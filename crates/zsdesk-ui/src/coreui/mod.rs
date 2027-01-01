//! M1：core-ui 页面装配与自绘文件浏览（新增通道，不替换既有 Win32/ZSUI 路径）。
//!
//! | 模块 | M1 条目 |
//! |---|---|
//! | [`accent`] | M1-9 品牌色来源与 `:root` 注入四条自检 |
//! | [`theme`] | T04 观感纯函数（`mix` / `on_accent` / `button_colors` / 固定色阶） |
//! | [`page`] | M1-1 / M1-4 / M1-10 29 句柄表、状态投影与页面重建 |
//! | [`filelist`] | M1-2 自绘文件列表（虚拟滚动 / 选择 / 排序 / 绘制） |
//! | [`navtree`] | M1-3 自绘导航树（`<custom id="nav_host">`） |
//! | [`shell_bridge`] | M1-5 / M1-6 / M1-7 既有 Shell 枚举结果投影 |
//! | [`host`] | M1-8 `--core-ui` 窗口宿主入口 |
//! | [`topbar`] | v3 48px 置顶栏 / 页签溢出几何（移植自 fluent-rust，MIT） |
//! | [`sidebar`] | v3 Arke 侧栏模型 / 宽度夹取 / 平滑插值（MIT 移植） |
//! | [`splitter`] | v3 6px 可拖拽分隔条状态机（MIT 移植） |
//! | [`tiles`] | v3 收藏夹与驱动器卡片 / 容量条（MIT 移植） |

pub mod accent;
pub mod filelist;
pub mod host;
pub mod navtree;
pub mod page;
pub mod shell_bridge;
pub mod sidebar;
pub mod splitter;
pub mod theme;
pub mod tiles;
pub mod topbar;

use zsdesk_coreui::api::{UiColor, UiDrawCtx, UiRect};

/// 绘制 Fluent 图标 PUA 字形（U+E700 区段）。
///
/// 这些字形没有系统字体 fallback：默认字体（如 Microsoft YaHei UI）不含它们，
/// `draw_text` 会渲染成方框。必须用系统内置图标字体
/// （`icon_font_family()` 探测 Segoe Fluent Icons / Segoe MDL2 Assets）显式指定。
/// 探测结果有进程级缓存，无图标字体的机器回退 `draw_text`（方框但不崩溃）。
pub(crate) fn draw_glyph(
    core: &zsdesk_coreui::safe::CoreUi,
    ctx: UiDrawCtx,
    glyph: &str,
    rect: UiRect,
    color: UiColor,
    font_size: f32,
) {
    match zsdesk_coreui::safe::icon_font_family() {
        // 水平居中：图标字形必须画在盒子中心（默认 leading 会靠左偏）。
        Some(family) => core.draw_text_family(
            ctx,
            glyph,
            rect,
            color,
            font_size,
            zsdesk_coreui::api::TEXT_ALIGN_CENTER,
            family,
        ),
        None => core.draw_text(ctx, glyph, rect, color, font_size),
    }
}

/// 绘制水平居中的普通文本（走默认字体链，`family` 空串 = 系统默认字体）。
///
/// `core.draw_text`（`ui_draw_text`）的水平对齐固定为 leading（左对齐），
/// 图标居中放在盒子里时文字会贴盒子左边，视觉上跑到图标左下方而不是正下方。
/// 这里经 `ui_draw_text_family`（fork 补丁新增）显式传 `TEXT_ALIGN_CENTER`，
/// 让文字以盒子水平中线居中 —— 与上方图标的中心对齐。
pub(crate) fn draw_text_centered(
    core: &zsdesk_coreui::safe::CoreUi,
    ctx: UiDrawCtx,
    text: &str,
    rect: UiRect,
    color: UiColor,
    font_size: f32,
) {
    core.draw_text_family(
        ctx,
        text,
        rect,
        color,
        font_size,
        zsdesk_coreui::api::TEXT_ALIGN_CENTER,
        "",
    );
}