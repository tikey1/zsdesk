//! M1-9：品牌色来源与 `:root` 注入自检（D14）。
//!
//! - 系统强调色由 `zsdesk_windows::theme::accent_color_hex()` 读注册表
//!   `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\AccentColor`
//!   （DWORD，BGR 序）得到；读不到时回退 `assets/themes.json` 的 `--app-accent`。
//! - `--app-accent` 只是**回退源值（数据字段）**，不进 `:root`；
//!   实际品牌色经 `ui_theme_set_accent_hex()` 写入库 token `--accent`。
//! - 注入顺序：`ui_theme_set_mode()` → `ui_theme_set_accent_hex()` →
//!   `ui_page_load_string()`（注入后的源码）。

use zsdesk_coreui::theme::{InjectError, RootVars, APP_VAR_PREFIX};

use crate::theme::Mode;

/// 生效强调色的来源，与 V1.11 启动日志口径一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentSource {
    System,
    Fallback,
    Default,
}

impl AccentSource {
    pub fn as_str(self) -> &'static str {
        match self {
            AccentSource::System => "system",
            AccentSource::Fallback => "fallback(themes.json)",
            AccentSource::Default => "default(library)",
        }
    }
}

/// 生效的强调色与来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accent {
    pub hex: String,
    pub source: AccentSource,
}

impl Accent {
    /// V1.11 启动日志行：`accent=#RRGGBB source=system|fallback(themes.json)|default(library)`。
    pub fn log_line(&self) -> String {
        format!("accent={} source={}", self.hex, self.source.as_str())
    }
}

/// 加载前自检失败的原因（V1.12 四条断言 + 键集约束）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectionError {
    /// `:root` 裸放源码顶层或不在 `<style>` 块内。
    BadPosition,
    /// 源码自带 `:root` 或 `<link>`，注入不会成为第一个 `:root`。
    BadOrder,
    /// `:root` 内混入普通 CSS 声明（只允许自定义属性）。
    BadContent(String),
    /// 键集含 `--app-accent`（它是回退源值，不是 CSS 变量）。
    BadKeySet,
    /// 变量名或值不合法。
    BadVar(InjectError),
}

impl std::fmt::Display for InjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InjectionError::BadPosition => {
                write!(f, "`:root` 必须在 `<style>` 块内，裸放顶层会导致 SFC parse failed")
            }
            InjectionError::BadOrder => {
                write!(f, "注入的 `:root` 必须是第一个 `:root`（且页面不能有 `<link>`），否则会被静默吃掉")
            }
            InjectionError::BadContent(decl) => {
                write!(f, "`:root` 内只允许自定义属性，非法声明：{decl}")
            }
            InjectionError::BadKeySet => {
                write!(f, "键集不得含 `--app-accent`（它是回退源值，由 ui_theme_set_accent_hex 写入）")
            }
            InjectionError::BadVar(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for InjectionError {}

/// 解析 `assets/themes.json` 中某一模式的 `--app-*` token 表。
pub fn theme_vars(themes_json: &str, mode: Mode) -> Result<RootVars, InjectionError> {
    let value: serde_json::Value =
        serde_json::from_str(themes_json).map_err(|e| InjectionError::BadContent(e.to_string()))?;
    let key = match mode {
        Mode::Light => "light",
        Mode::Dark => "dark",
    };
    let table = value
        .get(key)
        .and_then(|v| v.as_object())
        .ok_or_else(|| InjectionError::BadContent(format!("themes.json 缺少 {key} 调色板")))?;
    let mut vars = RootVars::new();
    for (name, raw) in table {
        if !name.starts_with(APP_VAR_PREFIX) || name == "--app-accent" {
            continue;
        }
        let text = raw
            .as_str()
            .ok_or_else(|| InjectionError::BadContent(format!("{name} 不是字符串")))?;
        vars.set(name, text).map_err(InjectionError::BadVar)?;
    }
    Ok(vars)
}

/// 解析 `themes.json` 的 `--app-accent` 回退值（浅色 / 深色）。
pub fn fallback_accent(themes_json: &str, mode: Mode) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(themes_json).ok()?;
    let key = match mode {
        Mode::Light => "light",
        Mode::Dark => "dark",
    };
    value
        .get(key)?
        .get("--app-accent")?
        .as_str()
        .map(ToOwned::to_owned)
}

/// D14：确定生效强调色。系统色 > themes.json 回退 > 库默认（不调 set_accent_hex）。
pub fn resolve_accent(themes_json: &str, mode: Mode) -> Accent {
    #[cfg(windows)]
    let system = zsdesk_windows::theme::accent_color_hex();
    #[cfg(not(windows))]
    let system: Option<String> = None;
    if let Some(hex) = system {
        return Accent { hex, source: AccentSource::System };
    }
    if let Some(hex) = fallback_accent(themes_json, mode) {
        return Accent { hex, source: AccentSource::Fallback };
    }
    Accent {
        hex: "#2563EB".to_string(),
        source: AccentSource::Default,
    }
}

