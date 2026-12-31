//! T04：Core UI 路径的观感纯函数（只借鉴 `SnakyWarrior/fluent-rust` 的算法与配色结构）。
//!
//! 边界：
//! - 仅 `--core-ui` 路径消费；默认 Win32/ZSUI 路径与 `crates/zsdesk-windows/src/theme.rs`
//!   零改动；D13 的窗口级 Mica/Acrylic 降级结论不变。
//! - `palette.rs` 的 7 角色（`bg` / `line` / `hover` / `active` / `accent` / `text` / `dim`）
//!   与 `mix()` / `on_accent()`、`winui.rs` 的 `button_colors()`、`material.rs` 的固定色阶
//!   与 `motion.rs` 的缓存失效策略全部以纯函数实现，**不引入任何依赖**。
//! - `material.rs` 的 `SEE_THROUGH = [32, 31]` 只映射为固定色阶权重，不启用透明窗口；
//!   core-ui 无运行时动画 API，时长/缓动只作 Rust 自绘的规范，不伪造 CSS 动画。

use std::time::{Duration, Instant};

use crate::theme::Mode;

/// `material.rs` 的 `SEE_THROUGH` 固定色阶权重（仅作不透明混色比例）。
pub const SEE_THROUGH_STEPS: [f32; 2] = [0.32, 0.31];
/// `fluent.rs` 的时长刻度（毫秒）。
pub const FASTER_MS: u32 = 83;
pub const FAST_MS: u32 = 167;
pub const NORMAL_MS: u32 = 250;
/// `motion.rs` 的系统动画偏好缓存时长（约 1 秒）。
/// Win32 探针为 `SPI_GETCLIENTAREAANIMATION`（0x1042）；`zsdesk-ui` 保持
/// `#![forbid(unsafe_code)]`，由宿主以 [`AnimationProbe`] 注入，不在此写 FFI。
pub const ANIMATION_CACHE_TTL: Duration = Duration::from_secs(1);
pub const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;

/// 系统客户端区域动画偏好探针；宿主可用 Win32 `SystemParametersInfoW` 实现。
pub type AnimationProbe = fn() -> bool;

