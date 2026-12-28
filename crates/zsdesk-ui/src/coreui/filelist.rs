//! M1-2：Rust 自绘文件列表（虚拟滚动、命中测试、选择模型、排序、绘制）。
//!
//! 数据模型与绘制分离：模型可在无 core-ui 的环境下单元测试；绘制由上层
//! `ui_custom_on_draw` 回调转调 [`FileListModel::draw`]，从而让
//! `zsdesk-ui` 保持 `#![forbid(unsafe_code)]`。
//!
//! U05 边界：`UiCustomDrawCallback` 签名来自 `api.rs`（头文件），
//! 绘制子集与回调线程仍须按 `docs/05-COREUI-ABI-NOTES.md` §2 做真机探针。

use std::collections::{BTreeMap, BTreeSet};

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

/// 一行文件数据（由 M1-5/M1-6 的 Shell 桥接填充）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub name: String,
    pub size: u64,
    pub kind: String,
    pub modified: String,
    pub is_dir: bool,
    /// 可选图标句柄（M1-5 图标 LRU 缓存产出），尚未加载时为 None。
    pub icon: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortColumn {
    Name,
    Size,
    Kind,
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortOrder {
    Asc,
    Desc,
}

/// M1-7：单个文件夹的视图记忆（排序、行高、滚动位置）。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FolderView {
    pub sort: Option<(SortColumn, SortOrder)>,
    pub row_height: f32,
    pub scroll_y: f32,
}

/// M1-7：按文件夹路径保存的视图记忆表。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ViewMemory {
    pub folders: BTreeMap<String, FolderView>,
}

impl ViewMemory {
    pub fn load(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, json)
    }
}

/// 列表绘制配色（来自 `themes.json` 的 `--app-*` token）。
#[derive(Debug, Clone, Copy)]
pub struct ListPalette {
    pub bg: UiColor,
    pub text: UiColor,
    pub text_secondary: UiColor,
    pub selection_bg: UiColor,
    pub hover: UiColor,
    pub divider: UiColor,
}

impl ListPalette {
    /// `#RRGGBB` → `UiColor`（alpha 1.0）。非法 hex 回退透明黑，不 panic。
    pub fn from_hex(hex: &str) -> UiColor {
        let raw = hex.strip_prefix('#').unwrap_or(hex);
        if raw.len() != 6 || !raw.is_ascii() {
            return UiColor::TRANSPARENT;
        }
        let Ok(r) = u8::from_str_radix(&raw[0..2], 16) else { return UiColor::TRANSPARENT };
        let Ok(g) = u8::from_str_radix(&raw[2..4], 16) else { return UiColor::TRANSPARENT };
        let Ok(b) = u8::from_str_radix(&raw[4..6], 16) else { return UiColor::TRANSPARENT };
        UiColor::rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }
}

/// 自绘文件列表模型。
#[derive(Debug, Clone)]
pub struct FileListModel {
    pub rows: Vec<FileRow>,
    pub row_height: f32,
    pub scroll_y: f32,
    pub selected: BTreeSet<usize>,
    pub anchor: Option<usize>,
    pub sort: Option<(SortColumn, SortOrder)>,
    pub marquee: Option<(f32, f32, f32, f32)>,
}

impl Default for FileListModel {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            row_height: 24.0,
            scroll_y: 0.0,
            selected: BTreeSet::new(),
            anchor: None,
            sort: None,
            marquee: None,
        }
    }
}

impl FileListModel {
    pub fn set_rows(&mut self, rows: Vec<FileRow>) {
        self.rows = rows;
        self.scroll_y = 0.0;
        self.selected.clear();
        self.anchor = None;
        if let Some((column, order)) = self.sort {
            self.sort_by(column, order);
        }
    }

    pub fn capture_view(&self) -> FolderView {
        FolderView {
            sort: self.sort,
            row_height: self.row_height,
            scroll_y: self.scroll_y,
        }
    }

    pub fn apply_view(&mut self, view: &FolderView) {
        if view.row_height > 0.0 {
            self.row_height = view.row_height;
        }
        self.scroll_y = view.scroll_y.max(0.0);
        if let Some((column, order)) = view.sort {
            self.sort_by(column, order);
        }
    }

    /// V1.3：只画可见行 + 最多 4 行缓冲区。
    pub fn visible_range(&self, viewport_h: f32) -> (usize, usize) {
        if self.row_height <= 0.0 || self.rows.is_empty() || viewport_h <= 0.0 {
            return (0, 0);
        }
        let first = (self.scroll_y / self.row_height).floor().max(0.0) as usize;
        let visible = (viewport_h / self.row_height).ceil().max(1.0) as usize;
        let count = (visible + 4).min(self.rows.len().saturating_sub(first));
        (first, first + count)
    }

