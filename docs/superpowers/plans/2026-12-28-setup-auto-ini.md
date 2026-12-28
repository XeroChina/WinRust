# setup.exe auto / setup.ini 静默安装实现计划

日期：2026-12-28
状态：待实现（用户已批准方向，两个设计分叉已拍板）

## 需求（用户原话）

1. `setup.exe auto`（带 `auto` 参数）：直接根据**根目录下 `setup.ini`** 的选项完成**全部安装**——一键后台解决所有问题。
2. 不带参数：显示正常 setup 界面（现状保持），同时**根据用户选择自动更新 setup.ini**。

## 已拍板的设计决定

| 决定 | 用户选择 |
|---|---|
| purge（不可逆删除预装应用）能否被 auto 静默安装 | **完全跟随 ini**（ini 列 purge 就装，不加额外开关） |
| auto 是否兼做修复 | 用户表述核心诉求为"一键后台解决所有问题" → **auto 即修复**：对 ini 列出的每个组件一律执行完整 `install_plugin`（update 语义），重建任务/进程/服务，自愈"marker 在但运行时集成丢失"（2026-12-28 任务栏事故的根因场景） |

## 背景：现状与根因

- `setup.exe auto` 现在打印 usage 退出 2（`src/cli.rs:138` 的 match 词表无 `auto`）；二进制与源码中无任何 `setup.ini` 引用。
- CLI 已有的机器接口：`install <names>|all --yes [--wintools <list>]`、`install ... --dry-run --json`、`update <name> --yes`。
- GUI 的选择**不持久化**：`reset_selection()`（src/ui/state.rs:136）每次按系统现状重置。
- 任务栏事故根因（见记忆 portable-marker-vs-runtime-state）：marker 只表示"曾装成功"，运行时集成（任务/Run key/服务）可独立丢失；`install` 对已装组件跳过，`update` 才重建。这就是 auto 必须"即修复"的原因。

## 设计

### setup.ini 格式（根目录，ANSI/UTF-8 无 BOM 均可，行式，非 Win32 Profile API）

```
# WinRust 安装选项。setup.exe auto 按此文件安装；GUI 应用更改后自动回写。
# 每行一个组件名；wintools 的子工具用 wintools = 记事本,计算器 列表语法。
topbar
rust-search
rust-settings
photoview
wintools = 记事本,计算器
```

- 组件名 = `PLUGINS[].name`（rust-search / rtaskmgr-win32 / topbar / rust-explorer / wiztree / photoview / rust-settings / rust-shortcuts / rust-explorer-app / wintools / debloat / purge）。
- `wintools = <列表>` 语法复用 `WtSelection::parse_list`（common/src/wintools.rs:156），与 `--wintools` 参数同源，**列表用规范英文工具 ID**（notepad/calc/regedit/events/devices/disks/player/notify），不支持中文名。
- 注释行 `#`、空行跳过；未知行 → 报错列出该行（沿用 `unknown_plugin` 的多语言风格）。
- `rust-explorer` 在 ini 中列出时**必须同时列出 topbar**（其安装有硬依赖检查，auto 前置校验给出明确错误而不是装到一半失败）。

### 新增纯逻辑模块：`src/autoini.rs`（[[test]] 目标，std + winrust-common，ADR-0001 合规 <300 行）

测试目标是独立 crate（gotchas.md），**无法引用 main.rs 的 PLUGINS**——组件名表由调用方传入，测试自建小表：

```rust
pub struct AutoIni { pub names: Vec<usize>, pub wintools: Option<WtSelection> }
pub fn parse(text: &str, names: &[&str]) -> Result<AutoIni, String>; // names[i] 即组件 i 的名字；返回的 Vec<usize> 按表序去重
pub fn render(names: &[&str], installed: &[bool], wt: WtSelection) -> String; // 按表序输出已装组件，注释头
```

- `parse` 负责：行 → 组件名索引（复用 `selection::install_order` 的排序去重语义）、`wintools = ...` 列表、rust-explorer 依赖预检、未知行报错带行号。
- `render` 负责：当前安装状态 + wintools 选择 → 确定性 ini 文本（注释头 + 已装名字按表序 + wintools 行）。
- 测试先行（TDD）：解析合法文件、未知组件名带行号报错、依赖缺失、空文件、注释行、wintools 列表往返（parse(render) 幂等）、render 的确定性输出（表序）。

