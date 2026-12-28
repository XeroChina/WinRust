//! Where the portable pack's exes come from, and the pack's integrity check.
//!
//! The portable pack's `payload-map.txt` says which subfolder under `Program\` each exe lives in and the
//! SHA256 it must have. A portable pack's `Program\` is user-writable, so nothing in it may decide what gets
//! installed as a SYSTEM task unless it still carries the hash the pack was built with.
//!
//! `packed_path` returns the pack's own file, which is copied by nobody: in a portable pack the exe is already
//! where the install puts it, and the hash check is what makes taking it from there safe.
//! Also a test target (std and winrust-common only): the unpack side, which needs the crate's `PAYLOAD` and
//! `log`, lives in `install/mod.rs`.
use winrust_common::tf;
use std::{fs, path::PathBuf};

/// `<root>\payload-map.txt`: `name = subfolder | sha256`, one exe per line, `#` comments. Written by
/// `scripts\pack-portable.ps1` next to the exes it describes.
pub(crate) fn map_file() -> Option<PathBuf> {
    winrust_common::portable::portable_root().map(|root| root.join("payload-map.txt"))
}

/// One map entry: the subfolder under `Program\` and the hash the file must have.
#[derive(Debug)]
struct Mapped {
    sub: String,
    sha: String,
}

fn bad_line(line: &str) -> String {
    tf!("некорректная строка в payload-map.txt: {line}", "malformed line in payload-map.txt: {line}", ar: "سطر مشوه في payload-map.txt: {line}", ja: "payload-map.txt の行が不正です: {line}", pt: "linha malformada em payload-map.txt: {line}", zh: "payload-map.txt 中的行格式有误：{line}", es: "línea malformada en payload-map.txt: {line}", de: "Fehlerhafte Zeile in payload-map.txt: {line}", fr: "ligne malformée dans payload-map.txt : {line}", tr: "payload-map.txt içinde hatalı satır: {line}", tw: "payload-map.txt 中的行格式有誤：{line}", uk: "помилковий рядок у payload-map.txt: {line}")
}

/// Parses the map. Every failure names the line it came from.
fn parse_map(text: &str) -> Result<Vec<(String, Mapped)>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, rest) = line.split_once('=').ok_or_else(|| bad_line(line))?;
        let name = name.trim();
        // ` | ` separates the subfolder from the hash: a subfolder name may hold a space one day.
        let (sub, sha) = rest.split_once(" | ").ok_or_else(|| bad_line(line))?;
        let sub = sub.trim();
        let sha = sha.trim().to_ascii_lowercase();
        if name.is_empty() || sub.is_empty() || sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad_line(line));
        }
        out.push((name.to_string(), Mapped { sub: sub.to_string(), sha }));
    }
    Ok(out)
}

/// The pack's map, or why it could not be read.
fn portable_map() -> Result<Vec<(String, Mapped)>, String> {
    let Some(file) = map_file() else {
        return Err(tf!("нет payload-map.txt: portable-пакет повреждён", "no payload-map.txt: the portable pack is damaged", ar: "لا يوجد payload-map.txt: حزمة المحمول تالفة", ja: "payload-map.txt がない: portable パックが壊れています", pt: "não existe payload-map.txt: o pacote portátil está danificado", zh: "没有 payload-map.txt：便携包已损坏", es: "no existe payload-map.txt: el paquete portable está dañado", de: "payload-map.txt fehlt: das portable Paket ist beschädigt", fr: "aucun payload-map.txt : le pack portable est endommagé", tr: "payload-map.txt yok: taşınabilir paket bozuk", tw: "沒有 payload-map.txt：便攜包已損壞", uk: "payload-map.txt відсутній: portable-пакет пошкоджено"));
    };
    let text = fs::read_to_string(&file).map_err(|e| tf!("нельзя прочитать {}: {e}", "cannot read {}: {e}", ar: "لا يمكن قراءة {}: {e}", ja: "{} が読めません: {e}", pt: "não se pode ler {}: {e}", zh: "无法读取 {}：{e}", es: "no se puede leer {}: {e}", de: "{} ist nicht lesbar: {e}", fr: "impossible de lire {} : {e}", tr: "{} okunamıyor: {e}", tw: "無法讀取 {}：{e}", uk: "не відкрити {}: {e}", file.display()))?;
    parse_map(&text)
}

