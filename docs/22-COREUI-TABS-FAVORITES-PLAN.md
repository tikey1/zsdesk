# docs/22 — Core UI 页签行 + 收藏栏落地设计

> 状态：设计定稿，实现未开始（工作树干净，基线 `3b6a2f3`）。
> 来源：software-architect 只读调研与设计（2026-12-31），由主理人转录落盘。
> 续作入口：见 `docs/23-TASK-HANDOFF-2026-12-31.md`。
> 基线：HEAD=`3b6a2f3`（CI run 52929583744 全绿已入 README-FORK）。

════════════════════════════════════════
一、调研证据（文件:行号）
════════════════════════════════════════

1. DSL 能力
- 标签支持表：`scripts/gates/uix_tag_check.py:62-75` SUPPORTED_TAGS 含 `button`/`custom`/`tabs`/`TabControl`；LEGACY `hbox/vbox/text` 等必须换 `div/span`。
- CSS 属性表：`scripts/gates/qa_uix_verify.py:55-70` 支持 `item-hover-background`/`selected-background`/`border-color`/`gap` 等——页签行/收藏栏若走 .uix 静态元素，hover 底色可声明；但 `border-bottom` 明确不支持（:73），Win11 页签的「底部 accent 指示条」无法用 CSS 表达。
- 事件禁令（D-15）：`uix_tag_check.py:80-86` FORBIDDEN_ATTRS 禁 onClick/@click——`.uix` 只能静态布局，交互必须 Rust 挂 C 回调（`spec/ffi-core-ui.md:656,692`）。
- 动态控件红线：`spec/ffi-core-ui.md:626` —— 运行时 `ui_widget_add_child` 的子控件**没有 CSS 级联结果 → flex 失效 → 尺寸 0 → 空白无报错**，明确「风险不可控」。**动态页签/收藏项不能用运行时 add_child 造 div**。
- 原生页签控件存在但不可用：DLL 导出 `ui_tab_add/ui_tab_control/ui_tab_get_active/ui_tab_set_active`（`docs/05-COREUI-EXPORTS.txt:433-436`）与 `TabControlWidget::AddTab(wstring, shared_ptr<Widget>)`（:927）。**弃用理由**：
  1. zsdesk-coreui loader 未绑定（`loader.rs` 全量符号表无 ui_tab_*）；
  2. AddTab 把页签内容当子 Widget 挂载，与 list_host/nav_host/preview_host 三个既有宿主及 32 句柄重建协议冲突；
  3. 页签视觉（内容底色/accent 条/×关闭）由库内部样式决定，走库 token 而非 `--app-*`，且 C API 无关闭按钮/指示条控制点；
  4. 引入 `tabs` 标签会改变元素数与句柄协议。

2. 句柄与门禁协议
- 32 句柄 = main 26 + preview 6（`assets/ui-ids.json:4-8,10-39`）；Rust 侧 `MAIN_IDS` 26 项（`page.rs:82+`）与 `ui_id_manifest_check.py` 都以 ui-ids.json 为单一事实源（其 `_comment` 明示三处同步：①ui-ids.json ②.uix ③docs/12 句柄统计）。
- `uix_tag_check.py:103-105` `EXPECTED_ELEMENT_COUNT`（main=35）与 :107-113 `EXPECTED_IDS` 也硬编码，需同步。
- main.uix 现有 `tab_host` 容器 + `tab_placeholder` 占位 label（`assets/main.uix` template）；`tab_placeholder` 的文本「标签页由 Rust 侧 TabManager 提供」正是为本次落地预留的接缝。
- 宿主形态权威裁定（main.uix 文件头 §7）：**Rust 自绘 → `<custom>`；文本投影 → `<label>`**；list_host/nav_host 即此模式。
- 自绘鼠标事件：loader 已绑 `ui_custom_on_mouse_down/up/move`（`loader.rs:195,197` 及 move），但 `safe.rs` 仅封装了 wheel（`safe.rs:295`）——**需补 down/up/move 三个安全封装**。
- `UiClickCallback` 无坐标（`api.rs:145`），整条 hit-test 必须走 custom mouse 回调（f32 x,y）。
- G13 间距刻度 `SPACE_SCALE={0,4,8,12,16,24,32,48}`（`theme_contrast_check.py:42`）；对比度 MIN_CONTRAST=4.5（:43）。

