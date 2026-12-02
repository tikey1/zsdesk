#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Rust 模块布局门禁 —— 静态拦截 `error[E0583]: file not found for module`。

背景：本机无 cargo / rustc，`mod X;` 与磁盘布局不一致不会被静态发现，
只会在 CI 的 `cargo test` 里以 E0583 爆出来。第 11 次 CI 实测：
`zsdesk-coreui` 的 5 个模块全部找不到文件，Test 步骤直接失败，
后续 Gate S13 / cargo build / package 全部被连带跳过。
「没有执行器的规则只是建议」—— 所以把 Rust 的模块文件解析规则机械复现，
并在 CI 的 `cargo test` **之前**执行。

Rust 2018+ 规则（简化到本项目实际用到的形态）：
  * `mod X;` —— 若紧邻 `#[path = "P"]`，文件 = dirname(F)/P；
    否则 F 为 mod-rs（`lib.rs` / `main.rs` / `mod.rs`）时找
    `dirname(F)/X.rs` 或 `dirname(F)/X/mod.rs`；
    F 为 non-mod-rs 时找 `dirname(F)/stem(F)/X.rs` 或
    `dirname(F)/stem(F)/X/mod.rs`。
  * `mod X { ... }` 是内联模块，不需要文件。
  * 找到的模块文件递归检查。

只做**文件存在性**判定，不解析 Rust 类型（那是 rustc 的职责，本机没有）。

支持 `#[path = "P"]` 与 `mod X;` 同行（含 `#[cfg(test)] #[path = "P"] mod X;`）：
同行 path/mod 就地配对，path 不跨行泄漏给下一行 `mod`；搜索前对字符串
字面量做等长掩码，避免 `let s = "mod fake;";` 造成假 FAIL。

已知局限：一行多个 `mod` 声明只取首个（本仓库无此写法）。

用法：
    python3 scripts/gates/rust_module_layout_check.py
    python3 scripts/gates/rust_module_layout_check.py --root <项目目录>

退出码：0 = 全过；1 = 有 FAIL；2 = 用法错误。
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

# `pub mod` / `pub(crate) mod` / `mod`，末尾 ; 表示外部模块，{ 表示内联模块。
# 无 ^ 锚：配合 .search() 识别同行 `#[path = "P"] mod X;`。
# \b 防止在 `submod X;` 之类标识符中间误命中 `mod`。
_MOD_DECL = re.compile(
    r"\b(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*([;{])"
)
_PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]')
_MOD_RS_NAMES = frozenset({"lib.rs", "main.rs", "mod.rs"})


def strip_comments(src: str) -> str:
    """把行注释 / 块注释替换成空格，保留换行与字符串内容，行号不丢失。"""
    out = []
    in_block = False
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        nxt = src[i + 1] if i + 1 < n else ""
        if in_block:
            if c == "*" and nxt == "/":
                out.append("  ")
                i += 2
                in_block = False
                continue
            out.append("\n" if c == "\n" else " ")
            i += 1
            continue
        if c == "/" and nxt == "*":
            out.append("  ")
            i += 2
            in_block = True
            continue
        if c == "/" and nxt == "/":
            j = src.find("\n", i)
            if j == -1:
                j = n
            out.append(" " * (j - i))
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n:
                if src[j] == "\\":
                    j += 2
                    continue
                if src[j] == '"':
                    j += 1
                    break
                j += 1
            out.append(src[i:j])
            i = j
            continue
        out.append(c)
        i += 1
    return "".join(out)


def mask_strings(line: str) -> str:
    """把字符串字面量内容替换为等长空格，引号与长度原样保留。

    strip_comments 原样保留字符串，直接对原文 .search() 会把
    `let s = "mod fake;";` 当成真实的 mod 声明。掩码只用于搜索定位；
    `#[path]` 的取值仍从原文对应 span 提取（掩码版 [^\\"]+ 命中空格，
    span 位置不变），因此两者不会错位。
    """
    out = []
    in_str = False
    i = 0
    n = len(line)
    while i < n:
        c = line[i]
        if in_str and c == "\\":
            out.append(" " * min(2, n - i))  # 转义序列两字符都占位
            i += 2
            continue
        if c == '"':
            out.append('"')
            in_str = not in_str
            i += 1
            continue
        out.append(" " if in_str else c)
        i += 1
    return "".join(out)