/// T04：`on_accent()` 派生的强调色前景；非法 hex 返回 `None`。
pub fn accent_foreground(hex: &str) -> Option<String> {
    use crate::coreui::theme::{on_accent, parse_hex, to_hex};
    Some(to_hex(on_accent(parse_hex(hex)?)))
}

/// T04：`button_colors()` 派生的强调色按钮显式状态色。
pub fn accent_button_states(
    accent_hex: &str,
    bg_hex: &str,
    disabled_bg_hex: &str,
) -> Option<crate::coreui::theme::ButtonColors> {
    use crate::coreui::theme::{button_colors, parse_hex};
    Some(button_colors(
        parse_hex(accent_hex)?,
        parse_hex(bg_hex)?,
        parse_hex(disabled_bg_hex)?,
    ))
}

/// 注入前检查原始 `.uix`：不能有 BOM / 已有 `:root` / `<link>`。
pub fn precheck_source(original: &str) -> Result<(), InjectionError> {
    if original.starts_with('\u{feff}') {
        return Err(InjectionError::BadPosition);
    }
    let lower = original.to_ascii_lowercase();
    if let Some(root_at) = find_first_root(&lower) {
        // 裸放顶层的 `:root` 会触发 SFC parse failed，优先报位置错误。
        let in_style = style_ranges(&lower)
            .iter()
            .any(|(start, end)| *start <= root_at && root_at < *end);
        return Err(if in_style {
            InjectionError::BadOrder
        } else {
            InjectionError::BadPosition
        });
    }
    if lower.contains("<link") {
        return Err(InjectionError::BadOrder);
    }
    Ok(())
}

/// 检查注入后的源码满足 V1.12 四条断言：
/// ① 位置（`<style>` 内）② 顺序（第一个 `:root`）
/// ③ 内容（只含 `--app-*` 自定义属性）④ 键集（无 `--app-accent`）。
pub fn validate_injected(source: &str) -> Result<(), InjectionError> {
    let lower = source.to_ascii_lowercase();
    let root_at = find_first_root(&lower).ok_or(InjectionError::BadPosition)?;
    // ① 位置：第一个 `:root` 必须位于某个 `<style>...</style>` 区间内。
    let in_style = style_ranges(&lower).iter().any(|(start, end)| {
        *start <= root_at && root_at < *end
    });
    if !in_style {
        return Err(InjectionError::BadPosition);
    }
    // ② 顺序：第一个 `:root` 之前不得有 `<link>`（link 的 CSS 会排在 inline style 之前）。
    if let Some(link_at) = lower.find("<link") {
        if link_at < root_at {
            return Err(InjectionError::BadOrder);
        }
    }
    // ③④ 内容 & 键集：解析注入块内的声明。
    let open = lower[root_at..]
        .find('{')
        .map(|i| root_at + i + 1)
        .ok_or(InjectionError::BadPosition)?;
    let close = lower[open..]
        .find('}')
        .map(|i| open + i)
        .ok_or(InjectionError::BadPosition)?;
    let body = &source[open..close];
    for decl in body.split(';') {
        let decl = decl.trim();
        if decl.is_empty() {
            continue;
        }
        let Some((name, value)) = decl.split_once(':') else {
            return Err(InjectionError::BadContent(decl.to_string()));
        };
        let name = name.trim();
        let value = value.trim();
        if !name.starts_with(APP_VAR_PREFIX) || name.len() <= APP_VAR_PREFIX.len() || value.is_empty() {
            return Err(InjectionError::BadContent(decl.to_string()));
        }
        if !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(InjectionError::BadContent(decl.to_string()));
        }
        if name == "--app-accent" {
            return Err(InjectionError::BadKeySet);
        }
    }
    Ok(())
}

/// 注入 `:root` 到页面源码最前面，并执行注入前/后自检。
pub fn inject_page(original: &str, vars: &RootVars) -> Result<String, InjectionError> {
    precheck_source(original)?;
    let mut safe_vars = RootVars::new();
    for (k, v) in vars.iter() {
        if k == "--app-accent" {
            return Err(InjectionError::BadKeySet);
        }
        safe_vars.set(k, v).map_err(InjectionError::BadVar)?;
    }
    let injected = safe_vars.inject_into(original).map_err(InjectionError::BadVar)?;
    validate_injected(&injected)?;
    Ok(injected)
}

fn find_first_root(lower: &str) -> Option<usize> {
    let mut idx = 0;
    while let Some(rel) = lower[idx..].find(":root") {
        let at = idx + rel;
        let after = lower[at + 5..].trim_start();
        if after.starts_with('{') {
            return Some(at);
        }
        idx = at + 5;
    }
    None
}

