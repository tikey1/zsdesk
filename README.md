**AI 修改**：自己做着玩（经 AI 辅助修改的 fork）。

# ZSDesk

> **Fork 说明**：本仓库是 [`qiu7824/zsdesk`](https://github.com/qiu7824/zsdesk) 的 fork（基于 v0.4.5），
> 目标为把 UI 从 ZSUI 迁移到 [`ghboke/core-ui`](https://github.com/ghboke/core-ui)、将图片预览与
> `C:/Program Files/GuoheView`（GuoheView）强关联，并采用 Windows 10 / WinUI 3 / Fluent 风格；
> 仅构建 x86-64、仅保留文件管理器（桌面格子功能已移除）。当前构建仍包含 ZSUI（MPL-2.0）依赖，
> 全量业务功能（M1）尚未装配，详见 [README-FORK.md](README-FORK.md)。

Windows 原生多标签文件管理器，使用 Rust、Win32/COM、Direct2D 和 DirectWrite。

[下载安装](https://github.com/qiu7824/zsdesk/releases/latest) · [使用说明](docs/user-guide.md) · [更新日志](CHANGELOG.md) · [问题反馈](https://github.com/qiu7824/zsdesk/issues)

适用于 Windows 10 1809（17763）及以上的 64 位 Windows。当前版本为 **0.4.5**，支持简体中文和英文界面。

English UI is available. Non-Chinese Windows systems use English by default. Choose **≡ → Language → English** to change the application language immediately. Each package includes `README.en.txt`.

## 选哪个版本

| 版本 | Cargo features | 功能 |
|---|---|---|
| 全量版 | `network` | 文件管理器功能（桌面格子已移除），本 fork 默认且唯一构建版本 |

全量版提供小于 5 MB 的完整离线安装包（`-full-x64-offline-setup.exe`，源码随上游保留、本 fork 的 CI 不产出），可安装到空目录。
本 fork 仅产出便携 ZIP（`ZSDesk-<版本>-full-x64.zip`），解压后运行 `ZSDesk.exe`，保留整个程序目录和 `data` 配置目录。

## 开始使用

1. 安装或解压后打开 ZSDesk，先用普通文件夹熟悉操作。
2. 按 **Ctrl+T** 新建标签，**Ctrl+L** 输入目录，**Ctrl+F** 搜索。
3. 在 **≡ → 布局** 开启双栏、调整标签位置和命令栏；两栏分别保留自己的目录与标签。
4. 需要替代系统文件管理器时，进入 **≡ → 系统集成 → 默认打开文件夹、磁盘和此电脑**；选择“不接管系统资源管理器”可恢复。
5. 需要替代系统文件管理器时，按 **≡ → 系统集成** 配置默认打开方式（详见上文）。

## 常用操作

| 操作 | 快捷键或入口 |
|---|---|
| 新建、关闭、恢复标签 | Ctrl+T / Ctrl+W / Ctrl+Shift+T |
| 标签栏 | 默认右键标签打开菜单；可在“≡ → 标签页”开启右键直接关闭，Shift+右键仍可打开菜单 |
| 在新标签打开文件夹 | 鼠标中键点击文件夹 |
| 后退、前进、上一级 | Alt+← / Alt+→ / Alt+↑，支持鼠标侧键 |
| 调整图标大小 | Ctrl+滚轮 |
| 快速预览 | 空格；右侧预览窗格用 Alt+P |
| 新窗口 | Ctrl+N |
| 单击或双击文件夹空白处返回上一级 | 在“预览与操作”中选择，单击返回默认关闭 |
| 新建文件夹 | 命令栏的文件夹按钮或 Ctrl+Shift+N |
| 多栏浏览 | 点击右下角双栏按钮左侧的三栏图标。左侧列出父目录，单击其中的文件夹后，中栏显示该文件夹。中栏单击项目时右栏预览，双击文件夹进入下一层。顶部面包屑可直接返回上级。 |
| 文件夹布局记忆 | 文件夹分别记住手动选定的单栏、双栏或多栏。再次点击已启用的布局按钮可以保存为单栏。尚未指定布局的文件夹沿用当前布局。 |
| 全局快捷键搜索 | 在资源管理器的“≡ → 系统集成 → 搜索快捷键设置”中录制或输入自定义组合键。搜索窗口在前台时，再按唤起键可收起。按分类筛选结果，↑ / ↓ 选择，Enter 打开，Ctrl+Enter 定位。结果支持多选和文件右键菜单，Ctrl+C 复制文件，Ctrl+Shift+C 复制路径。 |
| 解压到当前文件夹 | 选中压缩包，点击命令栏的“解压”。包内只有一个顶层文件夹时保留该文件夹，其余布局放入与压缩包同名的新文件夹。目标重名时自动编号。 |
| 显示文件夹总大小并排序 | 排序 → 计算并按总大小排序 |
| 检查版本更新 | 关于 ZSDesk → 检查更新 |

## 搜索、预览和右键

- **搜索**：默认自带搜索，用户可手动选择自己安装的 Everything.exe；网络共享及已有映射网络目录使用限定目录遍历搜索。首次建立本地索引需要时间，可在搜索设置中查看引擎、索引就绪状态和范围。
- **预览**：内置预览与 QuickLook 可选择。Office 文档预览需要相应的已安装组件；图片、音视频格式取决于系统解码器。
- **右键**：支持经典系统菜单和 Windows 11 样式。Windows 11 样式按对象显示常用操作，可勾选首屏应用扩展。Shift+右键可直接使用经典菜单。
- **Listary**：安装和连接方式见[详细使用说明](docs/user-guide.md)及 `integrations/listary`。

## 0.4.0 更新

- 安装首页可展开“选择安装位置”，选择登录 Windows 时打开文件管理主窗口。新装默认关闭，升级保留原设置。
- Windows 10 的“此电脑”恢复系统常用文件夹，左侧按根节点分组并提供“库”入口。窗口保留 ZSDesk 状态栏的计数、操作提示和视图按钮，去除内层重复底栏。
- 顶部和侧边标签均支持右键打开标签菜单，右键空白处关闭当前页。
- Windows 11 样式的右键菜单按需加载，支持管理应用扩展、文件类型命令及动态子菜单。关闭导航树、取消菜单或结束窗口会话时会释放相应资源。

完整变化见[更新日志](CHANGELOG.md)。

## 0.3.18 更新

- 右键顶部标签关闭所点页，右键标签栏空白处关闭当前页，Shift+右键打开标签菜单。

- “右键菜单 → 优先显示常用命令”可在加载扩展前显示常用操作，完整菜单仍可从末项打开。
- 快捷键列表支持滚轮和键盘翻页，搜索快捷键设置在当前面板打开。
- 内置搜索降低大结果集分页和索引快照的峰值内存。安装包和便携包含 Listary 6、7.0 的当前目录插件。

## 0.3.17 更新

- 增加英文界面和语言设置，修复网络文件夹搜索、剪切图标变浅及搜索后导航。
- 分离鼠标观察与桌面绘制，减少图标完成后的重复重绘，修复索引空闲释放，限制空闲菜单进程和文件窗口线程。
- 增加文件管理器托盘开关与右侧收藏夹宽度调整，改善任务栏分组、远程文件剪贴板及安装升级退出。

- 个别环境中当前标签难以辨认时，可开启“≡ → 布局 → 当前标签增强对比”；默认关闭，不改变既有主题，增强模式使用中性色轮廓而非蓝色短线。
- 地址栏支持在当前本地目录启动 `cmd`、`cmd.exe`；网络目录使用 PowerShell 或 pwsh。
- “接管新出现的系统浏览窗口”可以独立开启：不设为默认文件管理器时，仅在文件管理窗口打开期间生效，最后一个窗口关闭后停止。
- 改善 Win+E 按键与窗口激活时序，以及连续右键点击时的菜单准备行为。
- 启动时每天最多检查一次更新，可在“关于”中关闭；发现新版本后由用户决定下载。下载自动匹配版本类型并核对 SHA-256，安装版可启动安装程序，便携版打开已校验的 ZIP 后手动替换程序，保留 `data`。
- 包含文件选择窗口、上传文件夹识别与外部目录定位的修复。
- 原选择窗口具有额外选择动作或自定义确认下拉时，保留完整原生选择器及其回调。
- 桌面图标拖动时按可见窗口避让，历史布局中的不可见项目不占用落点；从格子拖出保留实际抓取点。

## 反馈问题

请在 [Issues](https://github.com/qiu7824/zsdesk/issues) 中提供程序版本和版本类型、Windows 版本、触发步骤、预期结果和错误信息。右键问题同时注明菜单样式及相关第三方扩展。

修复提交、正式发布与反馈电脑上的复测分别记录；各项进展见[兼容性与反馈状态](docs/feedback-status.md)。

## 构建与许可证

主体使用 Rust 与 Win32/COM，文件浏览和文件操作复用 Windows Shell。构建步骤、依赖和打包参数见[使用与开发说明](docs/user-guide.md)。

“预览与操作 → 空格预览方式”默认使用内置预览，也可选择自行安装并运行的 QuickLook；QuickLook 不可用时自动使用内置预览，编辑文件名及输入路径时仍按普通文本输入处理。QuickLook 不随 ZSDesk 安装。

音视频速览支持 Windows 媒体组件可解码的格式，并提供播放、暂停和进度定位；不支持的编码可用默认播放器打开。快速搜索窗格可从应用菜单打开，也可在搜索设置中启用全局快捷键，支持 Enter 打开结果、打开文件位置及 Esc 关闭。“关于 ZSDesk”提供检查更新和正式发布页入口。

## 文件夹与应用接入

“≡ → 系统集成”提供不接管（按备份恢复系统设置）、增加右键入口和默认打开文件夹和磁盘。
操作仅涉及当前用户注册表；“此电脑”可由 ZSDesk 打开，其他系统虚拟文件夹保持原有默认处理方式。
默认接管同时登记文件夹和磁盘的 `open`、`explore` 动作，保存原始处理程序与隐藏标志，恢复时保留其他程序后续写入的设置。
每个文件窗口的已完成导航标签登记到系统窗口集合，双栏分别登记；系统文件定位请求在对应窗格选中项目，Explorer 重启后重新登记。
“接管新出现的系统浏览窗口”监听新出现的单标签文件夹与“此电脑”，尽早暂时隐藏来源窗口，确认目标位置及选区后才关闭。
选区准备最多额外等待 150 毫秒，隐藏期限为 800 毫秒；超时、转发失败或按住 Shift 时恢复来源窗口，独立守护负责异常恢复。
已有窗口、多标签窗口、状态已改变的窗口及文件打开/保存对话框不会被关闭。

通用文件定位通过系统窗口登记和新窗口转发处理，无需逐个登记应用。
“系统集成 → 文件位置转发”保留为可选兼容组件，可以发现和选择 Codex、微信及其他兼容的 x64 应用，
也可手动添加程序，然后一键启用所选应用。登录启动单独设置，默认关闭。
仅调用受支持 Windows 文件定位接口的应用可接入；程序身份和调用模块在本地校验。
应用升级或转发组件被占用时会提示重新发现或重启相应应用。

组件由源码构建，随安装包放在 `routing/`。默认不带应用绑定或个人路径；
启用时才在当前配置目录生成绑定。已有旧版配置可保留兼容转发。
多个配置目录使用独立窗口标识，避免将文件定位请求送到另一实例。
支持严格识别的系统 `explorer.exe` 文件导航进程启动；未知开关、调试或挂起启动等仍由系统处理。
少数程序通过辅助 DLL 打开文件夹，可在“补充程序组件”中明确选择该程序目录内的调用组件。
已加载旧组件的应用需要先关闭，再应用设置，最后重新打开；旧转发保持可用，不会强制结束应用。
组件和配置说明见 [native/routing/README.md](native/routing/README.md)。

全量版支持系统 FTP、SMB/UNC，以及映射/断开网络驱动器、添加网络位置。
`sftp://` 和 `ssh://` 地址需要另行安装 SSHFS-Win 与 WinFsp。

## 数据

默认目录为 `%APPDATA%\ZSDesk`。程序旁的 `portable.flag` 使用相邻 `data/` 目录，
`--profile-dir` 可指定独立配置目录。
地址栏输入 `pwsh`、`powershell`、`nu` 或 `nushell` 可在当前文件夹启动对应终端。

窗口布局、会话、搜索索引、应用绑定和系统接管备份仅保存于本机，
不包含在源代码、默认配置或发行包中。卸载保留个人数据，并仅恢复仍由当前安装拥有的系统集成。

## 功能边界

- 文件列表、文件操作和虚拟目录复用 Windows Shell；本程序不替换系统任务栏、Shell 服务或其他应用的打开/保存对话框。
- 标签页快照保存视图类型、图标大小、可见列顺序及宽度、排序、分组、焦点、滚动位置及最多 256 项选择（PIDL 总量 128 KiB）；不支持相应接口的虚拟位置保留原生默认行为。
- 文件名搜索按设置使用自带索引或 Everything，不建立文件内容索引；自带索引遵守开发缓存目录排除和读取权限，Everything 的范围与扩展语法由其索引设置决定。
- 应用接入覆盖可识别的文件定位接口，不承诺接管每个软件的全部打开方式；SFTP/SSH 依赖 SSHFS-Win 与 WinFsp。
- Windows 11 原生菜单及预览能力受系统版本和已安装扩展影响，未支持的菜单组件使用原版表现形式。

## 构建

需要 Windows x64、Rust MSVC 工具链、Visual Studio C++ 工具与 Windows SDK；
验证工具链为 Rust 1.99.0。打包使用 PowerShell 7，安装器需要 Inno Setup 6.3 或更新版本。
构建需要 Rust 1.89 或更新版本；持续集成使用 Rust 1.99。
VC Runtime 从 Visual Studio x64 Redist 目录获取。
本 fork **不随包集成 Everything 引擎**：默认使用内置索引搜索；用户可自行安装 Everything.exe，
在搜索设置中选择后作为可选后端（程序不分发、不校验其文件）。

ZSUI 按需启用原生窗口、虚拟列表、输入和快捷键等功能。其固定源码版本记录于
`packaging/zsui-revision.txt`，位于本仓库的同级 `zsui/` 目录。

```powershell
git clone https://github.com/qiu7824/zsdesk.git
git clone https://github.com/qiu7824/zsui.git
git -C zsui checkout (Get-Content zsdesk/packaging/zsui-revision.txt -Raw).Trim()
Set-Location zsdesk

$env:CARGO_TARGET_DIR = 'C:\Build\ZSDesk-target'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_PROFILE_TEST_DEBUG = '0'
cargo test --workspace --release --locked
cargo build --release --locked -p zsdesk-app

# 可选功能版本
cargo build --release --locked -p zsdesk-app --no-default-features
cargo build --release --locked -p zsdesk-app --no-default-features --features network

# 转发组件与发行版本
./native/routing/build.ps1 -OutputDir 'C:\Build\ZSDesk-routing' -BuildDir 'C:\Build\ZSDesk-routing-build'
./scripts/package.ps1 -WorkDir 'C:\Build\ZSDesk-package' -TargetDir $env:CARGO_TARGET_DIR `
    -RoutingDir 'C:\Build\ZSDesk-routing' `
    -InnoCompiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

打包器验证程序版本与 feature 身份，生成文件哈希清单，移除本机编译路径信息；
`-Editions full` 可选择部分版本，
`-RuntimeDir` 可指定 Visual Studio Redist 下的 CRT 目录。

本 fork 的自身代码使用 [MIT](LICENSE)（Copyright (c) 2026 tikey1，并保留上游
`Copyright (c) 2026 ZSDesk contributors`）。UI 层正从上游的 ZSUI（MPL-2.0）迁移到
[`ghboke/core-ui`](https://github.com/ghboke/core-ui)（MIT，Copyright (c) 2026 Core UI contributors）；
当前构建仍包含 ZSUI，因此其 MPL-2.0 义务对分发产物生效。MinHook 使用 BSD-2-Clause。
完整第三方署名（含两上游代码引用、ZSUI、Explorer Column View、rust-pinyin 等；Everything 仅作可选后端、未随包分发）见
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) 与
[packaging/licenses/NOTICE.txt](packaging/licenses/NOTICE.txt)。
