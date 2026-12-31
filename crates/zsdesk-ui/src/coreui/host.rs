//! M1-8：core-ui 窗口宿主入口（`--core-ui` 开关化通道）。
//!
//! 只在显式传入 `--core-ui` 时启动，默认 Win32/ZSUI 路径完全不动（M1 覆盖
//! `spec/milestones.md` §2.5：保持可编译且不删 `zsui` 依赖）。
//! 串联顺序严格遵守 `assets/themes.json` revision 与 `docs/13` §0：
//! `set_theme_mode` → `set_accent_hex` → 注入 `:root` → `load_page` → 取 32 句柄 →
//! 注册自绘回调 → `show_window` → `run`。

use std::path::{Path, PathBuf};

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect, UiThemeMode};
use zsdesk_coreui::safe::{CallbackHandle, CoreUi};
use zsdesk_coreui::theme::RootVars;

use crate::coreui::accent::{resolve_accent, theme_vars, InjectionError};
use crate::coreui::filelist::{FileListModel, ListPalette};
use crate::coreui::navtree::{palette_from_vars, NavTreeModel};
use crate::coreui::page::{PageContext, PageError, ResolvedPalette};
use crate::coreui::theme::{accent_steps, parse_hex};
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

struct ListDrawState {
    model: FileListModel,
    palette: ListPalette,
}

struct NavDrawState {
    model: NavTreeModel,
    palette: ListPalette,
}

fn draw_list(state: &ListDrawState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    state.model.draw(core, ctx, rect, &state.palette);
}

fn draw_nav(state: &NavDrawState, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect) {
    state.model.draw(core, ctx, rect, &state.palette);
}

/// core-ui 宿主实例；持有页面、32 句柄与自绘回调状态。
///
/// 不变式：`core` 必须在 `attach_draw` 注册后保持堆地址稳定；
/// `draw_handles` 必须先于 `core` drop（避免 DLL 卸载后仍有回调状态）。
#[derive(Debug)]
pub struct CoreUiHost {
    draw_handles: Vec<CallbackHandle>,
    pub context: PageContext,
    pub list: FileListModel,
    pub nav: NavTreeModel,
    pub accent: String,
    /// T04：从 `themes.json` 令牌与生效强调色派生的固定色阶（全不透明，无窗口材质）。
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

        // set_mode 必须先于 set_accent_hex；两者都在 load_page 之前。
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
        let palette = make_palette(&vars, &appearance);
        let list = FileListModel::default();
        let nav = NavTreeModel::default();
        let mut host = Self {
            core,
            context,
            list,
            nav,
            accent: accent.hex,
            appearance,
            draw_handles: Vec::new(),
        };
        host.attach_callbacks(&palette);
        host.core.show_window(window);
        Ok(host)
    }

    /// 挂载/重挂 `list_host` 与 `nav_host` 自绘回调（U05 待真机探针）。
    pub fn attach_callbacks(&mut self, palette: &ListPalette) {
        self.draw_handles.clear();
        if let Some(list_host) = self.context.get("list_host") {
            let handle = self.core.attach_draw(
                list_host,
                ListDrawState { model: self.list.clone(), palette: *palette },
                draw_list,
            );
            self.draw_handles.push(handle);
        }
        if let Some(nav_host) = self.context.get("nav_host") {
            let handle = self.core.attach_draw(
                nav_host,
                NavDrawState { model: self.nav.clone(), palette: *palette },
                draw_nav,
            );
            self.draw_handles.push(handle);
        }
    }

    /// 更新列表模型并重挂自绘回调。
    pub fn update_list(&mut self, model: FileListModel, palette: &ListPalette) {
        self.list = model;
        self.attach_callbacks(palette);
    }

    /// 更新导航树模型并重挂自绘回调。
    pub fn update_nav(&mut self, model: NavTreeModel, palette: &ListPalette) {
        self.nav = model;
        self.attach_callbacks(palette);
    }

    /// 进入 core-ui 事件循环。
    pub fn run(&self) -> i32 {
        self.core.run()
    }
}

fn make_palette(vars: &RootVars, appearance: &ResolvedPalette) -> ListPalette {
    let mut palette = palette_from_vars(vars);
    let color = |rgb: [u8; 3]| UiColor::rgb(
        f32::from(rgb[0]) / 255.0,
        f32::from(rgb[1]) / 255.0,
        f32::from(rgb[2]) / 255.0,
    );
    // 自绘选中底色跟随生效强调色（系统色优先），hover / 分隔线跟随显式令牌或派生固定色阶。
    let steps = accent_steps(appearance.accent, appearance.bg);
    palette.hover = color(appearance.hover);
    palette.selection_bg = color(steps.soft);
    palette.divider = color(appearance.line);
    palette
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
            // 固定用 themes.json 回退强调色，避免测试依赖本机注册表系统强调色。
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
}
