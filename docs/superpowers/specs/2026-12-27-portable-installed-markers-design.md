# Portable plugin installation markers

## Context

An actual portable `setup.exe install topbar --yes` exited successfully without installing anything. In a portable pack, `Program\` ships the plugin exe, so file-based `PLUGINS[].installed` checks report true before the plugin has registered its shell integration, tasks, or file associations. The installer therefore short-circuits with “already installed.” The user selected an installation marker as the state source.

## Approved approach

In portable mode, store one marker per successfully integrated plugin under `<pack>\Data\installed\<plugin-name>`. A plugin is installed iff its marker exists. Write the marker only after the plugin install callback succeeds; remove it only after uninstall succeeds. Native/system installs keep their current per-plugin checks. `Program\` remains immutable package payload across uninstall.

Use this portable-aware check for all file-based plugin entries and rust-explorer’s custom check. Keep rtaskmgr’s IFEO-based native check, which observes real system integration rather than the shipped executable. Portable rollback must use the marker state and clear markers for successful uninstalls.

## Boundaries

- A missing marker in an old portable pack means “not installed,” allowing setup to apply integrations on first run.
- The marker is state only; it is never a code path, executable path, or authorization to run package contents.
- A failed install does not create a marker; a failed uninstall keeps its marker so the operation remains retryable.
- Non-portable installation behavior is unchanged.
- This change does not automatically install every plugin; the user still chooses which integrations to install.

## Verification

Add tests first for marker absence/presence, native-check passthrough outside portable mode, and marker deletion after uninstall state transitions. Run the focused test target, `scripts/check.ps1 -p plugin-launcher`, zh-TW and ADR checks, then the full GitHub Actions build (x64 and ARM64). Finally test a complete xero3 portable pack: a shipped topbar exe without a marker reports not installed; installing creates the marker and topbar integration; repeating install reports already installed; uninstall removes the marker without deleting `Program\topbar\topbar.exe`; reinstall succeeds. Repeat a registration case for photoview or wintools.
