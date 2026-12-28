#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
英文译文目录门禁 —— 静态核对源码中的中文字面量键是否都在 strings.en.json 里有译文。

背景：历史扫描脚本的转义解码只处理 `\\n \\r \\" \\\\`，把 Rust 源码里的 `\\t`
静默回落成字符 `t`，导致带真实 U+0009 的菜单项被误报为缺键；若照误报补字面
`\\\\t` 伪键，运行时传入的却是 U+0009，永不命中，还会污染 build.rs 生成的
blob 与 tr_format! 宏臂。本门禁完整复现 Rust 字符串转义解码，只认真实键。

用法：
    python3 scripts/gates/english_catalog_check.py
    python3 scripts/gates/english_catalog_check.py --root <项目目录>

默认项目根：脚本所在目录的上两级（scripts/gates/ -> 项目根）。
退出码：0 = 通过（可含 INFO）；1 = 缺键，或目录存在重复键 / 空键 / 空白译文；
        2 = 用法 / 环境错误（项目目录不存在、目录文件缺失、坏 JSON、非法转义）。

本脚本严格只读：不写任何文件、不调用 cargo、不做编译通过断言。

已知局限（只覆盖指定入口与首参字面量）：
  · 只扫 `crates/**/*.rs`（跳过 target/ 与 OUT_DIR），不扫其他 crate 或外部文件；
  · 只认 `i18n::text` / `i18n::wide` / `tr` / `tr_format`（可带 `!`）调用的首个
    字符串字面量参数；变量传入 `tr(s)`、`format!` 内嵌中文、跨行拼接
    （`"..." + "..."` 或 `concat!`）、`r#"..."#` 原始字符串均不覆盖；
  · 不做 Rust 注释剥离，注释里形状相同的调用也会被计入（沿用历史口径）；
  · 不判断译文语义是否准确，只判断键存在且译文非空白。
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import defaultdict
from pathlib import Path

CATALOG_REL = "crates/zsdesk-core/resources/strings.en.json"
CRATES_REL = "crates"

# 与历史扫描口径一致的入口集合；`!?` 覆盖 tr_format! 等宏调用。
LITERAL_RE = re.compile(
    r'\b(?:i18n::text|i18n::wide|tr|tr_format)\s*!?\(\s*"((?:[^"\\]|\\.)*)"'
)

SIMPLE_ESCAPES = {
    "n": "\n",
    "r": "\r",
    "t": "\t",
    "\\": "\\",
    '"': '"',
    "'": "'",
    "0": "\0",
}
HEX_DIGITS = frozenset("0123456789abcdefABCDEF")


class EnvironmentError_(Exception):
    """用法 / 环境错误（退出码 2）。"""


def decode_rust_literal(literal: str, loc: str) -> str:
    """完整解码 Rust 普通字符串字面量中的转义序列。

    支持 \\n \\r \\t \\\\ \\" \\' \\0 \\xNN \\u{...}；未知转义直接抛出
    EnvironmentError_，绝不吞掉反斜杠或静默回落成字母。
    """
    out: list[str] = []
    i = 0
    n = len(literal)
    while i < n:
        ch = literal[i]
        if ch != "\\":
            out.append(ch)
            i += 1
            continue
        if i + 1 >= n:
            raise EnvironmentError_(f"{loc}: 字符串末尾出现悬挂反斜杠")
        esc = literal[i + 1]
        if esc in SIMPLE_ESCAPES:
            out.append(SIMPLE_ESCAPES[esc])
            i += 2
        elif esc == "x":
            digits = literal[i + 2:i + 4]
            if len(digits) != 2 or any(d not in HEX_DIGITS for d in digits):
                raise EnvironmentError_(f"{loc}: 非法 `\\x` 转义 `\\{literal[i + 1:i + 4]}`")
            out.append(chr(int(digits, 16)))
            i += 4
        elif esc == "u":
            if i + 2 >= n or literal[i + 2] != "{":
                raise EnvironmentError_(f"{loc}: 非法 `\\u` 转义，缺少 `{{`")
            close = literal.find("}", i + 3)
            if close == -1:
                raise EnvironmentError_(f"{loc}: 非法 `\\u` 转义，缺少 `}}`")
            digits = literal[i + 3:close]
            if not 1 <= len(digits) <= 6 or any(d not in HEX_DIGITS for d in digits):
                raise EnvironmentError_(f"{loc}: 非法 `\\u{{{digits}}}` 转义")
            codepoint = int(digits, 16)
            if 0xD800 <= codepoint <= 0xDFFF or codepoint > 0x10FFFF:
                raise EnvironmentError_(f"{loc}: `\\u{{{digits}}}` 不是合法 Unicode 标量值")
            out.append(chr(codepoint))
            i = close + 1
        else:
            raise EnvironmentError_(
                f"{loc}: 未知 Rust 转义 `\\{esc}` —— 拒绝静默回落，请检查源码字面量"
            )
    return "".join(out)


