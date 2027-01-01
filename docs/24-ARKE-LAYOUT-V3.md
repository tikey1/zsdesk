# 24 — v3 Arke 布局改造与 fluent-rust MIT 移植说明（2027-01-01）

> 本文记录 `--core-ui` 路径从 v2 双层标题栏改为 v3 Arke 单层置顶布局的契约、
> 句柄/元素基线、第三方许可口径与预览图验收口径。历史轮次文档（`docs/12`~`docs/23`）
> 中的 `32 / 35 / 26` 等数值均为当轮快照，**现行契约以本文与 `assets/ui-ids.json` v4 为准**。

## 1. 用户决策（口径固定）

| 决策点 | 用户选择 |
|---|---|
| fluent-rust 代码借鉴方式 | **直接移植函数并补 MIT 署名**（而非「仅借鉴模式、零代码复制」） |
| 「最后生成预览图」验收口径 | **设计图 + CI 后真机截图**：先交标注「非真机渲染」的设计图，CI 构建成功后抓真实窗口截图 |
| 布局参照 | 用户提供的 Arke 截图仅作布局/视觉参照；零 Arke 代码、零截图/素材入仓 |

## 2. 布局变更（相对 v2）

1. **标签页置顶**：删除 32px `titlebar_host`、36px `tab_host`、40px `command_host`
   以及 `nav_hint` / `global_search` / `address`，合并为 48px 单层 `topbar_host` +
   `<custom id="top_strip">`。品牌方块、5 枚导航按钮、页签溢出条、＋、双栏与
   3 枚窗口控制由 Rust 自绘（`crates/zsdesk-ui/src/coreui/topbar.rs`）。
2. **侧边栏可拖拽调宽**：`<custom id="nav_host">` + 6px `<custom id="splitter">`；
   分隔条鼠标回调驱动 `ui_widget_set_size`，宽度夹取 180–420 DIP、内容区保底 380 DIP，
   并把 `sidebar_width` 与 `SidebarModel.width` 同步为单一事实源。
3. **主区卡片**：`<custom id="list_host">` 绘制收藏夹 4 卡与驱动器 2 列 5 卡，
   容量条 >90% 切告警色；地址栏保留 `<label id="breadcrumb">` 与
   `<custom id="search_badge">` + `<input id="search">`。
4. **预览窗格保持折叠**（`width: 0px`），保留 6 个 id。

## 3. 四方同步契约（v3/v4 历史快照）

> 2027-01-01 第四轮（§11）取消右侧预览窗格后，**现行契约为 v5**：
> `main.uix` 模板体 **24** 元素、`ui-ids.json` version 5 / total **23**（main **17** + preview 6）、
> `page.rs` `MAIN_IDS` 17 / `TOTAL_HANDLES` 23。下表为 v3 当轮值，保留作历史记录。

| 项 | v2（历史） | v3（现行） |
|---|---|---|
| `assets/main.uix` 模板体元素数 | 35 | **30** |
| `assets/ui-ids.json` version / total | 3 / 32 | **4 / 29** |
| `assets/ui-ids.json` pages.main.count | 26 | **23** |
| `page.rs` `MAIN_IDS` / `TOTAL_HANDLES` | 26 / 32 | **23 / 29** |
| `uix_tag_check.py` / `qa_uix_verify.py` 期望值 | 35 / 26 ids | **30 / 23 ids** |

删除 id：`titlebar_host`、`tab_host`、`tab_placeholder`、`command_host`、`nav_hint`、
`global_search`、`address`。新增 id：`topbar_host`、`top_strip`、`splitter`、`search_badge`。

`page.rs` 单测 `handle_ids_match_asset_contract` 已升级为直接读取
`assets/ui-ids.json` 强校验 `version` / `total` / `pages.main.count` 与 id 集合。

## 4. 主题token

`assets/themes.json` 新增 `revision.arke_layout` 与 `--app-drive-bar`
（light `#E8833A` / dark `#F2994A`，仅承载状态色/图形，不承载文字），
light/dark 各 37 键。D13（零窗口级 Mica/Acrylic）、D14 注入顺序
（`set_theme_mode → set_accent_hex → 注入 :root → load_page`）与 S13 命名空间不变。

