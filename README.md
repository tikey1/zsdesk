**AI 修改**：自己做着玩（经 AI 辅助修改的 fork）。

# ZSDesk

> **Fork 说明**：本仓库是 [`qiu7824/zsdesk`](https://github.com/qiu7824/zsdesk) 的 fork（已同步至 v0.5.8），
> 目标为把 UI 从 ZSUI 迁移到 [`ghboke/core-ui`](https://github.com/ghboke/core-ui)、将图片预览与
> GuoheView强关联，并采用 Windows 10 / WinUI 3 / Fluent 风格；
> 仅构建 x86-64、仅保留文件管理器（桌面格子功能已物理删除）。Core UI 通道的业务装配
> （`--core-ui` 开关、32 句柄重建协议、D14 系统强调色注入、页面/文件列表/导航树/Shell 桥）
> 已完成，`--app-*` 观感令牌扩展见 [README-FORK.md](README-FORK.md) 的「观感补强」小节。
> 当前构建仍包含 ZSUI（MPL-2.0）依赖（M3 替换未完成）；本轮 CI 尚未运行，
> 编译/测试/打包结论以 CI job/step conclusion 为准，详见 [README-FORK.md](README-FORK.md)。

Windows 原生多标签文件管理器，使用 Rust、Win32/COM、Direct2D 和 DirectWrite。
把项目目录收进同一个窗口，用双栏整理素材，用空格预览文件。文件列表沿用 Windows Shell，保留系统缩略图、拖放和右键扩展。

**[下载最新版](https://github.com/qiu7824/zsdesk/releases/latest)**　·　[蓝奏云镜像](https://www.ilanzou.com/s/KuVyHor8O)　·　[使用手册](docs/user-guide.md)　·　[更新日志](CHANGELOG.md)　·　[反馈问题](https://github.com/qiu7824/zsdesk/issues)

支持 Windows 10 1809 及以上版本和 Windows 11，需 x64 系统。界面支持简体中文和英文。

## 选择下载方式

| 使用场景 | 推荐下载 |
| --- | --- |
| 第一次安装 | 在[最新发行版](https://github.com/qiu7824/zsdesk/releases/latest)下载 `full-x64-setup.exe` 结尾的安装包 |
| 只想解压试用 | 在[最新发行版](https://github.com/qiu7824/zsdesk/releases/latest)下载 `full-x64.zip` 结尾的便携包，解压后运行 `ZSDesk.exe` |
| 已经装过 ZSDesk | 在「关于 ZSDesk」中检查更新，或到[发布页](https://github.com/qiu7824/zsdesk/releases/latest)下载原版型的安装包 |

| 版本 | Cargo features | 功能 |
|---|---|---|
| 全量版 | `network` | 文件管理器功能，本 fork 默认且唯一构建版本 |

全量版提供小于 5 MB 的完整离线安装包（`-full-x64-offline-setup.exe`，源码随上游保留、本 fork 的 CI 不产出），可安装到空目录。
本 fork 仅产出便携 ZIP（`ZSDesk-<版本>-full-x64.zip`），解压后运行 `ZSDesk.exe`，保留整个程序目录和 `data` 配置目录。

便携版升级前请退出程序，保留原有的 `data` 和 `portable.flag`。

## 第一次使用

1. 按 **Ctrl+L** 输入路径，按 **Ctrl+T** 新建标签。用鼠标中键点击文件夹也能在新标签中打开。
2. 按 **Ctrl+D** 收藏当前目录。点收藏文件夹图标或分类打开下拉菜单，滑过相邻书签即可切换。点击文件夹名称可直接打开。
3. 在右下角切换双栏，把来源目录和目标目录并排打开。选中文件后按 **空格** 快速预览，按 **Alt+P** 打开右侧预览窗格。
4. 按 **Ctrl+F** 搜索。右键搜索结果选择「打开所在文件夹」，可以回到原目录并选中该项。

## 按使用习惯调整

从窗口右上角的 **≡** 打开设置。下表列出当前源码中的可选功能，默认关闭。已发布版本提供的功能以[发布说明](https://github.com/qiu7824/zsdesk/releases/latest)为准。

| 想做什么 | 设置位置 |
| --- | --- |
| 查看文件属性、视频帧速率和文件夹内容摘要 | 预览与操作 → 悬停显示文件信息 |
| 在多标签窗口中选择另存位置和文件类型 | 系统集成 → 接管另存为窗口（多标签） |
| 选中文件后用 Filee 转换 | 系统集成 → Filee 格式转换，启用后用右键或 Ctrl+Shift+E |
| 按文件、文件夹和空白处设置右键命令 | 右键菜单 → 自定义常用命令… |
| 关闭最后一个文件窗口时停止后台接管和全局搜索快捷键 | 布局 → 关闭最后一个文件窗口时退出后台 |
| 减少文件列表左侧留白，调整行距和四周边距 | 布局 → 文件列表布局，也可从命令栏「查看」进入 |
| 在命令栏直接切换名称、日期、类型和大小排序 | 布局 → 排序与文件夹标记 → 命令栏显示快捷排序 |
| 按宽度和高度整理图片、视频 | 布局 → 排序与文件夹标记 → 图片与视频分辨率排序 |
| 把常用子文件夹放在列表上方，或给文件夹加颜色标记 | 布局 → 排序与文件夹标记 → 置顶常用文件夹 / 在列表中显示颜色标记 |
| 在缩略图名称下查看目录总大小 | 布局 → 排序与文件夹标记 → 在缩略图下显示文件夹大小 |
| Ctrl + 左键单击文件夹，新开一个标签 | 标签页 → Ctrl + 左键单击文件夹新建标签页 |
| 用 WebDAV 手动同步收藏、分类、设置 | 配置目录 → [WebDAV 同步](docs/user-guide.md#webdav-同步) |

右键收藏分类或收藏文件夹可设置书签颜色。书签栏默认使用浏览器式下拉，子分类在原处打开，按 **Backspace** 返回上一级。 右键收藏栏空白处，选择「导出收藏」保存为 HTML，或选择「导入收藏」合并到当前收藏。

开启后，可在文件夹右键菜单中置顶或设色。分辨率排序使用本机可读取的媒体属性，模型缩略图取决于对应格式的 Windows 缩略图提供程序。

<details>
<summary>更多常用设置与快捷键</summary>

| 操作 | 入口 |
| --- | --- |
| 关闭标签 / 恢复最近关闭的标签 | Ctrl+W / Ctrl+Shift+T |
| 更改缩略图大小 | Ctrl+滚轮 |
| 分别设置收藏、导航树、文件列表的打开方式 | 标签页 → 默认在新标签页中打开 |
| 移动快速访问中的固定目录 | 布局 → 导航窗格选项 → 显示图钉并自定义快速访问顺序 |
| 清理旧文件和应用缓存 | 命令栏「…」→ 空间清理。可在「清理规则」中启用扩展应用缓存和旧日志 |
| 更改系统默认文件管理器 | 系统集成 → 默认打开文件夹、磁盘和此电脑。选择「不接管系统资源管理器」可恢复 |
| 切换到英文 | ≡ → Language → English |

- 安装首页可展开“选择安装位置”，选择登录 Windows 时打开文件管理主窗口。新装默认关闭，升级保留原设置。
- Windows 10 的“此电脑”恢复系统常用文件夹，左侧按根节点分组并提供“库”入口。窗口保留 ZSDesk 状态栏的计数、操作提示和视图按钮，去除内层重复底栏。
- 顶部和侧边标签均支持右键打开标签菜单，右键空白处关闭当前页。
- Windows 11 样式的右键菜单按需加载，支持管理应用扩展、文件类型命令及动态子菜单。关闭导航树、取消菜单或结束窗口会话时会释放相应资源。

空间清理会先列出候选项，经确认后移入回收站。文件管理器里的「快速删除」是独立选项，默认关闭，开启后执行的是不可撤销的永久删除。

</details>

## 反馈与支持

**QQ 反馈群　1081902270**　·　[提交 Issue](https://github.com/qiu7824/zsdesk/issues/new)　·　[查看已有反馈](https://github.com/qiu7824/zsdesk/issues)

反馈时请附上 ZSDesk 版本、Windows 版本、操作步骤和实际结果。截图前请遮挡私人路径和文件名。

<details>
<summary>赞赏支持</summary>

如果 ZSDesk 帮你节省了时间，欢迎给项目点一颗 Star，也可以自愿赞赏支持开发。

![支付宝、微信和 QQ 赞赏码](docs/images/donate.png)

</details>

## 开发与许可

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
完整第三方署名（含两上游代码引用、ZSUI、Explorer Column View、rust-pinyin 等；fluent-rust 仅作纯算法与工程纪律参照、零代码复制；Everything 仅作可选后端、未随包分发）见
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) 与
[packaging/licenses/NOTICE.txt](packaging/licenses/NOTICE.txt)。
