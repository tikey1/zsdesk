//! Arke 风格可调侧边栏：主页胶囊、收藏夹 2×2、此电脑容量条、网络、底部工具条。
//!
//! 移植自 `SnakyWarrior/fluent-rust`（MIT OR Apache-2.0，选用 MIT 分支），
//! `Copyright (c) 2026 Lemxy`，来源：
//! - `plugins/rust-explorer/src/ui/nav_pins.rs`：`NAV_*` 常量与 `clamp_nav_w`
//! - `plugins/rust-explorer/src/ui/nav_paint.rs`：`step_nav_anim` 指数插值、grip 高亮
//! - `plugins/rust-explorer/src/ui/win11_side.rs`：`rows` 结构与 `usage` 容量条
//! 所有 Win32/GDI 代码未移植，绘制走 core-ui `UiDrawCtx`。

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

use crate::coreui::tiles::{ArkePalette, DriveCap, HomeTilesModel};

pub const NAV_DEFAULT_W: f32 = 240.0;
pub const NAV_MIN_W: f32 = 180.0;
pub const NAV_MAX_W: f32 = 420.0;
pub const CONTENT_MIN_W: f32 = 380.0;
pub const NAV_GRIP: f32 = 6.0;
pub const ROW_H: f32 = 34.0;
pub const DRIVE_ROW_H: f32 = 52.0;
pub const HEAD_H: f32 = 32.0;
pub const FAV_CELL_H: f32 = 72.0;
pub const FOOTER_H: f32 = 36.0;
pub const MOTION_RATE: f32 = 42.0;
pub const MOTION_EPS: f32 = 0.6;

/// 侧边栏宽度夹取（移植自 `nav_pins::clamp_nav_w`，以 DIP 计量，E12）。
pub fn clamp_sidebar_width(dip: f32, client_w_dip: f32) -> f32 {
    if !dip.is_finite() || !client_w_dip.is_finite() {
        return NAV_DEFAULT_W;
    }
    let max_for_win = (client_w_dip - CONTENT_MIN_W - NAV_GRIP).clamp(NAV_MIN_W, NAV_MAX_W);
    dip.clamp(NAV_MIN_W, max_for_win)
}

