//! Portable mode: when a `portable` marker file sits next to the programs, every
//! config, cache, log and exe lives inside that folder and nothing is written to
//! the system directories. Without the marker the paths are the original ones,
//! so deleting the marker returns a plain install.
//!
//! The layout a portable pack has:
//!
//! ```text
//! <root>\
//!   portable            marker file (or portable.txt): activates portable mode
//!   WinRust.exe         launcher (built from plugins/portable-launcher)
//!   setup.exe           system integration, runs the installers
//!   payload-map.txt     each exe's subfolder under Program\ and its SHA256 (setup.exe checks it)
//!   Program\            all WinRust exes, same subfolders as Program Files
//!   Data\               all user data, created on first use
//!     config\           was %ProgramData%\WinRust\*
//!     user\             was %APPDATA%\WinRust\* and the %APPDATA%\winrust-*.txt files
//!     local\            was %LOCALAPPDATA%\WinRust\*, rs-search, rs-shell, reshell, ...
//!     setup\            the installer's journal and log
//! ```
//!
//! Detection looks for the marker in the exe's own folder (the launcher at the
//! root), up to two parents above it (a program in `Program\<name>\`), or
//! `WINRUST_PORTABLE_DIR` pointing at the root directly, for tests and for a
//! launcher that wants to name a specific pack.

use std::path::{Path, PathBuf};

/// Names of the marker file: any one of these activates portable mode.
const MARKERS: &[&str] = &["portable", "portable.txt"];

/// True when the marker is found next to the running exe or in its parent folder.
pub fn is_portable() -> bool {
    portable_root().is_some()
}

/// The root folder of a portable pack, or `None` when not portable.
///
/// Checked in order: the exe's own directory and up to two parents (a program in `Program\<name>\` sits two
/// levels below the pack root), then `WINRUST_PORTABLE_DIR`.
pub fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;
    find_root(exe_dir).or_else(|| {
        let dir = PathBuf::from(std::env::var_os("WINRUST_PORTABLE_DIR")?);
        MARKERS.iter().any(|m| dir.join(m).is_file()).then_some(dir)
    })
}

fn find_root(start: &Path) -> Option<PathBuf> {
    start.ancestors().take(3).find(|dir| MARKERS.iter().any(|m| dir.join(m).is_file())).map(Path::to_path_buf)
}

/// The folder holding the WinRust exes: `<root>\Program` in portable mode, the
/// real Program Files otherwise.
pub fn program_dir() -> PathBuf {
    portable_root().map_or_else(
        || PathBuf::from(crate::launch::program_files_dir()),
        |root| root.join("Program"),
    )
}

/// `<root>\Data\config`: the shared look-and-bar settings that were `%ProgramData%\WinRust`.
/// `None` when not portable and the caller needs the original path itself.
pub fn config_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("Data").join("config"))
}

/// `<root>\Data\user`: the per-user files that were `%APPDATA%\WinRust` and `%APPDATA%\winrust-*.txt`.
pub fn user_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("Data").join("user"))
}

/// `<root>\Data\local`: the local caches that were `%LOCALAPPDATA%\WinRust`, `rs-search`,
/// `rs-shell`, `reshell` and the rest.
pub fn local_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("Data").join("local"))
}

/// `<root>\Data\setup`: the installer's journal and log.
pub fn setup_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("Data").join("setup"))
}

/// `<root>\Data\installed`: one marker file per installed plugin. In a portable pack the exes sit in
/// `Program\` whether or not a plugin is installed, so the installed state is tracked here instead.
pub fn installed_dir() -> Option<PathBuf> {
    portable_root().map(|root| root.join("Data").join("installed"))
}

/// A WinRust program exe by its relative path below Program Files (`rust-explorer\rust-explorer.exe`):
/// `<root>\Program\<rel>` in portable mode, `<ProgramFiles>\<rel>` otherwise. `Some` when the file exists.
pub fn find_program(rel: &str) -> Option<PathBuf> {
    let dir = program_dir();
    let path = dir.join(rel);
    path.is_file().then_some(path)
}

/// The config file that was `%ProgramData%\WinRust\<name>`: portable `<root>\Data\config\<name>`,
/// otherwise the original location. Always `Some`: the non-portable case falls back to the real
/// ProgramData directory, the portable one to the pack's Data folder.
pub fn config_file(name: &str) -> PathBuf {
    config_dir().map_or_else(
        || PathBuf::from(crate::launch::program_data_dir()).join("WinRust").join(name),
        |dir| dir.join(name),
    )
}

