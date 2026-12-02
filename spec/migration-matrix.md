# zsdesk → zsdesk-coreui 文件级迁移矩阵

> 契约编号：`ZC-MIG-001`
>
> 状态：已定（随 D11 生效）；2026-12-02 按架构师终裁重算基准，旧 v0.3.11 / v0.3.12 数字作废。
>
> 基线：`qiu7824/zsdesk` @ `9fbb767`（v0.4.5 上游代码面）。实测 `.rs` 数与行数以 `git ls-tree -r 9fbb767` + 逐文件 `wc -l` 为准；`spec/tools/matrix_calc.py` 须先加 `--ref` 方可重算，旧 v0.3.11 硬编码基线作废。
>
> 契约语义：本矩阵是「上游文件 → 本 fork 如何处置」的单向契约，输入恒为上游 v0.4.5 文件清单；四档描述每个上游文件的处置决定，勾选项 = 「已按所判档位处置完毕」。
>
> 基准终裁：取上游 v0.4.5 单一代码面，不取 fork 工作树，不双基准。理由：(1) 工作树是装配结果，拿结果当基准是用答案倒推题目；(2) 以工作树为基准，桌面代码已删会从清单消失而非落入删除档，抹掉「桌面彻底删」的审计痕迹；(3) 双基准破坏单一事实来源。
>
> 桌面代码「彻底删、只留文件夹代码」按最高优先级「明确不做」落入**删除档**：须将上游 22 个桌面 `.rs` 逐一列名（见 §5.1），逐项勾选 = 「确认未被搬回 fork」。不得压缩为一句「桌面全删」。
>
> fork 新增的 `crates/zsdesk-windows/src/shell/folder_services.rs` 与 core-ui 绑定层属「上游没有、fork 新写」，归第 6 节，与四档输入分列。

---

## 1. 四档定义

| 档 | 含义 | 判据 |
|---|---|---|
| **直接复用** | 原文件搬过去就能用，只需改 crate 名 / import 路径 | 文件内**不出现** ZSUI / `IExplorerBrowser` / `INameSpaceTreeControl` / ZSUI 窗口消息 |
| **改造** | 业务逻辑保留，**呈现层或依赖**要换 | 逻辑可留，但调用了 ZSUI 控件 / ExplorerBrowser / 原生树 / ZSUI 消息 |
| **重写** | 保留**意图**，代码基本重写 | 整个实现绑定在 ZSUI 的控件模型或原生 HWND 宿主上 |
| **删除** | 能力被明确放弃，或功能被替代 | 有明确替代物或明确的「不做」；**含用户拍板彻底删的 22 个桌面文件** |

---

## 2. 总计

| 档 | 文件数 | 行数 | 占行数比 |
|---|---:|---:|---:|
| 直接复用 | 113 | 25,851 | 33.6% |
| 改造 | 73 | 32,266 | 41.9% |
| 重写 | 10 | 7,026 | 9.1% |
| 删除 | 26 | 11,856 | 15.4% |
| **合计** | **222** | **76,999** | 100% |

**读法**：约 **75.5% 的代码行不需要从零写**（直接复用 113 + 改造 73 = 186 文件 / 58,117 行）。
需要从零写的是 **7,026 行（9.1%）** —— 这是 D01「全量移植」的**真实新增成本**
（不含 core-ui FFI 绑定层、不含自绘文件列表 / 导航树、不含 `.uix` 页面，见 §6）。

**删除档 26 文件 / 11,856 行的构成**：22 个桌面 `.rs`（11,050 行，用户拍板彻底删）+ 4 个既有「明确不做」（806 行，D04/D06）。
桌面代码是本次相对 v0.3.11 分类表的**最大变化**：旧表把 10 个桌面文件判为直接复用/改造，现在按最高优先级一律判删除。

> **注意**：重写 7,026 行与 §6 的新增代码是**两笔不同的账**：本表算「上游代码的处置」，
> §6 算「上游没有的新代码」。两者相加才是总工程量。

---

## 3. 分 crate 汇总