    /// 把内容坐标系 y 映射到行索引。
    pub fn hit_test(&self, y: f32) -> Option<usize> {
        if self.row_height <= 0.0 || y < 0.0 {
            return None;
        }
        let idx = (y / self.row_height).floor() as usize;
        (idx < self.rows.len()).then_some(idx)
    }

    pub fn select_single(&mut self, idx: usize) {
        self.selected.clear();
        if idx < self.rows.len() {
            self.selected.insert(idx);
            self.anchor = Some(idx);
        }
    }

    pub fn select_range(&mut self, idx: usize, extend: bool) {
        if idx >= self.rows.len() {
            return;
        }
        if !extend {
            self.select_single(idx);
            return;
        }
        let anchor = self.anchor.unwrap_or(idx);
        let (lo, hi) = if idx < anchor { (idx, anchor) } else { (anchor, idx) };
        self.selected = (lo..=hi).collect();
    }

    /// Ctrl+单击：切换单行选中状态（V1.4 反向选择的基础）。
    pub fn toggle(&mut self, idx: usize) {
        if idx >= self.rows.len() {
            return;
        }
        if !self.selected.insert(idx) {
            self.selected.remove(&idx);
        }
        self.anchor = Some(idx);
    }

    pub fn select_all(&mut self) {
        self.selected = (0..self.rows.len()).collect();
    }

    pub fn invert_selection(&mut self) {
        self.selected = (0..self.rows.len())
            .filter(|i| !self.selected.contains(i))
            .collect();
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    pub fn start_marquee(&mut self, x: f32, y: f32) {
        self.marquee = Some((x, y, x, y));
    }

    pub fn update_marquee(&mut self, x: f32, y: f32) {
        if let Some(m) = self.marquee.as_mut() {
            m.2 = x;
            m.3 = y;
        }
    }

    /// 结束框选：落在矩形内的行加入选中集。
    pub fn end_marquee(&mut self) {
        let Some((x1, y1, x2, y2)) = self.marquee.take() else { return };
        let (top, bottom) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
        let (_left, _right) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };
        let first = (top / self.row_height).floor().max(0.0) as usize;
        let last = (bottom / self.row_height).ceil().max(0.0) as usize;
        for idx in first..last.min(self.rows.len()) {
            self.selected.insert(idx);
        }
    }

    pub fn scroll_by(&mut self, delta: f32, viewport_h: f32) {
        let max_scroll = ((self.rows.len() as f32 * self.row_height) - viewport_h).max(0.0);
        self.scroll_y = (self.scroll_y - delta).clamp(0.0, max_scroll);
    }

    /// 稳定排序；目录优先，再按所选列升/降序。
    pub fn sort_by(&mut self, column: SortColumn, order: SortOrder) {
        self.sort = Some((column, order));
        let desc = order == SortOrder::Desc;
        self.rows.sort_by(|a, b| {
            let dir = if a.is_dir == b.is_dir {
                match column {
                    SortColumn::Name => a.name.cmp(&b.name),
                    SortColumn::Size => a.size.cmp(&b.size),
                    SortColumn::Kind => a.kind.cmp(&b.kind),
                    SortColumn::Modified => a.modified.cmp(&b.modified),
                }
            } else {
                b.is_dir.cmp(&a.is_dir)
            };
            if desc { dir.reverse() } else { dir }
        });
    }

    pub fn selected_total_size(&self) -> u64 {
        self.selected
            .iter()
            .filter_map(|i| self.rows.get(*i))
            .map(|r| r.size)
            .sum()
    }

    /// 绘制当前可见行；返回实际绘制行数（供 V1.3 计数断言）。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, palette: &ListPalette) -> usize {
        core.draw_fill_rect(ctx, rect, palette.bg);
        core.draw_push_clip(ctx, rect);
        let (first, last) = self.visible_range(rect.height());
        let name_w = (rect.width() * 0.46).max(80.0);
        let size_w = (rect.width() * 0.14).max(60.0);
        let kind_w = (rect.width() * 0.16).max(60.0);
        let left = rect.left;
        let mut drawn = 0usize;
        for idx in first..last {
            let row = &self.rows[idx];
            let y = rect.top + (idx as f32 * self.row_height) - self.scroll_y;
            let row_rect = UiRect { left, top: y, right: rect.right, bottom: y + self.row_height };
            if self.selected.contains(&idx) {
                core.draw_fill_rect(ctx, row_rect, palette.selection_bg);
            } else if idx % 2 == 1 {
                core.draw_fill_rect(ctx, row_rect, palette.hover);
            }
            let name_rect = UiRect { left: left + 8.0, top: y, right: left + name_w, bottom: y + self.row_height };
            core.draw_text(ctx, &row.name, name_rect, palette.text, 13.0);
            let size = format_size(row.size, row.is_dir);
            let size_rect = UiRect {
                left: left + name_w,
                top: y,
                right: left + name_w + size_w,
                bottom: y + self.row_height,
            };
            core.draw_text(ctx, &size, size_rect, palette.text_secondary, 12.0);
            let kind_rect = UiRect {
                left: left + name_w + size_w,
                top: y,
                right: left + name_w + size_w + kind_w,
                bottom: y + self.row_height,
            };
            core.draw_text(ctx, &row.kind, kind_rect, palette.text_secondary, 12.0);
            let mod_rect = UiRect {
                left: left + name_w + size_w + kind_w,
                top: y,
                right: rect.right,
                bottom: y + self.row_height,
            };
            core.draw_text(ctx, &row.modified, mod_rect, palette.text_secondary, 12.0);
            core.draw_line(
                ctx,
                row_rect.left,
                row_rect.bottom - 1.0,
                row_rect.right,
                row_rect.bottom - 1.0,
                palette.divider,
                1.0,
            );
            drawn += 1;
        }
        core.draw_pop_clip(ctx);
        drawn
    }
}

