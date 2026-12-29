//! `setup.exe auto`: read setup.ini beside the exe (or the portable pack root) and install what it lists.
//! Every listed component goes through install_plugin unconditionally (update semantics: rebuild tasks,
//! processes and services even when a marker says installed — heals a lost integration).
use crate::*;

/// Runs the auto command; returns the process exit code (0 ok, 1 a component failed, 2 ini error).
pub(crate) fn run(say: &mut dyn FnMut(&str)) -> i32 {
    let names: Vec<&str> = PLUGINS.iter().map(|p| p.name).collect();
    let exe_dir = env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    let portable_root = winrust_common::portable::portable_root();
    let ini_path = crate::autoini::setup_ini_path(&exe_dir, portable_root.as_deref());
    let text = match fs::read_to_string(&ini_path) {
        Ok(t) => t,
        Err(e) => {
            say(&tf!("не удалось прочитать {}: {e}", "could not read {}: {e}", ar: "تعذّرت قراءة {}: {e}", ja: "{} を読み込めません: {e}", pt: "não foi possível ler {}: {e}", zh: "无法读取 {}：{e}", es: "no se pudo leer {}: {e}", de: "{} konnte nicht gelesen werden: {e}", fr: "impossible de lire {} : {e}", tr: "{} okunamadı: {e}", tw: "無法讀取 {}：{e}", uk: "не вдалося прочитати {}: {e}", ini_path.display()));
            return 2;
        }
    };
    let ini = match crate::autoini::parse(&text, &names) {
        Ok(i) => i,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    if let Some(sel) = ini.wintools {
        set_wt_target(Some(sel));
    }
    let mut failed = false;
    // Before installing rust-explorer: its first install only defaults NativeDesktop to on when the value is absent.
    if let Some(on) = ini.native_desktop {
        if let Err(e) = set_native_desktop(on) {
            failed = true;
            say(&tf!("ошибка: native_desktop: {e}", "error: native_desktop: {e}", ar: "خطأ: native_desktop: {e}", ja: "エラー: native_desktop: {e}", pt: "erro: native_desktop: {e}", zh: "错误：native_desktop：{e}", es: "error: native_desktop: {e}", de: "Fehler: native_desktop: {e}", fr: "erreur : native_desktop : {e}", tr: "hata: native_desktop: {e}", tw: "錯誤：native_desktop：{e}", uk: "помилка: native_desktop: {e}", pl: "błąd: native_desktop: {e}"));
        }
    }
    for i in ini.names {
        match install_plugin(i) {
            Ok(m) => say(&m),
            Err(e) => {
                failed = true;
                say(&tf!("ошибка: {0}: {1}", "error: {0}: {1}", ar: "خطأ: {0}: {1}", ja: "エラー: {0}: {1}", pt: "erro: {0}: {1}", zh: "错误：{0}：{1}", es: "error: {0}: {1}", de: "Fehler: {0}: {1}", fr: "erreur : {0} : {1}", tr: "hata: {0}: {1}", tw: "錯誤：{0}：{1}", uk: "помилка: {0}: {1}", PLUGINS[i].name, e));
            }
        }
    }
    // write the actual installed state back into setup.ini
    let installed: Vec<bool> = PLUGINS.iter().map(|p| (p.installed)()).collect();
    let wt = wt_effective_selection();
    let native_desktop = native_desktop_enabled();
    if let Err(e) = fs::write(&ini_path, crate::autoini::render(&names, &installed, wt, native_desktop)) {
        say(&tf!("не удалось записать {}: {e}", "could not write {}: {e}", ar: "تعذّرت كتابة {}: {e}", ja: "{} に書き込めません: {e}", pt: "não foi possível gravar {}: {e}", zh: "无法写入 {}：{e}", es: "no se pudo escribir {}: {e}", de: "{} konnte nicht geschrieben werden: {e}", fr: "impossible d’écrire {} : {e}", tr: "{} yazılamadı: {e}", tw: "無法寫入 {}：{e}", uk: "не вдалося записати {}: {e}", ini_path.display()));
    }
    if failed { 1 } else { 0 }
}