def rel(root: Path, path: Path) -> str:
    try:
        return str(path.resolve().relative_to(root))
    except ValueError:
        return str(path)


def resolve_mod(name: str, tail: str, path_value, is_mod_rs: bool,
                path: Path, root: Path, lineno: int, fails: list, seen: set) -> None:
    """解析一条 `mod NAME;`：`path_value` 是同行/暂存下来的 #[path] 值（或 None）。"""
    if tail == "{":
        return  # 内联模块，不需要文件
    if path_value:
        candidates = [path.parent / path_value]
    elif is_mod_rs:
        candidates = [path.parent / f"{name}.rs", path.parent / name / "mod.rs"]
    else:
        base = path.parent / path.stem
        candidates = [base / f"{name}.rs", base / name / "mod.rs"]

    found = next((c for c in candidates if c.is_file()), None)
    if found is None:
        tried = ", ".join(rel(root, c) for c in candidates)
        fails.append(
            f"{rel(root, path)}:{lineno}: mod {name} 找不到模块文件"
            f"（已试 {tried}）—— rustc 会报 E0583"
        )
    else:
        check_file(found, root, fails, seen)


def check_file(path: Path, root: Path, fails: list, seen: set) -> None:
    real = path.resolve()
    if real in seen:
        return
    seen.add(real)

    try:
        src = path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as exc:
        fails.append(f"{rel(root, path)}: 读取失败（{exc}）")
        return

    clean = strip_comments(src)
    is_mod_rs = path.name in _MOD_RS_NAMES
    pending_path = None  # type: str | None

    for lineno, line in enumerate(clean.splitlines(), 1):
        masked = mask_strings(line)  # 字符串内容置空格，位置与原文一一对应
        pm = _PATH_ATTR.search(masked)
        dm = _MOD_DECL.search(masked)

        if pm and dm:
            # ① 同行 path + mod：就地配对，path 值从原文取，绝不泄漏给下一行。
            value = line[pm.start(1):pm.end(1)]
            name, tail = dm.group(1), dm.group(2)
            resolve_mod(name, tail, value, is_mod_rs,
                        path, root, lineno, fails, seen)
            pending_path = None
        elif dm:
            # ② 仅 mod：用之前暂存下来的 pending_path（如有）。
            name, tail = dm.group(1), dm.group(2)
            resolve_mod(name, tail, pending_path, is_mod_rs,
                        path, root, lineno, fails, seen)
            pending_path = None
        elif pm:
            # ③ 仅 path：暂存给下一行的 mod。
            pending_path = line[pm.start(1):pm.end(1)]
        else:
            # ④ 皆无：保留原有「#[cfg] 等属性不打断」逻辑。
            stripped = line.strip()
            if stripped and not stripped.startswith("#[") and not stripped.startswith("#!["):
                pending_path = None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".", help="项目根目录（默认当前目录）")
    args = ap.parse_args()
    root = Path(args.root).resolve()

    crate_srcs = sorted((root / "crates").glob("*/src"))
    if not crate_srcs:
        print(f"找不到 {root / 'crates'} 下的 crate 源码目录")
        return 2

    roots = []
    for s in crate_srcs:
        for name in ("lib.rs", "main.rs"):
            p = s / name
            if p.is_file():
                roots.append(p)
    if not roots:
        print("FAIL —— 找不到任何 crate root（lib.rs / main.rs），门禁拒绝空过")
        return 1

    fails = []
    seen = set()
    for r in roots:
        check_file(r, root, fails, seen)

    print(f"检查 {len(roots)} 个 crate root，递归覆盖 {len(seen)} 个 Rust 文件")
    if fails:
        print(f"FAIL —— {len(fails)} 处：")
        for f in fails:
            print("  -", f)
        return 1
    print("PASS —— 所有 mod 声明都能解析到真实文件（不会触发 E0583）。")
    return 0


# Windows runner 的 stdout 默认 cp1252，直接打印中文会抛 UnicodeEncodeError，
# 让门禁以「看起来失败」的方式崩掉（第 12 次 CI 的 Gate S14 实测）。
# 强制 UTF-8，保证脚本在 CI / 本机 / 被 import 时行为一致。
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

if __name__ == "__main__":
    sys.exit(main())
