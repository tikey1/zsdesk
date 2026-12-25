# ZSDesk Fork — Core UI 改造分支

这是 [`qiu7824/zsdesk`](https://github.com/qiu7824/zsdesk) 的 fork（建 fork 时基于 v0.3.11，
2026-11-15 同步上游 v0.3.12 `cb465e8`，2026-11-30 同步上游 v0.4.5 `9fbb767`，
2026-12-07 同步上游 **v0.4.6** `df610ab`，2026-12-12 同步上游 **v0.4.7** `498a75f`，
2026-12-21 同步上游 **v0.5.1** `4b63704`），
用于把 UI 从 ZSUI 迁移到 Core UI、把图片预览与 GuoheView 强关联，并采用
Windows 10 / WinUI 3 / Fluent 风格。**本 fork 仅保留文件管理器功能，桌面格子（desktop fences）
相关代码已按用户要求移除**（2026-11-30）。

> **最新状态（2026-12-22，v0.5.1 同步，CI #34 全绿）**：同步上游 `4b63704`（v0.5.1，历次最大同步：145 文件 / +24,492-1,092，跨 v0.4.8–v0.5.1 四版本）。用户拍板三项：① 一次合并 + 彻底清理；② 纳入空间清理子系统并修复；③ 版本升 0.5.1。合并后 20 处内容冲突 + 5 个 modify/delete 已裁决，桌面引用重接 `folder_services`。**fork 三条契约保持**：桌面格子物理删除、Everything 不强制集成、动态 CRT（`/MD`，禁 `target-feature=+crt-static`，Gate S7 / REDIST 不变）；唯一 edition `full` features 仍为 `network`，版本升 0.5.1。`crates/zsdesk-coreui` 的 workspace member 与 lock 中 `zsdesk-coreui 0.1.0` 保持不动；Cargo.lock 整取上游并回填 coreui 块，`packaging/zsui-revision.txt` 更新为上游 `9631f077`。**CI #34**（run `50941630887`，commit `cbe2533`）三 job 逐 step 全 `success`、4 artifact 齐全，`ZSDesk-full-x64` 6,096,748 B ≈ 5.81 MiB；CI #33 的 `space_audit` 双测试失败由 `cbe2533` 的 TEMP/TMP fixture 隔离修复确认关闭。合并防复发清单见 `PROJECT_STATE.md`「上游合并防复发清单（M0–M5）」。
>
> **历史状态（2026-12-12，v0.4.7 同步，CI #32 全绿）**：同步上游 `498a75f`（v0.4.7，8 提交 / 62 文件 / +2,594-850）。
> **用户拍板两项**：① `try_open_program` 采用**纯本地移植**（`ShellExecuteW`，不依赖已删除的桌面 Shell 视图）；② 版本号同步升 **0.4.7**。
> **fork 三条契约保持**：桌面格子代码物理删除、Everything 不强制集成、动态 CRT（`/MD`，禁 `target-feature=+crt-static`，Gate S7 / REDIST 不变）。
> 文件夹侧改动全量保留（explorer 转发、快捷方式解析、270 对话框与书签导入等）；`crates/zsdesk-coreui` 的 workspace member 与 lock 中 `zsdesk-coreui 0.1.0` 保持不动。
> CI #31 的 E0308 由 `35f45c4` 修复，CI #32 全绿。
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
> **已知限制（如实披露）**：
> ① Rust 侧目前是 FFI 绑定层 + 冒烟探针，**全量业务功能（M1）尚未装配**；
>    ZIP 里的 exe 跑通的是构建链路，不是功能完整的成品。
> ② 界面**未在真机渲染验收** —— `docs/13-UIX-FIRST-RENDER-CHECKLIST.md` 清单尚未执行；
>    32 个句柄是否全部取到、`:root` 注入是否被 core-ui 先定义者吃掉，仍需人工核对。
> ③ 目前只有 Actions artifact（默认 90 天过期），**尚无 Release 永久分发**；
>    Inno Setup 安装包（`packaging/windows/zsdesk.iss`）也未接进 CI 编译。
>
> 完整现状、冲突清单与分阶段计划见 [`docs/10-FORK-ROADMAP-COREUI.md`](docs/10-FORK-ROADMAP-COREUI.md)；
> 剩余工作快照见 `docs/15-REMAINING-WORK.md`。

## 目录增补（相对上游）

| 路径 | 内容 |
|---|---|
| `docs/07-UI-DESIGN-WINUI3.md` | Win10 / WinUI 3 风格界面设计方案（与源项目同名文档 SHA256 一致） |
| `docs/10-FORK-ROADMAP-COREUI.md` | 改造路线图、硬冲突、分阶段计划、工程规范 |
| `docs/16-ENGINEERING-DISCIPLINE.md` | 对标工程纪律（借鉴 rustyfiles / Arke 的纪律与验证口径，不移植引擎与跑分） |
| `assets/*.uix`、`assets/themes.json` | 静态布局与主题 token（遵守 D-15：只声明布局 / 样式 / token，无事件属性、无业务脚本） |
| `README-FORK.md` | 本文件 |

这些 `.uix` / 主题资产不参与 `cargo build`（未加入任何 crate 的 `include`）；
但**本 fork 已重写 `.github/workflows/build.yml`**（三 job：rust / core-ui / package），
当前 CI 实况见 `docs/ci.md`，不再沿用上游既有 CI 的行为。

## 上游基线

- 建 fork 时的上游基线：`6aec0c2 Release ZSDesk 0.3.11 fixes`
- **最新同步的上游 HEAD**：`4b63704`（v0.5.1，6 提交 / 145 文件，2026-12-21 以 `--no-ff` merge 合入为 `bf4c358`；CI #34 全绿）
- 历史同步节点：`cb465e862b`（v0.3.12，2 提交 / 108 文件，2026-11-15 合入）；**merge commit `aa44acc`** 的第一父 `9a3628b` 提供远端回滚锚点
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
