//! 48px 单层置顶综合栏：品牌、导航、页签、＋、窗口控制。
//!
//! 移植自 `SnakyWarrior/fluent-rust`（MIT OR Apache-2.0，选用 MIT 分支），
//! `Copyright (c) 2026 Lemxy`，来源：`plugins/rust-explorer/src/ui/tab_bar.rs`
//! 的 `TabMetrics` / `strip_geometry` / `close_rect` / `tab_caption` / `TabScrollState`
//! 纯布局与溢出算法。绘制全部改用 core-ui `UiDrawCtx`，零 Win32/GDI 代码。

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

use crate::coreui::tiles::ArkePalette;

/// 48px 置顶栏的固定度量（逻辑像素，E12 同源用于绘制与命中）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopMetrics {
    pub top: f32,
    pub bottom: f32,
    pub pad: f32,
    pub gap: f32,
    pub min_w: f32,
    pub max_w: f32,
    pub plus_w: f32,
    pub nav_w: f32,
    pub brand_w: f32,
    pub win_w: f32,
    pub dual_w: f32,
    pub close_l: f32,
    pub close_r: f32,
    pub close_half_h: f32,
}

impl TopMetrics {
    pub const fn arke() -> Self {
        Self {
            top: 8.0,
            bottom: 40.0,
            pad: 8.0,
            gap: 4.0,
            min_w: 44.0,
            max_w: 240.0,
            plus_w: 38.0,
            nav_w: 28.0,
            brand_w: 32.0,
            win_w: 46.0,
            dual_w: 28.0,
            close_l: 28.0,
            close_r: 8.0,
            close_half_h: 12.0,
        }
    }

    /// 左侧品牌 + 5 枚导航按钮的预留宽度。
    pub const fn left_reserve(&self) -> f32 {
        self.brand_w + self.gap + 5.0 * self.nav_w + self.gap
    }

    /// 右侧双栏 + 3 枚窗口控制的预留宽度。
    pub const fn right_reserve(&self) -> f32 {
        self.dual_w + self.gap + 3.0 * self.win_w + self.pad
    }
}

/// 命中结果（UI 线程转 `UiCommand`，draw 回调不产生状态变更）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopHit {
    Brand,
    Back,
    Forward,
    Refresh,
    Edit,
    ToggleSidebar,
    Tab(usize),
    CloseTab(usize),
    NewTab,
    Prev,
    Next,
    DualPane,
    Minimize,
    Maximize,
    CloseWindow,
    None,
}

/// 已排布的页签与按钮矩形（`tabs` / `close` 保留真实页签索引，屏幕外为空矩形）。
#[derive(Clone, Debug)]
pub struct StripGeom {
    pub tabs: Vec<UiRect>,
    pub close: Vec<UiRect>,
    pub plus: UiRect,
    pub prev: UiRect,
    pub next: UiRect,
    pub first: usize,
    pub visible: usize,
    pub left: UiRect,
    pub nav: [UiRect; 5],
    pub right: UiRect,
    pub dual: UiRect,
    pub win: [UiRect; 3],
}

const EMPTY: UiRect = UiRect { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 };

fn rect(l: f32, t: f32, r: f32, b: f32) -> UiRect {
    UiRect { left: l, top: t, right: r, bottom: b }
}

