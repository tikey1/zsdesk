#!/usr/bin/env python3
"""matrix_calc.py -- zsdesk -> zsdesk-coreui 文件级迁移矩阵统计工具.

口径（架构师终裁，见 spec/migration-matrix.md 头部）:
  * 基准 = 上游 v0.4.5 `9fbb767` 单一代码面；输入恒为 `git ls-tree -r <ref>` 的 .rs 清单。
  * 不取 fork 工作树、不双基准。工作树是装配结果，不能当基准倒推。
  * 行数统一 `wc -l` 语义（统计换行符个数），不读工作树文件。
  * CLS 四档分类表覆盖 v0.4.5 全部 222 个 .rs：
      - 保留 v0.3.11 旧表对 138 个存量文件的判档；
      - 桌面 22 个文件按最高优先级「明确不做」强制判「删除」；
      - 其余 84 个新增文件按依赖标记（ZSUI / IExplorerBrowser / Direct2D 等）判档。
  * 旧 v0.3.11 硬编码 BASE 临时目录与 138 行表已作废。

用法:
  python3 spec/tools/matrix_calc.py --ref 9fbb767
  python3 spec/tools/matrix_calc.py --ref 9fbb767 --repo <repo-root>
"""
import argparse
import collections
import os
import subprocess
import sys

DEFAULT_REF = "9fbb767dec663f404516535af2b83b56c9aa537c"
TIERS = ["直接复用", "改造", "重写", "删除"]

# 上游 v0.4.5 桌面相关 .rs（22 个）：按用户拍板「桌面代码彻底删、只留文件夹代码」，
# 一律判「删除」，逐项须确认为未被搬回 fork。
DESKTOP_RS = [
    "crates/zsdesk-app/examples/desktop_probe.rs",
    "crates/zsdesk-app/src/desktop/clipboard.rs",
    "crates/zsdesk-app/src/desktop/context_menu_regression.rs",
    "crates/zsdesk-app/src/desktop/drag_placement.rs",
    "crates/zsdesk-app/src/desktop/external_drop.rs",
    "crates/zsdesk-app/src/desktop/external_drop_regression.rs",
    "crates/zsdesk-app/src/desktop/fence.rs",
    "crates/zsdesk-app/src/desktop/host.rs",
    "crates/zsdesk-app/src/desktop/layer_regression.rs",
    "crates/zsdesk-app/src/desktop/lifecycle_regression.rs",
    "crates/zsdesk-app/src/desktop/menu_worker.rs",
    "crates/zsdesk-app/src/desktop/migration.rs",
    "crates/zsdesk-app/src/desktop/mod.rs",
    "crates/zsdesk-app/src/desktop/mouse_input.rs",
    "crates/zsdesk-app/src/desktop/outside_selection.rs",
    "crates/zsdesk-app/src/desktop/outside_selection_tests.rs",
    "crates/zsdesk-app/src/desktop/protocol.rs",
    "crates/zsdesk-app/src/desktop/return_to_desktop.rs",
    "crates/zsdesk-app/src/desktop/tencent_import.rs",
    "crates/zsdesk-app/src/desktop/window_message_regression.rs",
    "crates/zsdesk-core/src/model/desktop.rs",
    "crates/zsdesk-windows/src/desktop.rs",
]

