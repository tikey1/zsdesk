//! core-ui C API 的 safe 包装层（M1 装配入口）。
//!
//! `zsdesk-ui` 声明了 `#![forbid(unsafe_code)]`，因此页面装载、句柄查找、
//! 主题切换与自绘回调注册都必须由本模块封送：所有 `unsafe` 调用集中在这里，
//! 上层只看到 Rust 类型与 `Result`。
//!
//! ## 编码约定（沿用 `api.rs`）
//!
//! - `*_utf8` 参数传 NUL 结尾 UTF-8 字节（页面源码、JSON、id、主题 hex）；
//! - `*_utf16` 参数由 [`crate::to_utf16`] 构造（窗口标题、界面文本、绘制文本）。
//!
//! ## U 项边界
//!
//! 本层只保证「按头文件声明的 ABI 调用」，不宣称 U01~U12 的运行时语义已真机核实；
//! 回调签名与绘制子集仍须按 `docs/05-COREUI-ABI-NOTES.md` §2 做真机最小探针。

use core::ffi::c_void;

use crate::api::{
    UiColor, UiCustomDrawCallback, UiCustomMouseCallback, UiCustomWheelCallback, UiDrawCtx, UiPage,
    UiRect, UiThemeMode, UiWidget, UiWindow, UiWindowCloseCallback, UiWindowKeyCallback,
    UiWindowMouseButtonCallback, UiWindowResizeCallback,
};
pub use crate::loader::CoreUi;

/// 页面句柄（非 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page(UiPage);

impl Page {
    pub fn raw(self) -> UiPage {
        self.0
    }
}

/// 窗口句柄（非 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window(UiWindow);

impl Window {
    pub fn raw(self) -> UiWindow {
        self.0
    }
}

/// 回调状态句柄；`Drop` 时释放 trampoline 持有的用户数据。
pub struct CallbackHandle {
    ptr: *mut c_void,
    drop_fn: fn(*mut c_void),
}

// 回调状态只在 UI 线程上触发；句柄所有权可以跨线程移交以便统一回收。
unsafe impl Send for CallbackHandle {}

impl std::fmt::Debug for CallbackHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CallbackHandle").field("ptr", &self.ptr).finish()
    }
}

impl Drop for CallbackHandle {
    fn drop(&mut self) {
        (self.drop_fn)(self.ptr);
    }
}

/// 给 UTF-8 字符串补结尾 NUL；内嵌 NUL 视为非法输入。
fn c_utf8(value: &str) -> Result<Vec<u8>, String> {
    if value.as_bytes().contains(&0) {
        return Err("UTF-8 字符串含内嵌 NUL".to_string());
    }
    let mut bytes = Vec::with_capacity(value.len() + 1);
    bytes.extend_from_slice(value.as_bytes());
    bytes.push(0);
    Ok(bytes)
}

impl CoreUi {
    /// 初始化 core-ui 主题模式。0 表示成功（与 `ui_init` 返回值一致）。
    pub fn init_theme(&self, mode: UiThemeMode) -> bool {
        unsafe { (self.api.init_with_theme)(mode) == 0 }
    }

    /// 设置库主题模式。**必须先于** `set_accent_hex`（`themes.json` revision.accent_source.order）。
    pub fn set_theme_mode(&self, mode: UiThemeMode) {
        unsafe { (self.api.theme_set_mode)(mode) }
    }

    /// 设置强调色 hex（`#RRGGBB`），写入库 token `--accent`。
    pub fn set_accent_hex(&self, hex: &str) -> Result<(), String> {
        let bytes = c_utf8(hex)?;
        let code = unsafe { (self.api.theme_set_accent_hex)(bytes.as_ptr()) };
        if code == 0 {
            Ok(())
        } else {
            Err(format!("ui_theme_set_accent_hex({hex}) 返回 {code}"))
        }
    }

    /// 注册 `.uix` 资源目录（UTF-8 路径）。
    pub fn register_asset_dir(&self, dir: &str) -> Result<(), String> {
        let bytes = c_utf8(dir)?;
        unsafe { (self.api.asset_register_dir)(bytes.as_ptr()) }
        Ok(())
    }

    /// 加载页面源码（`ui_page_load_string`），必须在注入 `:root` 之后调用。
    pub fn load_page(&self, source: &str) -> Result<Page, String> {
        let bytes = c_utf8(source)?;
        let page = unsafe { (self.api.page_load_string)(bytes.as_ptr()) };
        if page == 0 {
            return Err("ui_page_load_string 返回空页（0）".to_string());
        }
        let page = Page(page);
        if let Some(err) = self.page_last_error(page) {
            return Err(format!("core-ui 页面加载失败：{err}"));
        }
        Ok(page)
    }