/// 目录显示「<DIR>」，文件按 KB/MB/GB 简写。
pub fn format_size(size: u64, is_dir: bool) -> String {
    if is_dir {
        return "<DIR>".to_string();
    }
    const K: f64 = 1024.0;
    let v = size as f64;
    if v < K {
        format!("{size} B")
    } else if v < K * K {
        format!("{:.1} KB", v / K)
    } else if v < K * K * K {
        format!("{:.1} MB", v / (K * K))
    } else {
        format!("{:.1} GB", v / (K * K * K))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(n: usize) -> Vec<FileRow> {
        (0..n)
            .map(|i| FileRow {
                name: format!("f{i:03}.txt"),
                size: i as u64 * 1024,
                kind: "文本文档".into(),
                modified: "2026-12-28".into(),
                is_dir: false,
                icon: None,
            })
            .collect()
    }

    #[test]
    fn virtual_scroll_caps_draw_rows() {
        let mut m = FileListModel::default();
        m.set_rows(sample(10_000));
        let (a, b) = m.visible_range(240.0); // 10 可见行 + 4 = 14
        assert_eq!(b - a, 14);
        m.scroll_by(-2400.0, 240.0);
        let (a, b) = m.visible_range(240.0);
        assert_eq!(a, 100);
        assert_eq!(b - a, 14);
    }

    #[test]
    fn hit_test_and_selection_semantics() {
        let mut m = FileListModel::default();
        m.set_rows(sample(10));
        assert_eq!(m.hit_test(0.0), Some(0));
        assert_eq!(m.hit_test(24.1), Some(1));
        assert_eq!(m.hit_test(240.0), None);
        m.select_range(4, false);
        m.select_range(7, true);
        assert_eq!(m.selected.len(), 4);
        m.toggle(7);
        assert!(!m.selected.contains(&7));
        m.select_all();
        assert_eq!(m.selected.len(), 10);
        m.invert_selection();
        assert!(m.selected.is_empty());
    }

    #[test]
    fn marquee_and_sort_are_stable() {
        let mut m = FileListModel::default();
        m.set_rows(sample(8));
        m.start_marquee(0.0, 0.0);
        m.update_marquee(100.0, 50.0);
        m.end_marquee();
        assert_eq!(m.selected.len(), 3); // y ∈ [0,50) → 行 0,1,2
        m.sort_by(SortColumn::Size, SortOrder::Desc);
        assert_eq!(m.rows[0].size, 7 * 1024);
    }

    #[test]
    fn view_memory_roundtrip() {
        let mut m = FileListModel::default();
        m.set_rows(sample(20));
        m.sort_by(SortColumn::Size, SortOrder::Desc);
        m.scroll_by(-100.0, 240.0);
        let mut memory = ViewMemory::default();
        memory.folders.insert("C:\\".into(), m.capture_view());
        let json = serde_json::to_string(&memory).unwrap();
        let loaded: ViewMemory = serde_json::from_str(&json).unwrap();
        let mut m2 = FileListModel::default();
        m2.set_rows(sample(20));
        m2.apply_view(&loaded.folders["C:\\"]);
        assert_eq!(m2.sort, Some((SortColumn::Size, SortOrder::Desc)));
        assert!((m2.scroll_y - m.scroll_y).abs() < 1e-5);
    }

    #[test]
    fn palette_hex_and_size_format() {
        let c = ListPalette::from_hex("#2563EB");
        assert!((c.r - 0x25 as f32 / 255.0).abs() < 1e-5);
        assert_eq!(format_size(0, true), "<DIR>");
        assert_eq!(format_size(512, false), "512 B");
        assert_eq!(format_size(1536, false), "1.5 KB");
    }
}
