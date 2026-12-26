# WinRust 便携版

解压即用，数据随目录走。不写注册表外的系统目录，不污染 `%APPDATA%` / `%LOCALAPPDATA%`。

## 目录结构

```
WinRust\
├─ WinRust.exe        便携启动器（双击启动，无窗口，启动完即退出）
├─ setup.exe          系统级设置工具（首次安装、IFEO、计划任务等，需管理员）
├─ portable           便携模式标志文件（存在即激活便携路径）
├─ payload-map.txt    Program\ 下每个 exe 的路径与 SHA256（setup.exe 安装前逐个校验）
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
4. **升级**：整体替换 `Program\` 下的 exe，保留 `Data\` 即可。

## 兼容模式

便携版默认启用 **NativeDesktop** 模式：保留 Windows Explorer 负责桌面与图标，
WinRust 的 topbar 任务栏和全部工具照常运行。这保证了 PecoFence、Nilesoft Shell、
Wallpaper Engine 等依赖原生桌面的软件正常工作。

如需关闭（让 rust-explorer 接管桌面），在 `Data\config\launcher.txt` 中添加
`# native_desktop off` 注释行，然后在 rust-settings 中手动切换。

## 非便携模式

删除根目录的 `portable` 标志文件，所有路径自动回退到原版行为（`%ProgramData%`、
`%APPDATA%`、`%LOCALAPPDATA%`），可与原版安装共存。