def load_catalog(path: Path) -> tuple[dict[str, str], list[str]]:
    """读取目录并返回 (键值字典, FAIL 列表)；坏 JSON 抛 EnvironmentError_。"""
    try:
        raw = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise EnvironmentError_(f"无法读取 {CATALOG_REL}: {exc}") from exc

    pairs: list[list[tuple[str, object]]] = []

    def object_pairs_hook(items: list[tuple[str, object]]) -> dict[str, object]:
        pairs.append(items)
        return dict(items)

    try:
        data = json.loads(raw, object_pairs_hook=object_pairs_hook)
    except json.JSONDecodeError as exc:
        raise EnvironmentError_(f"{CATALOG_REL}: JSON 解析失败 → {exc}") from exc

    if not isinstance(data, dict):
        raise EnvironmentError_(f"{CATALOG_REL}: 顶层不是 JSON 对象")

    fails: list[str] = []
    for obj in pairs:
        seen: set[str] = set()
        for key, value in obj:
            if key in seen:
                fails.append(f"目录重复键：{key!r}")
            seen.add(key)

    catalog: dict[str, str] = {}
    for key, value in data.items():
        if not key.strip():
            fails.append(f"目录空键：{key!r}")
        if not isinstance(value, str):
            raise EnvironmentError_(f"{CATALOG_REL}: 键 {key!r} 的译文不是字符串")
        if not value.strip():
            fails.append(f"目录空白译文：{key!r} -> {value!r}")
        catalog[key] = value
    return catalog, fails


def is_skipped(path: Path, out_dir: Path | None) -> bool:
    """跳过 target/ 与 OUT_DIR 下的生成文件。"""
    parts = path.parts
    if "target" in parts or "OUT_DIR" in parts:
        return True
    if out_dir is not None:
        try:
            path.relative_to(out_dir)
            return True
        except ValueError:
            pass
    return False


def scan_sources(crates_dir: Path, out_dir: Path | None
                 ) -> tuple[int, int, dict[str, list[str]]]:
    """扫描 crates/**/*.rs，返回 (文件数, 字面量数, {解码后键: [file:line]})。"""
    rs_files = sorted(p for p in crates_dir.rglob("*.rs")
                      if p.is_file() and not is_skipped(p, out_dir))
    occurrences: dict[str, list[str]] = defaultdict(list)
    literal_count = 0
    for path in rs_files:
        text = path.read_text(encoding="utf-8")
        for match in LITERAL_RE.finditer(text):
            line_no = text.count("\n", 0, match.start()) + 1
            loc = f"{path.as_posix()}:{line_no}"
            key = decode_rust_literal(match.group(1), loc)
            occurrences[key].append(loc)
            literal_count += 1
    return len(rs_files), literal_count, occurrences


def parse_args() -> argparse.Namespace:
    # <repo>/scripts/gates/english_catalog_check.py -> parents[2] = <repo>
    default_root = Path(__file__).resolve().parents[2]
    ap = argparse.ArgumentParser(description="英文译文目录静态门禁（只读）")
    ap.add_argument("--root", default=str(default_root),
                    help="项目根目录（默认脚本所在目录的上两级）")
    return ap.parse_args()


def main() -> int:
    args = parse_args()
    root = Path(args.root).resolve()
    catalog_path = root / CATALOG_REL
    crates_dir = root / CRATES_REL

    print("英文译文目录门禁 —— 源码字面量键 vs strings.en.json（静态，只读，不编译）")
    print(f"项目根：{root}")

    if not root.is_dir():
        print(f"FAIL  项目目录不存在：{root}")
        return 2
    if not catalog_path.is_file():
        print(f"FAIL  目录文件缺失：{catalog_path}")
        return 2
    if not crates_dir.is_dir():
        print(f"FAIL  源码目录缺失：{crates_dir}")
        return 2

    env_out_dir = os.environ.get("OUT_DIR")
    out_dir = Path(env_out_dir).resolve() if env_out_dir else None

    try:
        catalog, catalog_fails = load_catalog(catalog_path)
        file_count, literal_count, occurrences = scan_sources(crates_dir, out_dir)
    except EnvironmentError_ as exc:
        print(f"FAIL  {exc}")
        return 2

    print(f"目录键数：{len(catalog)}")
    print(f"扫描文件：{file_count} 个 .rs；首参字面量：{literal_count} 处；"
          f"去重后键：{len(occurrences)} 个")

    for msg in catalog_fails:
        print(f"  FAIL  {msg}")

    missing = {key: locs for key, locs in occurrences.items() if key not in catalog}
    if missing:
        print(f"  FAIL  缺少英译键：{len(missing)} 个（以下为源码出现位置）")
        for key in sorted(missing):
            print(f"    {key!r}")
            for loc in sorted(missing[key]):
                print(f"      {loc}")
    else:
        print("  PASS  所有源码字面量键均在目录中")

    unused = sorted(set(catalog) - set(occurrences))
    print(f"  INFO  目录未被静态扫描命中：{len(unused)} 个（仅提示，不判 FAIL）")

    print()
    if catalog_fails or missing:
        print(f"FAIL —— {len(catalog_fails)} 处目录问题 / {len(missing)} 个缺键")
        return 1
    print("PASS —— 英文译文目录门禁通过")
    return 0


# Windows runner 的 stdout 默认 cp1252，直接打印中文键会抛 UnicodeEncodeError。
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

if __name__ == "__main__":
    sys.exit(main())
