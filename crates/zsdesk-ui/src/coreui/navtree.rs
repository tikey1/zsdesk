//! M1-3：Rust 自绘导航树（已知文件夹 + 快速访问 + 展开收起）。
//!
//! 宿主固定为 `<custom id="nav_host">`（裁定见 `spec/ffi-core-ui.md` §4.3.4），
//! 不用 `<div>`（自绘回调会被静默忽略）。

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};
use zsdesk_coreui::safe::CoreUi;

use crate::coreui::filelist::ListPalette;

/// 导航树节点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavNode {
    pub id: String,
    pub label: String,
    pub depth: u8,
    pub children: Vec<NavNode>,
    pub expanded: bool,
    pub is_known_folder: bool,
}

impl NavNode {
    pub fn leaf(id: &str, label: &str, depth: u8) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            depth,
            children: Vec::new(),
            expanded: false,
            is_known_folder: false,
        }
    }

    pub fn folder(id: &str, label: &str, depth: u8, children: Vec<NavNode>) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            depth,
            children,
            expanded: false,
            is_known_folder: true,
        }
    }

    /// 已知文件夹 + 快速访问初始树（V1.8 展开「此电脑 / 回收站 / 快速访问 / 网络」）。
    pub fn initial_tree() -> Vec<NavNode> {
        vec![
            NavNode::folder(
                "quick_access",
                "快速访问",
                0,
                vec![
                    NavNode::leaf("quick_desktop", "桌面", 1),
                    NavNode::leaf("quick_downloads", "下载", 1),
                    NavNode::leaf("quick_documents", "文档", 1),
                ],
            ),
            NavNode::folder(
                "this_pc",
                "此电脑",
                0,
                vec![
                    NavNode::leaf("drive_c", "本地磁盘 (C:)", 1),
                    NavNode::leaf("drive_d", "本地磁盘 (D:)", 1),
                ],
            ),
            NavNode::leaf("recycle_bin", "回收站", 0),
            NavNode::leaf("network", "网络", 0),
        ]
    }
}

/// 自绘导航树模型。
#[derive(Debug, Clone)]
pub struct NavTreeModel {
    pub roots: Vec<NavNode>,
    pub row_height: f32,
    pub selected: Option<String>,
}

impl Default for NavTreeModel {
    fn default() -> Self {
        Self {
            roots: NavNode::initial_tree(),
            row_height: 26.0,
            selected: None,
        }
    }
}

impl NavTreeModel {
    /// 当前展开后可见的行（深度优先）。
    pub fn visible_nodes(&self) -> Vec<&NavNode> {
        let mut out = Vec::new();
        for root in &self.roots {
            collect_visible(root, &mut out);
        }
        out
    }

    /// 切换节点展开状态，返回是否命中。
    pub fn toggle_expand(&mut self, id: &str) -> bool {
        for root in &mut self.roots {
            if toggle_in(root, id) {
                return true;
            }
        }
        false
    }

    pub fn hit_test(&self, y: f32) -> Option<&NavNode> {
        if y < 0.0 || self.row_height <= 0.0 {
            return None;
        }
        let idx = (y / self.row_height).floor() as usize;
        self.visible_nodes().into_iter().nth(idx)
    }

    pub fn select(&mut self, id: Option<String>) {
        self.selected = id;
    }

    /// 绘制可见节点；返回绘制行数（供 V1.3 口径核对）。
    pub fn draw(&self, core: &CoreUi, ctx: UiDrawCtx, rect: UiRect, palette: &ListPalette) -> usize {
        core.draw_fill_rect(ctx, rect, palette.bg);
        core.draw_push_clip(ctx, rect);
        let nodes = self.visible_nodes();
        let mut drawn = 0usize;
        for (idx, node) in nodes.iter().enumerate() {
            let y = rect.top + idx as f32 * self.row_height;
            let row = UiRect {
                left: rect.left,
                top: y,
                right: rect.right,
                bottom: y + self.row_height,
            };
            if self.selected.as_deref() == Some(node.id.as_str()) {
                core.draw_fill_rect(ctx, row, palette.selection_bg);
            }
            let indent = 8.0 + f32::from(node.depth) * 16.0;
            let chevron = if !node.children.is_empty() {
                if node.expanded { "▾ " } else { "▸ " }
            } else {
                "  "
            };
            let text = format!("{chevron}{}", node.label);
            let text_rect = UiRect {
                left: rect.left + indent,
                top: y,
                right: rect.right,
                bottom: y + self.row_height,
            };
            let color = if node.is_known_folder { palette.text } else { palette.text_secondary };
            core.draw_text(ctx, &text, text_rect, color, 13.0);
            drawn += 1;
        }
        core.draw_pop_clip(ctx);
        drawn
    }
}

fn collect_visible<'a>(node: &'a NavNode, out: &mut Vec<&'a NavNode>) {
    out.push(node);
    if node.expanded {
        for child in &node.children {
            collect_visible(child, out);
        }
    }
}

fn toggle_in(node: &mut NavNode, id: &str) -> bool {
    if node.id == id {
        if !node.children.is_empty() {
            node.expanded = !node.expanded;
        }
        return true;
    }
    for child in &mut node.children {
        if toggle_in(child, id) {
            return true;
        }
    }
    false
}

/// 从 `themes.json` 的 token 表构造导航树配色。
pub fn palette_from_vars(vars: &zsdesk_coreui::theme::RootVars) -> ListPalette {
    let mut get = |key: &str, fallback: UiColor| -> UiColor {
        vars.iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| ListPalette::from_hex(v))
            .unwrap_or(fallback)
    };
    ListPalette {
        bg: get("--app-sidebar-bg", UiColor::rgb(0.96, 0.96, 0.96)),
        text: get("--app-text", UiColor::rgb(0.1, 0.1, 0.1)),
        text_secondary: get("--app-text-secondary", UiColor::rgb(0.38, 0.38, 0.38)),
        selection_bg: get("--app-selection-bg", UiColor::rgb(0.86, 0.94, 0.98)),
        hover: get("--app-hover", UiColor::rgb(0.93, 0.93, 0.93)),
        divider: get("--app-divider", UiColor::rgb(0.88, 0.88, 0.88)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_tree_has_four_roots_and_expands() {
        let mut model = NavTreeModel::default();
        assert_eq!(model.visible_nodes().len(), 4);
        assert!(model.toggle_expand("this_pc"));
        assert_eq!(model.visible_nodes().len(), 6);
        assert_eq!(model.hit_test(52.0).map(|n| n.id.as_str()), Some("drive_c"));
        assert!(model.toggle_expand("this_pc"));
        assert_eq!(model.visible_nodes().len(), 4);
    }

    #[test]
    fn quick_access_and_known_folders_present() {
        let model = NavTreeModel::default();
        let ids: Vec<_> = model.visible_nodes().into_iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, vec!["quick_access", "this_pc", "recycle_bin", "network"]);
    }
}