    /// 读取页面最近一次错误（空串视为无错误）。
    pub fn page_last_error(&self, page: Page) -> Option<String> {
        let ptr = unsafe { (self.api.page_last_error)(page.raw()) };
        if ptr.is_null() {
            return None;
        }
        let text = unsafe { std::ffi::CStr::from_ptr(ptr as *const std::ffi::c_char) }
            .to_string_lossy()
            .into_owned();
        if text.trim().is_empty() {
            None
        } else {
            Some(text)
        }
    }

    /// 销毁页面。调用前必须由上层摘掉所有句柄表项（见 `docs/13` §0 P0）。
    pub fn destroy_page(&self, page: Page) {
        unsafe { (self.api.page_destroy)(page.raw()) }
    }

    /// 页面根控件。
    pub fn page_root(&self, page: Page) -> Option<UiWidget> {
        let root = unsafe { (self.api.page_root)(page.raw()) };
        (root != 0).then_some(root)
    }

    /// 按键名写界面文本（UTF-16）。
    pub fn page_set_text(&self, page: Page, key: &str, text: &str) -> Result<(), String> {
        let k = c_utf8(key)?;
        let v = crate::to_utf16(text);
        unsafe { (self.api.page_set_text)(page.raw(), k.as_ptr(), v.as_ptr()) }
        Ok(())
    }

    /// 按键名写 JSON 载荷（UTF-8）。
    pub fn page_set_json(&self, page: Page, key: &str, json: &str) -> Result<(), String> {
        let k = c_utf8(key)?;
        let v = c_utf8(json)?;
        let code = unsafe { (self.api.page_set_json)(page.raw(), k.as_ptr(), v.as_ptr()) };
        if code == 0 {
            Ok(())
        } else {
            Err(format!("ui_page_set_json({key}) 返回 {code}"))
        }
    }

    /// 在控件树中按 id 查找句柄；0 视为未找到。
    pub fn find_by_id(&self, root: UiWidget, id: &str) -> Option<UiWidget> {
        let bytes = c_utf8(id).ok()?;
        let w = unsafe { (self.api.widget_find_by_id)(root, bytes.as_ptr()) };
        (w != 0).then_some(w)
    }

    /// 由页面打开窗口（传 NULL 配置，规避手写 `UiWindowConfig` 布局漂移）。
    pub fn open_window(&self, page: Page) -> Option<Window> {
        let w = unsafe { (self.api.page_open_window)(page.raw(), std::ptr::null()) };
        (w != 0).then_some(Window(w))
    }

    /// 显示窗口。
    pub fn show_window(&self, win: Window) {
        unsafe { (self.api.window_show)(win.raw()) }
    }

    /// 设置窗口标题（UTF-16）。
    pub fn set_window_title(&self, win: Window, title: &str) {
        let t = crate::to_utf16(title);
        unsafe { (self.api.window_set_title)(win.raw(), t.as_ptr()) }
    }

    /// 请求重排与重绘。
    pub fn invalidate_window(&self, win: Window) {
        unsafe {
            (self.api.window_invalidate)(win.raw());
            (self.api.window_relayout)(win.raw());
        }
    }

