//! M1-1 / M1-4 / M1-10：页面上下文（29 句柄表）、状态投影与重建协议。
//!
//! 切主题/换 accent 时必须走 [`PageContext::rebuild`]：
//! 先摘掉所有旧句柄 → 销毁旧 page → 重设 mode/accent → 重新注入 `:root` 加载新 page →
//! 重取全部 29 个句柄 → 重挂回调 → 刷新窗口（V1.13）。
//! 新 page 会让旧 `ui_widget_find_by_id` 句柄静默失效，绝不复用。

use std::collections::BTreeMap;

use zsdesk_coreui::api::{UiThemeMode, UiWidget};
use zsdesk_coreui::safe::{CoreUi, Page, Window};

use crate::coreui::accent::{inject_page, theme_vars, InjectionError};
use crate::coreui::theme::{button_colors, parse_hex, parse_theme_table};
use crate::theme::Mode;

/// T04：从 `themes.json` 解析并派生的 Core UI 固定色阶（全不透明，无窗口材质）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedPalette {
    pub bg: [u8; 3],
    pub line: [u8; 3],
    pub hover: [u8; 3],
    pub active: [u8; 3],
    pub accent: [u8; 3],
    pub text: [u8; 3],
    pub dim: [u8; 3],
    pub focus_ring: [u8; 3],
    pub disabled_bg: [u8; 3],
    pub disabled_fg: [u8; 3],
    pub on_accent: [u8; 3],
    pub over: [u8; 3],
    pub held: [u8; 3],
}

impl ResolvedPalette {
    /// 显式 token 优先；缺失时按 `custom_pal()` / `button_colors()` 比例派生。
    /// 基础表（bg / text / accent 回退链）走 [`parse_theme_table`] 共享入口；
    /// 失败时 fail-fast（`InjectionError`），保证在 `handles.clear()` 之前保住旧页面。
    pub fn from_themes(themes_json: &str, mode: Mode) -> Result<Self, InjectionError> {
        let table = parse_theme_table(themes_json, mode)
            .map_err(InjectionError::BadContent)?;
        let vars = theme_vars(themes_json, mode)?;
        let get = |key: &str| -> Option<[u8; 3]> {
            vars.iter()
                .find(|(k, _)| *k == key)
                .and_then(|(_, v)| parse_hex(v))
        };
        let derived = table.derived;
        let disabled_bg = get("--app-disabled-bg").unwrap_or(derived.hover);
        let buttons = button_colors(table.accent, table.bg, disabled_bg);
        Ok(Self {
            bg: table.bg,
            line: get("--app-line").unwrap_or(derived.line),
            hover: get("--app-hover").unwrap_or(derived.hover),
            active: get("--app-pressed").unwrap_or(derived.active),
            accent: table.accent,
            text: table.text,
            dim: get("--app-text-secondary").unwrap_or(derived.dim),
            focus_ring: get("--app-focus-ring").unwrap_or(table.accent),
            disabled_bg,
            disabled_fg: get("--app-disabled-fg").unwrap_or(derived.dim),
            on_accent: buttons.on_accent,
            over: buttons.over,
            held: buttons.held,
        })
    }

    /// 生效强调色（系统色或回退源值）确定后，重算按钮状态色与前景色。
    /// 显式 `--app-focus-ring` 保持不变，避免系统高亮色破坏焦点环对比度。
    pub fn with_effective_accent(mut self, accent: [u8; 3]) -> Self {
        let buttons = button_colors(accent, self.bg, self.disabled_bg);
        self.accent = accent;
        self.on_accent = buttons.on_accent;
        self.over = buttons.over;
        self.held = buttons.held;
        self
    }
}

/// `assets/main.uix` 的 23 个控件 id（与资产逐字一致；v4 Arke 布局）。
pub const MAIN_IDS: [&str; 23] = [
    "address_host",
    "breadcrumb",
    "infobar_host",
    "list_host",
    "nav_host",
    "preview_host",
    "preview_host_channel",
    "preview_host_name",
    "preview_host_size",
    "preview_host_state",
    "preview_image",
    "search",
    "search_badge",
    "splitter",
    "status_host",
    "status_image_channel",
    "status_item_count",
    "status_progress",
    "status_selected",
    "status_text",
    "status_thumb_cache",
    "top_strip",
    "topbar_host",
];