3. 数据模型现状
- 页签：`crates/zsdesk-core/src/model/explorer.rs:777,784` `pub tabs: Vec<ExplorerTab>`；`:992` `active_tab()`；`ExplorerTab`（:70）含 id/locked/history/view；页签行为偏好（double_click_close_tab/reuse_folder_tabs 等 :578-580）与 `closed_tabs.rs`、`window/tab_outline.rs`（Win32 拆页签轮廓，仅 native 路径）并存。coreui 路径目前只有 `host::run(dark)` 冒烟（`main.rs:70`），尚无 app 状态机驱动——本轮把「驱动接缝」定义出来，页签数据源即 `ExplorerSession.tabs`。
- 收藏栏：`crates/zsdesk-windows/src/shell/quick_pins.rs` `Pins.records: RefCell<Vec<(String,String)>>`（name,path），profile-local 排序、绝不动 Jump List；`quick_access_state.rs:10` `quick_access_pin_state()`（只读 System.Home.IsPinned + verb 兜底）；app 侧 `quick_access.rs:187,212` `request()/poll()` 异步枚举。**`Pins` 是 `pub(super)`**——需在 windows crate 开一个只读快照访问器（新增公开类型，不改内部行为）。

════════════════════════════════════════
二、实现方案（架构裁决）
════════════════════════════════════════

**裁决：页签行与收藏栏都走「`<custom>` 自绘宿主」路线，与 list_host/nav_host 同构。**

理由：动态条目数（页签开/关、收藏项增删）+ hover/按下态 + accent 强调条 + × 图标全部由 Rust draw 回调表达，零运行时 add_child（避开 ffi:626 红线）、零 D-15 违规、零库 token 混用；accent 条用 `effective accent`（host.rs 已有 `accent.hex`），与 D14 系统色优先完全一致；hit_test/draw 模式直接复用 `navtree.rs:111,124` 与 `filelist.rs:162` 的成熟范式。

布局（main.uix 变更，其余行不动）：

```xml
<div id="tab_host" class="tabbar">            <!-- 容器保留（id 复用，句柄数不变） -->
  <custom id="tab_strip" class="tab-strip" /> <!-- 替换 tab_placeholder（Rust 自绘页签） -->
</div>
<div class="divider" />
<div id="favorites_host" class="favoritesbar"><!-- 新增 32px 行 -->
  <custom id="favorites_bar" class="favorites-bar" />
</div>
```

- 页签行高 36px 不变（.tabbar 已有）；收藏栏 32px；间距只允许 4/8/12/16（G13 刻度）。
- 活动页签绘制规范：`--app-content-bg` 底 + 左侧 3px 生效强调色条 + ×（12×12 命中区 ≥16×16）+ 文字 `--app-text`；非活动页签 hover 用 `--app-hover`。收藏项：16×16 文件夹图标（draw_rect/draw_line 画，或后续接图标位图）+ 名称 `--app-text-secondary`、hover `--app-hover`。全部色值来自 ResolvedPalette（T04 令牌），**不在 .uix 引用任何新 token**。

数据流（对齐 spec/ffi-core-ui.md §4.4）：
custom mouse 回调（UI 线程）→ hit_test → 转 `UiCommand::TabXxx / FavoriteJump` → app 状态机改 `ExplorerSession` / 发目录跳转 → diff 后 Rust 调 `host.update_tabs()/update_favorites()` 重挂 draw（`attach_callbacks` 模式，host.rs:130-148）。

════════════════════════════════════════
三、契约影响（全部不受破坏）
════════════════════════════════════════

- **D14**：不动 `set_theme_mode → set_accent_hex → 注入 :root → load_page`（host.rs:97-100 零改动）；页签 accent 条在 Rust draw 里用 `accent.hex`，`--app-accent` 仍不进 :root。
- **句柄协议**：main 26 → **27**（去 tab_placeholder、加 tab_strip/favorites_bar）、总 32 → **33**。三处同步：ui-ids.json（version 4）、page.rs `MAIN_IDS`、docs/12 统计 + `uix_tag_check.py` 两常量。重建协议机制不变（find_by_id 循环自动覆盖新 id；draw_handles 在 attach_callbacks 重挂，页/主题重建后自动恢复）。
- **S13×5 / G05 / G13**：.uix 无新增静态文字（tab_placeholder 删除反而少一条）、无新 token、无 var(--app-accent)；新 class 间距落刻度。uix_tag_check 元素数 35 → 36。
- **english_catalog_check**：新增 1 个中文文案键（见 §六），补英译后 1787 → 1788。
- **硬契约**：pin 不动、`zsdesk-coreui 0.1.0` 块不动（loader 加符号是绑定层，不动 Cargo）、动态 CRT / full / x64 不动、D13 不动（零 DWM/材质 API）。

════════════════════════════════════════
四、改动文件清单（13 项）
════════════════════════════════════════

