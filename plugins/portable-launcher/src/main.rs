//! The portable launcher: starts the WinRust shell from a portable pack and exits.
//! No window, no tray, no constant presence — it reads `Data\config\launcher.txt`,
//! starts what it lists, and returns. `reshell.exe` keeps the shell alive.
//!
//! Commands:
//!   WinRust.exe             start (the default)
//!   WinRust.exe start       start the shell
//!   WinRust.exe stop        stop the shell and restore the Windows taskbar
//!   WinRust.exe restart     stop, then start
//!   WinRust.exe status      exit 0 when the shell is running, 1 when it is not
//!   WinRust.exe <tool>      start one program: explorer, taskmgr, settings,
//!                            shortcuts, search, setup, wallpaper, photoview,
//!                            wiztree, disk, wintools, debloat, purge

#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::os::windows::process::CommandExt;

/// The shell processes the launcher manages: topbar plus reshell.
const SHELL_PROCS: &[&str] = &["topbar.exe", "reshell.exe"];

/// Programs a single-tool command can start, by the name on the command line.
const TOOLS: &[(&str, &str)] = &[
    ("explorer", r"rust-explorer\rust-explorer.exe"),
    ("taskmgr", r"rtaskmgr\rtaskmgr-win32.exe"),
    ("settings", r"rust-settings\rust-settings.exe"),
    ("shortcuts", r"rust-shortcuts\rust-shortcuts.exe"),
    ("search", r"rs-search\rs.exe"),
    ("setup", r"setup.exe"),
    ("wallpaper", r"rust-settings\rs-wallpaper.exe"),
    ("photoview", r"photoview\photoview.exe"),
    ("wiztree", r"winrust-disk\wiztree.exe"),
    ("disk", r"winrust-disk\wiztree.exe"),
    ("wintools", r"wintools\wintools.exe"),
    ("debloat", r"debloat\debloat.exe"),
    ("purge", r"purge\purge.exe"),
    ("reshell", r"topbar\reshell.exe"),
    ("topbar", r"topbar\topbar.exe"),
    ("rs-shell", r"rust-explorer\rs-shell.exe"),
    ("rs-du", r"rtaskmgr\rs-du.exe"),
    ("oxid-settings", r"topbar\oxid-settings.exe"),
    ("lyrics", r"topbar\rusty-lyrics.exe"),
];

/// `Data\config\launcher.txt`: one command line per line, run at `start`.
/// Blank lines and lines starting with `#` are skipped. A missing file starts
/// the default shell: `rs-shell --overlay`.
fn launcher_file() -> PathBuf {
    winrust_common::portable::config_file("launcher.txt")
}

fn program_dir() -> PathBuf {
    winrust_common::portable::program_dir()
}

/// Runs a program from the portable pack without a console window. True when it started.
fn start_silent(rel: &str, args: &[&str]) -> bool {
    let exe = program_dir().join(rel);
    if !exe.is_file() {
        return false;
    }
    Command::new(&exe).args(args).creation_flags(0x0800_0000).spawn().is_ok()
}

/// The default shell: rs-shell's overlay covers the taskbar; reshell keeps the hotkeys and restores on exit.
fn default_shell() -> bool {
    let mut ok = false;
    // rs-shell --overlay starts topbar and hides the Windows taskbar.
    ok |= start_silent(r"rust-explorer\rs-shell.exe", &["--overlay"]);
    // reshell: the hotkey daemon and the watchdog that brings the stock taskbar back.
    ok |= start_silent(r"topbar\reshell.exe", &[]);
    ok
}

/// One command line of `launcher.txt`: `None` for a blank line or a `#` comment. A BOM an editor or an old
/// PowerShell write put on the first line is dropped: otherwise it would hide the command's name.
fn command_line(raw: &str) -> Option<&str> {
    let line = raw.trim_start_matches('\u{feff}').trim();
    (!line.is_empty() && !line.starts_with('#')).then_some(line)
}

/// Runs every non-empty, non-comment line of `launcher.txt`.
fn run_launcher_file() -> bool {
    let Ok(text) = std::fs::read_to_string(launcher_file()) else {
        return default_shell();
    };
    let mut started = false;
    for line in text.lines().filter_map(command_line) {
        // a command line: the program is the first token, the rest its arguments
        let (prog, args) = split_cmdline(line);
        let rel = program_rel(&prog);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        started |= start_silent(&rel, &args);
    }
    started
}

