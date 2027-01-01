# ZSDesk Fork — Core UI 改造分支

这是 [`qiu7824/zsdesk`](https://github.com/qiu7824/zsdesk) 的 fork（建 fork 时基于 v0.3.11，
2026-11-15 同步上游 v0.3.12 `cb465e8`，2026-11-30 同步上游 v0.4.5 `9fbb767`，
2026-12-07 同步上游 **v0.4.6** `df610ab`，2026-12-12 同步上游 **v0.4.7** `498a75f`，
2026-12-21 同步上游 **v0.5.1** `4b63704`，2026-12-31 同步上游 **v0.5.8** `5f5ecbe`），
用于把 UI 从 ZSUI 迁移到 Core UI、把图片预览与 GuoheView 强关联，并采用
Windows 10 / WinUI 3 / Fluent 风格。**本 fork 仅保留文件管理器功能，桌面格子（desktop fences）
相关代码已按用户要求移除**（2026-11-30）。

> **最新状态（2026-12-31，v0.5.8 同步 + T04 观感补强，CI #46 全绿）**：以 fork 为基线按「允许清单 + 显式 prune」合并上游 `qiu7824/zsdesk` `5f5ecbe`（v0.5.7 `450d9af` → v0.5.8 `1cc3375`/`5f5ecbe`，3 提交 / 233 文件差异），合并提交 `668102b`（双亲 `da2d76d` + `5f5ecbe`，97 文件 / +9,689-978）。可移植功能：大文件快速复制（fast_copy）、后台压缩（context_menu_zip / archive）、目录改名与空白返回、新 crate `zsdesk-search`、WebDAV 应用密码记忆、文件夹标记与标签拖出、selection_scroll / list_spacing 等；**36 个桌面字符串键与全部桌面代码拒绝进入**，架构复核发现的 `compact-full.nsi` 桌面恢复命令与 `exit_desktop_on_last_window` 残留已在 `8b8d447` 清除。版本随上游升 **0.5.8**（workspace / Cargo.lock / `zsdesk.rc`），core-ui pin `1840d689`、zsui pin `9631f077` 与 lock 中 `zsdesk-coreui 0.1.0` 块零漂移。英文目录 1787 键 missing=0，7 个静态门禁本地全 PASS；**承载本轮全部改动的 CI（run `52929583744`，#46，commit `0768d27`）三 job（rust / core-ui / package）逐 job conclusion 全 `success`**，4 个 artifact 齐全：`ZSDesk-full-x64` **6,196,814 B ≈ 5.91 MiB**（未触 10 MB 红线）、`zsdesk-app-full-x64` 3,575,189 B、`core-ui-x64` 1,977,278 B、`core-ui-build-log` 46,209 B；编译 / 单测 / 打包结论以各轮 CI job/step conclusion 为准。合并计划与门禁原始输出见 `docs/21-UPSTREAM-0.5.8-MERGE-PLAN.md`。
>
> **M1 Core UI 业务装配已完成**：`--core-ui` 开关化通道（默认 Win32/ZSUI 路径不动）、D14 系统强调色注入（`ui_theme_set_mode → ui_theme_set_accent_hex → 注入 :root → load_page`）、页面 / 文件列表 / 导航树 / Shell 桥与 29 句柄（main 23 + preview 6）重建协议均已装配；观感补强（T04）见下文「观感补强」小节。
>
> **v3 Arke 布局（2027-01-01，CI run `53089814818` 三 job 全绿；U06 根因已修，待复跑探针）**：标签页置顶（48px 单层 `top_strip`）、侧边栏 6px 分隔条连续拖拽调宽（180–420 DIP，内容区保底 380 DIP）、收藏夹 4 卡与驱动器 2 列卡片。布局 / 溢出几何 / 容量条 / 平滑插值算法直接移植自 `SnakyWarrior/fluent-rust`（MIT，`Copyright (c) 2026 Lemxy`），逐文件头与 `THIRD-PARTY-NOTICES.txt` §3 署名；Arke 仅作布局参照，零代码/素材复制。静态资产 `assets/main.uix` v3（模板体 30 元素）与 `assets/ui-ids.json` v4（29 唯一 id）及四方门禁、Rust `MAIN_IDS` 已同步。预览图：`output/arke-layout-preview.png`（设计图，非真机渲染）与 `output/arke-layout-real.png`（CI 产物真机截图）。**字体改为调用系统默认字体**（`SPI_GETICONTITLELOGFONT` 读系统 UI 字体 → `ui_theme_set_default_font`，随系统区域自动跟随）。**图标方框已修复**：PUA 图标字形（E7xx）无系统 fallback，fork 维护的 core-ui 补丁新增 `ui_draw_text_family` C API + `icon_font_family()` 探测（Segoe Fluent Icons / Segoe MDL2 Assets），20 个图标绘制点经 `draw_glyph` 显式指定图标字体（详见 `docs/24-ARKE-LAYOUT-V3.md` §9）。**U06 拖拽专项已收口**：应用侧拖拽状态机经库内注入路径实证零缺陷（debug server `drag_to` 实测分隔条精确位移 +100 DIP 且宽度保持），问题收敛于 core-ui 库真实鼠标 down 派发缺陷，待向上游报告（详见 `docs/24-ARKE-LAYOUT-V3.md` §10）。**图标方框已修复**：PUA 图标字形（E7xx）无系统 fallback，fork 维护的 core-ui 补丁新增 `ui_draw_text_family` C API + `icon_font_family()` 探测（Segoe Fluent Icons / Segoe MDL2 Assets），20 个图标绘制点经 `draw_glyph` 显式指定图标字体（详见 `docs/24-ARKE-LAYOUT-V3.md` §9）。
>
> **已知限制（如实披露）**：
> ① 真机渲染 / 29 句柄 / U05~U12 探针**仍未验收** —— `docs/13-UIX-FIRST-RENDER-CHECKLIST.md` 清单尚未在真机执行；v3 Arke 布局 U06 拖拽的根因（`btn` 语义）已修并随本轮 CI 重建，复跑探针见 `docs/24` §8.3；
> ② **本机 `cargo_run=false`（缺 MSVC link.exe / Windows SDK）**：编译、`cargo test --workspace --release --locked` 与打包结论以各轮 CI job/step conclusion 为准，静态门禁通过不等于编译/测试通过（本合并轮次已由 CI #46 run `52929583744` 全绿收口）；
> ③ ZSUI（MPL-2.0）仍是活跃 path 依赖（M3 替换未完成），其许可义务对分发产物继续生效；
> ④ D13 无障碍（高对比度 / UIA）与窗口级材质（Mica/Acrylic）维持降级结论，不宣传；
> ⑤ 目前只有 Actions artifact（默认 90 天过期），**尚无 Release 永久分发**；
>    Inno Setup 安装包（`packaging/windows/zsdesk.iss`）也未接进 CI 编译。
>
> **历史状态（2026-12-12 / 2026-12-21，v0.4.7 / v0.5.1 同步，CI #32 / #34 全绿）**：v0.4.7 纯本地移植 `try_open_program`（`ShellExecuteW`）并升 0.4.7；v0.5.1 为历次最大同步（145 文件 / +24,492-1,092），纳入空间清理子系统并修复，版本升 0.5.1，`packaging/zsui-revision.txt` 更新为上游 `9631f077`。三次同步均保持 fork 三条契约（桌面格子物理删除、Everything 不强制集成、动态 CRT），详见 `PROJECT_STATE.md`。
>
> **历史状态（2026-12-07，v0.4.6 同步，CI #30 全绿）**：同步上游 v0.4.6（18 提交 / 85 文件），
> **按用户拍板保留动态 CRT**（拒上游 `+crt-static`，保 Gate S7 与便携包 REDIST）、
> **全量吸收文件夹侧新功能**（自定义命令 / 搜索列记忆 / PDF 与重命名预览 / 文件颜色 / 文件夹过滤 /
> 动态「发送到」子菜单等），**桌面格子代码仍彻底删除**（含上游新增 `desktop/inventory.rs`）。
> 唯一 edition `full` 的 features 仍为 **`network`**；版本跟随上游 **0.4.6**；CI #30 三 job 全绿，详见 `PROJECT_STATE.md`。
> 回滚锚点：本地 tag / 备份分支 `pre-v0.4.6-merge` = `e4b360d`（合并前全绿基线）。
>
> **历史状态（2026-11-30，v0.4.5）**：同步 v0.4.5（48 提交）后彻底移除桌面格子
> （`crates/zsdesk-app/src/desktop/` 等 19 个 `.rs` + `model/desktop.rs` + 散落 shell 集成），
> edition `full` features 由 `network,desktop` 改为 `network`，版本 0.4.5，CI #27/#28 全绿。
> 历史回滚锚点：`pre-upstream-0.4.5-pre-desktop-removal` = `7070c9a`。
>
> **当前状态（2026-11-15，历史）**：M0 验收闭环已达成 —— **第 15 次 CI**（run `43673089804`，
> commit `63685f9`）三个 job 全部 `success`；纯文档提交 `9a3628b` 触发的**第 16 次 CI**
> （run `43674268118`）同样全绿，产物 `ZSDesk-full-x64` 4,941,625 B ≈ 4.71 MiB（**历史值**）。
>
> **上游 v0.3.12 同步收口 / M0 回归验证通过**：`--no-ff` merge 的 merge commit `aa44acc`
> 已推送，触发的**第 17 次 CI**（run `43678206351`）三个 job 逐 step 全 `success`、
> 唯一 `skipped` 是条件步骤「Package job failure locator」（job 成功时跳过，属预期），
> 4 个 artifact 齐全：`ZSDesk-full-x64` **5,594,915 B ≈ 5.34 MiB**（**当前值**，未触 10 MB 红线）、
> `zsdesk-app-full-x64` 3,006,887 B、`core-ui-x64` 1,981,859 B、`core-ui-build-log` 22,420 B。
> 这是扩大代码面上的回归验证，**不是** M1 前置达成、功能里程碑或 M0 重新达成。
> 详见 `PROJECT_STATE.md` 与 `docs/ci.md` §6。
>
> **2026-11-15 上游同步**：已用 `--no-ff` merge 合入 `qiu7824/zsdesk` v0.3.12
> （2 提交 / 108 文件，`ec7e5d2` + `cb465e8`），保留本 fork 重写的 CI、新 crate
> `crates/zsdesk-coreui/`、`.uix` 资产与全部机械门禁。合并前的全绿基线 `9a3628b`
> 由本地 tag / 备份分支 `pre-upstream-0.3.12` 固化；远端 `origin/main` 现为 `aa44acc`。
>
> 完整现状、冲突清单与分阶段计划见 [`docs/10-FORK-ROADMAP-COREUI.md`](docs/10-FORK-ROADMAP-COREUI.md)；
> 剩余工作快照见 `docs/15-REMAINING-WORK.md`。

## 观感补强（T04，2026-12-31）

- **令牌扩展**：`assets/themes.json` 的 `--app-*` 令牌扩至 light/dark 各 36 个（焦点环、hover/pressed 边框、divider-strong、elevation/shadow、卡片层次、语义状态色、disabled 色阶），键集对称，`--app-accent` 仍不进 `:root`（D14 回退源值口径不变）。
- **消费点**：`main.uix` / `preview.uix` 在 core-ui 受支持 CSS 子集内消费新令牌；`crates/zsdesk-ui/src/coreui/theme.rs` 以纯函数实现色彩派生（`mix` / `on_accent` / `custom_pal` / `button_colors` / `accent_steps`）与约 1 秒 TTL 的系统动画偏好缓存；动效规范 83/167/250 ms + `fast_out_slow_in` 仅作 Rust 自绘口径，不伪造 CSS 动画。
- **D13 边界不变**：不启用窗口级 Mica/Acrylic，Core UI 路径零 DWM 材质 API（`DWMWA_SYSTEMBACKDROP_TYPE` 等），`vendor/rust-glass`（GPU 框架，非 Mica 实现）未引入。
- **借鉴来源**：`SnakyWarrior/fluent-rust`（MIT OR Apache-2.0）——T04 阶段只借鉴纯算法模式与工程纪律（E10~E14，见 [docs/16-ENGINEERING-DISCIPLINE.md](docs/16-ENGINEERING-DISCIPLINE.md)）；v3 Arke 布局起改为**直接移植纯几何 / 容量 / 动效算法并补 MIT 署名**（`Copyright (c) 2026 Lemxy`，见 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) §3 与 `docs/24`），零新增依赖。