/// `assets/preview.uix` 的 6 个控件 id。
pub const PREVIEW_IDS: [&str; 6] = [
    "preview_body",
    "preview_channel",
    "preview_hint",
    "preview_size",
    "preview_state",
    "preview_title",
];

/// 页面上下文持有的句柄总数（main 23 + preview 6）。
pub const TOTAL_HANDLES: usize = 29;

#[derive(Debug)]
pub enum PageError {
    Injection(InjectionError),
    Load(String),
    MissingHandle(&'static str),
}

impl std::fmt::Display for PageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PageError::Injection(e) => write!(f, "主题注入自检失败：{e}"),
            PageError::Load(e) => write!(f, "页面加载失败：{e}"),
            PageError::MissingHandle(id) => write!(f, "页面缺少必需控件 id：{id}"),
        }
    }
}

impl std::error::Error for PageError {}

/// 已加载页面与其 29 个句柄（主页面 23 + 预览页 6）。
#[derive(Debug)]
pub struct PageContext {
    pub page: Page,
    pub window: Option<Window>,
    pub handles: BTreeMap<&'static str, UiWidget>,
    pub preview_page: Option<Page>,
    pub preview_handles: BTreeMap<&'static str, UiWidget>,
}

impl PageContext {
    /// 注入 `:root` 后加载主页面并取齐 23 个句柄；任一缺失即 fail-fast。
    pub fn load(core: &CoreUi, themes_json: &str, mode: Mode, main_source: &str) -> Result<Self, PageError> {
        let vars = theme_vars(themes_json, mode).map_err(PageError::Injection)?;
        let source = inject_page(main_source, &vars).map_err(PageError::Injection)?;
        let page = core.load_page(&source).map_err(PageError::Load)?;
        let root = core.page_root(page).ok_or(PageError::Load("页面根控件为 0".into()))?;
        let mut handles = BTreeMap::new();
        for id in MAIN_IDS {
            let widget = core.find_by_id(root, id).ok_or(PageError::MissingHandle(id))?;
            handles.insert(id, widget);
        }
        Ok(Self {
            page,
            window: None,
            handles,
            preview_page: None,
            preview_handles: BTreeMap::new(),
        })
    }