### CLI：`src/cli.rs` 新增 `auto` 词

```rust
["auto"] if yes => auto_install(),        // setup.exe auto --yes（或 auto 内部视为已确认）
["auto"] => auto_dryrun_then_yes(),       // setup.exe auto：打印将安装的清单后继续（一键语义，不再要 --yes）
```

实际分发（简化为单分支）：

- `["auto"]` → `auto_run()`：
  1. 找 ini：exe 旁 `setup.ini`（便携 = `portable_root()/setup.ini`，非便携 = exe 目录）。不存在 → 打印模板 + 提示，退出 2（**不静默装默认**，避免"丢一个文件就装了一堆"）。
  2. `autoini::parse` → 失败打印带行号的错误，退出 2。
  3. 对每个组件执行 `install_plugin(i)`（**无条件，即 update 语义**——这是"即修复"）。逐个执行，一个失败不中断其余（沿用 install 循环的 failed 收集），最后汇总：exit 0 全成功 / 1 有失败。
  4. wintools 列表：`set_wt_target(sel)` 后 install_plugin 走既有路径。
  5. 结束后把**实际安装状态**回写 ini（`autoini::render`），保证"ini = 系统状态"。
- usage 字符串加 `| auto`，`preview::install_args` 不需要动（auto 不带 --dry-run/--json）。
- purge 无额外拦截（用户已拍板"完全跟随 ini"）。

### GUI 回写：`src/ui/actions.rs` 的 `apply_steps` 完成处

- `apply_steps` 跑完所有步骤后（Ok 与 Err 都要写——GUI 的失败列表不影响其他组件已生效的事实）：收集 `rows()` 每个组件的 `INSTALLED[i]`（`refresh()` 已更新）+ `wt_selected()` → `autoini::render` → 写 exe 旁 `setup.ini`。写失败进 `soft()`（不阻塞完成页显示）。
- 不写 `PICK`/`STALE` 相关内容：ini 只表达"装了什么"，不表达"要不要更新"。
- **不回写卸载结果为"从 ini 删除"以外的语义**：ini 反映最终状态（卸载掉的组件自然不出现在文件里）。

### 便携包发布：`scripts/pack-portable.ps1`

- 打包时在 pack 根写一个带注释的默认 `setup.ini`（模板：默认勾选组 = `install all` 的默认集合，即 topbar/rust-search/rtaskmgr-win32/wiztree/photoview/rust-settings/rust-shortcuts——**不含 rust-explorer、wintools、debloat、purge**，与 GUI 首次默认一致）。用户改文件即可定制 auto 行为。

### 文本与文档

- 新用户可见文本走 `t!`/`tf!` 全语言（参照 `wt_warning` 等现有多语言行的写法）。
- `README*.md` 多语言同步改（AGENTS.md 规则）：便携版 README 增补 setup.ini 一节（dist/README-portable.md 已有结构，加"静默安装"小节）。
- `dist/README-portable.md` 的命令行清单加 `WinRust.exe setup` 旁注 setup.ini 用法一行。

## 实现顺序（TDD，红绿循环节奏，构建走 CI——本机无 cargo）

### Task 1: autoini.rs 纯逻辑模块

**交付**：`src/autoini.rs`（[[test]] 目标，std + winrust-common，ADR-0001 合规 <300 行）+ 根 `Cargo.toml` 登记测试目标。TDD：测试先红后绿。

**测试先行**：`#[cfg(test)]` 模块内写：合法文件解析、未知组件名带行号报错、rust-explorer 无 topbar 依赖预检、空文件、注释行、wintools 列表往返（parse(render) 幂等）、render 的确定性输出（PLUGINS 表序）。

**红灯提交**：autoini.rs 只有 `parse`/`render` 的占位实现（`unimplemented!()`，参数用 `let _ = ...` 消耗、此阶段不导入 `tf`，保证编译干净），提交，推送，CI 确认按预期失败——**失败必须是测试因占位实现 panic，不是编译错误**（CI 是 clippy `-D warnings`）。