## 5. fluent-rust MIT 移植清单

上游：`SnakyWarrior/fluent-rust`，`MIT OR Apache-2.0`（本 fork 选 MIT 分支），
`LICENSE-MIT` 权利人 `Copyright (c) 2026 Lemxy`。所有移植只取纯几何 / 容量 /
动效算法，Win32 / GDI / DOM 代码未移植，绘制全部走 core-ui `UiDrawCtx`，
无 fluent-rust crate 加入构建依赖。

| 目标文件 | 上游来源 | 移植要点 |
|---|---|---|
| `crates/zsdesk-ui/src/coreui/topbar.rs` | `plugins/rust-explorer/src/ui/tab_bar.rs` | `TabMetrics` / `strip_geometry` / `close_rect` / `tab_caption` / `TabScrollState` |
| `crates/zsdesk-ui/src/coreui/sidebar.rs` | `nav_pins.rs`、`nav_paint.rs`、`win11_side.rs` | `NAV_*` / `clamp_nav_w` / `step_nav_anim` / `rows` / 容量条 |
| `crates/zsdesk-ui/src/coreui/splitter.rs` | `plugins/rust-explorer/src/ui/nav_paint.rs` | `NAV_GRIP_HOT` / grip `mix` 高亮 / `nav_proc` 拖拽增量 |
| `crates/zsdesk-ui/src/coreui/tiles.rs` | `plugins/rust-explorer/src/ui/drive_tiles.rs` | `Tile` / `usage_bar` / `free_text` |

逐文件头与 `THIRD-PARTY-NOTICES.txt` §3 均含署名与 MIT 全文；
本文同时修正了原 NOTICE 中「No code was copied」与权利人署名的过期表述。

## 6. safe 层与鼠标事件语义（U06 待真机确认）

`crates/zsdesk-coreui/src/lib/safe.rs` 新增 `MousePhase { Down, Move, Up }` 与
`attach_mouse<T: Clone + 'static>`：分别注册 `ui_custom_on_mouse_down/move/up`
三枚 C 回调，把阶段作为 `MousePhase` 传给 6 参数安全 callback，`button` 仅表示按键编号
（`0` 左键、`2` 右键；详见 `spec/ffi-core-ui.md`）。同时新增 `set_widget_size`、
`set_widget_visible`、`widget_rect`、`window_dpi_scale` 与
`draw_fill_rounded_rect` / `draw_fill_rounded_rgba`（与 `ui_draw_fill_rounded_rect`
的 `rx, ry, UiColor` ABI 对齐）。

`host.rs` 的命中测试使用 `core.widget_rect(widget)` 归一化后的控件内坐标，
替换 v3 初稿的 4096 占位矩形；坐标原点（相对控件 vs 窗口）仍列入真机探针清单。

## 7. 静态门禁与验收口径

本地静态门禁（全 EXIT=0）：`uix_tag_check.py`、`theme_contrast_check.py`、
`qa_uix_verify.py`、`s13_token_namespace_check.py`、`ui_id_manifest_check.py`、
`rust_module_layout_check.py`、`english_catalog_check.py`。
`qa_uix_verify.py` 的 `font-family` 与 `preview-collapsed` 为基线已知 WARN。

**CI 实跑结论（按 job / step `conclusion` 判读）**：v3 落地后连续 5 轮 CI
逐步收敛编译 / 单测问题（run `53086290384`、`53086881184`、`53088161463`、
`53088790757` 均 `Rust 编译 / 测试` failure，原因依次为 38 个编译错误、
4 个单测编译错误、1 个十六进制浮点字面量、1 个 `right_reserve` 断言期望值），
最终 **run `53089814818`（commit `221e66c`）三 job（rust / core-ui / package）逐 job
`conclusion=success`**：`cargo test --workspace --release --locked` 通过、
Gate S13/S14/S7/S7'/S12 与 smoke-probe 全部通过，4 个 artifact 齐全，
`ZSDesk-full-x64` **6,209,231 B ≈ 5.92 MiB**（未触 10 MB 红线）。

