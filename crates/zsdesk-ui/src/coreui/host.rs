//! M1-8 / v3：core-ui 窗口宿主入口（`--core-ui` 开关化通道）。
//!
//! 只在显式传入 `--core-ui` 时启动，默认 Win32/ZSUI 路径完全不动。
//! 串联顺序严格遵守 `assets/themes.json` revision 与 `docs/13` §0：
//! `set_theme_mode` → `set_accent_hex` → 注入 `:root` → `load_page` → 取 23 句柄 →
//! 注册自绘/鼠标回调 → `show_window` → `run`。
//!
//! v3（Arke 布局）：5 个自绘宿主（top_strip / nav_host / splitter / list_host /
//! search_badge）+ 鼠标回调统一在 [`CoreUiHost::attach_callbacks`] 注册，
//! `create()` 与 `PageContext::rebuild()` 共用同一入口；draw 回调只读模型快照，
//! 所有尺寸/可见性变更只在鼠标事件回调执行（spec/ffi-core-ui.md Q5/Q6）。

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect, UiThemeMode, UiWidget};
use zsdesk_coreui::safe::{CallbackHandle, CoreUi, MousePhase};
use zsdesk_coreui::theme::RootVars;

use crate::coreui::accent::{resolve_accent, theme_vars, InjectionError};
use crate::coreui::filelist::{FileListModel, ListPalette};
use crate::coreui::navtree::palette_from_vars;
use crate::coreui::page::{PageContext, PageError, ResolvedPalette};
use crate::coreui::sidebar::SidebarModel;
use crate::coreui::splitter::SplitterModel;
use crate::coreui::theme::{accent_steps, parse_hex};
use crate::coreui::tiles::{ArkePalette, HomeTilesModel};
use crate::coreui::topbar::{TopBarModel, TopHit};
use crate::theme::Mode;

#[derive(Debug)]
pub enum HostError {
    Asset(PathBuf),
    Load(String),
    Injection(InjectionError),
    Page(PageError),
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HostError::Asset(p) => write!(f, "缺少 core-ui 界面资产：{}", p.display()),
            HostError::Load(e) => write!(f, "core-ui 加载失败：{e}"),
            HostError::Injection(e) => write!(f, "主题注入失败：{e}"),
            HostError::Page(e) => write!(f, "页面装配失败：{e}"),
        }
    }
}

impl std::error::Error for HostError {}

type Shared<T> = Arc<Mutex<T>>;

fn lock_clone<T: Clone>(shared: &Shared<T>) -> T {
    shared.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// U06 真机探针日志：设 `ZSDESK_UI_PROBE=1` 时输出到 stderr，默认零开销。
fn ui_probe(args: std::fmt::Arguments<'_>) {
    if ui_probe_enabled() {
        eprintln!("[ui-probe] {args}");
    }
}

fn ui_probe_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("ZSDESK_UI_PROBE").is_some_and(|v| v == "1"))
}

struct TopState {
    model: Shared<TopBarModel>,
    palette: ArkePalette,
}

struct NavState {
    model: Shared<SidebarModel>,
    palette: ArkePalette,
}

struct SplitterState {
    model: Shared<SplitterModel>,
    palette: ArkePalette,
}

struct TilesState {
    model: Shared<HomeTilesModel>,
    palette: ArkePalette,
}

#[derive(Clone)]
struct TopMouseState {
    model: Shared<TopBarModel>,
    widget: UiWidget,
}

#[derive(Clone)]
struct NavMouseState {
    model: Shared<SidebarModel>,
    widget: UiWidget,
    /// 面包屑 `<label id="breadcrumb">`：点击侧栏项后投影当前路径，给出即时反馈。
    breadcrumb: UiWidget,
    window: zsdesk_coreui::safe::Window,
}

#[derive(Clone)]
struct TilesMouseState {
    model: Shared<HomeTilesModel>,
    widget: UiWidget,
}

#[derive(Clone)]
struct SplitterMouseState {
    model: Shared<SplitterModel>,
    sidebar_width: Shared<f32>,
    nav: Shared<SidebarModel>,
    nav_widget: UiWidget,
    root_widget: UiWidget,
    window: zsdesk_coreui::safe::Window,
}

fn draw_top(state: &TopState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    lock_clone(&state.model).draw(core, ctx, rect, &state.palette);
}