fn style_ranges(lower: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = lower[cursor..].find("<style") {
        let start = cursor + rel;
        let Some(open_end) = lower[start..].find('>') else { break };
        let body_start = start + open_end + 1;
        let Some(close_rel) = lower[body_start..].find("</style>") else { break };
        ranges.push((start, body_start + close_rel));
        cursor = body_start + close_rel + 8;
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: &str = r##"{"light":{"--app-bg":"#F3F3F3","--app-divider":"#E0E0E0","--app-accent":"#2563EB"},"dark":{"--app-bg":"#202020","--app-accent":"#60A5FA"}}"##;

    #[test]
    fn accent_source_and_log_line() {
        let accent = resolve_accent(THEMES, Mode::Light);
        assert!(accent.source != AccentSource::Default);
        assert_eq!(accent.log_line(), format!("accent={} source={}", accent.hex, accent.source.as_str()));
    }

    #[test]
    fn root_vars_exclude_app_accent() {
        let vars = theme_vars(THEMES, Mode::Light).unwrap();
        assert_eq!(vars.len(), 2);
        assert!(vars.iter().all(|(k, _)| k != "--app-accent"));
    }

    #[test]
    fn valid_injection_passes_four_assertions() {
        let vars = theme_vars(THEMES, Mode::Light).unwrap();
        let page = "<window><template><div class=\"root\"></div></template></window>";
        let out = inject_page(page, &vars).unwrap();
        assert!(out.starts_with("<style>"));
        assert!(out.contains("--app-bg:#F3F3F3"));
        assert!(!out.contains("--app-accent"));
        assert_eq!(validate_injected(&out), Ok(()));
    }

    #[test]
    fn v1_12_bad_position_bare_root_at_top_level() {
        let bad = ":root{--app-bg:#F3F3F3;}\n<window></window>";
        assert_eq!(inject_page(bad, &theme_vars(THEMES, Mode::Light).unwrap()), Err(InjectionError::BadPosition));
    }

    #[test]
    fn v1_12_bad_order_source_has_own_root_or_link() {
        let vars = theme_vars(THEMES, Mode::Light).unwrap();
        assert_eq!(inject_page("<style>:root{--app-bg:#fff;}</style><window></window>", &vars), Err(InjectionError::BadOrder));
        assert_eq!(inject_page("<link rel=\"stylesheet\" href=\"a.css\"/><window></window>", &vars), Err(InjectionError::BadOrder));
    }

    #[test]
    fn v1_12_bad_content_plain_declaration_in_root() {
        let bad = "<style>:root{background:#fff;--app-bg:#F3F3F3;}</style><window></window>";
        assert!(matches!(validate_injected(bad), Err(InjectionError::BadContent(_))));
    }

    #[test]
    fn v1_12_bad_key_set_app_accent_in_root() {
        let bad = "<style>:root{--app-accent:#2563EB;}</style><window></window>";
        assert_eq!(validate_injected(bad), Err(InjectionError::BadKeySet));
    }

    #[test]
    fn bgr_dword_hex_helper() {
        assert_eq!(zsdesk_windows::theme::bgr_dword_to_hex(0xFFEB6030), "#EB6030");
    }

    #[test]
    fn accent_foreground_keeps_contrast_on_winui11_and_extremes() {
        use crate::coreui::theme::{contrast_ratio, parse_hex};
        for (accent, expected) in [
            ("#0067C0", "#ffffff"),
            ("#60CDFF", "#000000"),
            ("#000000", "#ffffff"),
            ("#FFFFFF", "#000000"),
        ] {
            let fg = accent_foreground(accent).unwrap();
            assert_eq!(fg, expected);
            assert!(contrast_ratio(parse_hex(&fg).unwrap(), parse_hex(accent).unwrap()) >= 4.5);
        }
        assert_eq!(accent_foreground("not-a-hex"), None);
    }

    #[test]
    fn accent_button_states_derive_explicit_hover_and_held() {
        let states = accent_button_states("#0067C0", "#F3F3F3", "#EDEDED").unwrap();
        assert_eq!(states.over, crate::coreui::theme::mix(states.accent, [0xF3, 0xF3, 0xF3], 0.16));
        assert_eq!(states.held, crate::coreui::theme::mix(states.accent, [0xF3, 0xF3, 0xF3], 0.31));
        assert_eq!(states.off, [0xED, 0xED, 0xED]);
        assert_eq!(states.on_accent, [0xFF, 0xFF, 0xFF]);
        assert!(accent_button_states("#0067C0", "#F3F3F3", "bad").is_none());
    }

    #[test]
    fn extended_theme_vars_inject_without_breaking_four_assertions() {
        let themes = include_str!("../../../../assets/themes.json");
        let page = "<window><template><div class=\"root\"></div></template></window>";
        for mode in [Mode::Light, Mode::Dark] {
            let vars = theme_vars(themes, mode).unwrap();
            for key in [
                "--app-focus-ring",
                "--app-hover-border",
                "--app-pressed-border",
                "--app-divider-strong",
                "--app-elevation-1",
                "--app-elevation-2",
                "--app-shadow-1",
                "--app-shadow-2",
                "--app-card-bg",
                "--app-card-border",
                "--app-card-hover",
                "--app-card-pressed",
                "--app-selected-border",
                "--app-soft-accent",
                "--app-disabled-bg",
                "--app-disabled-fg",
                "--app-success-bg",
                "--app-success-fg",
            ] {
                assert!(vars.iter().any(|(k, _)| k == key), "{mode:?} missing {key}");
            }
            let out = inject_page(page, &vars).unwrap();
            assert_eq!(validate_injected(&out), Ok(()));
            assert!(!out.contains("--app-accent"));
        }
    }
}