预览图口径（两阶段均已交付）：
- `output/arke-layout-preview.html` / `.png`：**设计预览，非真机渲染**，
  页眉与斜向水印均明确标注，仅用于布局与配色评审；
- `output/arke-layout-real.png`：**真机渲染截图**，来自 CI run `53089814818`
  的 `ZSDesk-full-x64` 便携包在本机运行 `--core-ui` 后的真实 1500×1000 窗口
  （1200×800 DIP @ 125% 缩放）。可见 48px 置顶标签栏、240px 侧栏、6px 分隔条、
  收藏夹 4 卡、驱动器 2 列 5 卡与容量条，布局与配色符合预期。

**真机仍待确认项（U06，如实披露）**：
1. 当前测试机未安装 Segoe Fluent Icons 字体，自绘区图标显示为方框占位，
   不影响布局与文字渲染；
2. 模拟鼠标拖拽分隔条未触发 `ui_widget_set_size` 宽度变化，
   `ui_custom_on_mouse_*` 的坐标原点、`button` 语义与 `ui_widget_set_size`
   在 flex 布局中的生效条件仍需真机探针核实；侧栏宽度夹取与平滑插值纯逻辑单测已通过。

## 8. U06 拖拽探针专项与系统默认字体（2027-01-01 第二轮）

### 8.1 拖拽失败根因（源码级核实，非猜测）

对钉住版 core-ui（`1840d689`）源码与头文件的逐行核对结论：

| # | 事实 | 出处 |
|---|------|------|
| 1 | `UiCustomMouseCallback` 的 `btn` **不是按键编号**：**`1` = 左键按下、`0` = 未按左键**（`MouseEvent::leftBtn`），`mouse_up` 恒为 `0` | `include/ui_core.h` L1404-1408（头文件原文明确警告「按 0 号键=左键的直觉写会把所有左键操作全挡掉」） |
| 2 | `x`/`y` 为**窗口 DIP 绝对坐标**，与 draw 回调 rect 同一坐标系 | 同上 |
| 3 | 按下后 `pressedWidget_` 生效，move/up 按 pointer-capture 语义继续送达该控件（拖出控件范围也收得到）；模拟按下（`pressFromSim_`）不 `SetCapture` 也不被「松开丢失」兜底取消 | `src/ui/ui_window.cpp` OnMouseMove / OnMouseDown / OnMouseUp |
| 4 | 布局引擎优先采用 `fixedW > 0`；CSS `width: 240px` 在页装载时也写入 `fixedW`（非 `percentW`），故 `ui_widget_set_size` 拖宽**有效且不被 CSS 覆盖** | `src/ui/widget.cpp`、`src/ui/page/widget_factory.cpp ApplyCommonStyle` |

v1 首轮真机探针失败的根因 = 事实 1：`splitter_mouse` 以 `button == 0` 判左键按下，
而左键按下时回调收到的 `button == 1` → `begin_drag` 从未触发 → 拖拽状态机未启动。
fork 的 `spec/ffi-core-ui.md` L1374 `btn == 2`（右键）同属过期表述，已一并修正
（右键检测应走 `ui_window_on_right_click`）。

### 8.2 修复内容

- `host.rs`：命中矩形由「局部 (0,0,w,h)」改为控件真实窗口矩形（`window_rect`）；
  `top_mouse` / `nav_mouse` / `splitter_mouse` 的左键判定改为 `button == 1`（`left_pressed`）；
- `safe.rs`：`attach_mouse` 文档按头文件原文重写 button / 坐标语义；
- 命中与绘制同源（E12）：draw rect 与 mouse 坐标系一致后，hover / 点击 / 拖拽共用一套几何。

### 8.3 真机探针协议（复跑用）

