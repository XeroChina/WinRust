//! setup.ini: the auto-install option file. `setup.exe auto` installs the components listed in the
//! file next to the exe; the GUI writes the current state back into it after applying changes.
//! Pure logic: parsing, validation and rendering. No Win32, no Windows state — a test target (see
//! Cargo.toml), so the component name table is passed in by the caller (the CLI passes PLUGINS names).

use winrust_common::wintools::{WtSelection, WtTool};

/// One line of setup.ini: a component name (checked against the table), or a `wintools = ...` list.
#[derive(Debug, PartialEq, Eq)]
pub struct AutoIni {
    /// Component indices into the name table, in table order, duplicates removed.
    pub names: Vec<usize>,
    /// The wintools sub-list, when the file names one.
    pub wintools: Option<WtSelection>,
}

/// Parse the content of setup.ini. `names[i]` is the component's command-line name (the table
/// order decides the install order and the render order). Comments (`#`) and blank lines are
/// skipped; unknown components, broken wintools lists and a `rust-explorer` without `topbar`
/// are errors, with the 1-based line number in the message.
pub fn parse(text: &str, names: &[&str]) -> Result<AutoIni, String> {
    let _ = (text, names); // the placeholder consumes its parameters so the test target compiles
    unimplemented!()
}

/// Render setup.ini for the current state: the header comment, the installed components in table
/// order, and the wintools line (`wintools = all` omitted, `none` for an empty selection).
/// Deterministic: `parse(render(...))` reproduces the state.
pub fn render(names: &[&str], installed: &[bool], wt: WtSelection) -> String {
    let _ = (names, installed, wt); // the placeholder consumes its parameters so the test target compiles
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    // a small table mirroring the PLUGINS order: rust-search, topbar, wintools, rust-explorer
    fn names() -> [&'static str; 4] { ["rust-search", "topbar", "wintools", "rust-explorer"] }

    fn parse_ok(text: &str) -> AutoIni { parse(text, &names()).unwrap_or_else(|e| panic!("unexpected error: {e}")) }

    #[test]
    fn parse_keeps_components_in_table_order() {
        assert_eq!(parse_ok("topbar\nrust-search\n").names, vec![0, 1]);
    }

    #[test]
    fn parse_dedups_repeated_names() {
        assert_eq!(parse_ok("topbar\ntopbar\nrust-search\n").names, vec![0, 1]);
    }

    #[test]
    fn parse_skips_comments_and_blank_lines() {
        assert_eq!(parse_ok("# comment\n\ntopbar\n").names, vec![1]);
    }

    #[test]
    fn parse_reports_unknown_component_with_line_number() {
        let e = parse("topbar\nnonsense\n", &names()).unwrap_err();
        assert!(e.contains("nonsense"), "error names the line: {e}");
        assert!(e.contains("2"), "error names the line number: {e}");
    }

    #[test]
    fn parse_requires_topbar_before_rust_explorer() {
        let e = parse("rust-explorer\n", &names()).unwrap_err();
        assert!(e.contains("topbar"), "error names the missing dependency: {e}");
        assert!(e.contains("1"), "error names the line number: {e}");
    }

    #[test]
    fn parse_wintools_list_with_csv() {
        let ini = parse_ok("wintools = notepad,calc\n");
        assert_eq!(ini.names, Vec::<usize>::new());
        let sel = ini.wintools.expect("wintools listed");
        assert!(sel.has(WtTool::Notepad) && sel.has(WtTool::Calc) && !sel.has(WtTool::Regedit));
    }

    #[test]
    fn parse_wintools_all_and_none() {
        assert_eq!(parse_ok("wintools = all\n").wintools, Some(WtSelection::ALL));
        assert_eq!(parse_ok("wintools = none\n").wintools, Some(WtSelection::EMPTY));
    }

    #[test]
    fn parse_wintools_bad_token_errors_with_line() {
        let e = parse("wintools = nope\n", &names()).unwrap_err();
        assert!(e.contains("nope"), "error names the bad token: {e}");
        assert!(e.contains("1"), "error names the line number: {e}");
    }

    #[test]
    fn parse_empty_file_gives_nothing() {
        let ini = parse_ok("");
        assert!(ini.names.is_empty() && ini.wintools.is_none());
    }

    #[test]
    fn render_lists_installed_in_table_order() {
        let text = render(&names(), &[true, false, true, true], WtSelection::ALL);
        assert!(text.contains("rust-search"), "rendered: {text}");
        assert!(!text.contains("topbar"), "installed only: {text}");
        assert!(!text.contains("wintools = "), "all tools = no line: {text}");
    }

    #[test]
    fn render_wintools_line_for_a_sub_list() {
        let sel = WtSelection::EMPTY.with(WtTool::Notepad, true).with(WtTool::Calc, true);
        let text = render(&names(), &[true, true, true, false], sel);
        assert!(text.contains("wintools = notepad,calc"), "rendered: {text}");
    }

    #[test]
    fn render_empty_wintools_writes_none_line() {
        let text = render(&names(), &[true, true, true, false], WtSelection::EMPTY);
        assert!(text.contains("wintools = none"), "rendered: {text}");
    }

    #[test]
    fn render_round_trips_through_parse() {
        let sel = WtSelection::EMPTY.with(WtTool::Notepad, true).with(WtTool::Calc, true);
        let text = render(&names(), &[true, true, true, false], sel);
        let back = parse(&text, &names()).expect("render output must parse");
        assert_eq!(back.names, vec![0, 1, 2]);
        assert_eq!(back.wintools, Some(sel));
    }

    #[test]
    fn render_is_deterministic() {
        let a = render(&names(), &[true, false, true, false], WtSelection::ALL);
        let b = render(&names(), &[true, false, true, false], WtSelection::ALL);
        assert_eq!(a, b);
    }
}