fn draw_nav(state: &NavState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    lock_clone(&state.model).draw(core, ctx, rect, &state.palette);
}

fn draw_splitter(state: &SplitterState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    lock_clone(&state.model).draw(core, ctx, rect, &state.palette);
}

fn draw_tiles(state: &TilesState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    lock_clone(&state.model).draw(core, ctx, rect, &state.palette);
}

fn draw_badge(state: &ArkePalette, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    let color = state.drive_bar;
    core.draw_fill_rounded_rgba(ctx, rect, 4.0, color.r, color.g, color.b, 1.0);
    crate::coreui::draw_glyph(core, ctx, "\u{E7F4}", rect, UiColor::rgb(1.0, 1.0, 1.0), 10.0);
}

/// 鼠标回调与 draw 回调共用**窗口 DIP 绝对坐标系**（`ui_core.h` L1404-1408），
/// 命中判定直接用控件的真实窗口矩形（E12：绘制与命中同源）。
fn window_rect(core: &CoreUi, widget: UiWidget) -> UiRect {
    core.widget_rect(widget)
}

/// 自绘回调的 `button` 语义：**1 = 左键按下、0 = 未按左键**（`MouseEvent::leftBtn`，
/// 不是按键编号）；`mouse_up` 恒为 0。按「0 号键 = 左键」的直觉判 `button == 0`
/// 会把所有左键操作全挡掉且无报错 —— U06 探针已实证该坑。
#[inline]
fn left_pressed(button: i32) -> bool {
    button == 1
}

fn top_mouse(
    state: &TopMouseState,
    core: &CoreUi,
    x: f32,
    y: f32,
    button: i32,
    phase: MousePhase,
) -> i32 {
    let Ok(mut guard) = state.model.lock() else { return 0 };
    let hit = guard.hit_test(window_rect(core, state.widget), x, y);
    guard.set_hover(Some(hit));
    if phase == MousePhase::Down && left_pressed(button) {
        match hit {
            TopHit::Tab(i) => guard.active = i,
            TopHit::NewTab => {
                let next = guard.tabs.len() + 1;
                guard.tabs.push(format!("新建页签 {next}"));
                guard.active = guard.tabs.len() - 1;
            }
            TopHit::CloseTab(i) if guard.tabs.len() > 1 => {
                guard.tabs.remove(i);
                guard.active = guard.active.min(guard.tabs.len() - 1);
            }
            TopHit::Prev => guard.scroll_first = guard.scroll_first.saturating_sub(1),
            TopHit::Next => guard.scroll_first = (guard.scroll_first + 1).min(guard.tabs.len() - 1),
            _ => {}
        }
    }
    1
}

fn nav_mouse(
    state: &NavMouseState,
    core: &CoreUi,
    x: f32,
    y: f32,
    button: i32,
    phase: MousePhase,
) -> i32 {
    use crate::coreui::sidebar::ItemKind;
    let Ok(mut guard) = state.model.lock() else { return 0 };
    let rect = window_rect(core, state.widget);
    let hit = guard.hit_test(rect, x, y);
    guard.hover = hit;
    // 收藏夹 2×2 网格需要细到「格子」的悬停态。
    let fav_hover = match hit {
        Some(i) if guard.items.get(i).is_some_and(|it| it.kind == ItemKind::Favorite) => {
            guard.favorite_hit(rect, x, y)
        }
        _ => None,
    };
    guard.hover_fav = fav_hover;
    let mut crumb: Option<String> = None;
    if phase == MousePhase::Down && left_pressed(button) {
        if let Some(i) = hit {
            let picked = guard.items.get(i).map(|it| (it.id.clone(), it.kind, it.label.clone()));
            if let Some((id, kind, label)) = picked {
                match kind {
                    ItemKind::Section if id == "favorites" => {
                        // 收藏夹标题行本身不可选，选中其下的具体格子。
                        if let Some(k) = guard.favorite_hit(rect, x, y) {
                            if let Some((fav_label, _, _)) = guard.favorites.get(k).cloned() {
                                guard.selected = Some(format!("fav_{k}"));
                                crumb = Some(format!("主页 > 收藏夹 > {fav_label}"));
                            }
                        }
                    }
                    ItemKind::Section => {}
                    ItemKind::Home => {
                        guard.selected = Some(id);
                        crumb = Some("主页".to_string());
                    }
                    _ => {
                        guard.selected = Some(id);
                        crumb = Some(format!("主页 > {label}"));
                    }
                }
            }
        }
    }
    drop(guard);
    if let Some(text) = crumb {
        core.set_label_text(state.breadcrumb, &text);
    }
    if phase == MousePhase::Down || phase == MousePhase::Move {
        core.invalidate_window(state.window);
    }
    1
}

