# 21 · 上游 v0.5.7 ~ v0.5.8 合并计划（架构师裁决，工程落地版）

> 本文是「上游 0.5.7 / 0.5.8 合并」的完整计划与裁决记录。执行分支：`integrate/upstream-0.5.8`；
> 合并基线：`da2d76d`（`origin/main`），上游：`FETCH_HEAD = 5f5ecbe`（`qiu7824/zsdesk`）。
> 本轮范围是**上游功能与稳定性同步**，不含 T04 观感补强（下一轮单独做）。

## 1. 范围基线

| 项目 | 值 |
|---|---|
| Fork HEAD / 合并基线 | `da2d76d` (`fix(coreui): box CoreUi for stable callback address [skip ci]`) |
| 上游 `FETCH_HEAD` | `5f5ecbe95ea5bafafb5c437c07f870bf2f283eb7` |
| 上游新增提交 | `450d9af` 0.5.7、`1cc3375` 0.5.8、`5f5ecbe` 0.5.8 深色视图/WebDAV 密码/文件夹标记/标签拖出 |
| Merge base | `68d25c4`（0.5.6 发布点） |
| 差异规模 | 233 文件 / +23886 / -23322 |
| `git merge-tree --write-tree da2d76d FETCH_HEAD` | 12 内容冲突 + 3 modify/delete 冲突，另有静默删除/覆盖风险 |
| 实际 `git merge --no-commit --no-ff FETCH_HEAD` | 15 个冲突（12 内容 + 3 `desktop/*` modify/delete），fork 专有目录未被自动删除 |
| 合并策略 | **以 fork 为基线、以上游为差异来源的「允许清单 + 显式 prune」**，禁止盲目 `checkout --ours/--theirs` |

允许进入的类别：文件管理器侧通用功能、后台压缩、大文件快速复制、目录改名/空白返回、选择与列表间距、标签拖出边框（仅文件管理器部分）、Win+E/接管/实例与宿主诊断、任务栏与快速访问、WebDAV 凭据记忆、新 crate `zsdesk-search`、通用安装与 payload 校验、译文目录 31 个非桌面键。

## 2. 硬契约阻断（上游内容不得进入）

1. **桌面格子复活**：`crates/zsdesk-app/src/desktop/*`、`crates/zsdesk-core/src/model/desktop.rs`、`crates/zsdesk-windows/src/desktop.rs`、`examples/desktop_probe.rs`、migration / backup / return_to_desktop / tencent_import、桌面快照/回滚/守卫，一律物理删除；`desktop/*` 三处 modify/delete 冲突保持删除。
2. **多 edition**：`edition.rs` 保留 fork `:1-31` 固定 `full`（features 仅 `network`）；`Cargo.toml` features 仅 `network`；`scripts/package.ps1` 的 `ValidateSet` 仅 `full`，不恢复 6 值。
3. **静态 CRT**：拒绝上游 `.cargo/config.toml` 的 `target-feature=+crt-static` 与 `package.ps1` 同 flag；保留动态 `/MD` 与 REDIST DLL 安装。
4. **Everything 打包**：`packaging/windows/zsdesk.iss` 与 `scripts/package.ps1` 不引入 `Everything.exe` 打包；仅保留用户自选外部 `Everything.exe` 的可选后端与 payload 拒绝检查。
5. **窗口级 Mica/Acrylic**：不得在 `--core-ui` 路径引入 `DWMWA_SYSTEMBACKDROP_TYPE`、`DwmExtendFrameIntoClientArea`、`SetWindowCompositionAttribute`；上游 `menus.rs` 材质菜单、`windows/src/theme.rs` DWM 材质、`storage.rs` 默认 Acrylic 均不引入 Core UI 路径。
6. **依赖与 pin**：不改 `core-ui` pin `1840d689`、不改 `zsui` pin `9631f077`；不改 `Cargo.lock` 中 `zsdesk-coreui 0.1.0` 块；不新增 `rust-glass` / `wgpu` / `winit` 等重量级依赖。
7. **产物文案**：`CHANGELOG.md` / `README.md` / `docs/user-guide.md` 以 fork 为底，仅取通用安装与 payload 校验，文案不得宣传桌面格子或窗口材质。

## 3. 逐类变更表

