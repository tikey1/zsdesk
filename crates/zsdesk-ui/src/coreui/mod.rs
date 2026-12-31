//! M1：core-ui 页面装配与自绘文件浏览（新增通道，不替换既有 Win32/ZSUI 路径）。
//!
//! | 模块 | M1 条目 |
//! |---|---|
//! | [`accent`] | M1-9 品牌色来源与 `:root` 注入四条自检 |
//! | [`theme`] | T04 观感纯函数（`mix` / `on_accent` / `button_colors` / 固定色阶） |
//! | [`page`] | M1-1 / M1-4 / M1-10 32 句柄表、状态投影与页面重建 |
//! | [`filelist`] | M1-2 自绘文件列表（虚拟滚动 / 选择 / 排序 / 绘制） |
//! | [`navtree`] | M1-3 自绘导航树（`<custom id="nav_host">`） |
//! | [`shell_bridge`] | M1-5 / M1-6 / M1-7 既有 Shell 枚举结果投影 |
//! | [`host`] | M1-8 `--core-ui` 窗口宿主入口 |

pub mod accent;
pub mod filelist;
pub mod host;
pub mod navtree;
pub mod page;
pub mod shell_bridge;
pub mod theme;
