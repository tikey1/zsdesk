//! M1-1 / M1-4 / M1-10：页面上下文（32 句柄表）、状态投影与重建协议。
//!
//! 切主题/换 accent 时必须走 [`PageContext::rebuild`]：
//! 先摘掉所有旧句柄 → 销毁旧 page → 重设 mode/accent → 重新注入 `:root` 加载新 page →
//! 重取全部 32 个句柄 → 重挂回调 → 刷新窗口（V1.13）。
//! 新 page 会让旧 `ui_widget_find_by_id` 句柄静默失效，绝不复用。

use std::collections::BTreeMap;

use zsdesk_coreui::api::{UiThemeMode, UiWidget};
use zsdesk_coreui::safe::{CoreUi, Page, Window};

use crate::coreui::accent::{inject_page, theme_vars, InjectionError};
use crate::theme::Mode;

/// `assets/main.uix` 的 26 个控件 id（与资产逐字一致）。
pub const MAIN_IDS: [&str; 26] = [
    "address",
    "address_host",
    "breadcrumb",
    "command_host",
    "global_search",
    "infobar_host",
    "list_host",
    "nav_hint",
    "nav_host",
    "preview_host",
    "preview_host_channel",
    "preview_host_name",
    "preview_host_size",
    "preview_host_state",
    "preview_image",
    "search",
    "status_host",
    "status_image_channel",
    "status_item_count",
    "status_progress",
    "status_selected",
    "status_text",
    "status_thumb_cache",
    "tab_host",
    "tab_placeholder",
    "titlebar_host",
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

/// 页面上下文持有的句柄总数（main 26 + preview 6）。
pub const TOTAL_HANDLES: usize = 32;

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

/// 已加载页面与其 32 个句柄（主页面 26 + 预览页 6）。
#[derive(Debug)]
pub struct PageContext {
    pub page: Page,
    pub window: Option<Window>,
    pub handles: BTreeMap<&'static str, UiWidget>,
    pub preview_page: Option<Page>,
    pub preview_handles: BTreeMap<&'static str, UiWidget>,
}

impl PageContext {
    /// 注入 `:root` 后加载主页面并取齐 26 个句柄；任一缺失即 fail-fast。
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
        // ① 先摘全部 32 个句柄，再销毁旧页（docs/13 §0 P0：否则句柄表吊住旧控件子树）。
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
        // ④ 重取预览页 6 个句柄，凑齐 32 个。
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
        assert_eq!(MAIN_IDS.len(), 26);
        assert_eq!(PREVIEW_IDS.len(), 6);
        assert_eq!(MAIN_IDS.len() + PREVIEW_IDS.len(), TOTAL_HANDLES);
        let main: BTreeSet<_> = MAIN_IDS.iter().collect();
        let preview: BTreeSet<_> = PREVIEW_IDS.iter().collect();
        assert_eq!(main.len(), 26);
        assert_eq!(preview.len(), 6);
        assert!(main.is_disjoint(&preview));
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
}