## 目录增补（相对上游）

| 路径 | 内容 |
|---|---|
| `docs/07-UI-DESIGN-WINUI3.md` | Win10 / WinUI 3 风格界面设计方案（与源项目同名文档 SHA256 一致） |
| `docs/10-FORK-ROADMAP-COREUI.md` | 改造路线图、硬冲突、分阶段计划、工程规范 |
| `docs/16-ENGINEERING-DISCIPLINE.md` | 对标工程纪律（借鉴 rustyfiles / Arke 的纪律与验证口径，不移植引擎与跑分） |
| `docs/24-ARKE-LAYOUT-V3.md` | v3 Arke 布局、29 句柄契约、fluent-rust MIT 移植清单与预览图口径 |
| `output/arke-layout-preview.html` / `.png` / `arke-layout-real.png` | 布局设计预览（标注「非真机渲染」）与 CI 产物真机截图 |
| `assets/*.uix`、`assets/themes.json` | 静态布局与主题 token（遵守 D-15：只声明布局 / 样式 / token，无事件属性、无业务脚本） |
| `README-FORK.md` | 本文件 |

这些 `.uix` / 主题资产不参与 `cargo build`（未加入任何 crate 的 `include`）；
但**本 fork 已重写 `.github/workflows/build.yml`**（三 job：rust / core-ui / package），
当前 CI 实况见 `docs/ci.md`，不再沿用上游既有 CI 的行为。

