# 对标工程纪律：从 rustyfiles / Arke 借鉴什么、不借鉴什么

- 日期：2026-12-25（调研快照）
- 适用：`tikey1/zsdesk`（`qiu7824/zsdesk` 的 Core UI 改造 fork，仅 `full` x64）
- 定位：**本文只沉淀可执行的工程纪律与验证口径，不引入对方代码、不移植对方引擎、不把对方跑分设为本项目 KPI。**
- 与现有规范的关系：补充 `docs/10-FORK-ROADMAP-COREUI.md` §5「沿用工程规范」与 `docs/15-REMAINING-WORK.md` 的诚实边界口径；现有 Gate 0~4 / R1~R12 / 三遍法 / DoD / 成员互查闸门继续有效，不打折、不替代。

## 1. 借鉴边界（先立红线）

| 项 | 结论 | 理由 |
|---|---|---|
| 架构路线 | **不照搬** | rustyfiles / Arke 是 Rust + GPUI 自绘 + 自研文件/复制引擎；本 fork 是 Rust + Win32/COM + Shell 底座 + Core UI UI 层，赛道不同 |
| 性能目标 | **不追跑分** | 不拿「10 万文件 101 ms」「1 万小文件 1.0 s」当近期目标；本 fork 的性能优势是 Shell 原生兼容与隔离稳定性 |
| 代码复用 | **只读不抄** | rustyfiles（MIT）可读实现思路，Arke（AGPL-3.0）**禁止直接搬入代码后分发**；只借鉴其文档与纪律 |
| 借鉴对象 | **纪律与验证方法** | 范围冻结、可复现基准、系统改动最小化、线程/进程隔离、门禁前移、发布完整性、隐私与脱敏 |

## 2. 从 Arke 借鉴的纪律

来源：`Koimsurai/Arke` README、`docs/what-arke-wont-do.md`、`docs/system-changes.md`、`docs/benchmarks.md`、`docs/architecture.md`。

1. **把「不做什么」写成硬清单。** Arke 明确不做进程内插件（改用集成 API）、不默认注入其他程序的 Open/Save 对话框、不自动以管理员运行、不内嵌浏览器、不做会拖慢自身的功能。
   - 本 fork 对应清单（既有拍板，写入本清单固化）：桌面格子物理删除、Everything 不随包集成、动态 CRT（`/MD`，禁 `+crt-static`）、仅 `full` x64、不引入 .NET 10、不替换任务栏与对话框、不追跑分。
   - **不照搬**「约 1.0 前不接受 Pull Requests」等只适合单人上游的条目。
2. **系统改动最小化且可回滚。** 默认零改动；仅可选组件写 HKCU，附清单与恢复路径；Shell 扩展在独立进程。
   - 本 fork 已有接管备份/恢复机制，后续新增任何系统集成必须同步补「改了什么、如何恢复」文档条目。
3. **基准必须可复现、条件必须披露。** 同一台 PC、同一批文件、按键计时；写明杀毒软件影响、Windows Search 索引内外差异、网络共享速率等前提。
4. **发布物可校验、渠道可溯源。** 每版 SHA-256 + VirusTotal + 构建来源验证（`gh attestation verify`），更新包签名，明确列出仿冒站点。
5. **错误报告脱敏。** 自动带版本/设置/日志，剔除账户名、计算机名、服务器名、文件名。

## 3. 从 rustyfiles 借鉴的纪律

来源：`gelenmedya/rustyfiles` README、`PRIVACY.md`、代码签名策略。

1. **UI 线程与重型工作严格隔离。** 列目录、图标、缩略图、右键菜单、复制全部在 UI 线程外；预览/解码器不放进主窗口进程。
   - 本 fork 已有菜单独立宿主、预览独立宿主、操作队列、1.2 s 菜单超时降级——**保持并补量化记录**，Core UI 接入后记录帧时间与冷启动。