# v0.4.5 四档分类表（222 条）：路径 -> 档位
CLS = {
"crates/zsdesk-app/build.rs":"直接复用",
"crates/zsdesk-app/examples/desktop_probe.rs":"删除",
"crates/zsdesk-app/examples/enum_probe.rs":"直接复用",
"crates/zsdesk-app/src/app.rs":"改造",
"crates/zsdesk-app/src/application_search.rs":"改造",
"crates/zsdesk-app/src/commands.rs":"改造",
"crates/zsdesk-app/src/context_menu_background.rs":"改造",
"crates/zsdesk-app/src/context_menu_child.rs":"直接复用",
"crates/zsdesk-app/src/context_menu_common.rs":"改造",
"crates/zsdesk-app/src/context_menu_namespace_tests.rs":"直接复用",
"crates/zsdesk-app/src/context_menu_prewarm.rs":"直接复用",
"crates/zsdesk-app/src/context_menu_process.rs":"改造",
"crates/zsdesk-app/src/context_menu_process_tests.rs":"改造",
"crates/zsdesk-app/src/context_menu_runtime_tests.rs":"直接复用",
"crates/zsdesk-app/src/context_preferences.rs":"直接复用",
"crates/zsdesk-app/src/desktop/clipboard.rs":"删除",
"crates/zsdesk-app/src/desktop/context_menu_regression.rs":"删除",
"crates/zsdesk-app/src/desktop/drag_placement.rs":"删除",
"crates/zsdesk-app/src/desktop/external_drop.rs":"删除",
"crates/zsdesk-app/src/desktop/external_drop_regression.rs":"删除",
"crates/zsdesk-app/src/desktop/fence.rs":"删除",
"crates/zsdesk-app/src/desktop/host.rs":"删除",
"crates/zsdesk-app/src/desktop/layer_regression.rs":"删除",
"crates/zsdesk-app/src/desktop/lifecycle_regression.rs":"删除",
"crates/zsdesk-app/src/desktop/menu_worker.rs":"删除",
"crates/zsdesk-app/src/desktop/migration.rs":"删除",
"crates/zsdesk-app/src/desktop/mod.rs":"删除",
"crates/zsdesk-app/src/desktop/mouse_input.rs":"删除",
"crates/zsdesk-app/src/desktop/outside_selection.rs":"删除",
"crates/zsdesk-app/src/desktop/outside_selection_tests.rs":"删除",
"crates/zsdesk-app/src/desktop/protocol.rs":"删除",
"crates/zsdesk-app/src/desktop/return_to_desktop.rs":"删除",
"crates/zsdesk-app/src/desktop/tencent_import.rs":"删除",
"crates/zsdesk-app/src/desktop/window_message_regression.rs":"删除",
"crates/zsdesk-app/src/early_window_hook.rs":"直接复用",
"crates/zsdesk-app/src/edition.rs":"直接复用",
"crates/zsdesk-app/src/explorer_forwarder.rs":"直接复用",
"crates/zsdesk-app/src/explorer_forwarder/visibility_guard.rs":"直接复用",
"crates/zsdesk-app/src/explorer_tray.rs":"改造",
"crates/zsdesk-app/src/fast_search.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/everything.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/everything_runtime.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/everything_status.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/mapped.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/metadata.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/native.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/native_scan.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/network.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/ntfs.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/query.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/runtime_regression.rs":"直接复用",
"crates/zsdesk-app/src/fast_search/snapshot.rs":"直接复用",
"crates/zsdesk-app/src/file_dialog_takeover.rs":"直接复用",
"crates/zsdesk-app/src/file_dialog_takeover/capabilities.rs":"直接复用",
"crates/zsdesk-app/src/file_dialog_takeover/guard.rs":"直接复用",
"crates/zsdesk-app/src/file_dialog_takeover/native_tests.rs":"直接复用",
"crates/zsdesk-app/src/file_dialog_takeover/watcher.rs":"直接复用",
"crates/zsdesk-app/src/flyout_menu.rs":"改造",
"crates/zsdesk-app/src/folder_dde.rs":"直接复用",
"crates/zsdesk-app/src/folder_size_data.rs":"直接复用",
"crates/zsdesk-app/src/framework_windows.rs":"删除",
"crates/zsdesk-app/src/installer_startup.rs":"直接复用",
"crates/zsdesk-app/src/instance.rs":"改造",
"crates/zsdesk-app/src/language.rs":"直接复用",
"crates/zsdesk-app/src/main.rs":"重写",
"crates/zsdesk-app/src/quick_search/control.rs":"改造",
"crates/zsdesk-app/src/quick_search/details.rs":"改造",
"crates/zsdesk-app/src/quick_search/mod.rs":"直接复用",
"crates/zsdesk-app/src/quick_search/popup.rs":"直接复用",
"crates/zsdesk-app/src/quick_search/resident.rs":"直接复用",
"crates/zsdesk-app/src/quick_search/shortcut.rs":"直接复用",
"crates/zsdesk-app/src/quick_search/timing.rs":"直接复用",
"crates/zsdesk-app/src/report_list.rs":"直接复用",
"crates/zsdesk-app/src/reveal.rs":"直接复用",
"crates/zsdesk-app/src/routing_control.rs":"直接复用",
"crates/zsdesk-app/src/runtime.rs":"改造",
"crates/zsdesk-app/src/shell_window_registry.rs":"改造",
"crates/zsdesk-app/src/storage.rs":"直接复用",
"crates/zsdesk-app/src/update_check.rs":"直接复用",
"crates/zsdesk-app/src/update_lanzou.rs":"直接复用",
"crates/zsdesk-app/src/update_shutdown.rs":"直接复用",
"crates/zsdesk-app/src/utility_buttons.rs":"改造",
"crates/zsdesk-app/src/utility_content.rs":"改造",
"crates/zsdesk-app/src/utility_panel.rs":"改造",
"crates/zsdesk-app/src/utility_panel_tests.rs":"改造",
"crates/zsdesk-app/src/utility_result_menu.rs":"直接复用",
"crates/zsdesk-app/src/utility_search.rs":"改造",
"crates/zsdesk-app/src/utility_table.rs":"改造",
"crates/zsdesk-app/src/win_e_bridge.rs":"改造",
"crates/zsdesk-app/src/window/address_input.rs":"改造",
"crates/zsdesk-app/src/window/archive_actions.rs":"直接复用",
"crates/zsdesk-app/src/window/bookmarks.rs":"直接复用",
"crates/zsdesk-app/src/window/column_browser.rs":"改造",
"crates/zsdesk-app/src/window/context_manager.rs":"改造",
"crates/zsdesk-app/src/window/context_menu.rs":"改造",
"crates/zsdesk-app/src/window/context_menu_regression.rs":"改造",
"crates/zsdesk-app/src/window/deferred_selection.rs":"改造",
"crates/zsdesk-app/src/window/detail_columns.rs":"改造",
"crates/zsdesk-app/src/window/diagnostics.rs":"改造",
"crates/zsdesk-app/src/window/dual_pane.rs":"重写",
"crates/zsdesk-app/src/window/everything_regression.rs":"直接复用",
"crates/zsdesk-app/src/window/folder_contents.rs":"直接复用",
"crates/zsdesk-app/src/window/folder_preview.rs":"直接复用",
"crates/zsdesk-app/src/window/folder_size_ranking.rs":"直接复用",
"crates/zsdesk-app/src/window/folder_sizes.rs":"直接复用",
"crates/zsdesk-app/src/window/folder_sizes_tests.rs":"改造",
"crates/zsdesk-app/src/window/font_scope.rs":"直接复用",
"crates/zsdesk-app/src/window/geometry.rs":"改造",
"crates/zsdesk-app/src/window/geometry_regression.rs":"改造",
"crates/zsdesk-app/src/window/global_search.rs":"改造",
"crates/zsdesk-app/src/window/hover_preview.rs":"改造",
"crates/zsdesk-app/src/window/image_decode.rs":"直接复用",
"crates/zsdesk-app/src/window/input.rs":"重写",
"crates/zsdesk-app/src/window/input_compat_tests.rs":"直接复用",
"crates/zsdesk-app/src/window/integrated_search.rs":"直接复用",
"crates/zsdesk-app/src/window/integration_navigation_regression.rs":"直接复用",
"crates/zsdesk-app/src/window/interaction_regression.rs":"改造",
"crates/zsdesk-app/src/window/keyboard.rs":"改造",
"crates/zsdesk-app/src/window/listary.rs":"直接复用",
"crates/zsdesk-app/src/window/media_preview.rs":"改造",
"crates/zsdesk-app/src/window/mod.rs":"重写",
"crates/zsdesk-app/src/window/mouse_gestures.rs":"重写",
"crates/zsdesk-app/src/window/mouse_navigation.rs":"直接复用",
"crates/zsdesk-app/src/window/navigation.rs":"改造",
"crates/zsdesk-app/src/window/paint.rs":"重写",
"crates/zsdesk-app/src/window/pane_input.rs":"改造",
"crates/zsdesk-app/src/window/picker.rs":"直接复用",
"crates/zsdesk-app/src/window/picker_regression.rs":"改造",
"crates/zsdesk-app/src/window/preview_handlers.rs":"改造",
"crates/zsdesk-app/src/window/preview_lifecycle_regression.rs":"改造",
"crates/zsdesk-app/src/window/preview_process.rs":"改造",
"crates/zsdesk-app/src/window/preview_selection.rs":"直接复用",
"crates/zsdesk-app/src/window/quick_preview.rs":"改造",
"crates/zsdesk-app/src/window/quicklook.rs":"改造",
"crates/zsdesk-app/src/window/quicklook_process_tests.rs":"改造",
"crates/zsdesk-app/src/window/rename_follow.rs":"直接复用",
"crates/zsdesk-app/src/window/routing_settings.rs":"直接复用",
"crates/zsdesk-app/src/window/search_panel.rs":"改造",
"crates/zsdesk-app/src/window/search_regression.rs":"改造",
"crates/zsdesk-app/src/window/selection_regression.rs":"改造",
"crates/zsdesk-app/src/window/session_regression.rs":"直接复用",
"crates/zsdesk-app/src/window/shell_registration.rs":"直接复用",
"crates/zsdesk-app/src/window/shell_reveal_regression.rs":"直接复用",
"crates/zsdesk-app/src/window/side_tabs.rs":"直接复用",
"crates/zsdesk-app/src/window/startup_settings.rs":"直接复用",
"crates/zsdesk-app/src/window/tab_contrast_regression.rs":"改造",
"crates/zsdesk-app/src/window/tab_transfer.rs":"直接复用",
"crates/zsdesk-app/src/window/terminal.rs":"改造",
"crates/zsdesk-app/src/window/thumbnail_regression.rs":"改造",
"crates/zsdesk-app/src/window/view_memory.rs":"直接复用",
"crates/zsdesk-app/src/window/wheel_input.rs":"重写",
"crates/zsdesk-app/src/window/window_actions.rs":"改造",
"crates/zsdesk-app/src/window/wps_preview.rs":"删除",
"crates/zsdesk-app/src/window/wps_render_process.rs":"删除",
"crates/zsdesk-core/build.rs":"直接复用",
"crates/zsdesk-core/src/error.rs":"直接复用",
"crates/zsdesk-core/src/i18n.rs":"直接复用",
"crates/zsdesk-core/src/lib.rs":"直接复用",
"crates/zsdesk-core/src/model.rs":"直接复用",
"crates/zsdesk-core/src/model/desktop.rs":"删除",
"crates/zsdesk-core/src/model/explorer.rs":"直接复用",
"crates/zsdesk-core/src/model/tab.rs":"直接复用",
"crates/zsdesk-core/src/model/view.rs":"直接复用",
"crates/zsdesk-core/src/path.rs":"直接复用",
"crates/zsdesk-platform/src/lib.rs":"直接复用",
"crates/zsdesk-platform/src/shell.rs":"改造",
"crates/zsdesk-ui/src/chrome.rs":"重写",
"crates/zsdesk-ui/src/lib.rs":"重写",
"crates/zsdesk-ui/src/menus.rs":"改造",
"crates/zsdesk-ui/src/theme.rs":"改造",
"crates/zsdesk-windows/build.rs":"直接复用",
"crates/zsdesk-windows/src/archive.rs":"直接复用",
"crates/zsdesk-windows/src/archive/system_reader.rs":"直接复用",
"crates/zsdesk-windows/src/archive/tests.rs":"直接复用",
"crates/zsdesk-windows/src/desktop.rs":"删除",
"crates/zsdesk-windows/src/enumerate.rs":"直接复用",
"crates/zsdesk-windows/src/flyout.rs":"改造",
"crates/zsdesk-windows/src/flyout_layout.rs":"改造",
"crates/zsdesk-windows/src/gfx.rs":"改造",
"crates/zsdesk-windows/src/integration.rs":"直接复用",
"crates/zsdesk-windows/src/lib.rs":"直接复用",
"crates/zsdesk-windows/src/ole/drop.rs":"改造",
"crates/zsdesk-windows/src/ole/mod.rs":"直接复用",
"crates/zsdesk-windows/src/shell/commands.rs":"直接复用",
"crates/zsdesk-windows/src/shell/compact_commands.rs":"直接复用",
"crates/zsdesk-windows/src/shell/drawn_menu.rs":"改造",
"crates/zsdesk-windows/src/shell/drawn_menu/command_icons.rs":"直接复用",
"crates/zsdesk-windows/src/shell/events.rs":"改造",
"crates/zsdesk-windows/src/shell/explorer_browser.rs":"改造",
"crates/zsdesk-windows/src/shell/feature_compatibility.rs":"直接复用",
"crates/zsdesk-windows/src/shell/file_dialogs.rs":"直接复用",
"crates/zsdesk-windows/src/shell/file_transfer.rs":"直接复用",
"crates/zsdesk-windows/src/shell/file_transfer_tests.rs":"直接复用",
"crates/zsdesk-windows/src/shell/folder_totals.rs":"直接复用",
"crates/zsdesk-windows/src/shell/icons.rs":"直接复用",
"crates/zsdesk-windows/src/shell/icons_alpha_tests.rs":"直接复用",
"crates/zsdesk-windows/src/shell/icons_worker.rs":"直接复用",
"crates/zsdesk-windows/src/shell/legacy_commands.rs":"直接复用",
"crates/zsdesk-windows/src/shell/menu.rs":"改造",
"crates/zsdesk-windows/src/shell/menu_catalog.rs":"直接复用",
"crates/zsdesk-windows/src/shell/menu_runtime_tests.rs":"改造",
"crates/zsdesk-windows/src/shell/menu_target.rs":"直接复用",
"crates/zsdesk-windows/src/shell/menu_target_tests.rs":"直接复用",
"crates/zsdesk-windows/src/shell/mod.rs":"直接复用",
"crates/zsdesk-windows/src/shell/namespace_tree.rs":"重写",
"crates/zsdesk-windows/src/shell/native_theme_test_context.rs":"直接复用",
"crates/zsdesk-windows/src/shell/new_menu.rs":"改造",
"crates/zsdesk-windows/src/shell/notify.rs":"直接复用",
"crates/zsdesk-windows/src/shell/packaged_commands.rs":"直接复用",
"crates/zsdesk-windows/src/shell/packaged_overlay.rs":"改造",
"crates/zsdesk-windows/src/shell/packaged_state_worker.rs":"改造",
"crates/zsdesk-windows/src/shell/pidl.rs":"直接复用",
"crates/zsdesk-windows/src/shell/quick_menu.rs":"改造",
"crates/zsdesk-windows/src/shell/search.rs":"直接复用",
"crates/zsdesk-windows/src/shell/shell_item.rs":"直接复用",
"crates/zsdesk-windows/src/shell/shell_item_contract_tests.rs":"直接复用",
"crates/zsdesk-windows/src/shell/view_background.rs":"删除",
"crates/zsdesk-windows/src/shell/view_background_regression.rs":"改造",
"crates/zsdesk-windows/src/shell/view_drop.rs":"改造",
"crates/zsdesk-windows/src/shell/view_state.rs":"改造",
"crates/zsdesk-windows/src/taskbar.rs":"直接复用",
"crates/zsdesk-windows/src/theme.rs":"改造",
}