/// 解析 `#RRGGBB`（大小写不敏感），非法输入返回 `None`。
pub fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let raw = hex.strip_prefix('#').unwrap_or(hex);
    if raw.len() != 6 || !raw.is_ascii() {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&raw[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// 格式化为小写 `#RRGGBB`。
pub fn to_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// P2：`themes.json` 单模式基础表——两侧派生入口（`ResolvedPalette` / `AppearanceTokens`）
/// 共享的解析结果，消除重复的 accent 回退链。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeTable {
    pub bg: [u8; 3],
    pub text: [u8; 3],
    pub accent: [u8; 3],
    /// `custom_pal(bg, text)` 一次算好的 4 个派生角色（line / hover / active / dim）。
    pub derived: DerivedPalette,
}

/// 共享解析入口：`--app-bg` / `--app-text` 必需；accent 回退链统一为
/// `--app-accent`（D14 回退源值）→ `--app-focus-ring` → `#0067C0`。
/// JSON 非法或调色板缺失时返回错误文本，由调用方映射各自的失败语义
/// （`ResolvedPalette` fail-fast / `AppearanceTokens` 静默保原配色）。
pub fn parse_theme_table(themes_json: &str, mode: Mode) -> Result<ThemeTable, String> {
    let value: serde_json::Value =
        serde_json::from_str(themes_json).map_err(|e| e.to_string())?;
    let key = match mode {
        Mode::Light => "light",
        Mode::Dark => "dark",
    };
    let table = value
        .get(key)
        .and_then(|v| v.as_object())
        .ok_or_else(|| format!("themes.json 缺少 {key} 调色板"))?;
    let get = |name: &str| -> Option<[u8; 3]> {
        table.get(name)?.as_str().and_then(parse_hex)
    };
    let bg = get("--app-bg").ok_or_else(|| "themes.json 缺少合法 --app-bg".to_string())?;
    let text = get("--app-text").ok_or_else(|| "themes.json 缺少合法 --app-text".to_string())?;
    Ok(ThemeTable {
        bg,
        text,
        accent: get("--app-accent")
            .or_else(|| get("--app-focus-ring"))
            .unwrap_or([0x00, 0x67, 0xC0]),
        derived: custom_pal(bg, text),
    })
}

/// `palette.rs::mix()`：两色线性插值，`t` 夹在 `0..=1`。
pub fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let mut out = [0u8; 3];
    for i in 0..3 {
        let v = f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t;
        out[i] = v.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// WCAG 相对亮度（0..=1）。
pub fn luminance([r, g, b]: [u8; 3]) -> f32 {
    let linear = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// WCAG 对比度（1.0..=21.0）。
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `winui.rs::on_color()`：按背景亮度在黑/白前景中选对比度更高者。
pub fn on_color(bg: [u8; 3]) -> [u8; 3] {
    let black = [0u8; 3];
    let white = [255u8; 3];
    if contrast_ratio(black, bg) >= contrast_ratio(white, bg) {
        black
    } else {
        white
    }
}

/// `palette.rs::on_accent()`：强调色上的前景色，保证文字可读。
pub fn on_accent(accent: [u8; 3]) -> [u8; 3] {
    on_color(accent)
}

/// `palette.rs::custom_pal()` 的 7 角色派生中的 4 个非主色角色（全不透明固定色阶）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DerivedPalette {
    pub line: [u8; 3],
    pub hover: [u8; 3],
    pub active: [u8; 3],
    pub dim: [u8; 3],
}

/// 从 `bg` 与 `text` 按比例派生 `line / hover / active / dim`。
/// 深色底朝白混、浅色底朝文字混，保证状态色与背景始终有层次差。
pub fn custom_pal(bg: [u8; 3], text: [u8; 3]) -> DerivedPalette {
    let toward = if luminance(bg) > 0.32 { text } else { [255, 255, 255] };
    DerivedPalette {
        line: mix(bg, toward, 0.12),
        hover: mix(bg, toward, 0.06),
        active: mix(bg, toward, SEE_THROUGH_STEPS[0] * 0.5),
        dim: mix(bg, text, 0.40),
    }
}

/// `winui.rs::Button{accent,over,held,off}` 的显式状态色集合。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonColors {
    pub accent: [u8; 3],
    pub over: [u8; 3],
    pub held: [u8; 3],
    pub off: [u8; 3],
    pub on_accent: [u8; 3],
}

/// 派生按钮的 hover / held / disabled 状态色与强调色前景。
pub fn button_colors(accent: [u8; 3], bg: [u8; 3], disabled_bg: [u8; 3]) -> ButtonColors {
    ButtonColors {
        accent,
        over: mix(accent, bg, SEE_THROUGH_STEPS[0] * 0.5),
        held: mix(accent, bg, SEE_THROUGH_STEPS[1]),
        off: disabled_bg,
        on_accent: on_accent(accent),
    }
}

/// `material.rs::Accent{Soft,Medium,Strong}` 映射到固定不透明色阶（无透明度）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentSteps {
    pub soft: [u8; 3],
    pub medium: [u8; 3],
    pub strong: [u8; 3],
}

pub fn accent_steps(accent: [u8; 3], bg: [u8; 3]) -> AccentSteps {
    AccentSteps {
        soft: mix(bg, accent, SEE_THROUGH_STEPS[0] * 0.5),
        medium: mix(bg, accent, SEE_THROUGH_STEPS[1]),
        strong: accent,
    }
}

/// `fluent.rs::fast_out_slow_in(t) = 3t^(2/3) - 2t`，仅作 Rust 自绘缓动规范。
pub fn fast_out_slow_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (3.0 * t.powf(2.0 / 3.0) - 2.0 * t).clamp(0.0, 1.0)
}

/// `motion.rs`：系统关闭动画时直接落终态（时长 0）；否则使用 `FAST_MS`。
pub fn motion_duration_ms(animations_enabled: bool) -> u32 {
    if animations_enabled { FAST_MS } else { 0 }
}

/// 带约 1 秒 TTL 的系统动画偏好缓存（探针由宿主注入，默认视为开启）。
#[derive(Debug)]
pub struct AnimationCache {
    checked_at: Option<Instant>,
    enabled: bool,
    probe: AnimationProbe,
}

impl Default for AnimationCache {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationCache {
    pub fn new() -> Self {
        Self::with_probe(|| true)
    }