| 类别 | 处理 | 关键文件 |
|---|---|---|
| Fork 专有资产/契约 | 全部保留 fork 版本（上游删除视为拒绝） | `assets/*.uix`、`assets/themes.json`、`assets/ui-ids.json`、`crates/zsdesk-coreui/*`、`crates/zsdesk-ui/src/coreui/*`、`scripts/gates/*`、`spec/*`、`docs/05~16`、`README-FORK.md`、`DECISIONS.md`、`SPEC.md`、`PROJECT_STATE.md` |
| 桌面格子 | 显式 prune | `crates/zsdesk-app/src/desktop/*`、`model/desktop.rs`、`windows/src/desktop.rs`、`examples/desktop_probe.rs` |
| 大文件快速复制 | 移植 | `crates/zsdesk-windows/src/shell/fast_copy.rs`、`fast_copy_io.rs`、`fast_copy_progress.rs`、`file_transfer.rs`、`file_transfer_tests.rs`、`menu.rs` |
| 后台压缩 | 移植（剥离 fence 菜单分支） | `crates/zsdesk-app/src/context_menu_zip.rs`、`crates/zsdesk-windows/src/archive/create.rs`、`archive/tests.rs`、`context_menu_process.rs` |
| 目录改名 / 空白返回 | 移植并接到 fork 宿主 | `window/folder_rename.rs`、`folder_rename_regression.rs`、`blank_release.rs`、`integration_navigation_regression.rs` |
| 选择与列表观感 | 移植 | `window/selection_scroll.rs`、`list_spacing.rs`、`list_icon_pixels.rs`、`list_spacing_regression.rs` |
| 标签拖出边框 | 仅文件管理器部分；剥离 `desktop/external_drop.rs` 耦合 | `window/tab_outline.rs`、`input.rs`、`dual_pane.rs`、`window/mod.rs` |
| 宿主/接管/诊断 | 移植，删 `--desktop` kind 与 desktop pending，保留 `exit_after_close=false` 与 4 参 `background_state` | `win_e_bridge.rs`、`explorer_forwarder*`、`file_dialog_takeover*`、`instance.rs`、`runtime.rs`、`window/open_inbox.rs`、`window/diagnostics.rs` |
| 任务栏/快速访问 | 移植 | `taskbar.rs`、`shell/quick_pins.rs`、`shell/quick_access_state.rs` |
| WebDAV 凭据记忆 | 移植，删 desktop layout 字段与文案，保留 `#[serde(deny_unknown_fields)]` | `profile_sync/credentials.rs`、`profile_sync/dialog.rs`、`profile_sync.rs`、`resources/zsdesk.rc` |
| 搜索提速 crate | 移植 | 新 crate `crates/zsdesk-search`（加入 workspace members 与 `Cargo.lock`，保留 `zsdesk-coreui 0.1.0`） |
| 译文目录 | 1756 → 1787（+31 非桌面键，-0，保留 fork 20 键，拒绝 36 桌面键） | `crates/zsdesk-core/resources/strings.en.json` |
| 安装与打包 | fork 为底，仅取通用 payload 校验与 ZIP 哈希校验 | `packaging/windows/zsdesk.iss`、`scripts/package.ps1`、`compact-full.nsi` |
| 文档 | fork 为底，仅补通用 0.5.8/0.5.7 可移植条目 | `CHANGELOG.md`、`README.md`、`docs/user-guide.md` |

## 4. 15 个冲突逐项裁决

| # | 冲突文件 | 裁决 |
|---|---|---|
| 1 | `CHANGELOG.md` | fork 头保留；新增 0.5.8/0.5.7 仅可移植条目，剔除桌面/版型/材质宣传 |
| 2 | `README.md` | 取 fork 全文，同步版本注记至 v0.5.8 |
| 3 | `crates/zsdesk-app/src/app.rs` | 取 fork CLI（拒 `--desktop`/`--desktop-guard`/`ImportTencent`/`verify_desktop_manifest`）；仅摘 `direct_activation`、`direct_selection` 与对应测试 |
| 4 | `crates/zsdesk-app/src/desktop/drag_placement.rs` | modify/delete → 保持删除 |
| 5 | `crates/zsdesk-app/src/desktop/host.rs` | modify/delete → 保持删除 |
| 6 | `crates/zsdesk-app/src/desktop/mod.rs` | modify/delete → 保持删除（连同 `loose_layout.rs` 一并删除） |
| 7 | `crates/zsdesk-app/src/edition.rs` | 取 fork `:1-31` 固定 `full` |
| 8 | `crates/zsdesk-app/src/main.rs` | 取 fork `--core-ui` 开关与 `update_shutdown` 返回语义 |
| 9 | `crates/zsdesk-app/src/profile_sync/dialog.rs` | 取上游凭据记忆逻辑，3 处确认文案去掉「和桌面格子布局」 |
| 10 | `crates/zsdesk-app/src/runtime.rs` | 取 `load_ui`、宿主崩溃报告、打开诊断、`Notice::Recover`、`direct_activation/selection`；删 `--desktop` kind、`exit_desktop_pending`、`desktop::pending_menu_threads` / `request_local_quit` |
| 11 | `crates/zsdesk-core/resources/strings.en.json` | 取 fork 1756 键 + 上游 31 非桌面键译文 = 1787；拒绝 36 桌面键 |
| 12 | `crates/zsdesk-ui/src/menus.rs` | 取 fork 菜单；剥离上游桌面格子组与 `desktop_running` / `exit-desktop-on-last-window` 分支；保留「快速复制（文件和文件夹）」文案 |
| 13 | `docs/user-guide.md` | fork 为底，版本 0.5.8 + WebDAV 凭据、标签拖出、文件夹右键标记的通用段落 |
| 14 | `packaging/windows/zsdesk.iss` | 取 fork 全文（已含 `manifest.sha256` 与 Everything 拒绝检查，动态 CRT DLL） |
| 15 | `scripts/package.ps1` | 取 fork 的 `ValidateSet('full')`、动态 CRT、REDIST；摘 `Find-ZipCompiler` / `New-PortableArchive` / Everything payload 拒绝与通用说明文案 |