1. 部署 CI 便携包，运行 `ZSDesk.exe --core-ui`；
2. 以 `PostMessageW` 投递真实消息队列事件（`wParam |= 0x4000` 模拟输入标记，
   对齐库内 `ui_debug_post_*`；坐标 = DIP × DPI 缩放的物理像素）：
   `WM_MOUSEMOVE`（悬停分隔条中心）→ `WM_LBUTTONDOWN`（`MK_LBUTTON|0x4000`）→
   多步 `WM_MOUSEMOVE`（横移，保持 `MK_LBUTTON`）→ `WM_LBUTTONUP`；
3. 抓图比对分隔条 / 侧栏位置是否随拖移变化，验证 `ui_widget_set_size` 生效。

### 8.4 字体：调用系统默认字体

- `zsdesk-coreui/safe.rs` 新增 `set_default_font` / `set_cjk_font` / `default_font`
  绑定（必需符号表，两份已知 DLL 均导出）与 `system_default_font()`（Win32
  `SystemParametersInfoW(SPI_GETICONTITLELOGFONT)` 读系统默认 UI 字体；
  不用 `NONCLIENTMETRICS.iMessageFont` —— 该结构 `iPaddedBorderWidth` 存在
  布局歧义，本机实测整包少 4 字节导致 face name 错位读成 "crosoft YaHei UI"，
  单发 LOGFONTW 无结构歧义）；
- `host.rs` 在 `load_page` 之前：读系统默认字体 → `set_default_font(Some(font))` +
  `set_cjk_font(None, Some(font))`；读不到不覆盖（库默认 `"Segoe UI"`）。
  中文系统生效字体即 "Microsoft YaHei UI"，英文系统 "Segoe UI"，随系统区域自动跟随；
- `.uix` 的 `font-family` 仅是设计记录（普通 LabelWidget 不读），不变；
- 图标 PUA 字形（E7xx）无独立字体 API（`ui_draw_text_ex` 仅 align/bold），
  依赖默认字体的 DirectWrite 回退链，缺图标字体的机器仍可能显示方框 —— 如实记录。

## §9 图标方框修复：core-ui 补丁新增 ui_draw_text_family（2027-01-01 第三轮）

### 9.1 根因

§8.4 末条如实记录的「图标 PUA 字形（E7xx）可能方框」在本机复现：图标全部由
Rust 自绘（`sidebar.rs` / `topbar.rs` / `tiles.rs` / `host.rs` 共 20 处
`core.draw_text`，字形 U+E700 区段），默认字体切到系统字体
（中文系统 = Microsoft YaHei UI）后，YaHei 不含这些私有区字形。读
ghboke/core-ui 源码（pin `1840d68`）确认两条关键事实：

1. **PUA 字形无 DirectWrite 系统 fallback**：私有使用区不在系统 fallback
   映射表内，缺字形即渲染方框；
2. **`Renderer::DrawText` 内部本就支持 `family` 参数**（`TextStyle.font_family`，
   DisplayList 与即时两条路径都透传），只是 C API `ui_draw_text` /
   `ui_draw_text_ex` 未暴露 —— API 缺口，不是能力缺口。

### 9.2 修复（fork 维护的 core-ui 补丁）

- **补丁** `packaging/core-ui-patches/0001-ui_draw_text_family-icon-font-api.patch`
  （+23 行，零行为变化）：新增 `ui_draw_text_family(ctx, text, rect, color,
  size, family)`，`family` 空串/NULL 与 `ui_draw_text` 完全一致；
- **CI**：`build.yml` core-ui job 在 checkout 上游后按 pinned revision 应用补丁
  （先 `--check`，失败即中止，防止 revision 漂移静默滑过）；
- **探测**：`safe::icon_font_family()` 按 `%SystemRoot%\Fonts` 存在性选
  `segflui.ttf`（Win11 "Segoe Fluent Icons"）→ `segmdl2.ttf`（Win10
  "Segoe MDL2 Assets"，Win11 保留），OnceLock 进程缓存，单测覆盖；
- **消费**：`coreui::draw_glyph` 共用辅助（有图标字体 → `draw_text_family`；
  没有 → 回退 `draw_text`，方框但不崩溃），20 个图标绘制点全部迁移；
