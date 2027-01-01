//! Arke 风格主区卡片（收藏夹 4 卡 + 驱动器 2 列卡）与容量条。
//!
//! 移植自 `SnakyWarrior/fluent-rust`（MIT OR Apache-2.0，选用 MIT 分支），
//! `Copyright (c) 2026 Lemxy`，来源：`plugins/rust-explorer/src/ui/drive_tiles.rs`
//! 的 `Tile` / `usage_bar` / `free_text` 纯几何与容量条算法；DOM/Win32/GDI
//! 代码未移植，绘制全部走 core-ui 的 `UiDrawCtx`。Arke 仅作布局参照，零代码/素材复制。

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

/// 自绘统一色板（全部不透明，来自 `themes.json` 的 `--app-*` 与生效强调色）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArkePalette {
    pub bg: UiColor,
    pub toolbar: UiColor,
    pub sidebar: UiColor,
    pub card: UiColor,
    pub card_border: UiColor,
    pub hover: UiColor,
    pub pressed: UiColor,
    pub selection: UiColor,
    pub accent: UiColor,
    pub drive_bar: UiColor,
    pub text: UiColor,
    pub text_secondary: UiColor,
    pub divider: UiColor,
    pub on_accent: UiColor,
}

/// 磁盘容量（字节），`free <= total`；`total = 0` 时视为未知。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriveCap {
    pub free_bytes: u64,
    pub total_bytes: u64,
}

impl DriveCap {
    /// 已用比例 `[0, 1]`；`total == 0` 或 `free > total` 时回落 0。
    pub fn used_ratio(&self) -> f32 {
        if self.total_bytes == 0 || self.free_bytes > self.total_bytes {
            return 0.0;
        }
        1.0 - self.free_bytes as f32 / self.total_bytes as f32
    }
}

/// 容量条文案：`"52 GB 可用，共 200 GB"`，整 GB 显示避免 `0 GB` 误读。
pub fn free_text(cap: DriveCap) -> String {
    let gb = |b: u64| (b as f64 / 1_073_741_824.0).round() as u64;
    format!("{} GB 可用，共 {} GB", gb(cap.free_bytes), gb(cap.total_bytes))
}

/// 收藏夹卡片文字盒：位于 32px 徽标（`card.top + 24..56`）正下方、与徽标同一水平中线。
/// 文字需配合 `coreui::draw_text_centered` 居中绘制，才会落在图标正下方。
pub fn fav_card_label_rect(card: UiRect) -> UiRect {
    UiRect { left: card.left, top: card.top + 64.0, right: card.right, bottom: card.top + 88.0 }
}

/// 卡片几何（G13 刻度：padding 12、gap 12、圆角 8）。
pub const CARD_PAD: f32 = 12.0;
pub const CARD_GAP: f32 = 12.0;
pub const CARD_RADIUS: f32 = 8.0;
pub const SECTION_GAP: f32 = 24.0;
pub const FAV_LABEL: &str = "收藏夹";
pub const DRIVE_LABEL: &str = "驱动器";

/// 收藏夹项（标签 + 图标字形 + 徽标色）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FavoriteCard {
    pub label: String,
    pub glyph: &'static str,
    pub badge: [u8; 3],
}

impl FavoriteCard {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self { label: "桌面".into(), glyph: "\u{E7C5}", badge: [0x23, 0xB9, 0xE6] },
            Self { label: "下载".into(), glyph: "\u{E896}", badge: [0x4C, 0xAF, 0x50] },
            Self { label: "文档".into(), glyph: "\u{E8A5}", badge: [0x5B, 0x9B, 0xE6] },
            Self { label: "图片".into(), glyph: "\u{E91B}", badge: [0xB3, 0x63, 0xD6] },
        ]
    }
}

/// 驱动器卡片。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveCard {
    pub label: String,
    pub cap: DriveCap,
}