静默风险处置：
- `crates/zsdesk-app/src/update_shutdown.rs` 自动合并引入上游 `crate::desktop::owns_host` 与 `run_if_requested() -> Option<Result<i32>>` → 恢复 fork 版本。
- `crates/zsdesk-app/src/window/input.rs` 自动合并引入 `exit-desktop-on-last-window` 菜单分支与桌面提示文案 → 剥离。
- `crates/zsdesk-ui/src/menus.rs` 自动合并引入 `desktop_running` 与 `exit-desktop-on-last-window` → 剥离。
- `crates/zsdesk-app/src/context_menu_process.rs` 中上游「desktop fence」注释 → 改为中性表述。

## 5. 版本核查

| 位置 | 目标 | 实测 |
|---|---|---|
| `Cargo.toml:13` `[workspace.package].version` | `0.5.8` | `0.5.8` |
| `Cargo.lock` 6 个工作区 crate（app/core/platform/search/ui/windows） | `0.5.8` | 全部 `0.5.8` |
| `Cargo.lock` `zsdesk-coreui` | `0.1.0` 不变 | `0.1.0`，依赖 `libloading` 不变 |
| `crates/zsdesk-app/resources/zsdesk.rc:16-17` | `FILEVERSION/PRODUCTVERSION 0,5,8,0` 且字符串 `0.5.8` | 一致 |
| `packaging/core-ui-revision.txt` | `1840d689` | `1840d689b51a32d392dbf06b8d594aef96696a80` |
| `packaging/zsui-revision.txt` | `9631f077` | `9631f077c83d8e4d7de2edefeeb16b4cc2afdbbf` |

## 6. 深色视图风险

上游 0.5.8 的深色修复（回收站删除文件、移动鼠标、切换标签、关闭窗口时的白闪；刷新后目录恢复浅色背景）落在 `crates/zsdesk-app/src/window/paint.rs`、`file_layout.rs`、`input.rs`、`list_icon_pixels.rs`、`dark_folder_regression.rs` 等 native 窗口路径。本 fork 的默认路径仍是 Win32/ZSUI，`--core-ui` 只是显式开关；因此：
- 深色修复对默认路径可直接生效，但需 CI 真机/集成测试确认；
- **风险**：`assets/themes.json` 与 `assets/*.uix` 的观感令牌未动（本轮禁止改），`--core-ui` 深色视图的白色闪烁**不因本次上游 native 修复而自动消失**；该问题留到 T04 观感补强单独评估；
- 验收口径：不得把上游深色修复表述为「Core UI 深色视图已修复」。

## 7. fluent-rust 参照与 rust-glass 纠偏

架构侧曾讨论用 `fluent-rust`（WinUI 风格资源/主题参照）与 `rust-glass`（窗口材质库）补齐观感；本次裁决：
- **fluent-rust 只作视觉参照**（配色、层次、状态色、间距刻度），不引入为运行时依赖，也不改 `assets/themes.json` 中已拍板的令牌键集；
- **rust-glass 纠偏**：不引入 `rust-glass` / `wgpu` / `winit`，理由是该路线带来重量级渲染栈与 DWM 窗口级材质，违背 D13 与 `docs/16` 的「不引入窗口级 Mica/Acrylic、不追跑分」契约；上游 0.5.8 的 DWM 材质代码同样不进来；
- 通用层次/状态色如要吸收，仅进入 `crates/zsdesk-ui/src/theme.rs` 的 `SurfacePalette` 公共 API（不得改成 `FencePalette`），并保持 `window/search_panel.rs` 的 `SurfacePalette` 契约。

## 8. D13 裁决