/// 视觉宽度平滑逼近目标宽度（移植自 `nav_paint::step_nav_anim`，E11）。
pub fn step_vis_width(cur: f32, target: f32, dt_sec: f32) -> f32 {
    let diff = target - cur;
    if diff.abs() <= MOTION_EPS || dt_sec <= 0.0 {
        return target;
    }
    let alpha = 1.0 - (-dt_sec.clamp(0.002, 0.05) * MOTION_RATE).exp();
    cur + diff * alpha
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Home,
    Section,
    Favorite,
    Drive,
    Link,
    Spacer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarItem {
    pub id: String,
    pub label: String,
    pub kind: ItemKind,
    pub glyph: &'static str,
    pub badge: Option<[u8; 3]>,
    pub cap: Option<DriveCap>,
    pub indent: u8,
}

impl SidebarItem {
    fn home() -> Self {
        Self { id: "home".into(), label: "主页".into(), kind: ItemKind::Home, glyph: "\u{E80F}", badge: None, cap: None, indent: 0 }
    }
    fn section(id: &str, label: &str) -> Self {
        Self { id: id.into(), label: label.into(), kind: ItemKind::Section, glyph: "", badge: None, cap: None, indent: 0 }
    }
    fn link(id: &str, label: &str, glyph: &'static str, indent: u8) -> Self {
        Self { id: id.into(), label: label.into(), kind: ItemKind::Link, glyph, badge: None, cap: None, indent }
    }
}

/// 收藏夹格子几何（下标 `k` → 第 `k/2` 行、第 `k%2` 列）：返回 `(格子底框, 图标盒, 文字盒)`。
///
/// 图标盒在格子上半部水平居中；文字盒位于图标**正下方**，左右边界与格子同宽，
/// 其水平中线与图标盒中线重合 —— 文字以居中方式绘制后正好落在图标下方。
pub fn fav_cell_boxes(grid: UiRect, k: usize) -> (UiRect, UiRect, UiRect) {
    let cell_w = (grid.width() - 16.0) / 2.0;
    let col = k % 2;
    let row = k / 2;
    let cx = grid.left + 8.0 + col as f32 * cell_w;
    let cy = grid.top + row as f32 * FAV_CELL_H;
    let cell = UiRect { left: cx + 2.0, top: cy + 2.0, right: cx + cell_w - 2.0, bottom: cy + FAV_CELL_H - 2.0 };
    let mid_x = cx + cell_w / 2.0;
    let icon = UiRect { left: mid_x - 16.0, top: cy + 8.0, right: mid_x + 16.0, bottom: cy + 40.0 };
    let label = UiRect { left: cx, top: cy + 44.0, right: cx + cell_w, bottom: cy + 66.0 };
    (cell, icon, label)
}

/// 侧边栏模型（纯数据 + 行几何 + 命中 + 绘制）。
#[derive(Clone, Debug)]
pub struct SidebarModel {
    pub items: Vec<SidebarItem>,
    pub favorites: Vec<(String, &'static str, [u8; 3])>,
    pub selected: Option<String>,
    pub hover: Option<usize>,
    /// 收藏夹网格的悬停格子下标（`hover` 只记到行，格子需要细分）。
    pub hover_fav: Option<usize>,
    pub width: f32,
    pub vis_width: f32,
}

impl Default for SidebarModel {
    fn default() -> Self {
        Self::arke_defaults()
    }
}

impl SidebarModel {
    /// 与截图对应的 Arke 结构（数据来自 `HomeTilesModel` 的默认示例，实际接入时由 Shell 快照替换）。
    pub fn arke_defaults() -> Self {
        let tiles = HomeTilesModel::default();
        let mut items = vec![SidebarItem::home(), SidebarItem::section("favorites", "收藏夹"), SidebarItem::section("this_pc", "此电脑")];
        items.push(SidebarItem::link("user_razer", "Razer", "\u{E77B}", 1));
        for (i, drive) in tiles.drives.iter().enumerate() {
            items.push(SidebarItem {
                id: format!("drive_{i}"),
                label: drive.label.clone(),
                kind: ItemKind::Drive,
                glyph: "\u{EDA2}",
                badge: None,
                cap: Some(drive.cap),
                indent: 1,
            });
        }
        items.push(SidebarItem::link("wsl_ubuntu", "zhuoyi-Ubuntu-20.04", "\u{E756}", 1));
        items.push(SidebarItem::section("network", "网络"));
        let favorites = tiles
            .favorites
            .iter()
            .map(|f| (f.label.clone(), f.glyph, f.badge))
            .collect();
        Self {
            items,
            favorites,
            selected: Some("home".into()),
            hover: None,
            hover_fav: None,
            width: NAV_DEFAULT_W,
            vis_width: NAV_DEFAULT_W,
        }
    }

    fn row_height(&self, item: &SidebarItem) -> f32 {
        match item.kind {
            ItemKind::Home => 40.0,
            ItemKind::Section => HEAD_H,
            ItemKind::Drive => DRIVE_ROW_H,
            ItemKind::Spacer => 8.0,
            ItemKind::Favorite | ItemKind::Link => ROW_H,
        }
    }

    /// 返回每个列表项的矩形（收藏夹 2×2 网格合为一项，高度为两行）。
    pub fn row_rects(&self, rect: UiRect) -> Vec<UiRect> {
        let mut y = rect.top + 8.0;
        let mut out = Vec::with_capacity(self.items.len());
        let grid_h = ((self.favorites.len() + 1) / 2) as f32 * FAV_CELL_H;
        for item in &self.items {
            let h = if item.id == "favorites" { HEAD_H + grid_h } else { self.row_height(item) };
            out.push(UiRect { left: rect.left, top: y, right: rect.right, bottom: y + h });
            y += h;
        }
        out
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width;
        self.vis_width = width;
    }

    /// 收藏夹 2×2 网格命中：返回格子下标（= `favorites` 下标）。
    pub fn favorite_hit(&self, rect: UiRect, x: f32, y: f32) -> Option<usize> {
        let idx = self.items.iter().position(|i| i.id == "favorites")?;
        let rows = self.row_rects(rect);
        let r = *rows.get(idx)?;
        let grid_top = r.top + HEAD_H;
        if x < r.left + 8.0 || x >= r.right - 8.0 || y < grid_top || y >= r.bottom {
            return None;
        }
        let cell_w = (r.width() - 16.0) / 2.0;
        if cell_w <= 0.0 {
            return None;
        }
        let col = ((x - (r.left + 8.0)) / cell_w).floor() as isize;
        let row = ((y - grid_top) / FAV_CELL_H).floor() as isize;
        if !(0..2).contains(&col) || row < 0 {
            return None;
        }
        let k = row as usize * 2 + col as usize;
        (k < self.favorites.len()).then_some(k)
    }

    /// 当前选中的收藏夹格子（`selected == "fav_<k>"`）。
    fn selected_favorite(&self) -> Option<usize> {
        self.selected.as_deref().and_then(|s| s.strip_prefix("fav_")).and_then(|s| s.parse().ok())
    }

    pub fn hit_test(&self, rect: UiRect, x: f32, y: f32) -> Option<usize> {
        if x < rect.left || x >= rect.right || y < rect.top || y >= rect.bottom - FOOTER_H {
            return None;
        }
        self.row_rects(rect).iter().position(|r| y >= r.top && y < r.bottom)
    }

    /// 2×2 收藏夹网格：彩色圆角徽标 + 正下方名称（水平居中于图标中线）；格子支持悬停/选中底。
    fn draw_favorites_grid(&self, core: &CoreUi, ctx: UiDrawCtx, grid: UiRect, pal: &ArkePalette) {
        if (grid.width() - 16.0) / 2.0 <= 0.0 {
            return;
        }
        let selected_fav = self.selected_favorite();
        for (k, (label, glyph, badge)) in self.favorites.iter().enumerate() {
            let (cell, icon, label_rect) = fav_cell_boxes(grid, k);
            let is_sel = selected_fav == Some(k);
            let is_hover = self.hover_fav == Some(k);
            if is_sel || is_hover {
                let bg = if is_sel { pal.pressed } else { pal.hover };
                core.draw_fill_rounded_rgba(ctx, cell, 8.0, bg.r, bg.g, bg.b, bg.a);
            }
            core.draw_fill_rounded_rgba(ctx, icon, 6.0, f32::from(badge[0]) / 255.0, f32::from(badge[1]) / 255.0, f32::from(badge[2]) / 255.0, 1.0);
            crate::coreui::draw_glyph(core, ctx, glyph, icon, UiColor::rgb(1.0, 1.0, 1.0), 18.0);
            crate::coreui::draw_text_centered(core, ctx, label, label_rect, pal.text, 12.0);
        }
    }

    /// 绘制侧栏；返回绘制的行/组数。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, pal: &ArkePalette) -> usize {
        core.draw_fill_rect(ctx, rect, pal.sidebar);
        let rows = self.row_rects(rect);
        let mut drawn = 0;
        for (i, (item, r)) in self.items.iter().zip(rows.iter()).enumerate() {
            let selected = self.selected.as_deref() == Some(item.id.as_str());
            let hovered = self.hover == Some(i);
            match item.kind {
                ItemKind::Home => {
                    let pill = UiRect { left: r.left + 8.0, top: r.top, right: r.right - 8.0, bottom: r.bottom };
                    let fill = if selected { pal.pressed } else if hovered { pal.hover } else { pal.sidebar };
                    core.draw_fill_rounded_rgba(ctx, pill, 8.0, fill.r, fill.g, fill.b, fill.a);
                    if selected {
                        let bar = UiRect { left: pill.left, top: pill.top + 8.0, right: pill.left + 3.0, bottom: pill.bottom - 8.0 };
                        core.draw_fill_rounded_rgba(ctx, bar, 1.0, pal.accent.r, pal.accent.g, pal.accent.b, 1.0);
                    }
                    crate::coreui::draw_glyph(core, ctx, item.glyph, UiRect { left: pill.left + 8.0, top: r.top, right: pill.left + 32.0, bottom: r.bottom }, pal.text, 16.0);
                    core.draw_text(ctx, &item.label, UiRect { left: pill.left + 36.0, top: r.top, right: pill.right - 8.0, bottom: r.bottom }, pal.text, 14.0);
                }
                ItemKind::Section => {
                    let glyph = if item.id == "favorites" { "\u{E841}" } else if item.id == "this_pc" { "\u{E7F4}" } else { "\u{E968}" };
                    let head = if item.id == "favorites" {
                        UiRect { left: r.left, top: r.top, right: r.right, bottom: r.top + HEAD_H }
                    } else {
                        *r
                    };
                    crate::coreui::draw_glyph(core, ctx, glyph, UiRect { left: head.left + 12.0, top: head.top, right: head.left + 36.0, bottom: head.bottom }, pal.text_secondary, 14.0);
                    core.draw_text(ctx, &item.label, UiRect { left: head.left + 36.0, top: head.top, right: head.right - 12.0, bottom: head.bottom }, pal.text, 14.0);
                    if item.id == "favorites" {
                        let grid = UiRect { left: r.left, top: r.top + HEAD_H, right: r.right, bottom: r.bottom };
                        self.draw_favorites_grid(core, ctx, grid, pal);
                    }
                }
                ItemKind::Favorite | ItemKind::Link => {
                    if item.kind == ItemKind::Favorite {
                        self.draw_favorites_grid(core, ctx, *r, pal);
                    } else {
                        let indent = 12.0 + f32::from(item.indent) * 16.0;
                        let row = UiRect { left: r.left + 4.0, top: r.top, right: r.right - 4.0, bottom: r.bottom };
                        let bg = if selected { pal.pressed } else if hovered { pal.hover } else { pal.sidebar };
                        core.draw_fill_rounded_rgba(ctx, row, 6.0, bg.r, bg.g, bg.b, bg.a);
                        if selected {
                            let bar = UiRect { left: row.left, top: row.top + 6.0, right: row.left + 3.0, bottom: row.bottom - 6.0 };
                            core.draw_fill_rounded_rgba(ctx, bar, 1.0, pal.accent.r, pal.accent.g, pal.accent.b, 1.0);
                        }
                        crate::coreui::draw_glyph(core, ctx, "\u{E76C}", UiRect { left: r.left + indent, top: r.top, right: r.left + indent + 16.0, bottom: r.bottom }, pal.text_secondary, 10.0);
                        crate::coreui::draw_glyph(core, ctx, item.glyph, UiRect { left: r.left + indent + 16.0, top: r.top, right: r.left + indent + 40.0, bottom: r.bottom }, pal.text_secondary, 14.0);
                        core.draw_text(ctx, &item.label, UiRect { left: r.left + indent + 44.0, top: r.top, right: r.right - 8.0, bottom: r.bottom }, pal.text, 13.0);
                    }
                }
                ItemKind::Drive => {
                    let indent = 12.0 + f32::from(item.indent) * 16.0;
                    let bg = if selected { pal.pressed } else if hovered { pal.hover } else { pal.sidebar };
                    let row = UiRect { left: r.left + 4.0, top: r.top, right: r.right - 4.0, bottom: r.bottom };
                    core.draw_fill_rounded_rgba(ctx, row, 6.0, bg.r, bg.g, bg.b, 1.0);
                    if selected {
                        let bar = UiRect { left: row.left, top: row.top + 6.0, right: row.left + 3.0, bottom: row.bottom - 6.0 };
                        core.draw_fill_rounded_rgba(ctx, bar, 1.0, pal.accent.r, pal.accent.g, pal.accent.b, 1.0);
                    }
                    crate::coreui::draw_glyph(core, ctx, "\u{E76C}", UiRect { left: r.left + indent, top: r.top, right: r.left + indent + 16.0, bottom: r.bottom }, pal.text_secondary, 10.0);
                    crate::coreui::draw_glyph(core, ctx, item.glyph, UiRect { left: r.left + indent + 16.0, top: r.top, right: r.left + indent + 40.0, bottom: r.bottom }, pal.text_secondary, 14.0);
                    let label = UiRect { left: r.left + indent + 44.0, top: r.top + 2.0, right: r.right - 8.0, bottom: r.top + 24.0 };
                    core.draw_text(ctx, &item.label, label, pal.text, 13.0);
                    if let Some(cap) = item.cap {
                        let used = cap.used_ratio();
                        let bar_w = (r.width() - indent - 64.0).max(0.0);
                        let bar = UiRect { left: r.left + indent + 44.0, top: r.top + 28.0, right: r.left + indent + 44.0 + bar_w, bottom: r.top + 32.0 };
                        let color = if used > 0.9 { UiColor::rgb(0.85, 0.25, 0.25) } else { pal.drive_bar };
                        core.draw_fill_rounded_rgba(ctx, bar, 2.0, pal.divider.r, pal.divider.g, pal.divider.b, 1.0);
                        let fill = UiRect { left: bar.left, top: bar.top, right: bar.left + bar_w * used, bottom: bar.bottom };
                        core.draw_fill_rounded_rgba(ctx, fill, 2.0, color.r, color.g, color.b, 1.0);
                        let caption = UiRect { left: bar.left, top: r.top + 34.0, right: r.right - 8.0, bottom: r.bottom };
                        core.draw_text(ctx, &format!("{} GB", (cap.free_bytes >> 30)), caption, pal.text_secondary, 11.0);
                    }
                }
                ItemKind::Spacer => {}
            }
            drawn += 1;
        }
        // 底部工具条
        let footer = UiRect { left: rect.left, top: rect.bottom - FOOTER_H, right: rect.right, bottom: rect.bottom };
        core.draw_fill_rect(ctx, footer, pal.sidebar);
        let glyphs = ["\u{E713}", "\u{E710}", "\u{E7F4}", "\u{E74D}"];
        let cell = 32.0;
        for (i, g) in glyphs.iter().enumerate() {
            let l = footer.left + 8.0 + i as f32 * cell;
            crate::coreui::draw_glyph(core, ctx, g, UiRect { left: l, top: footer.top, right: l + cell, bottom: footer.bottom }, pal.text_secondary, 14.0);
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32) -> UiRect {
        UiRect { left: 0.0, top: 0.0, right: w, bottom: 700.0 }
    }

    #[test]
    fn clamp_respects_min_max_and_content_floor() {
        assert_eq!(clamp_sidebar_width(100.0, 1200.0), NAV_MIN_W);
        assert_eq!(clamp_sidebar_width(999.0, 1200.0), NAV_MAX_W);
        assert_eq!(clamp_sidebar_width(240.0, 1200.0), 240.0);
        assert_eq!(clamp_sidebar_width(300.0, 600.0), 600.0 - CONTENT_MIN_W - NAV_GRIP);
        assert_eq!(clamp_sidebar_width(f32::NAN, 1200.0), NAV_DEFAULT_W);
    }

    #[test]
    fn step_vis_width_converges_and_snaps() {
        assert_eq!(step_vis_width(240.0, 300.0, 0.016) > 240.0, true);
        assert_eq!(step_vis_width(299.5, 300.0, 0.016), 300.0);
        assert_eq!(step_vis_width(240.0, 300.0, 0.0), 300.0);
    }

    #[test]
    fn arke_defaults_include_home_favorites_drives_network() {
        let m = SidebarModel::arke_defaults();
        assert_eq!(m.favorites.len(), 4);
        assert_eq!(m.items.iter().filter(|i| i.kind == ItemKind::Drive).count(), 5);
        assert_eq!(m.items.first().unwrap().label, "主页");
        assert_eq!(m.items.last().unwrap().label, "网络");
    }

    #[test]
    fn favorite_hit_maps_grid_cells() {
        let m = SidebarModel::arke_defaults();
        let r = rect(240.0);
        let fav_row = m.row_rects(r)[1];
        let cell_w = (fav_row.width() - 16.0) / 2.0;
        let top = fav_row.top + HEAD_H;
        assert_eq!(m.favorite_hit(r, fav_row.left + 8.0 + cell_w * 0.5, top + 20.0), Some(0));
        assert_eq!(m.favorite_hit(r, fav_row.left + 8.0 + cell_w * 1.5, top + FAV_CELL_H + 20.0), Some(3));
        assert_eq!(m.favorite_hit(r, fav_row.left + 2.0, top + 20.0), None);
        // 标题行不是格子
        assert_eq!(m.favorite_hit(r, fav_row.left + 8.0 + cell_w * 0.5, fav_row.top + 10.0), None);
    }

    #[test]
    fn fav_cell_label_is_centered_under_icon() {
        let m = SidebarModel::arke_defaults();
        let r = rect(240.0);
        let fav_row = m.row_rects(r)[1];
        let grid = UiRect { left: fav_row.left, top: fav_row.top + HEAD_H, right: fav_row.right, bottom: fav_row.bottom };
        for k in 0..m.favorites.len() {
            let (cell, icon, label) = fav_cell_boxes(grid, k);
            let icon_mid_x = (icon.left + icon.right) / 2.0;
            let label_mid_x = (label.left + label.right) / 2.0;
            // 文字中线 = 图标中线 = 格子水平中心（居中绘制后文字落在图标正下方）
            assert!((label_mid_x - icon_mid_x).abs() < 0.01, "k={k} 文字未与图标水平对齐");
            assert!((icon_mid_x - (cell.left + cell.right) / 2.0).abs() < 0.01, "k={k} 图标未在格子内居中");
            // 文字在图标下方，且不越出格子底框
            assert!(label.top >= icon.bottom, "k={k} 文字未在图标下方");
            assert!(label.bottom <= cell.bottom, "k={k} 文字越出格子");
            // 与命中测试同一套格子划分
            assert_eq!(m.favorite_hit(r, cell.left + 2.0, cell.top + 2.0), Some(k));
        }
    }

    #[test]
    fn row_rects_are_ordered_and_fit_sidebar() {
        let m = SidebarModel::arke_defaults();
        let rows = m.row_rects(rect(240.0));
        assert_eq!(rows.len(), m.items.len());
        for w in rows.windows(2) {
            assert!(w[0].bottom <= w[1].top);
        }
        assert_eq!(m.hit_test(rect(240.0), 20.0, 20.0), Some(0));
        assert_eq!(m.hit_test(rect(240.0), 20.0, 699.0), None);
    }
}