impl DriveCard {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self { label: "Win10Pro X64 (C:)".into(), cap: DriveCap { free_bytes: 52 << 30, total_bytes: 200 << 30 } },
            Self { label: "软件 (D:)".into(), cap: DriveCap { free_bytes: 942 << 30, total_bytes: 1_740 << 30 } },
            Self { label: "娱乐 (E:)".into(), cap: DriveCap { free_bytes: 211 << 30, total_bytes: 863 << 30 } },
            Self { label: "文档 (F:)".into(), cap: DriveCap { free_bytes: 747 << 30, total_bytes: 920 << 30 } },
            Self { label: "备用 (G:)".into(), cap: DriveCap { free_bytes: 51 << 30, total_bytes: 79 << 30 } },
        ]
    }
}

/// 主区卡片模型（纯数据 + 命中测试 + 绘制）。
#[derive(Clone, Debug)]
pub struct HomeTilesModel {
    pub favorites: Vec<FavoriteCard>,
    pub drives: Vec<DriveCard>,
    pub hover: Option<usize>,
}

impl Default for HomeTilesModel {
    fn default() -> Self {
        Self { favorites: FavoriteCard::defaults(), drives: DriveCard::defaults(), hover: None }
    }
}

/// 两张卡片区在 `rect` 内的精确矩形（收藏夹在上，驱动器在下）。
pub fn card_layout(rect: UiRect) -> (Vec<UiRect>, Vec<UiRect>, f32, f32) {
    let w = (rect.width() - 2.0 * CARD_PAD).max(0.0);
    let fav_w = ((w - 3.0 * CARD_GAP) / 4.0).max(0.0);
    let drive_w = ((w - CARD_GAP) / 2.0).max(0.0);
    let header_h = 32.0;
    // 顶部不加纵向 padding：收藏夹标题紧贴地址栏分隔线（用户要求取消「主页↔收藏夹」空隙），
    // CARD_PAD 仅作左右水平内边距。
    let fav_y = rect.top + header_h;
    let fav_h = 112.0;
    let drive_y = fav_y + fav_h + SECTION_GAP + header_h;
    let drive_h = 88.0;
    let favs = (0..4)
        .map(|i| UiRect {
            left: rect.left + CARD_PAD + i as f32 * (fav_w + CARD_GAP),
            top: fav_y,
            right: rect.left + CARD_PAD + i as f32 * (fav_w + CARD_GAP) + fav_w,
            bottom: fav_y + fav_h,
        })
        .collect();
    let drives = (0..5)
        .map(|i| {
            let (col, row) = (i % 2, i / 2);
            let left = rect.left + CARD_PAD + col as f32 * (drive_w + CARD_GAP);
            let top = drive_y + row as f32 * (drive_h + CARD_GAP);
            UiRect { left, top, right: left + drive_w, bottom: top + drive_h }
        })
        .collect();
    (favs, drives, rect.top, drive_y - SECTION_GAP - header_h)
}