## 上游基线

- 建 fork 时的上游基线：`6aec0c2 Release ZSDesk 0.3.11 fixes`
- **最新同步的上游 HEAD**：`5f5ecbe`（v0.5.8，3 提交 / 233 文件差异，2026-12-31 以「允许清单 + 显式 prune」合并合入为 `668102b`；集成分支 `integrate/upstream-0.5.8` 已由 CI #46 run `52929583744` 全绿收口）
- 历史同步节点：`4b63704`（v0.5.1，145 文件，2026-12-21 以 `--no-ff` merge 合入为 `bf4c358`，CI #34 全绿）；`cb465e862b`（v0.3.12，2 提交 / 108 文件，2026-11-15 合入）；**merge commit `aa44acc`** 的第一父 `9a3628b` 提供远端回滚锚点
- 合并前全绿锚点：本地 tag / 备份分支 `pre-upstream-0.3.12` = `9a3628b`（第 15 / 16 次 CI 全绿）；合并用 merge 而非 rebase，以保留 `docs/12` 的 `6ea629f` 等历史引用可解析
- 语言：Rust 为主，少量 C++ / C / PowerShell / C#
- 许可：MIT，`Copyright (c) 2026 ZSDesk contributors`；上游 `LICENSE` 与 `THIRD-PARTY-NOTICES.txt` 原样保留
- 构建：`cargo test --workspace --release --locked`，Rust 1.89+ / CI 固定 1.99.0；Windows x64