| 上游 crate | 文件 | 行数 | 直接复用 | 改造 | 重写 | 删除 |
|---|---:|---:|---|---|---|---|
| `zsdesk-core` | 10 | 2,316 | 9/1,393 | — | — | 1/923 |
| `zsdesk-platform` | 2 | 107 | 1/3 | 1/104 | — | — |
| `zsdesk-ui` | 4 | 2,307 | — | 2/1,222 | 2/1,085 | — |
| `zsdesk-windows` | 52 | 22,674 | 32/9,384 | 17/11,320 | 1/1,093 | 2/877 |
| `zsdesk-app` | 154 | 49,595 | 71/15,071 | 53/19,620 | 7/4,848 | 23/10,056 |
| **合计** | **222** | **76,999** | 113/25,851 | 73/32,266 | 10/7,026 | 26/11,856 |

---

## 4. 可勾选清单（上游 222 文件逐项）

> 勾选框 = 「这一项已按所判档位处置完毕」。行数均为 `git show 9fbb767:<path> | wc -l` 实测值。
> 标 **[新]** 的是 v0.4.5 相对 v0.3.11 新增的文件（84 个），其档位按依赖标记外推，逐档见本节表内分布。

### 4.1 `zsdesk-core` → `zsdesk-core`（10 文件 / 2,316 行）

| ✓ | 上游文件 | 行 | 档 | 处置要点 |
|---|---|---:|---|---|
| ☐ | `crates/zsdesk-core/build.rs` **[新]** | 15 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-core/src/error.rs` | 34 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-core/src/i18n.rs` **[新]** | 41 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-core/src/lib.rs` | 9 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-core/src/model.rs` | 6 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-core/src/model/desktop.rs` | 923 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-core/src/model/explorer.rs` | 934 | 直接复用 | `ExplorerSession` / `ExplorerTab` / `ShellLocation` —— 状态归属的权威模型 |
| ☐ | `crates/zsdesk-core/src/model/tab.rs` | 131 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-core/src/model/view.rs` | 163 | 直接复用 | `FileEntry` / `natural_cmp` / `RequestId` / `VisibleRange` |
| ☐ | `crates/zsdesk-core/src/path.rs` | 60 | 直接复用 | 原样搬运 / 改 import |

### 4.2 `zsdesk-platform` → `zsdesk-platform`（2 文件 / 107 行）

| ✓ | 上游文件 | 行 | 档 | 处置要点 |
|---|---|---:|---|---|
| ☐ | `crates/zsdesk-platform/src/lib.rs` | 3 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-platform/src/shell.rs` | 104 | 改造 | 加 `ShellItemSource` trait；`file_icon` 返回值 RGBA → BGRA 预乘 |

### 4.3 `zsdesk-ui` → `zsdesk-ui`（4 文件 / 2,307 行）

| ✓ | 上游文件 | 行 | 档 | 处置要点 |
|---|---|---:|---|---|
| ☐ | `crates/zsdesk-ui/src/chrome.rs` | 1,079 | 重写 | 窗口几何 / 标题栏 / 命令栏：ZSUI 控件 → `<TitleBar>` + `.uix` flex |
| ☐ | `crates/zsdesk-ui/src/lib.rs` | 6 | 重写 | 模块清单全变（filelist / navtree / preview / shell_page） |
| ☐ | `crates/zsdesk-ui/src/menus.rs` | 857 | 改造 | 菜单内容与启用规则保留；渲染改 `.uix` 声明式 `<menu>` |
| ☐ | `crates/zsdesk-ui/src/theme.rs` | 365 | 改造 | 令牌语义角色保留；取值改 core-ui `ui_theme_*()` |

### 4.4 `zsdesk-windows` → `zsdesk-windows`（52 文件 / 22,674 行）