/// The path a packed exe should be at, and a check that the file there is the one the pack was built with.
fn packed(name: &str, entries: &[(String, Mapped)]) -> Result<PathBuf, String> {
    let Some((_, m)) = entries.iter().find(|(n, _)| n == name) else {
        return Err(tf!("{name} нет в payload-map.txt", "{name} is not in payload-map.txt", ar: "{name} غير موجود في payload-map.txt", ja: "{name} は payload-map.txt にありません", pt: "{name} não está em payload-map.txt", zh: "payload-map.txt 中没有 {name}", es: "{name} no está en payload-map.txt", de: "{name} fehlt in payload-map.txt", fr: "{name} n’est pas dans payload-map.txt", tr: "{name} payload-map.txt içinde yok", tw: "payload-map.txt 中沒有 {name}", uk: "{name} відсутній у payload-map.txt"));
    };
    let path = winrust_common::portable::program_dir().join(&m.sub).join(name);
    let bytes = fs::read(&path).map_err(|e| tf!("{name}: файла нет в пакете: {e}", "{name}: the file is missing from the pack: {e}", ar: "{name}: الملف مفقود من الحزمة: {e}", ja: "{name}: パック内にファイルがありません: {e}", pt: "{name}: o arquivo está ausente do pacote: {e}", zh: "{name}：包里没有这个文件：{e}", es: "{name}: el archivo no está en el paquete: {e}", de: "{name}: die Datei fehlt im Pack: {e}", fr: "{name} : le fichier est absent du pack : {e}", tr: "{name}: dosya paket içinde yok: {e}", tw: "{name}：包裡沒有這個檔案：{e}", uk: "{name}: файлу немає в пакеті: {e}"))?;
    let got = winrust_common::store::sha256_hex(&bytes);
    if got != m.sha {
        return Err(tf!("{name}: проверка не пройдена: ожидалось {}, нашлось {}", "{name}: check failed: expected {}, found {}", ar: "{name}: فشل التحقق: المتوقع {}، الموجود {}", ja: "{name}: 検査に失敗: 期待 {}、実測 {}", pt: "{name}: verificação falhou: esperado {}, encontrado {}", zh: "{name}：校验未通过：期望 {}，实际 {}", es: "{name}: la verificación falló: se esperaba {}, se encontró {}", de: "{name}: Prüfung fehlgeschlagen: {} erwartet, {} gefunden", fr: "{name} : vérification échouée : {} attendu, {} trouvé", tr: "{name}: kiểm tra geçemedi: beklenen {}, bulunan {}", tw: "{name}：檢驗未通過：期望 {}，實際 {}", uk: "{name}: перевірка не пройшла: очікувалося {}, знайдено {}", m.sha.as_str(), got.as_str()));
    }
    Ok(path)
}

/// The portable pack's own file for one exe: hash-checked, and already where the install puts it.
pub(crate) fn packed_path(name: &str) -> Result<PathBuf, String> {
    packed(name, &portable_map()?)
}

/// The files an install needs, by name. `get` is what the install closures use instead of joining an unpack folder.
pub(crate) struct Payload {
    files: Vec<(String, PathBuf)>,
}

impl Payload {
    pub(crate) fn new(files: Vec<(String, PathBuf)>) -> Self {
        Self { files }
    }

    pub(crate) fn get(&self, name: &str) -> PathBuf {
        self.files.iter().find(|(n, _)| *n == name).map(|(_, p)| p.clone()).unwrap_or_else(|| PathBuf::from(name))
    }

    /// The folder the payload's files sit in (or were unpacked to): for callers that write their own files next to it.
    pub(crate) fn dir(&self) -> PathBuf {
        self.files.first().and_then(|(_, p)| p.parent().map(|d| d.to_path_buf())).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, sub: &str, sha: &str) -> (String, Mapped) {
        (name.to_string(), Mapped { sub: sub.to_string(), sha: sha.to_string() })
    }

    #[test]
    fn parses_names_subfolders_and_hashes() {
        // the shas are 64 hex digits, as the parser demands
        let map = parse_map("rs.exe = rs-search | 77a1b99a2007d7a439a254be0dfdb53c77a1b99a2007d7a439a254be0dfdb53c\n\n# comment\nTask manager.exe = rtaskmgr | 88a1b99a2007d7a439a254be0dfdb53c88a1b99a2007d7a439a254be0dfdb53c\n").unwrap();
        assert_eq!(map.len(), 2);
        assert_eq!(map[0].0, "rs.exe");
        assert_eq!(map[0].1.sub, "rs-search");
        assert_eq!(map[1].0, "Task manager.exe");
        assert_eq!(map[1].1.sha, "88a1b99a2007d7a439a254be0dfdb53c88a1b99a2007d7a439a254be0dfdb53c");
    }

    #[test]
    fn a_subfolder_with_a_space_survives_the_separator() {
        let map = parse_map(r"a.exe = my dir | 77a1b99a2007d7a439a254be0dfdb53c77a1b99a2007d7a439a254be0dfdb53c").unwrap();
        assert_eq!(map[0].1.sub, "my dir");
    }