    pub fn with_probe(probe: AnimationProbe) -> Self {
        Self { checked_at: None, enabled: true, probe }
    }

    pub fn enabled(&mut self) -> bool {
        let now = Instant::now();
        if self
            .checked_at
            .is_some_and(|at| now.duration_since(at) < ANIMATION_CACHE_TTL)
        {
            return self.enabled;
        }
        self.enabled = (self.probe)();
        self.checked_at = Some(now);
        self.enabled
    }

    pub fn invalidate(&mut self) {
        self.checked_at = None;
    }

    pub fn duration_ms(&mut self) -> u32 {
        motion_duration_ms(self.enabled())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: &str = include_str!("../../../../assets/themes.json");

    fn theme_map(mode: &str) -> std::collections::BTreeMap<String, String> {
        let value: serde_json::Value = serde_json::from_str(THEMES).unwrap();
        value[mode]
            .as_object()
            .unwrap()
            .iter()
            .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
            .collect()
    }

    #[test]
    fn mix_handles_endpoints_midpoint_and_extremes() {
        let black = [0u8; 3];
        let white = [255u8; 3];
        assert_eq!(mix(black, white, 0.0), black);
        assert_eq!(mix(black, white, 1.0), white);
        assert_eq!(mix(black, white, 0.5), [128, 128, 128]);
        assert_eq!(mix(black, white, -2.0), black);
        assert_eq!(mix(black, white, 3.0), white);
        assert_eq!(mix([10, 20, 30], [10, 20, 30], 0.7), [10, 20, 30]);
    }

    #[test]
    fn hex_roundtrip_and_invalid_inputs() {
        assert_eq!(parse_hex("#0067C0"), Some([0x00, 0x67, 0xC0]));
        assert_eq!(parse_hex("60CDFF"), Some([0x60, 0xCD, 0xFF]));
        assert_eq!(to_hex([0x00, 0x67, 0xC0]), "#0067c0");
        assert_eq!(parse_hex("#12345"), None);
        assert_eq!(parse_hex("#1234567"), None);
        assert_eq!(parse_hex("#GGHHII"), None);
    }

    #[test]
    fn contrast_and_on_accent_follow_wcag() {
        let black = [0u8; 3];
        let white = [255u8; 3];
        assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(black, black) - 1.0).abs() < 0.01);
        // WinUI 11 accent 色：浅底强调色配白前景，亮青强调色配黑前景。
        assert_eq!(on_accent([0x00, 0x67, 0xC0]), white);
        assert_eq!(on_accent([0x60, 0xCD, 0xFF]), black);
        assert_eq!(on_accent(black), white);
        assert_eq!(on_accent(white), black);
        for accent in [[0x00, 0x67, 0xC0], [0x60, 0xCD, 0xFF], [0x25, 0x63, 0xEB], [0xE7, 0x48, 0x56]] {
            assert!(contrast_ratio(on_accent(accent), accent) >= 4.5);
        }
    }

    #[test]
    fn custom_pal_keeps_state_steps_distinct_and_ordered() {
        for (bg, text) in [
            ([0xF3, 0xF3, 0xF3], [0x1B, 0x1B, 0x1B]),
            ([0x20, 0x20, 0x20], [0xF5, 0xF5, 0xF5]),
        ] {
            let p = custom_pal(bg, text);
            assert_ne!(p.line, bg);
            assert_ne!(p.hover, p.active);
            assert_ne!(p.active, p.dim);
            assert!(contrast_ratio(text, bg) >= 4.5);
            assert!(luminance(p.hover) != luminance(bg));
        }
    }

    #[test]
    fn button_colors_and_accent_steps_are_opaque_fixed_steps() {
        let bg = [0xF3, 0xF3, 0xF3];
        let accent = [0x00, 0x67, 0xC0];
        let b = button_colors(accent, bg, [0xED, 0xED, 0xED]);
        assert_eq!(b.accent, accent);
        assert_eq!(b.off, [0xED, 0xED, 0xED]);
        assert_eq!(b.on_accent, [255, 255, 255]);
        assert_ne!(b.over, b.held);
        assert!(contrast_ratio(b.on_accent, b.accent) >= 4.5);
        let s = accent_steps(accent, bg);
        assert_eq!(s.strong, accent);
        assert_ne!(s.soft, s.medium);
        assert_ne!(s.medium, s.strong);
    }