    /// 加载预览页并取齐 6 个句柄；page 由 `PageContext` 持有，避免悬空句柄。
    pub fn load_preview(
        &mut self,
        core: &CoreUi,
        themes_json: &str,
        mode: Mode,
        preview_source: &str,
    ) -> Result<(), PageError> {
        self.preview_handles.clear();
        if let Some(old) = self.preview_page.take() {
            core.destroy_page(old);
        }
        let vars = theme_vars(themes_json, mode).map_err(PageError::Injection)?;
        let source = inject_page(preview_source, &vars).map_err(PageError::Injection)?;
        let page = core.load_page(&source).map_err(PageError::Load)?;
        let root = core.page_root(page).ok_or(PageError::Load("预览页根控件为 0".into()))?;
        let mut handles = BTreeMap::new();
        for id in PREVIEW_IDS {
            let widget = core.find_by_id(root, id).ok_or(PageError::MissingHandle(id))?;
            handles.insert(id, widget);
        }
        self.preview_page = Some(page);
        self.preview_handles = handles;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<UiWidget> {
        self.handles.get(id).copied()
    }

    pub fn handle_count(&self) -> usize {
        self.handles.len() + self.preview_handles.len()
    }

    /// V1.13 页面重建闭环。
    ///
    /// `attach` 在新 page 装载完成后执行，用于重新注册自绘/鼠标/键盘回调。
    pub fn rebuild(
        &mut self,
        core: &CoreUi,
        themes_json: &str,
        mode: Mode,
        accent_hex: &str,
        main_source: &str,
        preview_source: &str,
        attach: impl FnOnce(&CoreUi, &Self),
    ) -> Result<(), PageError> {
        // ⓪ 重建前先验证主题令牌与派生色阶，失败时保留旧页面不破坏句柄表。
        ResolvedPalette::from_themes(themes_json, mode).map_err(PageError::Injection)?;
        // ① 先摘全部 29 个句柄，再销毁旧页（docs/13 §0 P0：否则句柄表吊住旧控件子树）。
        self.handles.clear();
        self.preview_handles.clear();
        if let Some(old) = self.preview_page.take() {
            core.destroy_page(old);
        }
        core.destroy_page(self.page);
        // ② 顺序：set_mode 先于 set_accent_hex（themes.json revision.accent_source.order）。
        core.set_theme_mode(ui_mode(mode));
        core.set_accent_hex(accent_hex).map_err(PageError::Load)?;
        // ③ 重新注入并加载新页，重取全部句柄。
        let vars = theme_vars(themes_json, mode).map_err(PageError::Injection)?;
        let source = inject_page(main_source, &vars).map_err(PageError::Injection)?;
        let page = core.load_page(&source).map_err(PageError::Load)?;
        let root = core.page_root(page).ok_or(PageError::Load("页面根控件为 0".into()))?;
        for id in MAIN_IDS {
            let widget = core.find_by_id(root, id).ok_or(PageError::MissingHandle(id))?;
            self.handles.insert(id, widget);
        }
        self.page = page;
        // ④ 重取预览页 6 个句柄，凑齐 29 个。
        self.load_preview(core, themes_json, mode, preview_source)?;
        // ⑤ 重挂回调并刷新窗口。
        attach(core, self);
        if let Some(win) = self.window {
            core.invalidate_window(win);
        }
        Ok(())
    }
}

/// `crate::theme::Mode` → core-ui `UiThemeMode`（DARK=0、LIGHT=1）。
pub fn ui_mode(mode: Mode) -> UiThemeMode {
    match mode {
        Mode::Dark => UiThemeMode::Dark,
        Mode::Light => UiThemeMode::Light,
    }
}

/// M1-4：Rust 状态 → `.uix` 小载荷投影（标签条 / 地址栏 / 状态栏）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct ShellProjection {
    pub tabs: Vec<String>,
    pub active_tab: usize,
    pub breadcrumb: String,
    pub status_text: String,
    pub item_count: usize,
    pub selected_count: usize,
    pub selected_size: String,
}

impl ShellProjection {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn handle_ids_match_asset_contract() {
        assert_eq!(MAIN_IDS.len(), 23);
        assert_eq!(PREVIEW_IDS.len(), 6);
        assert_eq!(MAIN_IDS.len() + PREVIEW_IDS.len(), TOTAL_HANDLES);
        let main: BTreeSet<_> = MAIN_IDS.iter().copied().collect();
        let preview: BTreeSet<_> = PREVIEW_IDS.iter().copied().collect();
        assert_eq!(main.len(), 23);
        assert_eq!(preview.len(), 6);
        assert!(main.is_disjoint(&preview));

        // QA C5：MAIN_IDS ↔ assets/ui-ids.json 强校验，防「全绿却白屏」的静默漏挂。
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../../assets/ui-ids.json")).unwrap();
        assert_eq!(manifest["version"], 4);
        assert_eq!(manifest["total"], TOTAL_HANDLES);
        assert_eq!(manifest["pages"]["main"]["count"], MAIN_IDS.len());
        assert_eq!(manifest["pages"]["preview"]["count"], PREVIEW_IDS.len());
        let declared_main: BTreeSet<&str> = manifest["pages"]["main"]["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let declared_preview: BTreeSet<&str> = manifest["pages"]["preview"]["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(main, declared_main, "MAIN_IDS 与 ui-ids.json 主页面 id 不一致");
        assert_eq!(preview, declared_preview, "PREVIEW_IDS 与 ui-ids.json 预览页 id 不一致");
    }