2. **可复现测量 + 诚实口径。** 内置 Speed test，公开测试机配置、测试日期、对比对象版本、指标定义（私有工作集、三次中位数、冷启动/后台），并提供环境变量复现路径。
3. **门禁前移与自动化数量化。** 每次推送前跑完整自动化测试；编译前机械门禁拦截确定性错误（本 fork 已有 `rust_module_layout_check.py` 与 Gate S13/S14，须继续保持正负控验证）。
4. **供应链与来源纪律。** 只从官方 Releases / Scoop 等固定渠道取包；不要求用户粘贴 PowerShell 命令「安装/修复」；每版 SHA-256 + VirusTotal；代码签名策略文档化。
5. **隐私零基线。** 无遥测；所有可能联网行为（更新检查、WebDAV 同步、可选 Everything 后端）列清单与关闭方式；可选组件按需安装并校验。
6. **实验性功能默认关闭并如实标注验证范围。** 不以「在单台机器上跑过」代替「通用已验证」。

## 4. 落到本 fork 的执行条目

| # | 纪律条目 | 来源 | 落地方式 | 验收口径 |
|---|---|---|---|---|
| D1 | 范围冻结清单 | Arke | 在 `README-FORK.md` / `PROJECT_STATE.md` 固定「不做清单」；新增功能须证明不拖慢主链路或先删旧功能 | 每次版本同步后逐条核对，无静默扩张 |
| D2 | 基准可复现与诚实口径 | Arke + rustyfiles | 新增性能记录时写明机器、系统、版本、测试日期、三次中位数、冷热启动、私有工作集、杀软状态；禁止引用他方跑分当本 fork 目标 | 无口径的性能数字不得写入文档 |
| D3 | 系统改动最小化与可回滚 | Arke + 本 fork | 接管默认关闭；新增系统集成必须附改动清单与恢复步骤，仅写 HKCU | 每次接管变更有备份与回滚验证记录 |
| D4 | 主线程 / 宿主隔离 | rustyfiles + 本 fork | 保持菜单、预览、操作队列隔离与有界缓存；Core UI 接入后补帧时间/冷启动观测 | 不把解码器或 Shell 扩展加载进主窗口进程 |
| D5 | 门禁前移与测试债透明 | rustyfiles + 本 fork | 机械门禁继续位于 `cargo test` 之前并做正负控；`--workspace --release --locked` 全量跑；84 个 ignored 测试保持「未执行」标注 | 不把「静态复核 / 未观测」写成「CI 实测通过」 |
| D6 | 发布完整性 | Arke + rustyfiles + 本 fork | 保留逐文件 bytes + SHA-256 manifest；Release 补 VirusTotal 链接与官方渠道声明；禁止粘贴式安装/修复命令 | 每版可离线校验哈希与来源 |
| D7 | 隐私与遥测零基线 | Arke + rustyfiles | 不采集遥测；联网行为清单与关闭方式写入用户文档 | 无未声明的网络请求 |
| D8 | 反馈脱敏 | Arke | 反馈模板与日志导出剔除账户、机器名、服务器名、私人路径与文件名 | 导出样本人工复核一次 |
| D9 | 许可与依赖红线 | 三者 | 保持 `--locked` 与第三方署名；**禁止引入 AGPL-3.0 代码**；ZSUI（MPL-2.0）在替换完成前如实披露 | 新增依赖先过许可核查 |

## 5. 建议落地次序

1. **P0（文档拍板）**：本文件经互查闸门通过后并入 `docs/`，链接写入 `README-FORK.md`「工程规范」与 `docs/10-FORK-ROADMAP-COREUI.md` §5。
2. **P1（清单固化）**：把 §4 的 D1 / D3 / D7 并入 `PROJECT_STATE.md` 的既有契约，不新增独立流程。
3. **P2（模板补齐）**：在 M1 装配前准备「基准记录模板」「系统改动/回滚清单模板」「反馈脱敏检查表」三份模板，随 DoD 使用。
4. **P3（验收挂钩）**：M1 业务功能逐条挂钩 D2 / D4 / D5 / D8，真机渲染验收与性能观测一并记录。

## 6. 参考来源（2026-12-25 读取）

- `https://github.com/gelenmedya/rustyfiles`（README、PRIVACY.md、代码签名策略）
- `https://github.com/Koimsurai/Arke`（README、`docs/what-arke-wont-do.md`、`docs/system-changes.md`、`docs/benchmarks.md`、`docs/architecture.md`）
- `tikey1/zsdesk`：`README-FORK.md`、`docs/10-FORK-ROADMAP-COREUI.md`、`docs/15-REMAINING-WORK.md`、`docs/user-guide.md`
