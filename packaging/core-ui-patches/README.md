# core-ui fork 补丁（pinned upstream: ghboke/core-ui `1840d68`）

CI 的 `core-ui` job 在 checkout 上游后、cmake 配置前按文件名序依次应用本目录的
`.patch`（先 `git apply --check`，失败即中止，禁止静默跳过 —— 上游 revision
漂移必须显式处理）。

## 0001-ui_draw_text_family-icon-font-api.patch

**目的**：修复自绘 Fluent 图标（U+E700 区段 PUA 字形）显示为方框，并让图标
字形在盒子内**水平居中**（默认 leading 会靠左偏）。

**根因**：这些私有区字形没有系统字体 fallback。fork 已把默认字体切到
`system_default_font()`（中文系统 = Microsoft YaHei UI），YaHei 不含 PUA
图标字形，`ui_draw_text` 固定走默认字体链 → 方框。而 core-ui 内部
`Renderer::DrawText` 本就支持 `family` 参数（`TextStyle.font_family`），
只是 C API 未暴露。

**改动**（+26 行，零行为变化）：
- `include/ui_core.h`：新增 `ui_draw_text_family(ctx, text, rect, color, size, align, family)`
  声明（`align` 为 `DWRITE_TEXT_ALIGNMENT` 口径：0=leading / 1=trailing / 2=center）；
- `src/ui/ui_api.cpp`：实现 —— `family` 为 NULL/空串时走默认字体链，`align` 透传到
  `TextStyle.alignment`（DisplayList 路径）与 `Renderer::DrawText(..., (DWRITE_TEXT_ALIGNMENT)align, ...)`
  （即时路径），垂直方向保持 `DWRITE_PARAGRAPH_ALIGNMENT_CENTER`。

**消费方**：`zsdesk-coreui::safe::{draw_text_family, icon_font_family}` 与
`zsdesk-ui::coreui::draw_glyph`（20 个图标绘制点，统一传 `TEXT_ALIGN_CENTER`）。字体族探测按
`%SystemRoot%\Fonts` 下 `segflui.ttf`（Win11 "Segoe Fluent Icons"）→
`segmdl2.ttf`（Win10 "Segoe MDL2 Assets"）顺序，进程内 OnceLock 缓存。

## 上游 revision 更新时的再生成方式

```bash
git clone https://github.com/ghboke/core-ui && cd core-ui
git checkout <new pinned revision>
# 手工重放上述改动（锚点若漂移需对照 include/ui_core.h 的 ui_draw_text_ex
# 与 src/ui/ui_api.cpp 的 ui_draw_text 实现）
git diff > <本仓库>/packaging/core-ui-patches/0001-ui_draw_text_family-icon-font-api.patch
```

长期方向：向 ghboke/core-ui 上游提 PR 收编该 API，收编后删除本补丁。