fn contains(r: UiRect, x: f32, y: f32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

impl HomeTilesModel {
    /// 命中：前 4 为收藏夹，其后为驱动器，None 为空白。
    pub fn hit_test(&self, rect: UiRect, x: f32, y: f32) -> Option<usize> {
        let (favs, drives, _, _) = card_layout(rect);
        if let Some(i) = favs.iter().position(|r| contains(*r, x, y)) {
            return Some(i);
        }
        drives.iter().position(|r| contains(*r, x, y)).map(|i| self.favorites.len() + i)
    }

    pub fn set_hover(&mut self, index: Option<usize>) {
        self.hover = index;
    }

    /// 绘制收藏夹 / 驱动器卡片；返回实际绘制的卡片数。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, pal: &ArkePalette) -> usize {
        core.draw_fill_rect(ctx, rect, pal.bg);
        let (favs, drives, fav_header_y, drive_header_y) = card_layout(rect);
        let header = UiRect {
            left: rect.left + CARD_PAD,
            top: fav_header_y,
            right: rect.right - CARD_PAD,
            bottom: fav_header_y + 32.0,
        };
        core.draw_text(ctx, FAV_LABEL, header, pal.text, 16.0);
        let header = UiRect {
            left: rect.left + CARD_PAD,
            top: drive_header_y,
            right: rect.right - CARD_PAD,
            bottom: drive_header_y + 32.0,
        };
        core.draw_text(ctx, DRIVE_LABEL, header, pal.text, 16.0);

        let mut drawn = 0;
        for (i, (card, r)) in self.favorites.iter().zip(favs.iter()).enumerate() {
            let fill = if self.hover == Some(i) { pal.hover } else { pal.card };
            core.draw_fill_rounded_rgba(ctx, *r, CARD_RADIUS, fill.r, fill.g, fill.b, fill.a);
            core.draw_rounded_rect(ctx, *r, CARD_RADIUS, pal.card_border, 1.0);
            let badge = UiRect {
                left: r.left + (r.width() - 32.0) / 2.0,
                top: r.top + 24.0,
                right: r.left + (r.width() + 32.0) / 2.0,
                bottom: r.top + 56.0,
            };
            let [br, bg, bb] = card.badge;
            core.draw_fill_rounded_rgba(
                ctx,
                badge,
                6.0,
                f32::from(br) / 255.0,
                f32::from(bg) / 255.0,
                f32::from(bb) / 255.0,
                1.0,
            );
            let glyph_rect = UiRect { left: badge.left, top: badge.top, right: badge.right, bottom: badge.bottom + 2.0 };
            crate::coreui::draw_glyph(core, ctx, card.glyph, glyph_rect, UiColor::rgb(1.0, 1.0, 1.0), 20.0);
            let label = fav_card_label_rect(*r);
            crate::coreui::draw_text_centered(core, ctx, &card.label, label, pal.text, 13.0);
            drawn += 1;
        }
        for (i, (card, r)) in self.drives.iter().zip(drives.iter()).enumerate() {
            let idx = self.favorites.len() + i;
            let fill = if self.hover == Some(idx) { pal.hover } else { pal.card };
            core.draw_fill_rounded_rgba(ctx, *r, CARD_RADIUS, fill.r, fill.g, fill.b, fill.a);
            core.draw_rect(ctx, *r, pal.card_border, 1.0);
            let icon = UiRect { left: r.left + 16.0, top: r.top + 24.0, right: r.left + 48.0, bottom: r.top + 56.0 };
            core.draw_fill_rounded_rgba(ctx, icon, 6.0, 0.42, 0.50, 0.60, 1.0);
            crate::coreui::draw_glyph(core, ctx, "\u{EDA2}", icon, UiColor::rgb(1.0, 1.0, 1.0), 18.0);
            let text_left = r.left + 56.0;
            let title = UiRect { left: text_left, top: r.top + 12.0, right: r.right - 12.0, bottom: r.top + 32.0 };
            core.draw_text(ctx, &card.label, title, pal.text, 14.0);
            let bar = UiRect { left: text_left, top: r.top + 36.0, right: r.right - 12.0, bottom: r.top + 44.0 };
            usage_bar(core, ctx, bar, pal, card.cap);
            let note = UiRect { left: text_left, top: r.top + 48.0, right: r.right - 12.0, bottom: r.bottom - 8.0 };
            core.draw_text(ctx, &free_text(card.cap), note, pal.text_secondary, 12.0);
            drawn += 1;
        }
        drawn
    }
}