fn tiles_mouse(
    state: &TilesMouseState,
    core: &CoreUi,
    x: f32,
    y: f32,
    _button: i32,
    _phase: MousePhase,
) -> i32 {
    let Ok(mut guard) = state.model.lock() else { return 0 };
    let hit = guard.hit_test(window_rect(core, state.widget), x, y);
    guard.set_hover(hit);
    1
}

fn splitter_mouse(
    state: &SplitterMouseState,
    core: &CoreUi,
    x: f32,
    _y: f32,
    button: i32,
    phase: MousePhase,
) -> i32 {
    // 三枚 C 回调各自独立注册：`button` 只表示「1 = 左键按下」（不是按键编号），
    // 事件阶段由 `MousePhase` 区分；右键不经本回调（`ui_window_on_right_click`）。
    ui_probe(format_args!("splitter_mouse phase={phase:?} button={button} x={x}"));
    if phase == MousePhase::Down && left_pressed(button) {
        if let Ok(mut guard) = state.model.lock() {
            let width = state.sidebar_width.lock().map(|w| *w).unwrap_or(crate::coreui::sidebar::NAV_DEFAULT_W);
            guard.hover = true;
            guard.begin_drag(x, width);
        }
        return 1;
    }
    let target = {
        let mut guard = state.model.lock().unwrap_or_else(|e| e.into_inner());
        match phase {
            MousePhase::Move => {
                let client_w_dip = core.widget_rect(state.root_widget).width();
                guard.move_drag(x, client_w_dip)
            }
            MousePhase::Up => {
                guard.hover = false;
                guard.end_drag();
                None
            }
            MousePhase::Down => None,
        }
    };
    if let Some(width) = target {
        let changed = if let Ok(mut shared) = state.sidebar_width.lock() {
            if (*shared - width).abs() > 0.5 {
                *shared = width;
                true
            } else {
                false
            }
        } else {
            false
        };
        if changed {
            // 侧栏宽度单一事实源：`sidebar_width` 与 `SidebarModel.width` 同步后驱动 set_size。
            if let Ok(mut nav) = state.nav.lock() {
                nav.set_width(width);
            }
            let rect = core.widget_rect(state.nav_widget);
            ui_probe(format_args!("set_widget_width width={width} nav_rect={rect:?}"));
            // 仅设宽：不钉 height（fixedH 保持 auto，窗口缩放时高度仍由布局拉伸）。
            core.set_widget_width(state.nav_widget, width);
            core.invalidate_window(state.window);
        }
    }
    1
}

/// core-ui 宿主实例；持有页面、23 句柄与自绘/鼠标回调状态。
///
/// 不变式：`core` 必须在全部回调句柄与共享状态之后 drop；
/// 所有 `mouse_handles` / `draw_handles` 必须先于 `core` drop。
#[derive(Debug)]
pub struct CoreUiHost {
    mouse_handles: Vec<CallbackHandle>,
    draw_handles: Vec<CallbackHandle>,
    top: Shared<TopBarModel>,
    nav: Shared<SidebarModel>,
    splitter: Shared<SplitterModel>,
    tiles: Shared<HomeTilesModel>,
    sidebar_width: Shared<f32>,
    pub context: PageContext,
    pub list: FileListModel,
    pub navtree: crate::coreui::navtree::NavTreeModel,
    pub accent: String,
    pub appearance: ResolvedPalette,
    pub core: Box<CoreUi>,
}