| ✓ | 上游文件 | 行 | 档 | 处置要点 |
|---|---|---:|---|---|
| ☐ | `crates/zsdesk-windows/build.rs` | 28 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/archive.rs` **[新]** | 277 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/archive/system_reader.rs` **[新]** | 143 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/archive/tests.rs` **[新]** | 125 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/desktop.rs` | 571 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-windows/src/enumerate.rs` | 167 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/flyout.rs` | 733 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/flyout_layout.rs` | 248 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/gfx.rs` | 556 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/integration.rs` | 893 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/lib.rs` | 25 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/ole/drop.rs` | 117 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/ole/mod.rs` | 3 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/commands.rs` | 306 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/compact_commands.rs` **[新]** | 1,365 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/drawn_menu.rs` **[新]** | 1,006 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-windows/src/shell/drawn_menu/command_icons.rs` **[新]** | 280 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/events.rs` | 25 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/shell/explorer_browser.rs` | 1,077 | 改造 | `IExplorerBrowser` 不可嵌（D04）；枚举/视图状态逻辑要保留 |
| ☐ | `crates/zsdesk-windows/src/shell/feature_compatibility.rs` **[新]** | 137 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/file_dialogs.rs` **[新]** | 223 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/file_transfer.rs` | 799 | 直接复用 | `IFileOperation` —— D04 的核心复用点 |
| ☐ | `crates/zsdesk-windows/src/shell/file_transfer_tests.rs` | 528 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/folder_totals.rs` **[新]** | 119 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/icons.rs` | 501 | 直接复用 | `IShellItemImageFactory` → BGRA 预乘（改一处转换，不改结构） |
| ☐ | `crates/zsdesk-windows/src/shell/icons_alpha_tests.rs` | 99 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/icons_worker.rs` **[新]** | 399 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/legacy_commands.rs` **[新]** | 411 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/menu.rs` | 1,478 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/shell/menu_catalog.rs` **[新]** | 249 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/menu_runtime_tests.rs` | 399 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/shell/menu_target.rs` **[新]** | 225 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/menu_target_tests.rs` **[新]** | 159 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/mod.rs` | 39 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/namespace_tree.rs` | 1,093 | 重写 | `INameSpaceTreeControl` 不可嵌（D07-A）；数据源 + 自绘树 |
| ☐ | `crates/zsdesk-windows/src/shell/native_theme_test_context.rs` **[新]** | 73 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/new_menu.rs` | 74 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/shell/notify.rs` | 85 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/packaged_commands.rs` **[新]** | 981 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-windows/src/shell/packaged_overlay.rs` **[新]** | 2,506 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-windows/src/shell/packaged_state_worker.rs` **[新]** | 1,983 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-windows/src/shell/pidl.rs` | 67 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/quick_menu.rs` | 61 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/shell/search.rs` | 52 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/shell_item.rs` | 385 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/shell_item_contract_tests.rs` | 119 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/shell/view_background.rs` | 306 | 删除 | ExplorerBrowser 背景绘制，随 D04 一并作废 |
| ☐ | `crates/zsdesk-windows/src/shell/view_background_regression.rs` **[新]** | 313 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-windows/src/shell/view_drop.rs` **[新]** | 68 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-windows/src/shell/view_state.rs` | 369 | 改造 |  |
| ☐ | `crates/zsdesk-windows/src/taskbar.rs` | 122 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-windows/src/theme.rs` | 307 | 改造 |  |

### 4.5 `zsdesk-app` → `zsdesk-app`（154 文件 / 49,595 行）

| ✓ | 上游文件 | 行 | 档 | 处置要点 |
|---|---|---:|---|---|
| ☐ | `crates/zsdesk-app/build.rs` | 28 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/examples/desktop_probe.rs` | 46 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/examples/enum_probe.rs` | 30 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/app.rs` | 510 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/application_search.rs` **[新]** | 205 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/commands.rs` | 122 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/context_menu_background.rs` | 450 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/context_menu_child.rs` **[新]** | 246 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/context_menu_common.rs` **[新]** | 75 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/context_menu_namespace_tests.rs` **[新]** | 55 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/context_menu_prewarm.rs` **[新]** | 54 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/context_menu_process.rs` | 1,505 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/context_menu_process_tests.rs` | 1,054 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/context_menu_runtime_tests.rs` **[新]** | 95 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/context_preferences.rs` | 39 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/desktop/clipboard.rs` **[新]** | 22 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/context_menu_regression.rs` | 136 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/drag_placement.rs` **[新]** | 213 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/external_drop.rs` **[新]** | 69 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/external_drop_regression.rs` **[新]** | 74 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/fence.rs` | 936 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/host.rs` | 3,409 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/layer_regression.rs` | 109 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/lifecycle_regression.rs` **[新]** | 244 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/menu_worker.rs` | 414 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/migration.rs` | 586 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/mod.rs` | 1,469 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/mouse_input.rs` **[新]** | 136 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/outside_selection.rs` **[新]** | 267 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/outside_selection_tests.rs` **[新]** | 173 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/protocol.rs` **[新]** | 58 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/return_to_desktop.rs` | 298 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/tencent_import.rs` | 667 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/desktop/window_message_regression.rs` | 230 | 删除 | **桌面彻底删：确认未被搬回 fork** |
| ☐ | `crates/zsdesk-app/src/early_window_hook.rs` **[新]** | 29 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/edition.rs` | 42 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/explorer_forwarder.rs` | 514 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/explorer_forwarder/visibility_guard.rs` | 408 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/explorer_tray.rs` **[新]** | 61 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/fast_search.rs` | 342 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/everything.rs` | 324 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/everything_runtime.rs` | 143 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/everything_status.rs` **[新]** | 134 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/mapped.rs` **[新]** | 720 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/metadata.rs` | 449 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/native.rs` | 441 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/native_scan.rs` | 54 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/network.rs` **[新]** | 118 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/ntfs.rs` | 269 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/query.rs` | 125 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/runtime_regression.rs` | 492 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/fast_search/snapshot.rs` | 204 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/file_dialog_takeover.rs` **[新]** | 441 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/file_dialog_takeover/capabilities.rs` **[新]** | 169 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/file_dialog_takeover/guard.rs` **[新]** | 116 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/file_dialog_takeover/native_tests.rs` **[新]** | 137 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/file_dialog_takeover/watcher.rs` **[新]** | 286 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/flyout_menu.rs` | 136 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/folder_dde.rs` **[新]** | 378 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/folder_size_data.rs` **[新]** | 159 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/framework_windows.rs` | 81 | 删除 | ZSUI 窗口框架桥接 → core-ui 窗口 |
| ☐ | `crates/zsdesk-app/src/installer_startup.rs` **[新]** | 150 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/instance.rs` | 141 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/language.rs` **[新]** | 68 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/main.rs` | 98 | 重写 | 入口：`CoreUi::load_checked` → `ui_init_with_theme` → `ui_run` |
| ☐ | `crates/zsdesk-app/src/quick_search/control.rs` | 394 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/quick_search/details.rs` **[新]** | 147 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/quick_search/mod.rs` | 79 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/quick_search/popup.rs` **[新]** | 4 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/quick_search/resident.rs` | 204 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/quick_search/shortcut.rs` **[新]** | 412 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/quick_search/timing.rs` **[新]** | 127 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/report_list.rs` **[新]** | 165 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/reveal.rs` | 52 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/routing_control.rs` | 1,238 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/runtime.rs` | 351 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/shell_window_registry.rs` | 1,073 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/storage.rs` | 465 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/update_check.rs` **[新]** | 354 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/update_lanzou.rs` **[新]** | 73 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/update_shutdown.rs` **[新]** | 58 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/utility_buttons.rs` **[新]** | 321 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/utility_content.rs` **[新]** | 209 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/utility_panel.rs` **[新]** | 732 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/utility_panel_tests.rs` **[新]** | 352 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/utility_result_menu.rs` **[新]** | 413 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/utility_search.rs` **[新]** | 358 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/utility_table.rs` **[新]** | 595 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/win_e_bridge.rs` | 455 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/address_input.rs` | 45 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/archive_actions.rs` **[新]** | 115 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/bookmarks.rs` | 322 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/column_browser.rs` **[新]** | 694 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/context_manager.rs` **[新]** | 219 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/context_menu.rs` | 441 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/context_menu_regression.rs` | 854 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/deferred_selection.rs` | 99 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/detail_columns.rs` **[新]** | 346 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/diagnostics.rs` | 461 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/dual_pane.rs` | 743 | 重写 | 双栏宿主 → `.uix` flex；导航/选择逻辑拆出保留 |
| ☐ | `crates/zsdesk-app/src/window/everything_regression.rs` | 352 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/folder_contents.rs` **[新]** | 145 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/folder_preview.rs` **[新]** | 69 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/folder_size_ranking.rs` **[新]** | 219 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/folder_sizes.rs` | 268 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/folder_sizes_tests.rs` **[新]** | 124 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/font_scope.rs` **[新]** | 43 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/geometry.rs` | 119 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/geometry_regression.rs` | 431 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/global_search.rs` | 472 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/hover_preview.rs` | 374 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/image_decode.rs` | 272 | 直接复用 | 纯 WIC，零 UI 依赖；首版不接线（D02/D06） |
| ☐ | `crates/zsdesk-app/src/window/input.rs` | 1,195 | 重写 | 输入分发 ZSUI → core-ui 回调 |
| ☐ | `crates/zsdesk-app/src/window/input_compat_tests.rs` **[新]** | 127 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/integrated_search.rs` | 239 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/integration_navigation_regression.rs` | 192 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/interaction_regression.rs` | 483 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/keyboard.rs` | 156 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/listary.rs` | 60 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/media_preview.rs` **[新]** | 268 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/mod.rs` | 1,875 | 重写 | 窗口宿主核心：ZSUI 窗口 → core-ui 页面（现 1,875 行，风险最高） |
| ☐ | `crates/zsdesk-app/src/window/mouse_gestures.rs` | 101 | 重写 |  |
| ☐ | `crates/zsdesk-app/src/window/mouse_navigation.rs` | 67 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/navigation.rs` | 554 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/paint.rs` | 795 | 重写 | Direct2D 绘制 → core-ui 自绘 |
| ☐ | `crates/zsdesk-app/src/window/pane_input.rs` | 390 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/picker.rs` **[新]** | 250 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/picker_regression.rs` **[新]** | 136 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/preview_handlers.rs` | 142 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/preview_lifecycle_regression.rs` | 107 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/preview_process.rs` | 380 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/preview_selection.rs` | 101 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/quick_preview.rs` | 884 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/quicklook.rs` | 160 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/quicklook_process_tests.rs` | 113 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/rename_follow.rs` **[新]** | 166 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/routing_settings.rs` | 202 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/search_panel.rs` | 355 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/search_regression.rs` | 462 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/selection_regression.rs` | 451 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/session_regression.rs` **[新]** | 25 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/shell_registration.rs` | 166 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/shell_reveal_regression.rs` | 155 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/side_tabs.rs` **[新]** | 54 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/startup_settings.rs` | 161 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/tab_contrast_regression.rs` **[新]** | 161 | 改造 | [新] 依赖 ZSUI/ExplorerBrowser/Direct2D，呈现层改 core-ui |
| ☐ | `crates/zsdesk-app/src/window/tab_transfer.rs` **[新]** | 148 | 直接复用 | [新] 纯逻辑，原样搬运/改 import |
| ☐ | `crates/zsdesk-app/src/window/terminal.rs` | 170 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/thumbnail_regression.rs` | 152 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/view_memory.rs` | 250 | 直接复用 | 原样搬运 / 改 import |
| ☐ | `crates/zsdesk-app/src/window/wheel_input.rs` | 41 | 重写 |  |
| ☐ | `crates/zsdesk-app/src/window/window_actions.rs` | 171 | 改造 |  |
| ☐ | `crates/zsdesk-app/src/window/wps_preview.rs` | 269 | 删除 | D06：Office/WPS 进程内预览 → 「用系统程序打开」 |
| ☐ | `crates/zsdesk-app/src/window/wps_render_process.rs` | 150 | 删除 | D06：同上 |

---

## 4.6 预览链路逐个判定（含依赖核对）

> **核对方法**：对上游预览相关文件逐个 grep `use` / `super::` / `crate::` 依赖，确认它们**到底绑在什么宿主上**，再定档。**不凭文件名猜。**
> 依据：**D02**（GuoheView 只外部调 exe）+ **D06**（预览窗格保留、内容降级）+ **D04**（core-ui 不可嵌原生 HWND 子控件）。
> 行数为 v0.4.5 实测值（v0.3.11 旧值已失真）。

| 上游文件 | 行 | 实际依赖（实测 grep） | 宿主性质 | 档 |
|---|---:|---|---|---|
| `window/preview_process.rs` | 380 | `std::process::Command` + `Child` + `HWND` + `HANDLE` + `pipe` | 独立子进程 + 原生窗口 | 改造 |
| `window/quicklook.rs` | 160 | `use super::*` + `HWND` + `ERROR_IO_PENDING` + 命名管道 | 原生窗口 + 管道 IPC | 改造 |
| `window/quick_preview.rs` | 884 | `mod image_decode` + `super::wps_preview` + `HWND` + `implement!(COM)` | 原生窗口 + 依赖被删的 wps_preview | 改造（摘掉 WPS 分支） |
| `window/hover_preview.rs` | 374 | `use super::preview_process` + `WM_SHELL_NAVIGATED`/`WM_LAYOUT`/`WM_DPICHANGED` + 线程 | 原生窗口 + 自定义消息 | 改造 |
| `window/preview_handlers.rs` | 142 | `PreviewProviderPreference` + `GUID` + `HWND` | 逻辑 + 原生窗口 | 改造 |
| `window/preview_selection.rs` | 101 | `use super::super::Slot` + `pane_input::Identity` + `CoTaskMemFree` | 纯逻辑，无 UI 宿主 | 直接复用 |
| `window/image_decode.rs` | 272 | 仅 `use super::{fit_dimensions,read_stream,wide,MAX_*}` + WIC | 纯 WIC，零 UI 依赖 | 直接复用（首版不接线） |
| `window/thumbnail_regression.rs` | 152 | `use super::*` + `CoCreateInstance` + `edition::THEMED` | 回归测试 | 改造 |
| `window/paint.rs` | 795 | `use super::*` + Direct2D + WIC + `zsdesk_ui::{chrome,theme}` + `zsdesk_windows::gfx` | Direct2D 绘制 | 重写 |

### 4.6.1 判定结论

| 档 | 文件 | 行数 |
|---|---|---:|
| 直接复用 | `preview_selection.rs`、`image_decode.rs` | 373 |
| 改造 | `preview_process.rs`、`quicklook.rs`、`quick_preview.rs`、`hover_preview.rs`、`preview_handlers.rs`、`thumbnail_regression.rs` | 2,092 |
| 重写 | `paint.rs` | 795 |
| 删除 | `wps_preview.rs`、`wps_render_process.rs` | 419 |

**三条关键结论**：
1. **`image_decode.rs` 是纯 WIC，零 UI 依赖** → 直接复用，零改造成本；按 D02/D06 **首版不接入预览路径**（保留为 M3+ 可选能力）。全仓 grep `ghde|GuoheView|guohe` 零命中，zsdesk 完全不用 `ghde.dll`。
2. **四个文件的宿主是原生窗口 / 子进程 / 自定义窗口消息**：`preview_process`、`quicklook`、`hover_preview`、`quick_preview`。core-ui 不可嵌原生 HWND 子控件（D04）→ 宿主部分必须换掉，业务规则（何时预览、预览哪个、取消）保留。
3. **`quick_preview.rs` 依赖被删的 `wps_preview`**（`super::wps_preview::supported/render`）→ 改造时必须**摘掉 WPS 分支**，否则编译不过。这是最容易漏的一处依赖。

---

## 5. 删除档：26 文件 / 11,856 行（明确的能力放弃）

### 5.1 桌面代码 22 个（用户拍板「彻底删、只留文件夹代码」）

> 逐项勾选 = 「确认该上游桌面文件未被搬回 fork」。**不得压缩为一句「桌面全删」**；括号内为 v0.4.5 实测行数。

| ✓ | 上游桌面文件 | 行 | 处置决定 |
|---|---|---:|---|
| ☐ | `crates/zsdesk-app/examples/desktop_probe.rs` | 46 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/clipboard.rs` | 22 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/context_menu_regression.rs` | 136 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/drag_placement.rs` | 213 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/external_drop.rs` | 69 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/external_drop_regression.rs` | 74 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/fence.rs` | 936 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/host.rs` | 3,409 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/layer_regression.rs` | 109 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/lifecycle_regression.rs` | 244 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/menu_worker.rs` | 414 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/migration.rs` | 586 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/mod.rs` | 1,469 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/mouse_input.rs` | 136 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/outside_selection.rs` | 267 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/outside_selection_tests.rs` | 173 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/protocol.rs` | 58 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/return_to_desktop.rs` | 298 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/tencent_import.rs` | 667 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-app/src/desktop/window_message_regression.rs` | 230 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-core/src/model/desktop.rs` | 923 | 彻底删，确认未搬回 fork |
| ☐ | `crates/zsdesk-windows/src/desktop.rs` | 571 | 彻底删，确认未搬回 fork |
| **小计** | **22 文件** | **11,050** | — |

### 5.2 既有「明确不做」删除 4 个（806 行）

| 文件 | 行 | 放弃的能力 | 替代物 | 决策 |
|---|---:|---|---|---|
| `crates/zsdesk-windows/src/shell/view_background.rs` | 306 | ExplorerBrowser 列表背景绘制 | 自绘列表背景 | D04 |
| `crates/zsdesk-app/src/framework_windows.rs` | 81 | ZSUI 窗口框架桥接 | core-ui 窗口 | D04 |
| `crates/zsdesk-app/src/window/wps_preview.rs` | 269 | Office/WPS 进程内预览 | 「用系统程序打开」/ GuoheView.exe | D06 |
| `crates/zsdesk-app/src/window/wps_render_process.rs` | 150 | WPS 渲染子进程 | 同上 | D06 |

> 以上 26 个文件是**有意放弃**，不是遗漏。桌面 22 个为最高优先级「明确不做」；每一条既有删除都在 `DECISIONS.md` 有对应决策记录。

---

## 6. 新增代码清单（上游没有、fork 新写）

> 本节**不进四档输入**：四档的输入恒为上游 v0.4.5 的 222 个 `.rs`；以下是 fork 侧新增，单列以对账工程量。
> 标 [实测] 的是当前 fork 工作树实测值，标 [估算] 的仍是规划值。

| 新增 | 落点 | 规模 | 里程碑 |
|---|---|---:|---|
| core-ui 动态绑定层 [实测] | `crates/zsdesk-coreui/`（8 个 `.rs`） | 2,434 行 | M0 |
| 文件夹侧共用函数 [实测] | `crates/zsdesk-windows/src/shell/folder_services.rs` | 168 行 | M0 |
| 自绘文件列表 [估算] | `crates/zsdesk-ui/src/filelist/` | 2,000–4,000 行 | M1 |
| 自绘导航树 [估算] | `crates/zsdesk-ui/src/navtree/` | 600–1,000 行 | M1 |
| `.uix` 页面 [估算] | `ui/*.uix` | 800–1,500 行 | M1–M2 |
| 预览窗格 [估算] | `crates/zsdesk-ui/src/preview/` | 500–900 行 | M2 |
| Shell 缩略图 / 属性 [估算] | `crates/zsdesk-windows/src/shell/{thumb,properties}.rs` | 300–500 行 | M1 |
| 核心 UI 胶水（状态投影）[估算] | `crates/zsdesk-ui/src/shell_page.rs` + `app.rs` | 500–900 行 | M1 |

**新增合计**：实测 2,602 行（绑定层 2,434 + folder_services 168）+ 规划约 4,700–8,800 行 [估算]。

---

## 7. 风险：哪几项最可能超工期

| # | 项 | 风险 | 早期探测手段 |
|---|---|---|---|
| 1 | `zsdesk-app/src/window/mod.rs`（1,875 行，v0.4.5 实测）重写 | 窗口宿主耦合 ZSUI 最深，现比 v0.3.11 的 1,511 行又涨 24% | M0 先做最小窗口（空白页 + 一个按钮 + `ui_custom` 画矩形），证明 core-ui 能承载 Rust 回调 |
| 2 | 自绘文件列表 | 交互细节多（框选/拖放/重命名） | M1 第一周只做「滚动 + 画行 + 单击选中」，量出每项成本再排后续 |
| 3 | `zsdesk-windows/src/shell/packaged_overlay.rs`（2,506 行，改造） | v0.4.5 新增的大文件，Shell 包化覆盖层依赖密集 | M1 先 grep 其 `IExplorerBrowser`/`zsdesk_ui` 依赖边界，确认哪些逻辑可原样留 |
| 4 | 声明式右键菜单的时序 | `ui_page_set_json` 与菜单弹出的先后 | M1 必须实测（见 `spec/milestones.md` V1.6） |
| 5 | OLE 拖出 | core-ui 的 `WM_CAPTURECHANGED` 处理未见文档承诺 | M1 做一个最小 DoDragDrop 探针（见 `spec/milestones.md` V1.7） |

> 桌面子系统（`desktop/host.rs` 3,409 行等 22 文件）已按用户拍板**彻底删除**，不再是工期风险项。

---

## 8. 关联文档

- `spec/crate-layout.md` —— 新落点的目录树与依赖方向
- `spec/ffi-core-ui.md` —— 自绘列表 / 导航树 / 菜单的具体落点
- `spec/milestones.md` —— 按里程碑切分本矩阵
- `spec/tools/matrix_calc.py` —— 重跑本矩阵统计：`python3 spec/tools/matrix_calc.py --ref 9fbb767`；须得 222 / 76,999，否则分类表与基准不一致