/// 8px 圆角容量条：底色 + 已用比例，>90% 切告警色（fluent-rust `drive_tiles::usage_bar` 算法）。
pub fn usage_bar(core: &CoreUi, ctx: UiDrawCtx, bar: UiRect, pal: &ArkePalette, cap: DriveCap) {
    core.draw_fill_rounded_rgba(ctx, bar, 4.0, pal.divider.r, pal.divider.g, pal.divider.b, 1.0);
    let ratio = cap.used_ratio();
    let w = bar.width() * ratio;
    if w <= 0.0 {
        return;
    }
    let color = if ratio > 0.9 {
        UiColor::rgb(0.85, 0.25, 0.25)
    } else {
        pal.drive_bar
    };
    let fill = UiRect { left: bar.left, top: bar.top, right: bar.left + w, bottom: bar.bottom };
    core.draw_fill_rounded_rgba(ctx, fill, 4.0, color.r, color.g, color.b, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn used_ratio_clamps_invalid_capacity() {
        assert_eq!(DriveCap { free_bytes: 50, total_bytes: 200 }.used_ratio(), 0.75);
        assert_eq!(DriveCap { free_bytes: 0, total_bytes: 0 }.used_ratio(), 0.0);
        assert_eq!(DriveCap { free_bytes: 300, total_bytes: 200 }.used_ratio(), 0.0);
    }

    #[test]
    fn free_text_uses_whole_gigabytes() {
        assert_eq!(free_text(DriveCap { free_bytes: 52 << 30, total_bytes: 200 << 30 }), "52 GB 可用，共 200 GB");
        assert_eq!(free_text(DriveCap { free_bytes: 0, total_bytes: 200 << 30 }), "0 GB 可用，共 200 GB");
    }

    #[test]
    fn fav_header_has_no_top_gap() {
        let rect = UiRect { left: 0.0, top: 0.0, right: 1200.0, bottom: 700.0 };
        let (favs, _, fav_header_y, _) = card_layout(rect);
        // 收藏夹标题盒顶格 list_host 顶部（无 12px 顶部留白），卡片紧随其后
        assert_eq!(fav_header_y, rect.top);
        assert!((favs[0].top - (fav_header_y + 32.0)).abs() < 0.01);
    }

    #[test]
    fn card_layout_returns_four_favorites_and_five_drives_without_overlap() {
        let rect = UiRect { left: 0.0, top: 0.0, right: 1200.0, bottom: 700.0 };
        let (favs, drives, _, _) = card_layout(rect);
        assert_eq!(favs.len(), 4);
        assert_eq!(drives.len(), 5);
        for w in favs.windows(2) {
            assert!(w[0].right <= w[1].left);
        }
        assert!(favs[3].bottom < drives[0].top);
        assert!(drives[0].right <= drives[1].left);
        assert!(drives[1].bottom <= drives[2].top);
    }

    #[test]
    fn fav_card_label_is_centered_below_badge() {
        let rect = UiRect { left: 0.0, top: 0.0, right: 1200.0, bottom: 700.0 };
        let (favs, _, _, _) = card_layout(rect);
        for card in &favs {
            let badge = UiRect {
                left: card.left + (card.width() - 32.0) / 2.0,
                top: card.top + 24.0,
                right: card.left + (card.width() + 32.0) / 2.0,
                bottom: card.top + 56.0,
            };
            let label = fav_card_label_rect(*card);
            // 文字盒水平中线与徽标中线重合（居中绘制后文字落在图标正下方）
            assert!(((label.left + label.right) / 2.0 - (badge.left + badge.right) / 2.0).abs() < 0.01);
            assert!(label.top >= badge.bottom, "文字盒应在徽标下方");
            assert!(label.bottom <= card.bottom, "文字盒不越出卡片");
        }
    }

    #[test]
    fn hit_test_matches_visible_cards() {
        let model = HomeTilesModel::default();
        let rect = UiRect { left: 0.0, top: 0.0, right: 1000.0, bottom: 700.0 };
        let (favs, drives, _, _) = card_layout(rect);
        let f = favs[2];
        assert_eq!(model.hit_test(rect, (f.left + f.right) / 2.0, (f.top + f.bottom) / 2.0), Some(2));
        let d = drives[4];
        assert_eq!(
            model.hit_test(rect, (d.left + d.right) / 2.0, (d.top + d.bottom) / 2.0),
            Some(model.favorites.len() + 4)
        );
        assert_eq!(model.hit_test(rect, 999.0, 1.0), None);
    }
}
