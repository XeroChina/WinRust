//! setup.ini: the auto-install option file. `setup.exe auto` installs the components listed in the
//! file next to the exe; the GUI writes the current state back into it after applying changes.
//! Pure logic: parsing, validation and rendering. No Win32, no Windows state — a test target (see
//! Cargo.toml), so the component name table is passed in by the caller (the CLI passes PLUGINS names).

use winrust_common::{tf, wintools::WtSelection};

/// One line of setup.ini: a component name (checked against the table), or a `wintools = ...` list.
#[derive(Debug, PartialEq, Eq)]
pub struct AutoIni {
    /// Component indices into the name table, in table order, duplicates removed.
    pub names: Vec<usize>,
    /// The wintools sub-list, when the file names one.
    pub wintools: Option<WtSelection>,
    /// `native_desktop = on|off`: whether Windows Explorer keeps the desktop and shell (on) or rust-explorer replaces it (off).
    pub native_desktop: Option<bool>,
}

/// Parse the content of setup.ini. `names[i]` is the component's command-line name (the table
/// order decides the install order and the render order). Comments (`#`) and blank lines are
/// skipped; unknown components, broken wintools lists and a `rust-explorer` without `topbar`
/// are errors, with the 1-based line number in the message.
///
/// A bare `wintools` line adds the component with its default tool list; `wintools = <list>`
/// adds it and overrides the list (`all`, `none`, or comma-separated tool IDs).
pub fn parse(text: &str, names: &[&str]) -> Result<AutoIni, String> {
    let mut picked: Vec<usize> = Vec::new();
    let mut wintools: Option<WtSelection> = None;
    let mut native_desktop: Option<bool> = None;
    let mut rx_line: Option<usize> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        let n = i + 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("native_desktop") {
            let rest = rest.trim_start();
            let Some(value) = rest.strip_prefix('=') else {
                return Err(tf!("неверная строка native_desktop в setup.ini (строка {n}): «{line}»", "invalid native_desktop line in setup.ini (line {n}): \"{line}\"", ar: "سطر native_desktop غير صالح في setup.ini (السطر {n}): «{line}»", ja: "setup.ini の native_desktop 行が不正です ({n} 行目): «{line}»", pt: "linha native_desktop inválida em setup.ini (linha {n}): \"{line}\"", zh: "setup.ini 中 native_desktop 行无效（第 {n} 行）：「{line}」", es: "línea native_desktop inválida en setup.ini (línea {n}): «{line}»", de: "ungültige native_desktop-Zeile in setup.ini (Zeile {n}): „{line}“", fr: "ligne native_desktop invalide dans setup.ini (ligne {n}) : « {line} »", tr: "setup.ini dosyasında geçersiz native_desktop satırı (satır {n}): «{line}»", tw: "setup.ini 中的 native_desktop 行無效（第 {n} 行）：「{line}」", uk: "недійсний рядок native_desktop у setup.ini (рядок {n}): «{line}»", pl: "nieprawidłowy wiersz native_desktop w setup.ini (wiersz {n}): „{line}”"));
            };
            native_desktop = Some(match value.trim().to_ascii_lowercase().as_str() {
                "on" | "1" | "true" => true,
                "off" | "0" | "false" => false,
                _ => return Err(tf!("неверное значение native_desktop в setup.ini (строка {n}): «{line}»", "invalid native_desktop value in setup.ini (line {n}): \"{line}\"", ar: "قيمة native_desktop غير صالحة في setup.ini (السطر {n}): «{line}»", ja: "setup.ini の native_desktop の値が不正です ({n} 行目): «{line}»", pt: "valor native_desktop inválido em setup.ini (linha {n}): \"{line}\"", zh: "setup.ini 中 native_desktop 的值无效（第 {n} 行）：「{line}」", es: "valor native_desktop inválido en setup.ini (línea {n}): «{line}»", de: "ungültiger native_desktop-Wert in setup.ini (Zeile {n}): „{line}“", fr: "valeur native_desktop invalide dans setup.ini (ligne {n}) : « {line} »", tr: "setup.ini dosyasında geçersiz native_desktop değeri (satır {n}): «{line}»", tw: "setup.ini 中的 native_desktop 值無效（第 {n} 行）：「{line}」", uk: "недійсне значення native_desktop у setup.ini (рядок {n}): «{line}»", pl: "nieprawidłowa wartość native_desktop w setup.ini (wiersz {n}): „{line}”")),
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("wintools") {
            let rest = rest.trim_start();
            let Some(idx) = wintools_index(names) else {
                return Err(tf!("wintools строка в setup.ini, но компонента wintools нет в списке (строка {n})", "a wintools line in setup.ini but no wintools component in the table (line {n})", ar: "سطر wintools في setup.ini لكن مكون wintools غير موجود في القائمة (السطر {n})", ja: "setup.ini に wintools 行がありますが、wintools コンポーネントが表にありません ({n} 行目)", pt: "uma linha wintools em setup.ini, mas o componente wintools não está na tabela (linha {n})", zh: "setup.ini 中有 wintools 行，但组件表中没有 wintools（第 {n} 行）", es: "una línea wintools en setup.ini, pero no hay componente wintools en la tabla (línea {n})", de: "eine wintools-Zeile in setup.ini, aber kein wintools-Komponent in der Tabelle (Zeile {n})", fr: "une ligne wintools dans setup.ini, mais pas de composant wintools dans la table (ligne {n})", tr: "setup.ini dosyasında wintools satırı var ama tabloda wintools bileşeni yok (satır {n})", tw: "setup.ini 中有 wintools 行，但元件表中沒有 wintools（第 {n} 行）", uk: "рядок wintools у setup.ini, але компонента wintools немає в таблиці (рядок {n})"));
            };
            picked.push(idx);
            if rest.is_empty() {
                continue; // the bare component, with its default tool list
            }
            let Some(value) = rest.strip_prefix('=') else {
                return Err(tf!("неверная строка wintools в setup.ini (строка {n}): «{line}»", "invalid wintools line in setup.ini (line {n}): \"{line}\"", ar: "سطر wintools غير صالح في setup.ini (السطر {n}): «{line}»", ja: "setup.ini の wintools 行が不正です（{n} 行目）: «{line}»", pt: "linha wintools inválida em setup.ini (linha {n}): «{line}»", zh: "setup.ini 中 wintools 行无效（第 {n} 行）：「{line}」", es: "línea wintools inválida en setup.ini (línea {n}): «{line}»", de: "ungültige wintools-Zeile in setup.ini (Zeile {n}): «{line}»", fr: "ligne wintools invalide dans setup.ini (ligne {n}) : «{line}»", tr: "setup.ini dosyasında geçersiz wintools satırı (satır {n}): «{line}»", tw: "setup.ini 中的 wintools 行無效（第 {n} 行）：「{line}」", uk: "недійсний рядок wintools у setup.ini (рядок {n}): «{line}»"));
            };
            wintools = Some(match value.trim() {
                "none" => WtSelection::EMPTY,
                "all" => WtSelection::ALL,
                "" => WtSelection::EMPTY,
                other => WtSelection::parse_list(other).map_err(|bad| tf!("неверный список в wintools строке setup.ini (строка {n}): «{bad}»", "invalid list in the wintools line of setup.ini (line {n}): \"{bad}\"", ar: "قائمة غير صالحة في سطر wintools بـ setup.ini (السطر {n}): «{bad}»", ja: "setup.ini の wintools 行のリストが不正です（{n} 行目）: «{bad}»", pt: "lista inválida na linha wintools de setup.ini (linha {n}): «{bad}»", zh: "setup.ini 中 wintools 行的列表无效（第 {n} 行）：「{bad}」", es: "lista inválida en la línea wintools de setup.ini (línea {n}): «{bad}»", de: "ungültige Liste in der wintools-Zeile von setup.ini (Zeile {n}): «{bad}»", fr: "liste invalide dans la ligne wintools de setup.ini (ligne {n}) : «{bad}»", tr: "setup.ini dosyasında wintools satırındaki liste geçersiz (satır {n}): «{bad}»", tw: "setup.ini 中 wintools 行的列表無效（第 {n} 行）：「{bad}」", uk: "недійсний список у рядку wintools у setup.ini (рядок {n}): «{bad}»"))?,
            });
            continue;
        }
        if let Some(idx) = names.iter().position(|&name| name == line) {
            if names[idx] == "rust-explorer" {
                rx_line = Some(n);
            }
            picked.push(idx);
        } else {
            return Err(tf!("неизвестный компонент в setup.ini (строка {n}): «{line}»", "unknown component in setup.ini (line {n}): \"{line}\"", ar: "مكوّن إضافي غير معروف في setup.ini (السطر {n}): «{line}»", ja: "setup.ini に不明なコンポーネントがあります（{n} 行目）: «{line}»", pt: "componente desconhecido em setup.ini (linha {n}): «{line}»", zh: "setup.ini 中有未知组件（第 {n} 行）：「{line}」", es: "componente desconocido en setup.ini (línea {n}): «{line}»", de: "unbekannter Komponent in setup.ini (Zeile {n}): «{line}»", fr: "composant inconnu dans setup.ini (ligne {n}) : «{line}»", tr: "setup.ini dosyasında bilinmeyen bir bileşen (satır {n}): «{line}»", tw: "setup.ini 中有未知元件（第 {n} 行）：「{line}」", uk: "невідомий компонент у setup.ini (рядок {n}): «{line}»"));
        }
    }
    picked.sort_unstable();
    picked.dedup();
    if let Some(rx) = rx_line {
        let has_topbar = names.iter().position(|&name| name == "topbar").is_some_and(|idx| picked.contains(&idx));
        if !has_topbar {
            return Err(tf!("rust-explorer в setup.ini (строка {rx}) требует topbar в этом же файле", "rust-explorer in setup.ini (line {rx}) requires topbar in the same file", ar: "rust-explorer في setup.ini (السطر {rx}) يحتاج إلى topbar في نفس الملف", ja: "setup.ini の rust-explorer（{rx} 行目）は同じファイルに topbar を必要とします", pt: "o rust-explorer em setup.ini (linha {rx}) precisa de topbar no mesmo arquivo", zh: "setup.ini 中的 rust-explorer（第 {rx} 行）需要同一文件中列出 topbar", es: "el rust-explorer en setup.ini (línea {rx}) necesita topbar en el mismo archivo", de: "rust-explorer in setup.ini (Zeile {rx}) benötigt topbar in derselben Datei", fr: "le rust-explorer dans setup.ini (ligne {rx}) nécessite topbar dans le même fichier", tr: "setup.ini dosyasındaki rust-explorer (satır {rx}) aynı dosyada topbar gerektirir", tw: "setup.ini 中的 rust-explorer（第 {rx} 行）需要同一檔案中列出 topbar", uk: "rust-explorer у setup.ini (рядок {rx}) потребує topbar у цьому ж файлі"));
        }
    }
    Ok(AutoIni { names: picked, wintools, native_desktop })
}

fn wintools_index(names: &[&str]) -> Option<usize> {
    names.iter().position(|&name| name == "wintools")
}

/// The setup.ini to read and write: the portable pack's root (`portable_root()`), or the exe's own
/// folder when the installer is not in a pack.
pub fn setup_ini_path(exe_dir: &std::path::Path, portable_root: Option<&std::path::Path>) -> std::path::PathBuf {
    portable_root.unwrap_or(exe_dir).join("setup.ini")
}

/// Render setup.ini for the current state: the header comment, the installed components in table
/// order, the wintools line (`all` omitted, `none` for an empty selection), and the portable
/// `native_desktop` choice.
/// Deterministic: `parse(render(...))` reproduces the state.
pub fn render(names: &[&str], installed: &[bool], wt: WtSelection, native_desktop: Option<bool>) -> String {
    let mut out = String::from("# WinRust setup.ini — setup.exe auto installs the components listed here.\n");
    out.push_str("# The installer GUI rewrites this file with the current state. One component per line.\n");
    out.push_str("# A wintools line lists its tools: comma-separated IDs, or all/none.\n");
    out.push_str("# native_desktop = off replaces Explorer with rust-explorer (needs topbar); on keeps Explorer.\n");
    for (i, name) in names.iter().enumerate() {
        if installed.get(i).copied().unwrap_or(false) {
            out.push_str(name);
            out.push('\n');
        }
    }
    if !wt.is_all() {
        let list = if wt.is_empty() { "none".to_string() } else { wt.format_csv() };
        out.push_str("wintools = ");
        out.push_str(&list);
        out.push('\n');
    }
    if let Some(on) = native_desktop {
        out.push_str(if on { "native_desktop = on\n" } else { "native_desktop = off\n" });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use winrust_common::wintools::WtTool;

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
        assert_eq!(ini.names, vec![2]);
        let sel = ini.wintools.expect("wintools listed");
        assert!(sel.has(WtTool::Notepad) && sel.has(WtTool::Calc) && !sel.has(WtTool::Regedit));
    }

    #[test]
    fn parse_wintools_bare_line_adds_the_component_without_a_list() {
        let ini = parse_ok("wintools\n");
        assert_eq!(ini.names, vec![2]);
        assert_eq!(ini.wintools, None);
    }

    #[test]
    fn parse_wintools_line_without_the_component_in_the_table_errors() {
        let e = parse("wintools\n", &["rust-search", "topbar"]).unwrap_err();
        assert!(e.contains("1"), "error names the line: {e}");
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
        assert!(ini.names.is_empty() && ini.wintools.is_none() && ini.native_desktop.is_none());
    }

    #[test]
    fn parse_native_desktop_accepts_boolean_values() {
        for (text, want) in [
            ("native_desktop = off\n", false),
            ("native_desktop = 0\n", false),
            ("native_desktop = false\n", false),
            ("native_desktop = on\n", true),
            ("native_desktop = 1\n", true),
            ("native_desktop = TRUE\n", true),
        ] {
            assert_eq!(parse_ok(text).native_desktop, Some(want), "{text:?}");
        }
    }

    #[test]
    fn parse_native_desktop_bad_line_errors_with_line() {
        let e = parse("topbar\nnative_desktop off\n", &names()).unwrap_err();
        assert!(e.contains("2"), "error names the line number: {e}");
        let e = parse("native_desktop = maybe\n", &names()).unwrap_err();
        assert!(e.contains("maybe"), "error names the bad value: {e}");
        assert!(e.contains("1"), "error names the line number: {e}");
    }

    #[test]
    fn render_lists_installed_in_table_order() {
        let text = render(&names(), &[true, false, true, true], WtSelection::ALL, None);
        assert!(text.lines().any(|l| l == "rust-search"), "rendered: {text}");
        assert!(!text.lines().any(|l| l == "topbar"), "installed only: {text}");
        assert!(!text.lines().any(|l| l.starts_with("wintools = ")), "all tools = no line: {text}");
    }

    #[test]
    fn render_wintools_line_for_a_sub_list() {
        let sel = WtSelection::EMPTY.with(WtTool::Notepad, true).with(WtTool::Calc, true);
        let text = render(&names(), &[true, true, true, false], sel, None);
        assert!(text.contains("wintools = notepad,calc"), "rendered: {text}");
    }

    #[test]
    fn render_empty_wintools_writes_none_line() {
        let text = render(&names(), &[true, true, true, false], WtSelection::EMPTY, None);
        assert!(text.contains("wintools = none"), "rendered: {text}");
    }

    #[test]
    fn render_writes_native_desktop_choice() {
        let off = render(&names(), &[true, true, false, false], WtSelection::ALL, Some(false));
        assert!(off.lines().any(|l| l == "native_desktop = off"), "rendered: {off}");
        let on = render(&names(), &[true, true, false, false], WtSelection::ALL, Some(true));
        assert!(on.lines().any(|l| l == "native_desktop = on"), "rendered: {on}");
        let absent = render(&names(), &[true, true, false, false], WtSelection::ALL, None);
        assert!(!absent.lines().any(|l| l.starts_with("native_desktop =")), "rendered: {absent}");
    }

    #[test]
    fn render_round_trips_through_parse() {
        let sel = WtSelection::EMPTY.with(WtTool::Notepad, true).with(WtTool::Calc, true);
        let text = render(&names(), &[true, true, true, false], sel, Some(false));
        let back = parse(&text, &names()).expect("render output must parse");
        assert_eq!(back.names, vec![0, 1, 2]);
        assert_eq!(back.wintools, Some(sel));
        assert_eq!(back.native_desktop, Some(false));
    }

    #[test]
    fn render_is_deterministic() {
        let a = render(&names(), &[true, false, true, false], WtSelection::ALL, None);
        let b = render(&names(), &[true, false, true, false], WtSelection::ALL, None);
        assert_eq!(a, b);
    }

    #[test]
    fn setup_ini_path_prefers_the_portable_root() {
        let exe_dir = std::path::Path::new(r"C:\pack\Program");
        let root = std::path::Path::new(r"C:\pack");
        assert_eq!(setup_ini_path(exe_dir, Some(root)), std::path::PathBuf::from(r"C:\pack\setup.ini"));
    }

    #[test]
    fn setup_ini_path_falls_back_to_the_exe_folder() {
        let exe_dir = std::path::Path::new(r"C:\Users\u\Downloads\WinRust");
        assert_eq!(setup_ini_path(exe_dir, None), std::path::PathBuf::from(r"C:\Users\u\Downloads\WinRust\setup.ini"));
    }
}