fn contains(r: UiRect, x: f32, y: f32) -> bool {
    r.right > r.left && x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// 页签行几何（移植自 fluent-rust `strip_geometry`，溢出时显示 `[<] 页签 [>] [+]`）。
pub fn strip_geometry(bounds: UiRect, n: usize, active: usize, first: usize, m: TopMetrics) -> StripGeom {
    let (btn_t, btn_b) = (bounds.top + m.top + 2.0, bounds.top + m.bottom - 2.0);
    let left = rect(bounds.left + m.pad, btn_t, bounds.left + m.pad + m.brand_w, btn_b);
    let mut nav = [EMPTY; 5];
    for (i, slot) in nav.iter_mut().enumerate() {
        let l = left.right + m.gap + i as f32 * (m.nav_w + m.gap);
        *slot = rect(l, btn_t, l + m.nav_w, btn_b);
    }
    let dual_l = bounds.right - m.right_reserve();
    let dual = rect(dual_l, btn_t, dual_l + m.dual_w, btn_b);
    let mut win = [EMPTY; 3];
    for (i, slot) in win.iter_mut().enumerate() {
        let l = dual.right + m.gap + i as f32 * m.win_w;
        *slot = rect(l, bounds.top, l + m.win_w, bounds.top + m.bottom + 8.0);
    }
    let track_l = nav[4].right + m.gap;
    let track_r = dual.left - m.gap;
    let mut out = StripGeom {
        tabs: vec![EMPTY; n],
        close: vec![EMPTY; n],
        plus: EMPTY,
        prev: EMPTY,
        next: EMPTY,
        first: 0,
        visible: 0,
        left,
        nav,
        right: rect(dual.left, bounds.top, bounds.right, bounds.top + m.bottom + 8.0),
        dual,
        win,
    };
    if track_r <= track_l || n == 0 {
        out.plus = rect(track_l.max(bounds.left), btn_t, track_r.min(bounds.right), btn_b);
        return out;
    }
    let track_w = track_r - track_l;
    let normal_w = ((track_w - m.plus_w - m.gap) / n as f32 - m.gap).clamp(m.min_w, m.max_w);
    let need = n as f32 * (normal_w + m.gap) + m.plus_w;
    let (tw, plus_w, prev_w, next_w, start) = if need <= track_w {
        (normal_w, m.plus_w, 0.0, 0.0, track_l)
    } else {
        let chrome = 2.0 * m.nav_w + m.plus_w + 3.0 * m.gap;
        let avail = (track_w - chrome).max(m.min_w);
        let visible = ((avail + m.gap) / (m.min_w + m.gap)).floor().max(1.0) as usize;
        let w = ((avail + m.gap) / visible as f32 - m.gap).clamp(m.min_w, m.max_w);
        (w, m.plus_w, m.nav_w, m.nav_w, track_l + m.nav_w + m.gap)
    };
    out.plus = rect(track_r - plus_w, btn_t, track_r, btn_b);
    if prev_w > 0.0 {
        out.prev = rect(track_l, btn_t, track_l + prev_w, btn_b);
        out.next = rect(out.plus.left - m.gap - next_w, btn_t, out.plus.left - m.gap, btn_b);
    }
    let first = first.min(n.saturating_sub(1));
    out.first = first;
    let slots = if prev_w > 0.0 {
        ((out.next.left - m.gap - start) / (tw + m.gap)).floor().max(1.0) as usize
    } else {
        ((out.plus.left - m.gap - start) / (tw + m.gap)).floor().max(1.0) as usize
    };
    for slot in 0..slots {
        let idx = first + slot;
        if idx >= n {
            break;
        }
        let l = start + slot as f32 * (tw + m.gap);
        if l + tw > out.plus.left {
            break;
        }
        out.tabs[idx] = rect(l, bounds.top + m.top, l + tw, bounds.top + m.bottom);
        // 仅活动页签与足够宽的页签显示 ×，与 fluent-rust close_rect 同口径。
        if tw >= m.close_l + m.close_r + 12.0 && (idx == active || tw >= 72.0) {
            let cy = (out.tabs[idx].top + out.tabs[idx].bottom) / 2.0;
            out.close[idx] = rect(
                out.tabs[idx].right - m.close_l,
                cy - m.close_half_h,
                out.tabs[idx].right - m.close_r,
                cy + m.close_half_h,
            );
        }
        out.visible += 1;
    }
    out
}

/// 置顶栏模型（纯数据）。
#[derive(Clone, Debug)]
pub struct TopBarModel {
    pub tabs: Vec<String>,
    pub active: usize,
    pub hover: Option<TopHit>,
    pub scroll_first: usize,
}

impl Default for TopBarModel {
    fn default() -> Self {
        Self { tabs: vec!["主页".into()], active: 0, hover: None, scroll_first: 0 }
    }
}

impl TopBarModel {
    pub fn set_hover(&mut self, hit: Option<TopHit>) {
        self.hover = hit;
    }

    /// 按当前几何命中；页签关闭按钮优先于页签本体。
    pub fn hit_test(&self, rect: UiRect, x: f32, y: f32) -> TopHit {
        let m = TopMetrics::arke();
        let g = strip_geometry(rect, self.tabs.len(), self.active, self.scroll_first, m);
        for (i, r) in g.win.iter().enumerate() {
            if contains(*r, x, y) {
                return [TopHit::Minimize, TopHit::Maximize, TopHit::CloseWindow][i];
            }
        }
        if contains(g.dual, x, y) { return TopHit::DualPane; }
        if contains(g.plus, x, y) { return TopHit::NewTab; }
        if contains(g.prev, x, y) { return TopHit::Prev; }
        if contains(g.next, x, y) { return TopHit::Next; }
        for (i, r) in g.close.iter().enumerate() {
            if contains(*r, x, y) { return TopHit::CloseTab(i); }
        }
        for (i, r) in g.tabs.iter().enumerate() {
            if contains(*r, x, y) { return TopHit::Tab(i); }
        }
        for (i, r) in g.nav.iter().enumerate() {
            if contains(*r, x, y) {
                return [TopHit::Back, TopHit::Forward, TopHit::Refresh, TopHit::Edit, TopHit::ToggleSidebar][i];
            }
        }
        if contains(g.left, x, y) { return TopHit::Brand; }
        TopHit::None
    }

    /// 绘制 48px 置顶栏；返回绘制的页签数。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, pal: &ArkePalette) -> usize {
        core.draw_fill_rect(ctx, rect, pal.toolbar);
        let m = TopMetrics::arke();
        let g = strip_geometry(rect, self.tabs.len(), self.active, self.scroll_first, m);
        let accent = pal.accent;

        // 品牌方块（橙色圆角 + 白色图标）
        let brand_fill = UiColor::rgb(pal.drive_bar.r, pal.drive_bar.g, pal.drive_bar.b);
        core.draw_fill_rounded_rgba(ctx, g.left, 4.0, brand_fill.r, brand_fill.g, brand_fill.b, 1.0);
        crate::coreui::draw_glyph(core, ctx, "\u{E7C5}", g.left, UiColor::rgb(1.0, 1.0, 1.0), 14.0);

        let nav_glyphs = ["\u{E72B}", "\u{E72A}", "\u{E72C}", "\u{E70A}", "\u{E89F}"];
        for (i, r) in g.nav.iter().enumerate() {
            if matches!(self.hover, Some(h) if h == [TopHit::Back, TopHit::Forward, TopHit::Refresh, TopHit::Edit, TopHit::ToggleSidebar][i]) {
                core.draw_fill_rounded_rgba(ctx, *r, 4.0, pal.hover.r, pal.hover.g, pal.hover.b, 1.0);
            }
            crate::coreui::draw_glyph(core, ctx, nav_glyphs[i], *r, pal.text, 14.0);
        }

        // 页签：活动页签用内容底色 + 左侧 3px 生效强调色条
        for (i, (label, r)) in self.tabs.iter().zip(g.tabs.iter()).enumerate() {
            if r.right <= r.left { continue; }
            let is_active = i == self.active;
            let bg = if is_active { pal.bg } else if matches!(self.hover, Some(TopHit::Tab(j)) if j == i) { pal.hover } else { pal.toolbar };
            core.draw_fill_rounded_rgba(ctx, *r, 6.0, bg.r, bg.g, bg.b, 1.0);
            if is_active {
                let bar = UiRect { left: r.left, top: r.top + 6.0, right: r.left + 3.0, bottom: r.bottom - 6.0 };
                core.draw_fill_rounded_rgba(ctx, bar, 1.0, accent.r, accent.g, accent.b, 1.0);
            }
            let close = g.close[i];
            let text_right = if close.right > close.left { close.left - 4.0 } else { r.right - 8.0 };
            let text_rect = UiRect { left: r.left + 12.0, top: r.top, right: text_right, bottom: r.bottom };
            core.draw_text(ctx, label, text_rect, if is_active { pal.text } else { pal.text_secondary }, 13.0);
            if close.right > close.left {
                crate::coreui::draw_glyph(core, ctx, "\u{E711}", close, pal.text_secondary, 10.0);
            }
        }
        crate::coreui::draw_glyph(core, ctx, "\u{E710}", g.plus, pal.text, 14.0);
        if g.prev.right > g.prev.left { crate::coreui::draw_glyph(core, ctx, "\u{E76C}", g.prev, pal.text, 10.0); }
        if g.next.right > g.next.left { crate::coreui::draw_glyph(core, ctx, "\u{E76C}", g.next, pal.text, 10.0); }
        crate::coreui::draw_glyph(core, ctx, "\u{E89A}", g.dual, pal.text, 14.0);
        let win_glyphs = ["\u{E738}", "\u{E739}", "\u{E711}"];
        for (i, r) in g.win.iter().enumerate() {
            if i == 2 && matches!(self.hover, Some(TopHit::CloseWindow)) {
                core.draw_fill_rect(ctx, *r, UiColor::rgb(0.86, 0.24, 0.24));
            } else if matches!(self.hover, Some(h) if h == [TopHit::Minimize, TopHit::Maximize, TopHit::CloseWindow][i]) {
                core.draw_fill_rect(ctx, *r, pal.hover);
            }
            crate::coreui::draw_glyph(core, ctx, win_glyphs[i], *r, pal.text, 12.0);
        }
        core.draw_fill_rect(ctx, UiRect { left: rect.left, top: rect.bottom - 1.0, right: rect.right, bottom: rect.bottom }, pal.divider);
        self.tabs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> UiRect {
        UiRect { left: 0.0, top: 0.0, right: 1200.0, bottom: 48.0 }
    }

    #[test]
    fn metrics_reserve_chrome_on_both_sides() {
        let m = TopMetrics::arke();
        assert_eq!(m.left_reserve(), 180.0);
        assert_eq!(m.right_reserve(), 178.0);
        assert!(m.left_reserve() + m.right_reserve() < 1200.0);
    }

    #[test]
    fn single_tab_and_new_button_do_not_overlap() {
        let g = strip_geometry(rect(), 1, 0, 0, TopMetrics::arke());
        assert!(g.tabs[0].right < g.plus.left);
        assert!(g.nav[4].right < g.tabs[0].left);
        assert!(g.dual.left > g.plus.right);
    }

    #[test]
    fn many_tabs_enter_overflow_and_stay_disjoint() {
        let n = 24;
        let g = strip_geometry(rect(), n, 5, 0, TopMetrics::arke());
        assert!(g.visible > 0 && g.visible < n);
        assert!(g.prev.right > g.prev.left && g.next.right > g.next.left);
        for r in g.tabs.iter().filter(|r| r.right > r.left) {
            assert!(r.right <= g.next.left || r.left >= g.next.right);
            assert!(r.right <= g.plus.left);
        }
    }

    #[test]
    fn hit_test_prefers_close_over_tab_and_recognizes_nav() {
        let model = TopBarModel::default();
        let g = strip_geometry(rect(), 1, 0, 0, TopMetrics::arke());
        let c = g.close[0];
        assert_eq!(model.hit_test(rect(), (c.left + c.right) / 2.0, (c.top + c.bottom) / 2.0), TopHit::CloseTab(0));
        let t = g.tabs[0];
        assert_eq!(model.hit_test(rect(), t.left + 20.0, (t.top + t.bottom) / 2.0), TopHit::Tab(0));
        let b = g.nav[0];
        assert_eq!(model.hit_test(rect(), (b.left + b.right) / 2.0, 24.0), TopHit::Back);
        assert_eq!(model.hit_test(rect(), 600.0, 47.0), TopHit::None);
    }
}
