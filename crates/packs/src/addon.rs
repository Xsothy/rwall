//! Add-ons (catalog `addons`, since 0.9.4): parts of RWall added on demand instead of shipped
//! in the installer. The only one is `piano`: the recorded notes (`<note>.wav`, about 36 MB).
//! Without them the piano is off; adding them unpacks the notes into `piano-samples` next to
//! wallpaper.toml (where rwall.exe looks first) and Settings switches the piano on.

use crate::catalog::{Item, Kind};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The folder next to wallpaper.toml that holds the piano's notes.
pub const PIANO_DIR: &str = "piano-samples";
/// Written into the folder after a complete install: the add-on's version.
const VERSION_FILE: &str = "addon-version.txt";
const MAX_ENTRIES: usize = 128;
const MAX_TOTAL: u64 = 96 * 1024 * 1024;

/// `C4.wav`, `D#3.wav`, `F#7.wav`... (what synth.rs reads), or the licence text.
fn allowed_name(name: &str) -> bool {
    if name == "LICENSE.txt" {
        return true;
    }
    let Some(stem) = name.strip_suffix(".wav") else { return false };
    let b = stem.as_bytes();
    let (note, octave) = match b.len() {
        2 => (&b[..1], b[1]),
        3 if b[1] == b'#' => (&b[..2], b[2]),
        _ => return false,
    };
    (b'A'..=b'G').contains(&note[0]) && octave.is_ascii_digit()
}

/// Check a downloaded piano pack: only `<note>.wav` files and LICENSE.txt at the zip's root,
/// no folders, size caps, and at least one note. Returns the number of notes.
pub fn verify_piano_pack(zip_path: &Path, item: &Item) -> Result<usize, String> {
    if item.kind != Kind::Addon || item.id != "piano" {
        return Err("that is not the piano".into());
    }
    let f = std::fs::File::open(zip_path).map_err(|e| format!("could not open {}: {e}", zip_path.display()))?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| format!("this is not a piano pack (not a zip): {e}"))?;
    if zip.len() > MAX_ENTRIES {
        return Err(format!("the pack has {} files; at most {MAX_ENTRIES} are allowed", zip.len()));
    }
    let (mut total, mut notes) = (0u64, 0usize);
    for i in 0..zip.len() {
        let e = zip.by_index_raw(i).map_err(|e| format!("could not read the zip: {e}"))?;
        if e.encrypted() {
            return Err("the pack is password protected".into());
        }
        if !e.is_file() || !allowed_name(e.name()) {
            return Err(format!("the pack has a file that isn't a piano note: {:?}", e.name()));
        }
        total += e.size();
        if total > MAX_TOTAL {
            return Err("the pack unpacks to more than 96 MB".into());
        }
        if e.name().ends_with(".wav") {
            notes += 1;
        }
    }
    if notes == 0 {
        return Err("the pack has no notes".into());
    }
    Ok(notes)
}

/// Unpack a verified piano pack into `<cfg_dir>\piano-samples`. It goes into a new folder first,
/// which then replaces the old one, so a failure leaves the old notes as they were.
pub fn install_piano(zip_path: &Path, cfg_dir: &Path, version: &str) -> Result<PathBuf, String> {
    let dest = cfg_dir.join(PIANO_DIR);
    let new = cfg_dir.join(format!("{PIANO_DIR}.new"));
    let old = cfg_dir.join(format!("{PIANO_DIR}.old"));
    let _ = std::fs::remove_dir_all(&new);
    let result = (|| {
        std::fs::create_dir_all(&new).map_err(|e| format!("could not make {}: {e}", new.display()))?;
        let f = std::fs::File::open(zip_path).map_err(|e| format!("could not open the pack: {e}"))?;
        let mut zip = zip::ZipArchive::new(f).map_err(|e| format!("could not read the pack: {e}"))?;
        let mut total = 0u64;
        for i in 0..zip.len() {
            let mut e = zip.by_index(i).map_err(|e| format!("could not read the pack: {e}"))?;
            let name = e.name().to_string();
            if !e.is_file() || !allowed_name(&name) {
                return Err(format!("the pack has a file that isn't a piano note: {name:?}"));
            }
            let mut out = std::fs::File::create(new.join(&name)).map_err(|e| format!("could not write {name}: {e}"))?;
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                let n = e.read(&mut buf).map_err(|e| format!("could not unpack {name}: {e}"))?;
                if n == 0 {
                    break;
                }
                total += n as u64;
                if total > MAX_TOTAL {
                    return Err("the pack unpacks to more than 96 MB".into());
                }
                out.write_all(&buf[..n]).map_err(|e| format!("could not write {name}: {e}"))?;
            }
        }
        std::fs::write(new.join(VERSION_FILE), version).map_err(|e| format!("could not write the version: {e}"))?;
        let _ = std::fs::remove_dir_all(&old);
        if dest.exists() {
            std::fs::rename(&dest, &old).map_err(|e| format!("could not replace the old notes (is the piano playing?): {e}"))?;
        }
        if let Err(e) = std::fs::rename(&new, &dest) {
            let _ = std::fs::rename(&old, &dest);
            return Err(format!("could not put the notes in place: {e}"));
        }
        let _ = std::fs::remove_dir_all(&old);
        Ok(dest.clone())
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&new);
    }
    result
}