/// `%APPDATA%\WinRust\<name>` in a normal install, `<root>\Data\user\<name>` in portable mode.
pub fn user_file(name: &str) -> PathBuf {
    user_dir().map_or_else(
        || {
            std::env::var_os("APPDATA")
                .map(|a| PathBuf::from(a).join("WinRust").join(name))
                .unwrap_or_else(|| PathBuf::from(name))
        },
        |dir| dir.join(name),
    )
}

/// `%APPDATA%\winrust-<name>.txt` (a flat per-user file), `<root>\Data\user\winrust-<name>.txt` in portable mode.
pub fn user_flat_file(name: &str) -> PathBuf {
    user_dir().map_or_else(
        || {
            std::env::var_os("APPDATA")
                .map(|a| PathBuf::from(a).join(format!("winrust-{name}.txt")))
                .unwrap_or_else(|| PathBuf::from(format!("winrust-{name}.txt")))
        },
        |dir| dir.join(format!("winrust-{name}.txt")),
    )
}

/// `%LOCALAPPDATA%\<sub>\<name>` in a normal install, `<root>\Data\local\<sub>\<name>` in portable mode.
/// `sub` may be empty (`WinRust\<name>`).
pub fn local_file(sub: &str, name: &str) -> PathBuf {
    local_dir().map_or_else(
        || {
            std::env::var_os("LOCALAPPDATA")
                .map(|l| {
                    let p = PathBuf::from(l);
                    if sub.is_empty() { p.join(name) } else { p.join(sub).join(name) }
                })
                .unwrap_or_else(|| PathBuf::from(name))
        },
        |dir| if sub.is_empty() { dir.join(name) } else { dir.join(sub).join(name) },
    )
}

/// `%LOCALAPPDATA%\<sub>` (a directory), `<root>\Data\local\<sub>` in portable mode.
pub fn local_dir_path(sub: &str) -> PathBuf {
    local_dir().map_or_else(
        || {
            std::env::var_os("LOCALAPPDATA")
                .map(|l| {
                    let p = PathBuf::from(l);
                    if sub.is_empty() { p } else { p.join(sub) }
                })
                .unwrap_or_else(|| PathBuf::from(sub))
        },
        |dir| if sub.is_empty() { dir } else { dir.join(sub) },
    )
}

/// Make sure the `Data\` tree exists. Call once at startup; every directory is
/// created even before it is used, so the first write never has to.
pub fn ensure_data_dirs() {
    if let Some(root) = portable_root() {
        for sub in ["config", "user", "local", "setup"] {
            let _ = std::fs::create_dir_all(root.join("Data").join(sub));
        }
    }
}

/// The portable marker path, for the launcher that creates it or checks for it.
pub fn marker_path() -> Option<PathBuf> {
    portable_root().map(|root| root.join(MARKERS[0]))
}

/// True when `path` is inside a portable pack's `Program\` or `Data\` tree.
pub fn is_in_pack(path: &Path) -> bool {
    let Some(root) = portable_root() else { return false };
    let root = root.canonicalize().unwrap_or(root);
    let Ok(p) = path.canonicalize() else { return false };
    let p = p.to_path_buf();
    p.starts_with(root.join("Program")) || p.starts_with(root.join("Data"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_names_are_recognized() {
        assert!(MARKERS.contains(&"portable"));
        assert!(MARKERS.contains(&"portable.txt"));
    }

    #[test]
    fn root_is_found_from_a_program_in_program_subfolder() {
        let root = std::env::temp_dir().join(format!("winrust-portable-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let deep = root.join(r"Program\topbar");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_root(&deep), None);
        std::fs::write(root.join("portable"), b"").unwrap();
        assert_eq!(find_root(&deep), Some(root.clone()));
        assert_eq!(find_root(&root), Some(root.clone()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn non_portable_falls_back_to_system_paths() {
        // With no marker and no env var, the helpers return the original locations.
        unsafe { std::env::remove_var("WINRUST_PORTABLE_DIR") };
        let exe = std::env::current_exe().unwrap();
        let exe_dir = exe.parent().unwrap();
        for m in MARKERS {
            assert!(!exe_dir.join(m).is_file(), "test exe dir must not carry a marker");
        }
        // The functions themselves do not panic; the non-portable branches return
        // paths under ProgramData / APPDATA / LOCALAPPDATA.
        let cfg = config_file("style.txt");
        assert!(cfg.to_string_lossy().contains("WinRust"));
        assert!(cfg.to_string_lossy().contains("style.txt"));
    }
}