    /// 注册窗口关闭回调。
    pub fn on_window_close(
        &self,
        win: Window,
        cb: UiWindowCloseCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.window_on_close)(win.raw(), cb, ud) }
    }

    /// 注册窗口尺寸变化回调。
    pub fn on_window_resize(
        &self,
        win: Window,
        cb: UiWindowResizeCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.window_on_resize)(win.raw(), cb, ud) }
    }

    /// 注册窗口键盘回调。
    pub fn on_window_key(
        &self,
        win: Window,
        cb: UiWindowKeyCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.window_on_key)(win.raw(), cb, ud) }
    }

    /// 注册窗口鼠标按键回调。
    pub fn on_window_mouse_button(
        &self,
        win: Window,
        cb: UiWindowMouseButtonCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.window_on_mouse_button)(win.raw(), cb, ud) }
    }

    /// 注册自绘控件的绘制回调（U05：签名来自头文件，语义待真机探针）。
    pub fn on_custom_draw(
        &self,
        widget: UiWidget,
        cb: UiCustomDrawCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.custom_on_draw)(widget, cb, ud) }
    }

    /// 以 safe 回调注册自绘绘制。
    ///
    /// `data` 由返回的 [`CallbackHandle`] 持有；它必须在 `widget` 销毁前保持存活。
    /// `unsafe` 仅存在于本层的 trampoline 中，调用方无需写 unsafe。
    pub fn attach_draw<T: 'static>(
        &self,
        widget: UiWidget,
        data: T,
        draw: fn(&T, &CoreUi, UiDrawCtx, UiRect),
    ) -> CallbackHandle {
        struct State<T> {
            core: *const CoreUi,
            data: T,
            draw: fn(&T, &CoreUi, UiDrawCtx, UiRect),
        }
        unsafe extern "C" fn trampoline<T>(
            _w: UiWidget,
            ctx: UiDrawCtx,
            rect: UiRect,
            ud: *mut c_void,
        ) {
            let state = &*(ud as *const State<T>);
            let core = &*state.core;
            (state.draw)(&state.data, core, ctx, rect);
        }
        fn drop_state<T>(ptr: *mut c_void) {
            drop(unsafe { Box::from_raw(ptr as *mut State<T>) });
        }
        let state = Box::into_raw(Box::new(State {
            core: self as *const CoreUi,
            data,
            draw,
        }));
        let handle = CallbackHandle { ptr: state.cast(), drop_fn: drop_state::<T> };
        unsafe { (self.api.custom_on_draw)(widget, trampoline::<T>, state.cast()) }
        handle
    }

    /// 注册自绘控件的滚轮回调（U06：语义待真机探针）。
    pub fn on_custom_wheel(
        &self,
        widget: UiWidget,
        cb: UiCustomWheelCallback,
        ud: *mut c_void,
    ) {
        unsafe { (self.api.custom_on_mouse_wheel)(widget, cb, ud) }
    }
}

/// 自绘鼠标事件阶段（三枚 C 回调各自独立注册，`button` 仅表示按键编号）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MousePhase {
    Down,
    Move,
    Up,
}

impl MousePhase {
    pub const fn as_c(self) -> i32 {
        match self {
            MousePhase::Down => 0,
            MousePhase::Move => 1,
            MousePhase::Up => 2,
        }
    }
}