/// The piano add-on's version on this PC: from its version file, or "1.0.0" for the notes an
/// older installer put there. None when there are no notes.
pub fn piano_version(cfg_dir: &Path) -> Option<String> {
    let dir = cfg_dir.join(PIANO_DIR);
    if !dir.join("C4.wav").is_file() {
        return None;
    }
    let v = std::fs::read_to_string(dir.join(VERSION_FILE)).ok().map(|s| s.trim().to_string());
    Some(v.filter(|v| rwall_update::Version::parse(v).is_ok()).unwrap_or_else(|| "1.0.0".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item() -> Item {
        Item {
            id: "piano".into(),
            name: "Piano".into(),
            author: "RWall".into(),
            version: "1.0.0".into(),
            blurb: String::new(),
            file: "rwall-piano-1.0.0.zip".into(),
            url: "https://s3.lorsothy.app/rwall/addons/rwall-piano-1.0.0.zip".into(),
            size: 1,
            sha256: "0".repeat(64),
            thumb: "https://rwall.lorsothy.app/x.webp".into(),
            min_version: None,
            kind: Kind::Addon,
        }
    }

    fn zip_with(dir: &Path, files: &[(&str, &[u8])]) -> PathBuf {
        let p = dir.join("piano.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
        p
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rwall-addon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names() {
        for ok in ["C4.wav", "D#3.wav", "A0.wav", "LICENSE.txt"] {
            assert!(allowed_name(ok), "{ok}");
        }
        for bad in ["c4.wav", "H4.wav", "C44.wav", "x/C4.wav", "../C4.wav", "C4.exe", "C#.wav", "readme.md", ""] {
            assert!(!allowed_name(bad), "{bad}");
        }
    }

    #[test]
    fn verifies_installs_and_replaces() {
        let d = tmp("ok");
        let z = zip_with(&d, &[("C4.wav", b"RIFF1"), ("D#4.wav", b"RIFF2"), ("LICENSE.txt", b"cc")]);
        assert_eq!(verify_piano_pack(&z, &item()).unwrap(), 2);
        let cfg = d.join("cfg");
        assert_eq!(piano_version(&cfg), None);
        install_piano(&z, &cfg, "1.0.0").unwrap();
        assert_eq!(std::fs::read(cfg.join("piano-samples/C4.wav")).unwrap(), b"RIFF1");
        assert_eq!(piano_version(&cfg).as_deref(), Some("1.0.0"));
        // an older installer's folder (no version file) counts as 1.0.0, and is replaced
        std::fs::remove_file(cfg.join("piano-samples").join(VERSION_FILE)).unwrap();
        assert_eq!(piano_version(&cfg).as_deref(), Some("1.0.0"));
        install_piano(&z, &cfg, "1.1.0").unwrap();
        assert_eq!(piano_version(&cfg).as_deref(), Some("1.1.0"));
        assert!(!cfg.join("piano-samples.new").exists() && !cfg.join("piano-samples.old").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn refuses_anything_else() {
        let d = tmp("bad");
        for files in [
            vec![("C4.wav", &b"x"[..]), ("evil.exe", &b"x"[..])],
            vec![("notes/C4.wav", &b"x"[..])],
            vec![("LICENSE.txt", &b"x"[..])],
        ] {
            let z = zip_with(&d, &files);
            assert!(verify_piano_pack(&z, &item()).is_err(), "{files:?}");
        }
        let mut w = item();
        w.kind = Kind::Widget;
        let z = zip_with(&d, &[("C4.wav", b"x")]);
        assert!(verify_piano_pack(&z, &w).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