impl CoreUiHost {
    /// 从 `assets_dir` 读取 `main.uix` / `preview.uix` / `themes.json` 并装配窗口。
    pub fn create(assets_dir: &Path, dark: bool) -> Result<Self, HostError> {
        let main_path = assets_dir.join("main.uix");
        let preview_path = assets_dir.join("preview.uix");
        let themes_path = assets_dir.join("themes.json");
        let main_source = std::fs::read_to_string(&main_path).map_err(|_| HostError::Asset(main_path.clone()))?;
        let preview_source = std::fs::read_to_string(&preview_path).map_err(|_| HostError::Asset(preview_path.clone()))?;
        let themes_json = std::fs::read_to_string(&themes_path).map_err(|_| HostError::Asset(themes_path.clone()))?;

        let core = Box::new(CoreUi::load_default().map_err(|e| HostError::Load(e.to_string()))?);
        let mode = if dark { Mode::Dark } else { Mode::Light };
        let ui_mode = if dark { UiThemeMode::Dark } else { UiThemeMode::Light };
        if !core.init_theme(ui_mode) {
            return Err(HostError::Load("ui_init_with_theme 失败".into()));
        }
        let vars = theme_vars(&themes_json, mode).map_err(HostError::Injection)?;
        let accent = resolve_accent(&themes_json, mode);
        eprintln!("{}", accent.log_line());

        // 字体：调用系统默认字体（SPI_GETICONTITLELOGFONT，随系统区域设置，
        // 中文系统为 "Microsoft YaHei UI"、英文系统为 "Segoe UI"）。读不到时
        // 不覆盖，保持库默认 "Segoe UI"。拉丁文走默认字体，CJK 范围显式映射到
        // 系统字体；两步都必须先于 load_page（spec/ffi-core-ui.md 契约 2）。
        if let Some(font) = zsdesk_coreui::safe::system_default_font() {
            core.set_default_font(Some(&font));
            core.set_cjk_font(None, Some(&font));
        }

        // D14：set_mode 必须先于 set_accent_hex；两者都在 load_page 之前（零改动）。
        core.set_theme_mode(ui_mode);
        core.set_accent_hex(&accent.hex).map_err(HostError::Load)?;
        let dir = assets_dir.to_string_lossy();
        core.register_asset_dir(dir.as_ref()).map_err(HostError::Load)?;

        let mut context = PageContext::load(&core, &themes_json, mode, &main_source).map_err(HostError::Page)?;
        context.load_preview(&core, &themes_json, mode, &preview_source).map_err(HostError::Page)?;
        let window = core.open_window(context.page).ok_or_else(|| HostError::Load("ui_page_open_window 返回 0".into()))?;
        core.set_window_title(window, "ZSDesk");
        context.window = Some(window);

        let resolved = ResolvedPalette::from_themes(&themes_json, mode).map_err(HostError::Injection)?;
        let effective_accent = parse_hex(&accent.hex).unwrap_or(resolved.accent);
        let appearance = resolved.with_effective_accent(effective_accent);
        let palette = make_arke_palette(&vars, &appearance);
        let list = FileListModel::default();
        let navtree = crate::coreui::navtree::NavTreeModel::default();
        let mut host = Self {
            mouse_handles: Vec::new(),
            draw_handles: Vec::new(),
            top: Arc::new(Mutex::new(TopBarModel::default())),
            nav: Arc::new(Mutex::new(SidebarModel::default())),
            splitter: Arc::new(Mutex::new(SplitterModel::default())),
            tiles: Arc::new(Mutex::new(HomeTilesModel::default())),
            sidebar_width: Arc::new(Mutex::new(crate::coreui::sidebar::NAV_DEFAULT_W)),
            core,
            context,
            list,
            navtree,
            accent: accent.hex,
            appearance,
        };
        host.attach_callbacks(&palette);
        host.core.show_window(window);
        // U06 真机诊断通道：core-ui 命名管道 debug server（`tree` / `widget` /
        // `mouse_down` / `drag_to` ...），仅在探针模式下开启。
        if ui_probe_enabled() {
            // server 内部自加 `\\.\pipe\` 前缀，这里只传短名。
            let rc = host.core.start_debug_server(window, "zsdesk-ui-debug");
            ui_probe(format_args!("debug_server rc={rc} pipe=\\\\.\\pipe\\zsdesk-ui-debug"));
        }
        Ok(host)
    }