1. `assets/main.uix` —— tab_placeholder → tab_strip；新增 favorites_host/favorites_bar 行
2. `assets/ui-ids.json` —— v3→v4，main 27 / total 33
3. `scripts/gates/uix_tag_check.py` —— EXPECTED_ELEMENT_COUNT/EXPECTED_IDS 同步
4. `crates/zsdesk-coreui/src/lib/safe.rs` —— on_custom_mouse_down/up/move 三个封装（+api.rs 如需新 type alias，实际已有 UiCustomMouseCallback:151）
5. `crates/zsdesk-ui/src/coreui/tabstrip.rs` —— 新模块：TabStripModel（hit_test/draw/关闭命中/＋命中）+ 同文件单测（E10）
6. `crates/zsdesk-ui/src/coreui/favorites.rs` —— 新模块：FavoritesModel + 同文件单测
7. `crates/zsdesk-ui/src/coreui/mod.rs` —— 挂两模块
8. `crates/zsdesk-ui/src/coreui/host.rs` —— attach_callbacks 挂两自绘宿主 draw+mouse；update_tabs/update_favorites；CoreUiCommand 枚举出口
9. `crates/zsdesk-ui/src/coreui/page.rs` —— MAIN_IDS 27 项
10. `crates/zsdesk-windows/src/shell/quick_pins.rs`（或新 quick_snapshot.rs）—— pub 只读 `favorites_snapshot() -> Vec<(String,String)>`（不改 pub(super) 内部）
11. `crates/zsdesk-app/src/` —— coreui driver 骨架（**文件名 `coreui_driver.rs` 为建议名，非既定路径，实现时定名**）—— tab 数据 ← ExplorerSession.tabs；favorites ← quick_access poll + snapshot；UiCommand 分发
12. `crates/zsdesk-core/resources/strings.en.json` —— +1 键
13. `docs/12` 句柄统计 / `docs/16` §4.1 追加条目 / README-FORK 观感小节补一段

════════════════════════════════════════
五、任务列表（T01~T05）
════════════════════════════════════════

- **T01 资产与门禁基线**（P0）：#1 #2 #3 #12 + docs/12 统计。依赖：无。门禁：uix_tag/ui_id_manifest/S13/contrast/qa_uix 全绿。
- **T02 绑定层扩展**（P0）：#4。依赖：无（与 T01 并行）。验证：safe 封装单测（哑 callback 触发路径）。
- **T03 TabStrip/Favorites 纯函数模块**（P0）：#5 #6 #7。依赖：T01（令牌/句柄 id 定稿）。E10：hit_test 边界/空态/双模式对比度同文件单测。
- **T04 host 接线 + 驱动骨架**（P0）：#8 #9 #10 #11。依赖：T02+T03。注意：回调地址稳定（da2d76d 教训）；draw 回调里禁 set_visible/触发重绘的调用（spec/ffi Q5）。
- **T05 收口验证**（P1）：#13 + 全门禁 + 契约扫描 + rustfmt AST + CI 提交。依赖：T04。

════════════════════════════════════════
六、新增中文文案与建议英译
════════════════════════════════════════

- `新建页签` → `New tab`（＋按钮 tooltip，`ui_widget_set_tooltip`，UTF-16）；本轮仅此 1 键（页签/收藏条目文本全部动态来自数据，不走 i18n）。若后续做页签右键菜单，再按需加键。

════════════════════════════════════════
七、风险与禁止项
════════════════════════════════════════

**禁止**：
- 运行时 add_child 造动态条目（ffi:626）；
- .uix 出现 var(--app-accent)/事件属性（D-15）；
- 改 pins / Cargo.lock 0.1.0 块 / host.rs:97-100 注入顺序；
- 页签行走原生 ui_tab_*（本轮裁决不用，理由见 §一.1，未来若库补全 close/样式 API 可重评）；
- 越 D13（零窗口材质）。

**风险**：
1. 自绘 mouse 回调在 page 重建后必须重挂（并入 attach_callbacks，遗漏 → 页签点不动）；
2. 收藏栏枚举走 Shell COM（quick_pins 既有 STA 约束），快照必须在 poll 线程外传递，不得在 draw 回调里做 COM 调用；
3. × 命中区与页签最小宽度在窄窗口下的收缩策略需在 TabStripModel 定死（建议：页签 min 120px、溢出画「≡」溢出列表，本轮可先溢出截断）；
4. 本机 cargo_run=false，E0433 类名字解析错误静态复核抓不到（8ccdc5d 教训），编译结论以 CI 为准。