    #[test]
    fn shell_projection_carries_breadcrumb_and_status() {
        let p = ShellProjection {
            tabs: vec!["C:\\".into()],
            active_tab: 0,
            breadcrumb: "此电脑 > 本地磁盘 (C:)".into(),
            status_text: "已选 1 项 / 12.3 MB".into(),
            item_count: 42,
            selected_count: 1,
            selected_size: "12.3 MB".into(),
        };
        let value: serde_json::Value = serde_json::from_str(&p.to_json()).unwrap();
        assert_eq!(value["breadcrumb"], "此电脑 > 本地磁盘 (C:)");
        assert_eq!(value["status_text"], "已选 1 项 / 12.3 MB");
    }

    #[test]
    fn ui_mode_uses_library_codes() {
        assert_eq!(ui_mode(Mode::Dark) as i32, 0);
        assert_eq!(ui_mode(Mode::Light) as i32, 1);
    }

    #[test]
    fn resolved_palette_reads_explicit_tokens_and_matches_opaque_contrast() {
        use crate::coreui::theme::{contrast_ratio, parse_hex};
        let themes = include_str!("../../../../assets/themes.json");
        for mode in [Mode::Light, Mode::Dark] {
            let p = ResolvedPalette::from_themes(themes, mode).unwrap();
            assert_eq!(p.bg, parse_hex(&theme_vars(themes, mode).unwrap().iter()
                .find(|(k, _)| *k == "--app-bg").unwrap().1).unwrap());
            assert!(contrast_ratio(p.text, p.bg) >= 4.5);
            assert!(contrast_ratio(p.dim, p.bg) >= 4.5);
            assert!(contrast_ratio(p.on_accent, p.accent) >= 4.5);
            assert_ne!(p.hover, p.active);
            assert_ne!(p.over, p.held);
            assert_ne!(p.disabled_bg, p.disabled_fg);
        }
    }

    #[test]
    fn resolved_palette_derives_when_tokens_are_missing_and_rebinds_effective_accent() {
        use crate::coreui::theme::custom_pal;
        let minimal = r##"{"light":{"--app-bg":"#F3F3F3","--app-text":"#1B1B1B","--app-accent":"#0067C0"},"dark":{"--app-bg":"#202020","--app-text":"#F5F5F5","--app-accent":"#60CDFF"}}"##;
        let p = ResolvedPalette::from_themes(minimal, Mode::Light).unwrap();
        assert_eq!(p.line, custom_pal(p.bg, p.text).line);
        assert_eq!(p.hover, custom_pal(p.bg, p.text).hover);
        assert_eq!(p.active, custom_pal(p.bg, p.text).active);
        assert_eq!(p.focus_ring, p.accent);
        assert_eq!(p.on_accent, [255, 255, 255]);

        // P2 统一回退链：--app-accent 缺失但 --app-focus-ring 存在 → accent 取 focus_ring。
        let degraded = r##"{"light":{"--app-bg":"#F3F3F3","--app-text":"#1B1B1B","--app-focus-ring":"#60CDFF"}}"##;
        let fallback = ResolvedPalette::from_themes(degraded, Mode::Light).unwrap();
        assert_eq!(fallback.accent, [0x60, 0xCD, 0xFF]);
        // 有 --app-accent 时回退链第一级生效，显式 --app-focus-ring 保持独立。
        let explicit = ResolvedPalette::from_themes(
            r##"{"light":{"--app-bg":"#F3F3F3","--app-text":"#1B1B1B","--app-accent":"#0067C0","--app-focus-ring":"#FF0000"}}"##,
            Mode::Light,
        )
        .unwrap();
        assert_eq!(explicit.accent, [0x00, 0x67, 0xC0]);
        assert_eq!(explicit.focus_ring, [0xFF, 0x00, 0x00]);

        let rebound = p.with_effective_accent([0x60, 0xCD, 0xFF]);
        assert_eq!(rebound.accent, [0x60, 0xCD, 0xFF]);
        assert_eq!(rebound.on_accent, [0, 0, 0]);
        assert_eq!(rebound.over, button_colors([0x60, 0xCD, 0xFF], p.bg, p.disabled_bg).over);
        assert_eq!(rebound.focus_ring, p.focus_ring);
        assert!(ResolvedPalette::from_themes("{bad json", Mode::Light).is_err());
    }
}