    /// 挂载/重挂全部自绘 + 鼠标回调（`create()` 与 `PageContext::rebuild()` 共用）。
    pub fn attach_callbacks(&mut self, palette: &ArkePalette) {
        self.mouse_handles.clear();
        self.draw_handles.clear();
        let window = self.context.window;
        let nav_widget = self.context.get("nav_host");
        let root_widget = self.core.page_root(self.context.page);
        // 侧栏宽度单一事实源在 Rust（`sidebar_width`）：`.nav-host` 故意不写
        // CSS `width` —— core-ui 在 hover / pressed 状态变化时按 CSS 重算样式，
        // CSS 里的固定 width 会把拖拽后的 `fixedW` 打回 240px（v6 连续操作
        // 回归发现：拖宽后第一次点击/悬停侧栏即回弹）。每次挂载（含页面重建
        // 后的重挂）在这里把当前宽度写回控件，写在打印 rect 之前便于探针核对。
        if let Some(w) = nav_widget {
            let width = self
                .sidebar_width
                .lock()
                .map(|v| *v)
                .unwrap_or(crate::coreui::sidebar::NAV_DEFAULT_W);
            self.core.set_widget_width(w, width);
            // 立即重排，让下面的 rect 探针日志反映写入后的真实宽度
            //（`set_widget_width` 只置脏，不重排的话日志里还是 SizeHint 的 100）。
            if let Some(win) = window {
                self.core.invalidate_window(win);
            }
        }
        ui_probe(format_args!(
            "attach: nav={nav_widget:?} splitter={:?} root={root_widget:?} window={window:?}",
            self.context.get("splitter"),
        ));
        for id in ["top_strip", "nav_host", "splitter", "list_host", "search_badge"] {
            if let Some(w) = self.context.get(id) {
                ui_probe(format_args!("rect {id} = {:?}", self.core.widget_rect(w)));
            } else {
                ui_probe(format_args!("rect {id} = MISSING"));
            }
        }

        if let Some(w) = self.context.get("top_strip") {
            self.draw_handles.push(self.core.attach_draw(w, TopState { model: self.top.clone(), palette: *palette }, draw_top));
            self.mouse_handles.extend(self.core.attach_mouse(w, TopMouseState { model: self.top.clone(), widget: w }, top_mouse));
        }
        if let Some(w) = nav_widget {
            self.draw_handles.push(self.core.attach_draw(w, NavState { model: self.nav.clone(), palette: *palette }, draw_nav));
            if let (Some(crumb), Some(win)) = (self.context.get("breadcrumb"), window) {
                let state = NavMouseState { model: self.nav.clone(), widget: w, breadcrumb: crumb, window: win };
                self.mouse_handles.extend(self.core.attach_mouse(w, state, nav_mouse));
            }
        }
        if let Some(w) = self.context.get("splitter") {
            self.draw_handles.push(self.core.attach_draw(w, SplitterState {
                model: self.splitter.clone(),
                palette: *palette,
            }, draw_splitter));
            if let (Some(nav), Some(root), Some(win)) = (nav_widget, root_widget, window) {
                let state = SplitterMouseState {
                    model: self.splitter.clone(),
                    sidebar_width: self.sidebar_width.clone(),
                    nav: self.nav.clone(),
                    nav_widget: nav,
                    root_widget: root,
                    window: win,
                };
                self.mouse_handles.extend(self.core.attach_mouse(w, state, splitter_mouse));
            }
        }
        if let Some(w) = self.context.get("list_host") {
            self.draw_handles.push(self.core.attach_draw(w, TilesState { model: self.tiles.clone(), palette: *palette }, draw_tiles));
            self.mouse_handles.extend(self.core.attach_mouse(w, TilesMouseState { model: self.tiles.clone(), widget: w }, tiles_mouse));
        }
        if let Some(w) = self.context.get("search_badge") {
            self.draw_handles.push(self.core.attach_draw(w, *palette, draw_badge));
        }
    }

    /// 更新卡片模型并重挂自绘回调。
    pub fn update_tiles(&mut self, model: HomeTilesModel, palette: &ArkePalette) {
        *self.tiles.lock().unwrap_or_else(|e| e.into_inner()) = model;
        self.attach_callbacks(palette);
    }

    /// 更新侧栏模型并重挂自绘回调。
    pub fn update_sidebar(&mut self, model: SidebarModel, palette: &ArkePalette) {
        *self.nav.lock().unwrap_or_else(|e| e.into_inner()) = model;
        self.attach_callbacks(palette);
    }

    /// 进入 core-ui 事件循环。
    pub fn run(&self) -> i32 {
        self.core.run()
    }
}