    #[test]
    fn motion_spec_respects_system_animation_off() {
        assert_eq!(motion_duration_ms(false), 0);
        assert_eq!(motion_duration_ms(true), FAST_MS);
        assert_eq!(FASTER_MS, 83);
        assert_eq!(NORMAL_MS, 250);
        assert!((fast_out_slow_in(0.0) - 0.0).abs() < 1e-6);
        assert!((fast_out_slow_in(1.0) - 1.0).abs() < 1e-6);
        assert!(fast_out_slow_in(0.5) > 0.5);
        let mut cache = AnimationCache::with_probe(|| false);
        assert_eq!(cache.duration_ms(), 0);
        assert_eq!(cache.duration_ms(), 0, "TTL 内命中缓存，不重复调用探针");
        cache.invalidate();
        assert!(cache.checked_at.is_none());
        assert_eq!(cache.duration_ms(), 0);
        assert_eq!(SPI_GETCLIENTAREAANIMATION, 0x1042);
    }

    #[test]
    fn parse_theme_table_unifies_accent_fallback_chain() {
        // 真实资产：恒有 --app-accent，两侧入口对真实配置零行为差异。
        let full = parse_theme_table(THEMES, Mode::Light).unwrap();
        assert_eq!(full.accent, parse_hex(&theme_map("light")["--app-accent"]).unwrap());
        assert_eq!(full.derived, custom_pal(full.bg, full.text));

        // 退化分支①：--app-accent 缺失但 --app-focus-ring 存在 → 取 focus_ring。
        let degraded = parse_theme_table(
            r##"{"light":{"--app-bg":"#F3F3F3","--app-text":"#1B1B1B","--app-focus-ring":"#60CDFF"}}"##,
            Mode::Light,
        )
        .unwrap();
        assert_eq!(degraded.accent, [0x60, 0xCD, 0xFF]);

        // 退化分支②：两者皆缺 → #0067C0。
        let bare = parse_theme_table(
            r##"{"light":{"--app-bg":"#F3F3F3","--app-text":"#1B1B1B"}}"##,
            Mode::Light,
        )
        .unwrap();
        assert_eq!(bare.accent, [0x00, 0x67, 0xC0]);

        // 失败路径：非法 JSON / 缺 --app-bg，返回错误文本供调用方映射语义。
        assert!(parse_theme_table("{bad", Mode::Light).is_err());
        assert!(parse_theme_table(r##"{"light":{"--app-text":"#1B1B1B"}}"##, Mode::Light).is_err());
    }

    #[test]
    fn themes_json_light_dark_tokens_are_symmetric_and_legible() {
        let light = theme_map("light");
        let dark = theme_map("dark");
        let light_keys: std::collections::BTreeSet<_> = light.keys().collect();
        let dark_keys: std::collections::BTreeSet<_> = dark.keys().collect();
        assert_eq!(light_keys, dark_keys);
        assert!(light.contains_key("--app-accent"));
        for (mode, t) in [("light", &light), ("dark", &dark)] {
            let fg = parse_hex(&t["--app-text"]).unwrap();
            let secondary = parse_hex(&t["--app-text-secondary"]).unwrap();
            for surface in [
                "--app-bg",
                "--app-content-bg",
                "--app-sidebar-bg",
                "--app-toolbar-bg",
                "--app-card-bg",
                "--app-elevation-1",
                "--app-elevation-2",
            ] {
                let bg = parse_hex(&t[surface]).unwrap();
                assert!(contrast_ratio(fg, bg) >= 4.5, "{mode} {surface} text");
                assert!(contrast_ratio(secondary, bg) >= 4.5, "{mode} {surface} secondary");
            }
            for name in ["info", "warning", "danger", "success"] {
                let sf = parse_hex(&t[&format!("--app-{name}-fg")]).unwrap();
                let sb = parse_hex(&t[&format!("--app-{name}-bg")]).unwrap();
                assert!(contrast_ratio(sf, sb) >= 4.5, "{mode} {name}");
            }
            let accent = parse_hex(&t["--app-accent"]).unwrap();
            assert!(contrast_ratio(on_accent(accent), accent) >= 4.5, "{mode} accent");
        }
    }
}
