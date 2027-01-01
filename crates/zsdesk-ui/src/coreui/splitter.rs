//! 可调侧边栏的 6px 分隔条（拖拽状态机与 hover 高亮）。
//!
//! 移植自 `SnakyWarrior/fluent-rust`（MIT OR Apache-2.0，选用 MIT 分支），
//! `Copyright (c) 2026 Lemxy`，来源：`plugins/rust-explorer/src/ui/nav_paint.rs`
//! 的 `NAV_GRIP_HOT` / grip 高亮 `mix(pal().line, pal().accent, grip)` 与
//! `nav_proc` 的 `WM_MOUSEMOVE` 拖拽增量算法；所有 UI 变更限于事件回调，
//! draw 回调只读状态。

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

use crate::coreui::sidebar::{clamp_sidebar_width, NAV_GRIP};
use crate::coreui::theme::mix;
use crate::coreui::tiles::ArkePalette;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SplitterModel {
    pub hover: bool,
    /// `(pointer_x_at_down, sidebar_width_at_down)`
    pub drag: Option<(f32, f32)>,
}

impl SplitterModel {
    pub fn begin_drag(&mut self, x: f32, width: f32) {
        self.drag = Some((x, width));
    }

    /// 拖拽中的目标宽度（DIP），由 `clamp_sidebar_width` 夹紧。
    pub fn move_drag(&self, x: f32, client_w_dip: f32) -> Option<f32> {
        let (start_x, start_w) = self.drag?;
        Some(clamp_sidebar_width(start_w + (x - start_x), client_w_dip))
    }

    pub fn end_drag(&mut self) -> bool {
        self.drag.take().is_some()
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// 绘制 hover/拖拽高亮；`grip` 取 0..=1，色值走 `mix`（fluent-rust 同款）。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, pal: &ArkePalette) {
        core.draw_fill_rect(ctx, rect, pal.sidebar);
        let grip = if self.is_dragging() { 1.0 } else if self.hover { 0.5 } else { 0.0 };
        let base = [pal.divider.r, pal.divider.g, pal.divider.b]
            .map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8);
        let accent = [pal.accent.r, pal.accent.g, pal.accent.b]
            .map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8);
        let [r, g, b] = mix(base, accent, grip);
        let w = if grip > 0.0 { NAV_GRIP.max(2.0) } else { 1.0 };
        let line = UiRect { left: rect.left, top: rect.top, right: rect.left + w, bottom: rect.bottom };
        core.draw_fill_rect(ctx, line, UiColor::rgb(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_delta_clamps_to_window() {
        let mut s = SplitterModel::default();
        s.begin_drag(100.0, 240.0);
        assert_eq!(s.move_drag(160.0, 1200.0), Some(300.0));
        assert_eq!(s.move_drag(10.0, 1200.0), Some(180.0));
        assert_eq!(s.move_drag(1000.0, 1200.0), Some(420.0));
        assert!(s.is_dragging());
        assert!(s.end_drag());
        assert_eq!(s.move_drag(160.0, 1200.0), None);
    }

    #[test]
    fn mix_is_opaque_and_bounded() {
        let [r, g, b] = mix([0, 0, 0], [255, 128, 64], 0.5);
        assert_eq!((r, g, b), (128, 64, 32));
        assert_eq!(mix([10, 20, 30], [40, 50, 60], 2.0), [40, 50, 60]);
    }
}