`DECISIONS.md` D13（用户 2026-11-13 拍板）：**无障碍与窗口材质 → 接受降级并记录**。
- core-ui 无 Mica/Acrylic、无高对比度、无 UIA 入口；QA Δ-B1 修正口径为 `backdrop` 并非零命中（widget 级 CSS `backdrop-filter` 与菜单模糊捕获存在），但**窗口级** `DWMWA_SYSTEMBACKDROP` / `DWMWA_MICA` / `SetWindowCompositionAttribute` / `ACCENT_POLICY` 为零命中，D13 三项限制结论不变；
- 本合并严禁在 Core UI 路径恢复窗口级材质，亦不得在文档/发行说明中宣传窗口材质；
- 复评条件：core-ui 上游补上 UIA 桥接或系统材质入口后再议。

## 9. 观感补强边界（T04 另轮）

- 本轮**不执行** T04；不改 `assets/themes.json` / `assets/*.uix` 的任何观感令牌；
- 允许后续在 T04 讨论的范围：fluent-rust 参照下的层次/状态色、间距刻度、Core UI 深色视图白闪，
  但必须继续满足 S13 token 命名空间、G05 双主题对比度 ≥ 4.5:1、D13 窗口材质零命中与 D15 标签合规。

## 10. 任务列表与门禁

| 任务 | 内容 | 状态 |
|---|---|---|
| T01 | `integrate/upstream-0.5.8` 建支、`merge --no-commit`、审计 15 冲突与 fork 专有文件 | 完成 |
| T02 | 逐类裁决冲突、硬契约阻断、静默风险 prune | 完成 |
| T03 | 可移植上游功能落地、版本 0.5.8、译文目录 1787 | 完成 |
| T04 | 观感补强（下一轮，本轮不做） | 未开始 |

门禁（本地静态，全部执行）：
- `english_catalog_check.py` —— **PASS**，目录 1787 键，missing=0；
- `rust_module_layout_check.py` —— **PASS**，7 crate root / 298 个 .rs，`mod` 全部可解析；
- `uix_tag_check.py` —— **PASS**；
- `theme_contrast_check.py` —— **PASS**，light 最低 5.78:1 / dark 最低 6.75:1；
- `qa_uix_verify.py` —— **PASS**，5 处非阻塞 WARN；
- `s13_token_namespace_check.py` —— **PASS**；
- `ui_id_manifest_check.py --root .` —— **PASS**，32 个唯一 id / 3 页；
- `coreui_export_gate.py` —— 需 `--dll`/`--source-dir`（CI `core-ui` job 的 S7' 门禁），本机无编译产物，未执行；
- AST 语法检查：`rustc 1.100.1` / `rustfmt 1.11.0-stable` 对全部 82 个新增/修改 `.rs` 做 `--emit stdout` 解析，**0 parse error**；
- 契约扫描（覆盖 `packaging/windows/compact-full.nsi`、`zsdesk.iss`、`package.ps1` 与全部源码）：桌面目录/文件不存在、安装包脚本无 `--desktop`/`--report-desktop`/`ResumeFences`/`FencesChoice`、源码与安装包脚本无桌面宿主退出偏好字段（`exit_desktop_on_last_window`，仅本契约说明中提及，代码零命中）、代码与配置无 `+crt-static`、Core UI 路径零 DWM 材质 API、payload 无 `Everything*.exe/dll/lng`、pin 与 lock 块未变、无 `rust-glass`/`wgpu`/`winit`。

## 11. CI 判读口径

本机 `cargo_run=false`（缺 MSVC `link.exe` / Windows SDK），**不得声称本地全量编译或测试通过**。编译、单测、打包、S7' 导出面门禁的结论全部以 CI 为准：
- `rust` job：S13 五门禁 + `cargo test --workspace --release --locked`；
- `core-ui` job：S7' `coreui_export_gate.py`；
- `package` job：`-RuntimeDir`（动态 CRT REDIST）+ `manifest.sha256` 校验 + 便携 ZIP 哈希校验。

CI 失败时按「先门禁 → 再编译 → 再测试 → 再打包」顺序定位；若出现 `E0583` 以 `rust_module_layout_check.py` 交叉核对；若出现英文译文缺失以 `english_catalog_check.py` 的 missing 列表定位。

## 12. 回滚命令

仅本地提交到 `integrate/upstream-0.5.8`，**不推送、不触发 CI**。若需回滚已合并提交：

```bash
git checkout main
git revert -m 1 <merge-commit-hash>
```

禁止 `reset --hard`、`force push`、`rebase` 已发布提交。若合并前需保留现场，可参照既有 `backup/pre-upstream-0.5.3-merge` / `backup/pre-upstream-0.5.6-merge` 建本地备份分支。
