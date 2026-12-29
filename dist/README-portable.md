# WinRust 便携版

解压即用，数据随目录走。不写注册表外的系统目录，不污染 `%APPDATA%` / `%LOCALAPPDATA%`。

## 目录结构

```
WinRust\
├─ WinRust.exe        便携启动器（双击启动，无窗口，启动完即退出）
├─ setup.exe          系统级设置工具（首次安装、IFEO、计划任务等，需管理员）
├─ portable           便携模式标志文件（存在即激活便携路径）
├─ payload-map.txt    Program\ 下每个 exe 的路径与 SHA256（setup.exe 安装前逐个校验）
├─ setup.ini          静默安装选项文件（setup.exe auto 按此安装；GUI 改动后自动回写）
├─ Program\           全部 18 个运行程序（与安装器在 Program Files 下的布局一致）
│   ├─ topbar\          topbar.exe, reshell.exe, oxid-settings.exe, rusty-lyrics.exe
│   ├─ rust-explorer\   rust-explorer.exe, rs-shell.exe
│   ├─ rs-search\       rs.exe, rs-launcher.exe
│   ├─ rtaskmgr\        rtaskmgr-win32.exe, rs-du.exe
│   ├─ rust-settings\   rust-settings.exe, rs-wallpaper.exe
│   ├─ rust-shortcuts\  rust-shortcuts.exe
│   ├─ winrust-disk\    wiztree.exe
│   ├─ photoview\       photoview.exe
│   ├─ wintools\        wintools.exe
│   ├─ debloat\         debloat.exe
│   └─ purge\           purge.exe
└─ Data\              全部用户数据（首次启动自建）
   ├─ config\          共享配置：主题、语言、任务栏布局、launcher.txt 等
   ├─ user\            用户配置：快捷键、搜索规则、壁纸、快捷方式等
   ├─ local\           本地缓存：搜索索引、崩溃日志、rs-shell 日志等
   └─ setup\           setup.exe 的安装日志与回滚记录
```

## 使用

1. **双击 `WinRust.exe`**：启动壳层（rs-shell --overlay + reshell），启动完立即退出，不常驻。
2. **命令行**：
   - `WinRust.exe start` — 启动壳层
   - `WinRust.exe stop` — 停止壳层并恢复 Windows 原生任务栏
   - `WinRust.exe restart` — 重启壳层
   - `WinRust.exe status` — 查看壳层是否在运行
   - `WinRust.exe explorer` — 启动文件管理器
   - `WinRust.exe settings` — 启动设置
   - `WinRust.exe taskmgr` — 启动任务管理器
   - `WinRust.exe search` — 启动搜索
   - `WinRust.exe setup` — 启动系统级设置工具
3. **首次使用**：运行 `setup.exe`（需管理员）完成系统集成——创建计划任务、IFEO、快捷方式等，全部指向当前 `Program\` 目录。日志与回滚记录写入 `Data\setup\`。安装前它会按 `payload-map.txt` 校验 `Program\` 下的每个 exe，被改动或缺失的文件会让本次安装失败并回滚。
4. **升级**：整体替换 `Program\` 下的 exe，保留 `Data\` 即可。便携包不支持自动更新，设置里的更新开关不会显示。

## 静默安装（setup.ini）

`setup.exe auto`（需管理员）读取根目录的 `setup.ini`，按其中列出的组件完成安装——
无需任何交互，适合脚本/批量部署。每行一个组件名，`#` 开头为注释；wintools 的子工具
用 `wintools = notepad,calc` 列表（工具 ID：notepad/calc/regedit/events/devices/disks/player/notify）。
组件名：rust-search、rtaskmgr-win32、topbar、rust-explorer、wiztree、photoview、rust-settings、
rust-shortcuts、rust-explorer-app、wintools、debloat、purge。

- `native_desktop = off` 关闭原生桌面兼容模式，让 `rust-explorer` 接管资源管理器（需同时列出
  `topbar` 和 `rust-explorer`，安装后注销并重新登录）；`native_desktop = on`（默认）保留
  Windows Explorer 负责桌面，只叠加 WinRust 任务栏。

- `auto` 对每个组件**无条件**走完整安装（update 语义）：即使 marker 显示"已安装"，也会重建
  计划任务/进程/服务——可用来自愈"装了但集成丢了"的状态。
- `rust-explorer` 需要同文件里也列出 `topbar`。
- 结束后 `setup.exe auto` 会把实际安装状态回写到 `setup.ini`；GUI（`setup.exe` 无参数）应用更改后
  同样回写，所以 ini 始终反映当前状态。
- 不带参数的 `setup.exe` 仍显示正常的 setup 界面。


## 兼容模式

便携版默认启用 **NativeDesktop** 模式：保留 Windows Explorer 负责桌面与图标，
WinRust 的 topbar 任务栏和全部工具照常运行。这保证了 PecoFence、Nilesoft Shell、
Wallpaper Engine 等依赖原生桌面的软件正常工作。

如需关闭（让 rust-explorer 接管桌面），在 `setup.ini` 中加 `native_desktop = off` 并运行
`setup.exe auto`，或把注册表 `HKCU\Software\rs-shell\NativeDesktop` 设为 `0`，然后注销并重新登录。

## 非便携模式

删除根目录的 `portable` 标志文件，所有路径自动回退到原版行为（`%ProgramData%`、
`%APPDATA%`、`%LOCALAPPDATA%`），可与原版安装共存。