- 方案取舍：弃「临时切全局字体绘制图标」（每帧两次清空 TextFormat 缓存），
  取「per-draw family」—— 性能零损、语义正确，可向 ghboke/core-ui 提 PR 收编，
  收编后删除补丁（见 `packaging/core-ui-patches/README.md`）。

## §10 U06 拖拽探针专项收口（2027-01-01 第三轮）

### 10.1 诊断工具与方法升级

- **探针日志构建**（`ZSDESK_UI_PROBE=1` 门控 stderr 日志）覆盖 attach rect / 三路
  mouse 回调 (phase,button,x) / set_widget_size 调用；
- **core-ui 命名管道 debug server**（fork 提交 `eede238`+`f7f4f24`）：探针模式下
  `host.rs` 启动 `\\.\pipe\zsdesk-ui-debug`，外部可发 `tree` / `widget <id>` /
  `mouse_down` / `drag_to` 等库内命令（协议见 core-ui `ui_debug_server.cpp`），
  直读布局引擎真实 rect，绕开消息模拟歧义。

### 10.2 已确证事实（多轮真机复现）

| # | 事实 | 证据 |
|---|------|------|
| 1 | **应用侧拖拽状态机零缺陷** | debug server `drag_to 246 396 → 346 396` 返回 ok，splitter rect `[244,57,250,763]` → `[344,57,350,763]`（精确 +100 DIP），`begin_drag → move_drag → set_widget_size → 布局重排` 全链生效，Up 后宽度保持 |
| 2 | splitter 回调挂载正常 | attach 时句柄齐全；hover 命中区 move 回调正常触发（含 leave 派发语义） |
| 3 | **真实鼠标 down 不可达 custom 回调**（真机复现 4+ 轮） | 真实点击（mouse_event / SendInput，落点精确在命中区中心）零 Down 日志、零 capture 建立；posted（`wParam \|= 0x4000`）down 仅早期一例触发，后续复现不可达 |
| 4 | 按下态 move/up 派发异常 | 按住拖动时偶发 `Move button=1` 但坐标与输入不符（呈 0.8 DIP 步长递减，疑似输入状态被污染），`begin_drag` 未先触发却有 `move_drag` 效果 |
| 5 | 早期实例曾进程退出 | 拖拽实验后 pid=0（窗口销毁），复现一次；debug server 建立后未再复现，疑似前轮实验状态异常累积 |

### 10.3 结论与后续

- **U06「拖拽无效」不是 fork 应用层缺陷**：拖拽几何 / 状态机 / set_size 同源闭环
  经库内注入路径实证可用。问题收敛于 **core-ui 库真实输入 down 派发**（WndProc
  `WM_LBUTTONDOWN → OnMouseDown → HitTest → CustomWidget::OnMouseDown →
  mouseDownCb` 链中真实消息路径某环失效；库内 `ui_debug_mouse_down` 直调路径
  全通）。core-ui 源码已核对 `ui_window.cpp` 的 WndProc / OnMouseDown /
  HitTest / Contains，未见显式缺陷 —— 需运行时对照定位（候选：measure 上下文
  下的 rect 时序、pressedWidget_ 与真实输入交互、消息队列合并）。
- **后续动作**：向 ghboke/core-ui 上游提 issue（附本节证据与 debug server
  复现方法：`drag_to` vs 真实点击差异），或在 fork 补丁内修（需先最小复现定位）。
- 探针日志与 debug server 均为 `ZSDESK_UI_PROBE=1` 门控，默认零开销，随构建保留
  以支持上游协作。

### 10.4 更正（2027-01-01 第四轮）：10.2-3/10.2-4 的结论作废

第四轮用「前置激活 + core-ui 侧 WndProc/OnMouseDown/Contains 三级探针」复测，
**真实输入 down/move/up 全部正常派发**，10.3 的「core-ui 库真实输入 down 派发缺陷」
结论**不成立**，予以撤回。关键证据（`ZSDESK_UI_PROBE=1` 构建，CI run `53119040582`）：