def git(repo, *args):
    return subprocess.check_output(["git", "-C", repo, *args])

def resolve_repo(arg):
    return subprocess.check_output(
        ["git", "-C", arg, "rev-parse", "--show-toplevel"]
    ).decode("utf-8", "replace").strip()

def check_ref(repo, ref):
    try:
        kind = subprocess.check_output(
            ["git", "-C", repo, "cat-file", "-t", ref],
            stderr=subprocess.DEVNULL,
        ).decode().strip()
    except subprocess.CalledProcessError:
        sys.exit("ERROR: ref 不存在于本仓库: %s" % ref)
    if kind != "commit":
        sys.exit("ERROR: ref 不是 commit: %s (%s)" % (ref, kind))

def list_rs(repo, ref):
    out = git(repo, "ls-tree", "-r", ref, "--name-only").decode("utf-8", "replace")
    return sorted(p for p in out.splitlines() if p.endswith(".rs"))

def line_count(repo, ref, path):
    raw = git(repo, "show", "%s:%s" % (ref, path))
    return raw.count(b"\n")   # == wc -l

def main():
    ap = argparse.ArgumentParser(description="重算迁移矩阵四档统计（上游单一代码面）")
    ap.add_argument("--ref", default=DEFAULT_REF,
                    help="上游 commit ref，默认 9fbb767 (v0.4.5)。必须显式可传以复跑历史基准。")
    ap.add_argument("--repo", default=".",
                    help="git 仓库路径，默认当前目录；自动解析到仓库根。")
    args = ap.parse_args()

    repo = resolve_repo(args.repo)
    ref = args.ref
    check_ref(repo, ref)

    actual = list_rs(repo, ref)
    aset = set(actual)
    cset = set(CLS)

    print("基线 ref : %s" % ref)
    print("输入清单 : git ls-tree -r %s --name-only | grep '.rs$'" % ref)
    print("未分类   : %s" % (sorted(aset - cset) or "无"))
    print("多余     : %s" % (sorted(cset - aset) or "无"))
    print("总数     : actual=%d classified=%d" % (len(aset), len(cset)))

    tot = collections.defaultdict(lambda: [0, 0])            # tier -> [files, lines]
    pc = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))
    for p, c in CLS.items():
        if p not in aset:
            continue
        n = line_count(repo, ref, p)
        tot[c][0] += 1; tot[c][1] += n
        crate = p.split("/")[1]
        pc[crate][c][0] += 1; pc[crate][c][1] += n

    tf = tl = 0
    print("\n=== 总计 ===")
    for c in TIERS:
        print("%s: %d files, %d lines" % (c, tot[c][0], tot[c][1]))
        tf += tot[c][0]; tl += tot[c][1]
    print("TOTAL: %d files, %d lines" % (tf, tl))

    print("\n=== 分 crate ===")
    for crate in ["zsdesk-core", "zsdesk-platform", "zsdesk-ui", "zsdesk-windows", "zsdesk-app"]:
        d = pc[crate]
        s = sum(v[0] for v in d.values()); sl = sum(v[1] for v in d.values())
        parts = " | ".join("%s %d/%d" % (c, d[c][0], d[c][1]) for c in TIERS if c in d)
        print("%-16s %3d files %6d lines  %s" % (crate, s, sl, parts))

    print("\n=== 桌面 22 文件判档核对（须全部为删除）===")
    bad = [p for p in DESKTOP_RS if CLS.get(p) != "删除" or p not in aset]
    print("桌面文件数: %d / 22" % len(DESKTOP_RS))
    print("非删除或缺席: %s" % (bad or "无"))

    ok = (tf == 222 and tl == 76999 and not bad and not (aset ^ cset))
    print("\nSELF-CHECK: %s (expect 222 files / 76999 lines)" % ("PASS" if ok else "FAIL"))
    return 0 if ok else 1

if __name__ == "__main__":
    sys.exit(main())