    #[test]
    fn a_line_without_the_separator_is_named() {
        let e = parse_map("rs.exe = rs-search").unwrap_err();
        assert!(e.contains("payload-map.txt"), "{e}");
        assert!(e.contains("rs.exe = rs-search"), "{e}");
    }

    #[test]
    fn a_short_or_non_hex_hash_is_named() {
        assert!(parse_map("rs.exe = rs-search | 9f2c").is_err());
        assert!(parse_map(r"rs.exe = rs-search | zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz").is_err());
    }

    #[test]
    fn a_name_absent_from_the_map_is_named() {
        let e = packed("topbar.exe", &[entry("rs.exe", "rs-search", "0")]).unwrap_err();
        assert!(e.contains("topbar.exe"), "{e}");
        assert!(e.contains("payload-map.txt"), "{e}");
    }

    /// A fake pack root with a map and one exe in `Program\`, for the `packed_path` chain.
    ///
    /// `WINRUST_PORTABLE_DIR` is a process-wide setting, so the tests that set it run one at a time.
    static PACK_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct Pack {
        dir: PathBuf,
        keep_env: Option<std::ffi::OsString>,
        _lock: std::sync::MutexGuard<'static, ()>,
    }

    impl Pack {
        fn new(name: &str, map: &str, bytes: &[u8]) -> Self {
            let _lock = PACK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let dir = std::env::temp_dir().join(format!("winrust-payload-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join(r"Program\rs-search")).unwrap();
            fs::write(dir.join("portable"), b"").unwrap();
            fs::write(dir.join("payload-map.txt"), map).unwrap();
            fs::write(dir.join(r"Program\rs-search\rs.exe"), bytes).unwrap();
            let keep_env = std::env::var_os("WINRUST_PORTABLE_DIR");
            unsafe { std::env::set_var("WINRUST_PORTABLE_DIR", &dir) };
            Self { dir, keep_env, _lock }
        }
    }

    impl Drop for Pack {
        fn drop(&mut self) {
            match self.keep_env.take() {
                Some(v) => unsafe { std::env::set_var("WINRUST_PORTABLE_DIR", v) },
                None => unsafe { std::env::remove_var("WINRUST_PORTABLE_DIR") },
            }
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn packed_path_returns_the_hash_checked_pack_file() {
        let sha = winrust_common::store::sha256_hex(b"pack exe");
        let p = Pack::new("ok", &format!("rs.exe = rs-search | {sha}\n"), b"pack exe");
        assert_eq!(packed_path("rs.exe").unwrap(), p.dir.join(r"Program\rs-search\rs.exe"));
    }

    #[test]
    fn a_tampered_pack_file_fails_the_hash_check() {
        let sha = winrust_common::store::sha256_hex(b"the original");
        let _p = Pack::new("tamper", &format!("rs.exe = rs-search | {sha}\n"), b"tampered");
        let e = packed_path("rs.exe").unwrap_err();
        assert!(e.contains("rs.exe"), "{e}");
        assert!(e.contains(&sha), "{e}");
    }

    #[test]
    fn a_damaged_or_absent_map_is_reported() {
        // one Pack at a time: a second while the first holds the lock would deadlock
        {
            let _p = Pack::new("nomap", "# nothing in the map\n", b"");
            let e = packed_path("rs.exe").unwrap_err();
            assert!(e.contains("rs.exe"), "{e}");
        }
        {
            let _p = Pack::new("badmap", "rs.exe = rs-search | zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz\n", b"");
            let e = packed_path("rs.exe").unwrap_err();
            assert!(e.contains("payload-map.txt"), "{e}");
        }
    }

    #[test]
    fn payload_get_returns_the_resolved_paths() {
        let p = Payload::new(vec![("rs.exe".into(), PathBuf::from(r"C:\pack\Program\rs-search\rs.exe"))]);
        assert_eq!(p.get("rs.exe"), PathBuf::from(r"C:\pack\Program\rs-search\rs.exe"));
        // a name that was not asked for is not one of the files: it comes back as-is rather than joined to a folder
        assert_eq!(p.get("topbar.exe"), PathBuf::from("topbar.exe"));
    }

    #[test]
    fn payload_dir_is_the_folder_of_its_files() {
        let p = Payload::new(vec![
            ("rs.exe".into(), PathBuf::from(r"C:\Program Files\plugin-launcher-tmp-1\rs.exe")),
            ("topbar.exe".into(), PathBuf::from(r"C:\Program Files\plugin-launcher-tmp-1\topbar.exe")),
        ]);
        assert_eq!(p.dir(), PathBuf::from(r"C:\Program Files\plugin-launcher-tmp-1"));
        // an empty payload has no folder to speak of
        assert_eq!(Payload::new(vec![]).dir(), PathBuf::new());
    }
}