```
[ui-probe] wndproc LBUTTONDOWN lp=(309,512) dpi=1.25
[ui-probe] OnMouseDown x=309.0 y=512.0 dx=247.2 dy=409.6
[ui-probe] OnMouseDown hit=...9D0 id=splitter custom=1 rect=(244.0,57.0,250.0,763.0)
[ui-probe] CustomWidget::OnMouseDown id=splitter e=(247.2,409.6) rect=(244.0,57.0,250.0,763.0) contains=1 cb=1
[ui-probe] splitter_mouse phase=Down button=1 x=247.2
[ui-probe] splitter_mouse phase=Move button=1 x=256.8 → set_widget_size width=249.6
...（连续拖到 x=356.8 → width=349.6）
[ui-probe] wndproc LBUTTONUP lp=(446,512)
[ui-probe] splitter_mouse phase=Up button=0 x=356.8
```

- 真实鼠标点击侧栏行：`wndproc LBUTTONDOWN → OnMouseDown → hit id=nav_host → 
  CustomWidget::OnMouseDown contains=1 cb=1` —— 应用回调被正常调用；
- **前轮失败的真实原因**：探针脚本的 `SetForegroundWindow` 被 Windows 前台锁
  静默拒绝，目标窗口并未真正激活/置前，鼠标点到了别的窗口，导致「down 不达」假象
  （hover 能派发是因为鼠标确实移到了该窗口的放大区域，两轮脚本光标落点不同）。
  第四轮脚本改用 `AttachThreadInput + BringWindowToTop + SetForegroundWindow`
  并 `GetClientRect/ClientToScreen` 精确换算坐标后全部通过；
- **结论**：U06 的拖拽失效在第二轮修完 `btn` 布尔语义与窗口绝对坐标后**已实际闭环**
  （本轮真机实测侧栏拖宽 240 → 349.6 DIP），无需向 core-ui 提 issue，也无需库内补丁；
- 教训（写进探针协议）：真机鼠标实验前必须先验证窗口确为前台
  （`GetForegroundWindow() == hwnd` 否则中止），不能用「down 没日志」直接推断库缺陷。


## §11 第四轮：取消右侧预览窗格 · 图标居中 · 侧栏点击反馈（2027-01-01）

### 11.1 右边栏取消，仅保留左边栏

用户要求「右边栏取消，仅保留左边栏」。真机截图中右侧白色窄栏即 `preview_host`
（`<div class="preview-host">`，CSS `width: 0px` 未生效：子 `<custom id="preview_image">`
的 `SizeHint` 在 `fixedW=0` 时返回 100px，把容器撑开到 ~115px）。处理：

- `assets/main.uix`：删除 `preview_host` 容器 + `preview_image` + 4 个
  `preview_host_*` 元信息 label（共 6 个元素）及 3 条 CSS 规则；模板体 30 → **24** 元素；
- 契约升级 **v5**：`assets/ui-ids.json` version 5 / total **23**（main **17** + preview 6）；
  `page.rs` `MAIN_IDS` 23 → 17、`TOTAL_HANDLES` 29 → 23；
  `scripts/gates/uix_tag_check.py` / `qa_uix_verify.py` 期望值同步（元素 24 / id 17）；
- `preview.uix` 独立页与其 6 个 id 保留不动（`PREVIEW_IDS` 不变）；
- 真机验证：`list_host` 右边界由 ~1090 变为 1200（贴窗口右缘），右侧白栏消失。

### 11.2 图标图案居中

上一轮 `ui_draw_text_family` 只透传 `family`，水平对齐写死 `DWRITE_TEXT_ALIGNMENT_LEADING`
（左对齐）→ 24px 盒子里 16px 字形贴左，视觉「太偏左」。修复：

- core-ui 补丁 `ui_draw_text_family` 增加 `int align` 参数（DWRITE_TEXT_ALIGNMENT 口径，
  `TextStyle.alignment` 与 `Renderer::DrawText(..., align, ...)` 都透传）；
