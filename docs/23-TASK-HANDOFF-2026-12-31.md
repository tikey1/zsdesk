# 23 · 任务交接：Core UI 页签样式 + 收藏栏落地（2026-12-31 暂停点）

> 本文档记录用户于 2026-12-31 17:25 指示「暂停任务，先把文件和后续步骤存到云端」时的任务断点。
> 后续会话按本文档 + `docs/22-COREUI-TABS-FAVORITES-PLAN.md` 直接续作，无需重新调研。

## 1. 任务状态

| 项 | 状态 |
|---|---|
| 用户需求 | 按预览图（`output/coreui-appearance-preview.html`，Win11 资源管理器布局）把**页签样式**与**收藏栏**落地为 `--core-ui` 路径真实 UI |
| 架构设计 | ✅ 已定稿，正在落盘 `docs/22-COREUI-TABS-FAVORITES-PLAN.md` |
| 工程实现 | ⏸ 已暂停，工作树干净（无未提交改动），T01~T05 均未产生代码 |
| 基线 | `main` = `3b6a2f3`（CI run `52929583744` 全绿 + README 记录 `52931642979` 亦全绿） |

## 2. 设计核心结论（详见 docs/22）

- 页签行与收藏栏都走 **`<custom>` 自绘宿主**（与 `list_host`/`nav_host` 同构）；禁止运行时 `ui_widget_add_child` 造动态条目（`spec/ffi-core-ui.md:626` 红线）；弃用原生 `ui_tab_*`（loader 未绑定、AddTab 与 32 句柄协议冲突、样式走库 token）。
- 布局：`tab_host` 内 `tab_placeholder` → `<custom id="tab_strip">`；新增 `favorites_host` 32px 行内 `<custom id="favorites_bar">`。
- 句柄协议：main 26→27、总 32→33；三处同步（`ui-ids.json` v4、`page.rs MAIN_IDS`、`uix_tag_check.py` 两常量）+ docs/12 统计。
- i18n：仅新增 1 键 `新建页签` → `New tab`（1787→1788）。
- 数据源：页签 ← `ExplorerSession.tabs`（`model/explorer.rs:70,777,992`）；收藏 ← `quick_pins.rs` 快照 + `quick_access poll`（快照在 poll 线程外传递，draw 回调内零 COM）。
- 绑定层：`safe.rs` 需补 `on_custom_mouse_down/up/move` 三封装（loader 已绑符号）。

## 3. 后续步骤（按序续作）

1. **工程实现**（工程师寇豆码）：按 `docs/22` T01~T05 一次做完，本地提交到 `main`，不推送；自检 7 门禁 + 契约扫描 + rustfmt AST；警惕 E0433 类跨文件符号缺失（8ccdc5d 教训）。
2. **QA 验证**（用户明确指令：**QA 验证通过后才推送**）：全门禁独立复跑 + 非空门反例 + diff 抽查 + 路由判定。
3. **架构复核**：对照 docs/22 设计逐项核对（33 句柄、D14 顺序、S13、i18n 1788）。
4. **推送 CI**（主理人执行）：`git push origin main` 触发三 job，按 job/step `conclusion` 判读；失败走 SOP 修复重推；全绿后把 run 号与 artifact 尺寸写回 `README-FORK.md`。
5. **README/协议同步**（用户长期惯例）：落地完成后实时修订 `README-FORK.md` / `README.md` / `THIRD-PARTY-NOTICES.txt`，如实记录页签与收藏栏能力、33 句柄口径，不宣传未验收能力。

## 4. 契约与禁止项（续作时同样有效）

- 不改 pins `1840d689` / `9631f077`、`Cargo.lock` `zsdesk-coreui 0.1.0` 块；动态 CRT `/MD`；仅 full/network/x64。
- D13 维持降级：零窗口级 Mica/Acrylic，`--app-accent` 不进 `:root`，D14 注入顺序 `host.rs:97-100` 零改动。
- `.uix` 无事件属性（D-15）、无新 token 引用；间距只用 4/8/12/16（G13）。
- 本机 `cargo_run=false`：报告一律写「静态 AST 通过、待 CI」，「测试通过」仅指 CI 实跑（E15/M6）。
- 回滚：`git revert -m 1 <merge>`；不 reset --hard、不 force push、不 rebase 已发布提交。

## 5. 相关文件索引

- 设计：`docs/22-COREUI-TABS-FAVORITES-PLAN.md`（架构师落盘中）
- 预览图：`output/coreui-appearance-preview.html`（用户拍板的布局参照）
- 上一轮收口：`docs/21-UPSTREAM-0.5.8-MERGE-PLAN.md`、`README-FORK.md`「最新状态」（CI `52929583744` 全绿）
- 纪律：`docs/16-ENGINEERING-DISCIPLINE.md`（E10~E15）、`PROJECT_STATE.md`（M0~M6 防复发清单）