## 交付形态（已拍板）

**只做全量 x64 版本**：唯一 edition 为 `full`（features **`network`**，即默认 features），平台仅 `windows-x64`。不构建 / 不测试 / 不发布 `standard` / `network` / `themed` 单版，也不做 32 位 x86。
**功能集范围（2026-11-30 收窄）**：桌面格子（desktop fences / 桌面栅栏 / 腾讯布局迁移）相关代码**已移除**；文件管理器、Listary、MinHook、SQLite 等保留。**Everything 不随包集成**（用户拍板）：默认使用内置索引搜索，用户可自行安装 Everything.exe 作为可选搜索后端；`package.ps1` 不再强制 `-EverythingDir`、不再带 pin 校验与引擎文件。上游 0.4.x 新增的 offline-setup 链（`compact-full.nsi` 等）随源码保留，但本 fork 的 CI 不产出该安装包。

上游 `scripts/package.ps1` 本身已是 x64-only：强制校验 Visual C++ x64 Redistributable（C++ v14 运行库），并生成逐文件 `bytes + SHA-256` manifest；本 fork 已移除其中的 Everything engine pin 校验（不随包集成 Everything）。CI 需从「多 edition 并行」收窄为「仅 full x64」，详见路线图 §3.6 / §4。

## 注意事项

- 上游 `zsdesk-ui` 与 `zsdesk-app` 依赖仓库外的 `zsui`（`../../../zsui`，MPL-2.0）；CI 通过额外 checkout `qiu7824/zsui` 满足。本地单独 clone 本仓库无法直接编译，需要按 `.github/workflows/build.yml` 的方式同时准备 ZSUI。
- fork 的 GitHub Actions 默认未启用，需在仓库 Actions 页面手动开启。
- 本 fork 目标平台仅 Windows x64，不构建 / 不发布 32 位 x86。

## 工程规范

沿用 `dev-discipline` 与代码审查机制（Gate 0~4 / R1~R12 / 三遍法 / DoD）；每次写完代码做审查留痕；创建 CI 前先复查 UI 设计代码是否正在更新；成果上传云盘需用户明确确认。详见路线图第 5 节；对标 rustyfiles / Arke 的工程纪律见 [docs/16-ENGINEERING-DISCIPLINE.md](docs/16-ENGINEERING-DISCIPLINE.md)（只借鉴纪律与验证口径，不移植引擎、不追跑分）。