- `api.rs` 新增 `TEXT_ALIGN_LEADING/TRAILING/CENTER`（0/1/2）；
- `safe::draw_text_family` 同步签名；`coreui::draw_glyph` 统一传 `TEXT_ALIGN_CENTER`；
- 垂直方向沿用 `DWRITE_PARAGRAPH_ALIGNMENT_CENTER`（原本就垂直居中）；
- 真机像素测量：桌面徽标（32 DIP 蓝底 40×40 px，字形白色像素 bbox 23×23 px）
  字形中心与徽标中心偏移 **(0.0, 0.0) px**（居中前水平偏左约 8 px）。

### 11.3 点击侧栏图标无反应

两层原因，都已修：

1. **选中态只画了「主页」一行**：`sidebar.rs` 的 Link / Drive 行不消费 `selected`，
   收藏夹网格则因 `items` 里没有 `ItemKind::Favorite` 条目而**根本没画**（收藏夹标题
   占了 144px 空白）。点击后 `selected` 变了但屏幕无任何变化 → 表现为「无反应」：
   - 收藏夹行改为「32px 标题 + 2×2 网格」并真实绘制（`draw_favorites_grid`），
     行高 `HEAD_H + grid_h`；
   - 收藏夹格子支持独立命中（`favorite_hit`，返回格子下标）与 hover / 选中底色；
   - Link / Drive 行补选中底色 + 左侧强调条；`SidebarModel` 新增 `hover_fav`；
2. **点击后没有可见投影**：`nav_mouse` 现在选中后调用 `ui_label_set_text`
   更新 `<label id="breadcrumb">`（`主页` / `主页 > 软件 (D:)` / `主页 > 收藏夹 > 桌面`）
   并 `invalidate_window`；`loader.rs` / `safe.rs` 新增 `ui_label_set_text` 绑定。
3. 另经真机探针核实：真实鼠标 down/move/up 派发本身正常（见 §10.4），
   点击 `主页` → `nav_host` 回调、点击驱动器行 → 选中高亮 + 面包屑 **实测生效**。

### 11.4 本轮 CI 与验证

- `39f519b`（E0502 修复 + 收藏夹网格）run `53119040582` **三 job 全绿**
  （core-ui 源码构建 / Rust 编译测试 / 便携包组装）；
- 真机验证（run `53119040582` 产物）：右侧预览栏消失、收藏夹 2×2 网格可见、
  点击「软件 (D:)」选中高亮 + 面包屑变化、真实拖动分隔条 240 → 349.6 DIP、
  图标字形像素级居中；
- 探针脚本沉淀：`%TEMP%\zsdesk_u06_down.py`（前置激活校验 + AttachThreadInput +
  ClientToScreen 换算 + 真实 mouse_event）。


## §12 第五轮：收藏夹文字居中到图标正下方 · 点击/拖拽连续操作回归（2027-01-01）

### 12.1 收藏夹文字移到对应图标下方

真机截图（`output/v5-sidebar-selected.png`、`output/v5-arke-full.png`）中，收藏夹格子的
图标徽标在格子里水平居中，但名称文字用的是 `core.draw_text`（`ui_draw_text`，
水平对齐固定 leading 左对齐），文字从格子左边界起笔 —— 视觉上落在图标的左下方，
而不是图标正下方。两处收藏夹同名同因，一并修：

- `coreui/mod.rs` 新增 `draw_text_centered`：经 fork 补丁的 `ui_draw_text_family`
  显式传 `TEXT_ALIGN_CENTER`，`family` 传空串走**默认字体链**（系统默认字体，
  不是图标字体）；
- `sidebar.rs` 抽出纯几何 `fav_cell_boxes(grid, k) -> (cell, icon, label)`：
  图标盒 `cy+8..40` 在格子中线居中（`mid_x ± 16`）；文字盒 `cy+44..66` 与格子同宽，
  水平中线 = 图标中线，位于图标下方（间隔 4px，底边距格子底框 4px）；
  `draw_favorites_grid` 改用该几何 + `draw_text_centered`；