/// 保留 M1 的 `ListPalette` 派生（测试与既有调用口径）。
#[allow(dead_code)]
fn make_palette(vars: &RootVars, appearance: &ResolvedPalette) -> ListPalette {
    let mut palette = palette_from_vars(vars);
    let color = |rgb: [u8; 3]| UiColor::rgb(
        f32::from(rgb[0]) / 255.0,
        f32::from(rgb[1]) / 255.0,
        f32::from(rgb[2]) / 255.0,
    );
    let steps = accent_steps(appearance.accent, appearance.bg);
    palette.hover = color(appearance.hover);
    palette.selection_bg = color(steps.soft);
    palette.divider = color(appearance.line);
    palette
}

/// v3 Arke 布局自绘色板：`--app-*` + 生效强调色，全不透明。
fn make_arke_palette(vars: &RootVars, appearance: &ResolvedPalette) -> ArkePalette {
    let get = |key: &str, fallback: [u8; 3]| -> [u8; 3] {
        vars.iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| parse_hex(v))
            .unwrap_or(fallback)
    };
    let color = |rgb: [u8; 3]| UiColor::rgb(
        f32::from(rgb[0]) / 255.0,
        f32::from(rgb[1]) / 255.0,
        f32::from(rgb[2]) / 255.0,
    );
    let steps = accent_steps(appearance.accent, appearance.bg);
    ArkePalette {
        bg: color(appearance.bg),
        toolbar: color(get("--app-toolbar-bg", appearance.bg)),
        sidebar: color(get("--app-sidebar-bg", appearance.bg)),
        card: color(get("--app-card-bg", appearance.bg)),
        card_border: color(get("--app-card-border", appearance.line)),
        hover: color(appearance.hover),
        pressed: color(appearance.active),
        selection: color(steps.soft),
        accent: color(appearance.accent),
        drive_bar: color(get("--app-drive-bar", [0xE8, 0x83, 0x3A])),
        text: color(appearance.text),
        text_secondary: color(appearance.dim),
        divider: color(appearance.line),
        on_accent: color(appearance.on_accent),
    }
}

/// 可执行文件同目录的 `assets` 文件夹。
pub fn default_assets_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")))
        .unwrap_or_else(|| PathBuf::from("assets"))
}

/// `--core-ui` 入口：返回进程退出码。
pub fn run(dark: bool) -> Result<i32, HostError> {
    let host = CoreUiHost::create(&default_assets_dir(), dark)?;
    Ok(host.run())
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: &str = include_str!("../../../../assets/themes.json");

    #[test]
    fn make_palette_uses_opaque_fixed_steps_for_both_modes() {
        for dark in [false, true] {
            let mode = if dark { Mode::Dark } else { Mode::Light };
            let vars = theme_vars(THEMES, mode).unwrap();
            let resolved = ResolvedPalette::from_themes(THEMES, mode).unwrap();
            let appearance = resolved.with_effective_accent(resolved.accent);
            let palette = make_palette(&vars, &appearance);
            for c in [
                palette.bg,
                palette.text,
                palette.text_secondary,
                palette.selection_bg,
                palette.hover,
                palette.divider,
            ] {
                assert_eq!(c.a, 1.0, "Core UI 自绘色阶必须全不透明");
            }
            assert_ne!(palette.hover, palette.divider);
            assert_ne!(palette.selection_bg, palette.bg);
            assert_eq!(appearance.on_accent, crate::coreui::theme::on_accent(appearance.accent));
        }
    }

    #[test]
    fn arke_palette_reads_drive_bar_and_is_opaque() {
        for dark in [false, true] {
            let mode = if dark { Mode::Dark } else { Mode::Light };
            let vars = theme_vars(THEMES, mode).unwrap();
            let resolved = ResolvedPalette::from_themes(THEMES, mode).unwrap();
            let appearance = resolved.with_effective_accent(resolved.accent);
            let p = make_arke_palette(&vars, &appearance);
            for c in [p.bg, p.toolbar, p.sidebar, p.card, p.card_border, p.drive_bar, p.text, p.text_secondary, p.divider] {
                assert_eq!(c.a, 1.0);
            }
            assert_eq!(p.drive_bar.r, f32::from(if dark { 0xF2u8 } else { 0xE8u8 }) / 255.0);
        }
    }
}