/// Splits a command line into the program token and its arguments, respecting double quotes.
fn split_cmdline(line: &str) -> (String, Vec<String>) {
    let mut chars = line.chars().peekable();
    let mut prog = String::new();
    let mut in_quotes = false;
    while let Some(&c) = chars.peek() {
        if c == '"' {
            in_quotes = !in_quotes;
            chars.next();
            continue;
        }
        if c.is_whitespace() && !in_quotes {
            break;
        }
        prog.push(c);
        chars.next();
    }
    let rest: String = chars.collect();
    let args = parse_args(&rest);
    (prog, args)
}

/// Parses the argument portion of a command line (after the program token).
fn parse_args(s: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c == '"' {
            in_quotes = !in_quotes;
            chars.next();
            continue;
        }
        if c.is_whitespace() && !in_quotes {
            if !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
            chars.next();
            continue;
        }
        current.push(c);
        chars.next();
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

/// Maps a program name (as it appears in launcher.txt) to its relative path in `Program\`.
fn program_rel(prog: &str) -> String {
    let lower = prog.trim().to_ascii_lowercase();
    for (name, rel) in TOOLS {
        if lower == *name {
            return (*rel).to_string();
        }
    }
    // not a known short name: try the name as a path relative to Program\
    if Path::new(&prog).extension().is_some() {
        prog.trim().to_string()
    } else {
        format!("{prog}.exe")
    }
}

/// Stops the shell: terminates topbar and reshell, then restores the Windows taskbar.
fn stop_shell() {
    for proc in SHELL_PROCS {
        for pid in winrust_common::proc::pids(proc) {
            winrust_common::proc::kill(pid);
        }
    }
    // topbar --restore brings the stock taskbar back after it is gone.
    let restore = program_dir().join("topbar").join("topbar.exe");
    if restore.is_file() {
        let _ = Command::new(restore).arg("--restore").creation_flags(0x0800_0000).spawn();
    }
}

fn shell_running() -> bool {
    SHELL_PROCS.iter().any(|p| !winrust_common::proc::pids(p).is_empty())
}

fn main() {
    // GUI subsystem: make sure the portable Data tree exists before anything reads it.
    winrust_common::portable::ensure_data_dirs();
    let args: Vec<String> = winrust_common::launch::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("start");
    let exit = match cmd {
        "" | "start" => {
            run_launcher_file();
            0
        }
        "stop" => {
            stop_shell();
            0
        }
        "restart" => {
            stop_shell();
            std::thread::sleep(std::time::Duration::from_millis(500));
            run_launcher_file();
            0
        }
        "status" => if shell_running() { 0 } else { 1 },
        // a single tool: start it and exit
        _ => {
            let rel = match TOOLS.iter().find(|(name, _)| *name == cmd) {
                Some((_, rel)) => Some((*rel).to_string()),
                None => {
                    eprintln!("WinRust: unknown command '{cmd}'. Try: start, stop, restart, status, or a tool name.");
                    None
                }
            };
            match rel {
                Some(rel) if start_silent(&rel, &[]) => 0,
                Some(rel) => {
                    eprintln!("WinRust: {rel} not found in the portable pack.");
                    1
                }
                None => 2,
            }
        }
    };
    std::process::exit(exit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lines_split_program_and_arguments() {
        let (prog, args) = split_cmdline(r#"rs-shell --overlay"#);
        assert_eq!(prog, "rs-shell");
        assert_eq!(args, vec!["--overlay"]);
        let (prog, args) = split_cmdline(r#""C:\Program\topbar.exe" --restore"#);
        assert_eq!(prog, r"C:\Program\topbar.exe");
        assert_eq!(args, vec!["--restore"]);
    }

    #[test]
    fn short_names_map_to_program_relative_paths() {
        assert_eq!(program_rel("explorer"), r"rust-explorer\rust-explorer.exe");
        assert_eq!(program_rel("settings"), r"rust-settings\rust-settings.exe");
        assert_eq!(program_rel("topbar.exe"), "topbar.exe");
    }

    #[test]
    fn blank_lines_split_to_empty() {
        // a blank line has no program token and no arguments
        let (prog, args) = split_cmdline("");
        assert!(prog.is_empty());
        assert!(args.is_empty());
    }

    #[test]
    fn command_line_skips_blank_lines_comments_and_a_bom() {
        assert_eq!(command_line("rs-shell --overlay"), Some("rs-shell --overlay"));
        assert_eq!(command_line("   "), None);
        assert_eq!(command_line("# a comment"), None);
        // the BOM an editor or an old PowerShell write puts on the first line
        assert_eq!(command_line("\u{feff}rs-shell --overlay"), Some("rs-shell --overlay"));
        assert_eq!(command_line("\u{feff}# comment after a BOM"), None);
    }
}