- `tiles.rs` 主区「收藏夹」4 卡同样处理：新增 `fav_card_label_rect(card)`
  （`card.top+64..88`，徽标 `top+24..56` 正下方），标签改 `draw_text_centered`；
- 单测：`sidebar::tests::fav_cell_label_is_centered_under_icon`（4 格逐一断言
  文字中线 = 图标中线 = 格子中线、文字在图标下方且不越界、与 `favorite_hit` 同划分）、
  `tiles::tests::fav_card_label_is_centered_below_badge`。

### 12.2 连续操作回归发现并修复：拖宽后点击/悬停侧栏宽度回弹 240

连续操作回归（先拖拽调宽、再点击侧栏项）实测：拖拽后侧栏宽度正常（如 309.6 DIP），
但随后第一次点击侧栏任意项（鼠标移入 `nav_host`）宽度立刻回弹到 240 DIP
（截图中分隔线 x 由 313.6 回到 244）。用 core-ui 命名管道 `debug_server` 最小复现：

```
widget nav_host → rect [0,57,240,763] fixedW 240
drag_to 247 400 327 400 → widget nav_host → rect [0,57,390,763] fixedW 389.6
click_at 96 435         → widget nav_host → rect [0,57,240,763] fixedW 240   ← 回弹
```

根因（core-ui 源码 `page/widget_factory.cpp::ApplyCommonStyle`）：hover / pressed
状态位变化时 `Widget::RefreshCssState → RecomputeStyleNow` 重放 CSS 到 widget，
`.nav-host { width: 240px }` 每次都会把 `fixedW` 写回 240，覆盖拖拽期间
`ui_widget_set_size` 写入的宽度。修复（Rust 侧，无需新增 core-ui 补丁）：

- `assets/main.uix`：`.nav-host` **删除 `width: 240px`**（只保留背景），并在注释
  里写明侧栏宽度由 Rust 单一事实源驱动、CSS 不得再写 width；
- `crates/zsdesk-coreui`：loader 表新增 `ui_widget_set_width` 绑定，safe 层新增
  `set_widget_width(widget, width)`（**仅设宽**，不再用 `set_widget_size` 把当前
  高度顺便钉进 `fixedH`，窗口缩放时侧栏高度仍由布局拉伸）；
- `crates/zsdesk-ui/src/coreui/host.rs`：`attach_callbacks` 每次挂载（含页面重建
  后的重挂）按 `sidebar_width` 写入当前宽度；`splitter_mouse` 拖拽改走
  `set_widget_width`（探针日志字段相应改为 `set_widget_width width=…`）。

### 12.3 第六轮：取消顶部「主页 ↔ 收藏夹」之间的空隙（2027-01-01）

用户要求去掉主区顶部「主页」面包屑与「收藏夹」标题之间的空隙。探针实测
`list_host top = 138 DIP`，而地址栏底 + 分隔线只到 ~102 DIP —— 中间 ~36px 是
`infobar`（CSS 声明 `height: 0px`，但 core-ui 对空 `<div>` 按最小内容高度撑成
~36px，和 preview_host 的 `width:0 → SizeHint 100` 同类问题），加上「收藏夹」
标题盒自身还有 12px 顶部 padding，两段合计在顶部压出 ~48px 空白带。修复：

- `assets/main.uix`：删除 `<div id="infobar_host" class="infobar" />` 与
  `.infobar` CSS（Rust 侧从未使用该句柄）；模板体 24 → 23 元素；
- 契约升级 **v6**：`assets/ui-ids.json` version=6 / total=22 / main=16；
  `page.rs` MAIN_IDS `[&str; 16]`（移除 `infobar_host`）、TOTAL_HANDLES=22；
  `uix_tag_check.py` / `qa_uix_verify.py` 期望同步（元素 23、id 集移除 infobar_host）；
- `tiles.rs` `card_layout`：收藏夹标题盒顶格 `list_host` 顶部（去掉纵向
  CARD_PAD，仅保留左右水平内边距），卡片紧随 32px 标题盒之后；
- 新增单测 `tiles::tests::fav_header_has_no_top_gap`（标题盒顶格 + 卡片紧随）。
