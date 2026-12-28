# 便携插件安装标记实现计划

> **面向 AI 代理的工作者：** 按任务逐项执行；每个行为先写失败测试，再实现。该计划基于已讨论的设计 `docs/superpowers/specs/2026-12-27-portable-installed-markers-design.md`，并计入当前工作树已有的未提交草稿。

**目标：** 便携 setup 根据 `Data\installed\<plugin>` 判断集成状态，避免把包预置的 exe 当成已安装，同时保留普通系统安装的现有判据。

**架构：** 在 installer 的小型 `installed.rs` 模块集中处理 portable-aware 状态判定和 marker I/O；`install_plugin`/`uninstall_plugin` 在插件操作成功的边界维护 marker。PLUGINS 的文件型判断与 rust-explorer 自定义判断改为便携标记判断；普通安装继续调用原生检查。

**技术栈：** Rust 2024、现有 `winrust-common::portable` 路径 helper、独立 Cargo `[[test]]` 目标；不新增依赖。

**规格：** `docs/superpowers/specs/2026-12-27-portable-installed-markers-design.md`

## 全局约束

- 标记只存于 `<root>\Data\installed\<plugin>`；`Program\` 内 exe 的存在不代表已安装。
- 安装 callback 成功后才创建标记；callback 失败不创建标记。
- 卸载 callback 成功后才移除标记；卸载失败保留标记。
- 非便携模式的 `installed()` 结果维持当前行为。
- `rtaskmgr-win32` 的 IFEO 判据保留；rust-explorer 的中断恢复状态不得被预置 exe 的存在掩盖。
- 便携 rollback 使用 marker，但 rust-search 的 journal-only 残留恢复路径必须保留。
- 首次安装成功但 marker 写入失败时，不得返回成功并让集成处于不可见状态；应回滚首次集成并返回错误。更新时已有 marker 应保留，不因重复写入失败而丢失状态。
- 不改变系统安装器或自动更新行为。

## 文件与职责

- `src/install/installed.rs`：纯状态策略、可注入目录的 marker path/write/remove、插件名常量及独立测试（当前有未提交草稿，需先补 TDD 覆盖）。
- `common/src/portable.rs`：`Data\installed` 目录 helper（当前已有未提交草稿）。
- `src/install/mod.rs`：安装/卸载 marker 生命周期与便携 leftovers 判定（当前有未提交接线，需处理写入失败和 rust-search journal 例外）。
- `src/main.rs`：10 个文件型状态闭包使用 portable-aware helper（当前已有未提交改动）。
- `src/install/explorer/mod.rs`：`rx_installed` 使用 marker，同时保留 AutoRestartShell snapshot 的中断恢复判定（当前改动需要修正 portable 分支）。
- `Cargo.toml`：`install-installed` 独立测试目标（当前已有未提交项）。

## 审查重点（Review Focus）

- 旧便携包没有 marker，但 `Program\` 预置 exe 齐全：所有相关插件显示未安装，首次安装能运行。
- 首次安装 callback 成功但 marker 写入失败：回滚集成并报错；更新时已存在 marker 不会被破坏。
- callback 安装失败：没有 marker；callback 卸载失败：marker 保留。
- 成功卸载后 marker 消失，但 `Program\` 包内 exe 保留；重装可以成功。
- `rollback` 的便携 leftovers 不被包目录误导；rust-search 的 journal-only 状态、rust-explorer 的 AutoRestartShell snapshot 仍可恢复。

---

### 任务 1：先为状态策略与 marker I/O 写测试

**文件：**
- 修改：`src/install/installed.rs`
- 测试目标：`Cargo.toml` 的 `install-installed`

- [ ] **步骤 1：添加失败测试**

添加独立纯测试策略函数 `portable_state(portable, marker_exists, native_installed)` 的行为测试：

```rust
assert!(!portable_state(true, false, true));  // 包内 exe 存在但无 marker，仍未安装
assert!(portable_state(true, true, false));   // portable marker 决定已安装
assert!(portable_state(false, false, true));  // 普通安装采用 native 状态
assert!(!portable_state(false, true, false));
```

为以 `&Path` 根目录注入的 marker helper 添加文件系统测试：空目录初始未安装；创建 marker 后已安装；删除后未安装；写入失败返回 `Err` 且不产生 marker。测试使用唯一临时目录和 Drop 清理，不修改全局 `WINRUST_PORTABLE_DIR`。

- [ ] **步骤 2：运行测试确认失败**

运行：`cargo test --locked --test install-installed`
预期：因 `portable_state` 与可注入 marker helper 尚不存在而编译失败。

- [ ] **步骤 3：实现测试所需纯函数/helper**

在 `installed.rs` 增加：`portable_state(bool, bool, bool) -> bool`、`marker_path(root: &Path, name: &str) -> PathBuf`、`write_marker_in(root: &Path, name: &str) -> io::Result<()>`、`remove_marker_in(root: &Path, name: &str) -> io::Result<()>`。运行时 helper 复用这些纯/可注入函数；marker 是空文件，写入对已存在 marker 幂等。

- [ ] **步骤 4：运行测试确认通过**

运行：`cargo test --locked --test install-installed`
预期：策略和 marker 文件测试全部 PASS。

- [ ] **步骤 5：Commit**

提交状态逻辑与测试。

### 任务 2：安装与卸载的 marker 生命周期

**文件：**
- 修改：`src/install/installed.rs`
- 修改：`src/install/mod.rs`
- 测试：`install-installed`

- [ ] **步骤 1：为失败语义补测试**

覆盖 marker 已存在时重复写入保持已安装；marker 写入失败返回错误；删除不存在 marker 幂等成功。安装器调用点遵循：首次安装标记失败时调用该插件既有 `uninst()` 回滚并返回错误；已安装更新时不得删除已有 marker。

- [ ] **步骤 2：运行测试确认预期失败**

运行：`cargo test --locked --test install-installed`
预期：幂等/失败语义测试至少一项失败。

- [ ] **步骤 3：接入成功/失败边界**

`install_plugin`：callback 成功后才写 marker。portable 首次安装 marker 写入失败时调用 `uninst()`，记录回滚错误并返回 marker 写入错误；若安装前 `was == true`，不重新创建或覆盖现有 marker。普通安装不读写 marker。

`uninstall_plugin`：仅 `uninst()` 成功后移除 marker；失败保持 marker。

- [ ] **步骤 4：修复 leftovers 规则**

portable 下先按 marker 判定；额外保留 rust-search 的 `Program\WinRust\journal\rust-search.txt` journal-only 例外。rust-explorer 的 AutoRestartShell snapshot 作为恢复证据，与 marker 合并，确保无 marker 的中断状态仍可卸载恢复。

- [ ] **步骤 5：运行 focused tests**

运行：`cargo test --locked --test install-installed`
预期：全部 PASS。

- [ ] **步骤 6：Commit**

提交 installer 生命周期接线。

### 任务 3：接入 PLUGINS 与 rust-explorer 状态判定

**文件：**
- 修改：`src/main.rs`
- 修改：`src/install/explorer/mod.rs`
- 测试：`src/install/installed.rs`

- [ ] **步骤 1：先添加名称映射测试**

测试覆盖 11 个 marker 名：10 个文件型插件（rust-search、topbar、wiztree、photoview、rust-settings、rust-shortcuts、rust-explorer-app、wintools、debloat、purge）以及 rust-explorer。断言每个名称非空、唯一，并与 PLUGINS 项名称一致。

- [ ] **步骤 2：运行测试验证**

运行：`cargo test --locked --test install-installed`
预期：若 marker 常量或映射缺项/重复，测试 FAIL。

- [ ] **步骤 3：改状态闭包**

10 个文件型插件闭包调用 `install::is_installed(NAME_CONST, || original_file_check)`；`rtaskmgr-win32` 的 `tm_installed` 保持不变。`rx_installed`：非 portable 保留现有 exe/snapshot 判据；portable 使用 `marker(rust-explorer) || snapshot_present`，不能仅以包内 exe 判已安装。

- [ ] **步骤 4：审查所有状态消费者**

检查 `refresh()`、CLI install/update/uninstall、依赖解析、`rollback()`、`updater_sync()` 及 `update/apply.rs` 对 `(p.installed)()` 的使用，确认它们均获得 portable marker 语义；确认 check-zh-tw 的 PLUGINS 行解析不受 name 常量影响。

- [ ] **步骤 5：运行 focused tests**

运行：`cargo test --locked --test install-installed`
预期：全部 PASS。

- [ ] **步骤 6：Commit**

提交判定闭包接线。

### 任务 4：完整验证与端到端安装

**文件：**
- 按前述任务；不额外扩展范围。

- [ ] **步骤 1：运行仓库静态检查**

运行：`python -X utf8 scripts/check-zh-tw.py`、`python -X utf8 scripts/check-adr-lines.py`、`git diff --check`。
预期：翻译错误 0、ADR 超限文件 0、diff 无空白错误。

- [ ] **步骤 2：运行本地 Rust 检查**

运行：`cargo test --locked --test install-installed` 和 `powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -p plugin-launcher`。
预期：PASS。当前环境先前未检测到 cargo/rustc；若仍不可用，明确标为未执行，不能宣称通过。

- [ ] **步骤 3：检查最终差异**

核对改动只涉及 marker 状态，不改变普通安装判据、自动更新、payload hash 校验和卸载不删 `Program\` 的行为。

- [ ] **步骤 4：推送并检查 CI**

检查 GitHub Actions x64、ARM64 jobs 全绿；失败时先读取 CI 错误日志再处理。

- [ ] **步骤 5：用完整、未损坏的 xero3 包实际验证**

管理员确认后验证：预置 topbar exe + 无 marker => 未安装；安装成功 => marker 与系统集成状态出现；重复安装 => 已安装；卸载成功 => marker/系统集成移除但 `Program\topbar\topbar.exe` 留存；重装成功。再选 photoview 或 wintools 验证文件关联注册。