impl CoreUi {
    /// 以 safe 回调注册自绘控件的 mouse down / move / up。
    ///
    /// `UiCustomMouseCallback` 携带 `(widget, x, y, button, ud) -> i32`，
    /// 其中 `button` 是按键编号（0 左键、2 右键），事件阶段由三枚独立回调区分；
    /// 本封装把阶段作为 `MousePhase` 一并交给 `callback`。三枚句柄由返回的
    /// `Vec<CallbackHandle>` 持有，必须早于 `widget` / `CoreUi` 销毁。
    /// 回调内禁止调用 `attach_callbacks`，且不得在 draw 回调中改控件尺寸。
    pub fn attach_mouse<T: Clone + 'static>(
        &self,
        widget: UiWidget,
        data: T,
        callback: fn(&T, &CoreUi, f32, f32, i32, MousePhase) -> i32,
    ) -> Vec<CallbackHandle> {
        struct State<T> {
            core: *const CoreUi,
            data: T,
            callback: fn(&T, &CoreUi, f32, f32, i32, MousePhase) -> i32,
        }
        macro_rules! trampoline {
            ($name:ident, $phase:expr) => {
                unsafe extern "C" fn $name<T>(
                    _w: UiWidget,
                    x: f32,
                    y: f32,
                    button: i32,
                    ud: *mut c_void,
                ) -> i32 {
                    let state = &*(ud as *const State<T>);
                    let core = &*state.core;
                    (state.callback)(&state.data, core, x, y, button, $phase)
                }
            };
        }
        trampoline!(down_trampoline, MousePhase::Down);
        trampoline!(move_trampoline, MousePhase::Move);
        trampoline!(up_trampoline, MousePhase::Up);
        fn drop_state<T>(ptr: *mut c_void) {
            drop(unsafe { Box::from_raw(ptr as *mut State<T>) });
        }
        let fns = [
            (self.api.custom_on_mouse_down, down_trampoline::<T> as UiCustomMouseCallback),
            (self.api.custom_on_mouse_move, move_trampoline::<T> as UiCustomMouseCallback),
            (self.api.custom_on_mouse_up, up_trampoline::<T> as UiCustomMouseCallback),
        ];
        let mut handles = Vec::with_capacity(3);
        for (register, cb) in fns {
            let state = Box::into_raw(Box::new(State {
                core: self as *const CoreUi,
                data: data.clone(),
                callback,
            }));
            handles.push(CallbackHandle { ptr: state.cast(), drop_fn: drop_state::<T> });
            unsafe { register(widget, cb, state.cast()) }
        }
        handles
    }

    /// 把自绘控件设为可聚焦。
    pub fn set_custom_focusable(&self, widget: UiWidget, focusable: bool) {
        unsafe { (self.api.custom_set_focusable)(widget, i32::from(focusable)) }
    }

    /// 设置控件尺寸（侧边栏拖拽调节宽度；不得在 draw 回调中调用）。
    pub fn set_widget_size(&self, widget: UiWidget, width: f32, height: f32) {
        unsafe { (self.api.widget_set_size)(widget, width, height) }
    }

    /// 设置控件可见性（不得在 draw 回调中调用）。
    pub fn set_widget_visible(&self, widget: UiWidget, visible: bool) {
        unsafe { (self.api.widget_set_visible)(widget, i32::from(visible)) }
    }

    /// 读取控件当前矩形（DPI / 命中同源核对）。
    pub fn widget_rect(&self, widget: UiWidget) -> UiRect {
        unsafe { (self.api.widget_get_rect)(widget) }
    }

    /// 窗口当前 DPI 缩放（E12：自绘尺寸与命中统一按逻辑像素）。
    pub fn window_dpi_scale(&self, win: UiWindow) -> f32 {
        unsafe { (self.api.window_dpi_scale)(win) }.max(0.01)
    }

    /// 填充圆角矩形（与 `ui_draw_fill_rounded_rect` ABI 一致：`rx`/`ry`/`UiColor`）。
    pub fn draw_fill_rounded_rect(
        &self,
        ctx: UiDrawCtx,
        rect: UiRect,
        radius: f32,
        color: UiColor,
    ) {
        unsafe { (self.api.draw_fill_rounded_rect)(ctx, rect, radius, radius, color) }
    }

    /// 按 RGBA 分量填充圆角矩形（上层的便利封装，仍只在本层写 `unsafe`）。
    pub fn draw_fill_rounded_rgba(
        &self,
        ctx: UiDrawCtx,
        rect: UiRect,
        radius: f32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) {
        self.draw_fill_rounded_rect(ctx, rect, radius, UiColor { r, g, b, a });
    }

    /// 描边圆角矩形（卡片 / 胶囊边框）。
    pub fn draw_rounded_rect(
        &self,
        ctx: UiDrawCtx,
        rect: UiRect,
        radius: f32,
        color: UiColor,
        width: f32,
    ) {
        unsafe { (self.api.draw_rounded_rect)(ctx, rect, radius, radius, color, width) }
    }

    /// 填充矩形。
    pub fn draw_fill_rect(&self, ctx: UiDrawCtx, rect: UiRect, color: UiColor) {
        unsafe { (self.api.draw_fill_rect)(ctx, rect, color) }
    }

    /// 描边矩形。
    pub fn draw_rect(&self, ctx: UiDrawCtx, rect: UiRect, color: UiColor, width: f32) {
        unsafe { (self.api.draw_rect)(ctx, rect, color, width) }
    }

    /// 绘制线段。
    pub fn draw_line(
        &self,
        ctx: UiDrawCtx,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: UiColor,
        width: f32,
    ) {
        unsafe { (self.api.draw_line)(ctx, x1, y1, x2, y2, color, width) }
    }

    /// 绘制文本（UTF-16）。
    pub fn draw_text(
        &self,
        ctx: UiDrawCtx,
        text: &str,
        rect: UiRect,
        color: UiColor,
        font_size: f32,
    ) {
        let t = crate::to_utf16(text);
        unsafe { (self.api.draw_text)(ctx, t.as_ptr(), rect, color, font_size) }
    }

    /// 测量文本宽度（UTF-16）。
    pub fn draw_measure_text(&self, ctx: UiDrawCtx, text: &str, font_size: f32) -> f32 {
        let t = crate::to_utf16(text);
        unsafe { (self.api.draw_measure_text)(ctx, t.as_ptr(), font_size) }
    }

    /// 压入绘制裁剪区；与 `draw_pop_clip` 成对使用。
    pub fn draw_push_clip(&self, ctx: UiDrawCtx, rect: UiRect) {
        unsafe { (self.api.draw_push_clip)(ctx, rect) }
    }

    /// 弹出绘制裁剪区。
    pub fn draw_pop_clip(&self, ctx: UiDrawCtx) {
        unsafe { (self.api.draw_pop_clip)(ctx) }
    }

    /// 进入 core-ui 事件循环。
    pub fn run(&self) -> i32 {
        unsafe { (self.api.run)() }
    }

    /// 请求退出事件循环。
    pub fn quit(&self, code: i32) {
        unsafe { (self.api.quit)(code) }
    }
}