**绿灯提交**：实现 parse/render，CI 绿。

### Task 2: CLI auto 词 + auto_run 主循环

**交付**：`src/cli.rs` 新增 `["auto"]` 分支（usage 同步加 `| auto`）。

**行为**：
1. ini 定位：便携 = `portable_root()/setup.ini`，非便携 = exe 目录。不存在 → 打印模板 + 提示，退出 2。
2. `autoini::parse` → 失败打印带行号错误，退出 2。
3. 对每个组件**无条件**执行 `install_plugin(i)`（update 语义，自愈运行时集成丢失）。一个失败不中断其余，最后汇总退出码（0 全成功 / 1 有失败）。
4. wintools 列表：`set_wt_target(sel)` 后走既有路径。
5. 结束后用 `autoini::render` 按实际安装状态回写 ini。
6. purge 无额外拦截（用户拍板：完全跟随 ini）。

**验证**：CLI 无法本地验证；用编译 + 单测覆盖 ini 定位的可测纯函数（exe 目录/portable_root 的拼接逻辑抽小函数 + 测试）。CI 绿后做提权运行时验证（Task 5 统一做）。

### Task 3: GUI 回写 + 便携包默认 ini

**交付**：`src/ui/actions.rs` 的 `apply_steps` 完成后（Ok/Err 都要）：收集 `rows()` 的 `INSTALLED[i]` + `wt_selected()` → `autoini::render` → 写 exe 旁 `setup.ini`；写失败进 `soft()`。`scripts/pack-portable.ps1` 打包时写带注释的默认 `setup.ini`（默认组 = topbar/rust-search/rtaskmgr-win32/wiztree/photoview/rust-settings/rust-shortcuts，不含 rust-explorer/wintools/debloat/purge）。

### Task 4: 文本与文档

**交付**：新用户可见文本走 `t!`/`tf!` 全语言；`README*.md` 多语言同步（便携版 README 增 setup.ini 一节 + `WinRust.exe setup` 命令清单加一行）；跑 zh-TW 检查与 ADR 行数检查。

### Task 5: 部署与端到端验证

**交付**：CI 全绿后下载新 setup.exe → 替换 `D:\Output\WinRust\setup.exe` → 提权运行逐项验证（沿用 `work\verify-setup-auto\` 的捕获方法）：

| 场景 | 预期 |
|---|---|
| `setup.exe auto`（ini 含 topbar），重复运行 | 每次都完整执行（update 语义），日志"已更新"，任务/进程完好 |
| 人为删 `\topbar` 任务后 `setup.exe auto` | 任务重建（自愈，复现 12/28 事故场景）|
| ini 写 purge | purge 执行（用户授权完全跟随 ini）|
| ini 未知组件名 | 退出 2，错误指明行号 |
| ini 缺失 | 退出 2 + 模板提示，无系统更改 |
| GUI 改选后应用 | setup.ini 内容与最终状态一致 |
| ini 列 rust-explorer 不列 topbar | 前置报错 |

## 风险与边界

- **auto 的"无条件重装"对 purge 的意义**：purge 已装时重装 = 重跑删除（幂等但再次不可逆）。用户已明确授权"完全跟随 ini"；文档里写明。
- **并发**：auto 与 GUI 同时跑无保护（现状 CLI 也没有）；BUSY 锁只在 GUI 内部。文档注明"auto 运行时不要同时操作 GUI"。风险低，暂不加锁（简单优先）。
- **ini 编码**：`fs::read_to_string` 处理 UTF-8 无 BOM；pack-portable.ps1 用 WriteAllLines 无 BOM 写默认文件（项目已有先例）。组件名与工具 ID 均为 ASCII，编码依赖只在注释行上。
- **300 行上限**：autoini.rs 纯逻辑约 150-200 行含测试；cli.rs 已超限（GRANDFATHERED），只增不重排。
- **`auto` 与 `--lang` 组合**：`--lang` 已是全局参数（cli.rs:109），auto 继承，无需额外处理。
