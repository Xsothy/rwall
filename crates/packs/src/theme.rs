//! Theme packs (format 1, see apps/site/docs/theme-pack-format.md): validate and install.

use crate::catalog::{valid_id, Item, Kind};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

pub const MAX_ENTRIES: usize = 16;
pub const MAX_ENTRY: u64 = 40 * 1024 * 1024;
pub const MAX_TOTAL: u64 = 120 * 1024 * 1024;
const MAX_TOML: u64 = 64 * 1024;
const MAX_SIDE: u32 = 16384;
/// The scene keys, in the order they are returned.
const KEYS: [&str; 5] = ["day", "dawn", "dusk", "night", "mask"];

#[derive(Deserialize)]
struct TomlFile {
    format: Option<i64>,
    theme: Option<TomlTheme>,
    scene: Option<TomlScene>,
}

#[derive(Deserialize)]
struct TomlTheme {
    id: Option<String>,
    name: Option<String>,
    author: Option<String>,
    version: Option<String>,
}

#[derive(Deserialize)]
struct TomlScene {
    day: Option<String>,
    dawn: Option<String>,
    dusk: Option<String>,
    night: Option<String>,
    mask: Option<String>,
    horizon: Option<f64>,
    pixel_rows: Option<f64>,
}

/// One picture inside a pack.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// "day", "dawn", "dusk", "night" or "mask"
    pub key: &'static str,
    /// the file name in the zip (and in the install folder)
    pub file: String,
    pub width: u32,
    pub height: u32,
}

/// A theme pack that passed every check. Nothing is on disk yet except the zip.
#[derive(Debug, Clone)]
pub struct ThemePack {
    pub zip: PathBuf,
    pub id: String,
    /// The scene name, shown in RWall and used as `[scenes."<name>"]`.
    pub name: String,
    pub author: String,
    pub version: String,
    /// Where the sky ends, % from the top, as written in the pack (may be outside 0..90).
    pub horizon: Option<f64>,
    /// As written in the pack. Never applied: it is a global setting.
    pub pixel_rows: Option<f64>,
    /// Pictures in the order day, dawn, dusk, night, mask (only those present).
    pub pictures: Vec<Picture>,
    /// Things worth a heads-up (different picture size, odd horizon...). The pack is usable.
    pub warnings: Vec<String>,
    /// Every file in the zip with its size (includes theme.toml).
    files: Vec<(String, u64)>,
}

impl ThemePack {
    /// The catalog entry and the pack must agree on id and version.
    pub fn check_matches(&self, item: &Item) -> Result<(), String> {
        if item.kind != Kind::Theme {
            return Err("that is not a theme".into());
        }
        if self.id != item.id {
            return Err(format!("the pack is for {:?}, not {:?}", self.id, item.id));
        }
        if self.version != item.version {
            return Err(format!("the pack is version {}, the list says {}", self.version, item.version));
        }
        Ok(())
    }
}

/// What Settings must write into wallpaper.toml after [`install_theme_pack`].
#[derive(Debug, Clone)]
pub struct InstalledTheme {
    /// `<cfg_dir>\themes\<id>`
    pub dir: PathBuf,
    pub id: String,
    pub version: String,
    /// The scene name: write `[scenes."<name>"]`.
    pub name: String,
    /// Scene key (day, dawn, dusk, night, mask) and the full path of the installed file.
    /// Write each as a single-quoted TOML string.
    pub files: Vec<(String, PathBuf)>,
    /// `horizon` for the scene, clamped to 0..=90, or None to leave it out.
    pub horizon: Option<f64>,
    /// An older copy of this id was replaced.
    pub replaced: bool,
}

fn bad_name(n: &str) -> Option<&'static str> {
    if n.is_empty() {
        Some("an empty file name")
    } else if n.ends_with('/') || n.ends_with('\\') {
        Some("a folder")
    } else if n.contains('/') || n.contains('\\') {
        Some("a file inside a folder")
    } else if n.contains("..") || n.contains(':') || n.starts_with('.') {
        Some("an unsafe file name")
    } else {
        None
    }
}

fn layout_ok(n: &str) -> bool {
    n == "theme.toml"
        || n.split_once('.').is_some_and(|(stem, ext)| KEYS.contains(&stem) && matches!(ext, "png" | "jpg"))
}

fn read_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str, max: u64) -> Result<Vec<u8>, String> {
    let entry = zip.by_name(name).map_err(|e| format!("could not read {name}: {e}"))?;
    let mut buf = Vec::new();
    entry.take(max + 1).read_to_end(&mut buf).map_err(|e| format!("could not read {name}: {e}"))?;
    if buf.len() as u64 > max {
        return Err(format!("{name} is bigger than the zip says"));
    }
    Ok(buf)
}

fn open(path: &Path) -> Result<zip::ZipArchive<std::fs::File>, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("could not open {}: {e}", path.display()))?;
    zip::ZipArchive::new(f).map_err(|e| format!("this is not a theme pack (not a zip): {e}"))
}

/// List the zip's files, applying the structure rules. Returns (name, declared size).
fn list_files(zip: &mut zip::ZipArchive<std::fs::File>) -> Result<Vec<(String, u64)>, String> {
    if zip.len() > MAX_ENTRIES {
        return Err(format!("the pack has {} files; at most {MAX_ENTRIES} are allowed", zip.len()));
    }
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(|e| format!("could not read the zip: {e}"))?;
        let name = entry.name().to_string();
        if let Some(why) = bad_name(&name) {
            return Err(format!("the pack has {why}: {name:?}"));
        }
        if entry.is_dir() {
            return Err(format!("the pack has a folder: {name:?}"));
        }
        if entry.encrypted() {
            return Err(format!("{name} is password protected"));
        }
        if entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
            return Err(format!("{name} is a link"));
        }
        if !layout_ok(&name) {
            return Err(format!("the pack has a file RWall doesn't know: {name:?}"));
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            return Err(format!("the pack has {name:?} twice"));
        }
        if entry.size() > MAX_ENTRY {
            return Err(format!("{name} is too big ({} MB)", entry.size() >> 20));
        }
        total += entry.size();
        if total > MAX_TOTAL {
            return Err("the pack unpacks to more than 120 MB".into());
        }
        files.push((name, entry.size()));
    }
    Ok(files)
}

fn clean_text(label: &str, v: Option<String>, max: usize) -> Result<String, String> {
    let v = v.ok_or_else(|| format!("theme.toml: [theme] {label} is missing"))?;
    if v.trim().is_empty() || v.chars().count() > max || v.chars().any(char::is_control) {
        return Err(format!("theme.toml: [theme] {label} is empty, too long or has odd characters"));
    }
    Ok(v)
}

fn decode(bytes: &[u8], file: &str) -> Result<(u32, u32), String> {
    let cant = |e: &dyn std::fmt::Display| format!("{file} is not a picture RWall can read: {e}");
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e| cant(&e))?;
    if !matches!(reader.format(), Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)) {
        return Err(format!("{file} is not a PNG or JPEG picture"));
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let img = reader.decode().map_err(|e| cant(&e))?;
    Ok((image::GenericImageView::width(&img), image::GenericImageView::height(&img)))
}

/// Check a downloaded (or hand-picked) theme pack against every rule in format 1: zip layout
/// (at most 16 files, 40 MB each, 120 MB in all, no folders, no `..`), theme.toml, the file
/// names it points to, and that every picture decodes. Reads the whole zip; nothing is written.
/// Call [`ThemePack::check_matches`] (or [`validate_theme_pack_for`]) to tie it to a catalog item.
pub fn validate_theme_pack(zip_path: &Path) -> Result<ThemePack, String> {
    let mut zip = open(zip_path)?;
    let files = list_files(&mut zip)?;
    if !files.iter().any(|(n, _)| n == "theme.toml") {
        return Err("the pack has no theme.toml".into());
    }
    let text = read_entry(&mut zip, "theme.toml", MAX_TOML)?;
    let text = String::from_utf8(text).map_err(|_| "theme.toml is not text".to_string())?;
    let t: TomlFile = toml::from_str(&text).map_err(|e| format!("theme.toml: {}", e.message()))?;
    match t.format {
        Some(1) => {}
        Some(n) => return Err(format!("this pack is format {n}; this RWall reads format 1. Update RWall.")),
        None => return Err("theme.toml: format is missing".into()),
    }
    let th = t.theme.ok_or("theme.toml: [theme] is missing")?;
    let id = clean_text("id", th.id, 64)?;
    if !valid_id(&id) {
        return Err("theme.toml: [theme] id must be 1 to 64 characters of a-z, 0-9 and -".into());
    }
    let name = clean_text("name", th.name, 100)?;
    let author = clean_text("author", th.author, 100)?;
    let version = clean_text("version", th.version, 32)?;
    rwall_update::Version::parse(&version).map_err(|e| format!("theme.toml: {e}"))?;
    let sc = t.scene.ok_or("theme.toml: [scene] is missing")?;
    if sc.day.is_none() {
        return Err("theme.toml: [scene] day is missing".into());
    }
    for (label, v) in [("horizon", sc.horizon), ("pixel_rows", sc.pixel_rows)] {
        if v.is_some_and(|v| !v.is_finite()) {
            return Err(format!("theme.toml: [scene] {label} must be a number"));
        }
    }

    let given = [("day", &sc.day), ("dawn", &sc.dawn), ("dusk", &sc.dusk), ("night", &sc.night), ("mask", &sc.mask)];
    let mut pictures: Vec<Picture> = Vec::new();
    let mut named: HashSet<&str> = HashSet::new();
    let sizes: HashMap<&str, u64> = files.iter().map(|(n, s)| (n.as_str(), *s)).collect();
    for (key, value) in given {
        let Some(file) = value else { continue };
        if let Some(why) = bad_name(file) {
            return Err(format!("theme.toml: [scene] {key} is {why}: {file:?}"));
        }
        if !sizes.contains_key(file.as_str()) {
            return Err(format!("theme.toml: [scene] {key} names {file}, which is not in the pack"));
        }
        let stem_ok = file.split_once('.').is_some_and(|(stem, _)| stem == key);
        if !stem_ok || file == "theme.toml" {
            return Err(format!("theme.toml: [scene] {key} must name a file called {key}.png or {key}.jpg"));
        }
        named.insert(file.as_str());
        let bytes = read_entry(&mut zip, file, MAX_ENTRY)?;
        let (width, height) = decode(&bytes, file)?;
        pictures.push(Picture { key: KEYS.iter().find(|k| **k == key).unwrap(), file: file.clone(), width, height });
    }
    for (n, _) in &files {
        if n != "theme.toml" && !named.contains(n.as_str()) {
            return Err(format!("the pack has {n}, but theme.toml doesn't use it"));
        }
    }

    let mut warnings = Vec::new();
    let day = pictures[0].clone();
    for p in &pictures[1..] {
        if p.key == "mask" {
            let a = day.width as f64 / day.height as f64;
            let b = p.width as f64 / p.height as f64;
            if (a - b).abs() / a > 0.01 {
                warnings.push("The mask has a different shape from the day picture.".to_string());
            }
        } else if (p.width, p.height) != (day.width, day.height) {
            warnings.push(format!("{} is a different size from day. RWall scales it, but the framing may be off.", p.key));
        }
    }
    if sc.horizon.is_some_and(|h| !(0.0..=90.0).contains(&h)) {
        warnings.push("horizon is outside 0 to 90. RWall limits it.".to_string());
    }
    if sc.pixel_rows.is_some_and(|p| !(60.0..=2000.0).contains(&p)) {
        warnings.push("pixel_rows is outside 60 to 2000. RWall limits it.".to_string());
    }
    Ok(ThemePack {
        zip: zip_path.to_path_buf(),
        id,
        name,
        author,
        version,
        horizon: sc.horizon,
        pixel_rows: sc.pixel_rows,
        pictures,
        warnings,
        files,
    })
}

/// [`validate_theme_pack`] plus [`ThemePack::check_matches`]: the one call after a download.
pub fn validate_theme_pack_for(zip_path: &Path, item: &Item) -> Result<ThemePack, String> {
    let pack = validate_theme_pack(zip_path)?;
    pack.check_matches(item)?;
    Ok(pack)
}

/// Unpack `pack` into `<cfg_dir>\themes\<id>\`. The files go into a temporary folder in
/// `themes` first and the folder is renamed into place, so a failure leaves the old copy (if
/// any) untouched, and other folders are never touched. Returns what to write into
/// wallpaper.toml; this function does not edit it.
pub fn install_theme_pack(pack: &ThemePack, cfg_dir: &Path) -> Result<InstalledTheme, String> {
    if !valid_id(&pack.id) {
        return Err("bad theme id".into());
    }
    let cfg = std::path::absolute(cfg_dir).map_err(|e| e.to_string())?;
    let themes = cfg.join("themes");
    let dest = themes.join(&pack.id);
    let pid = std::process::id();
    let tmp = themes.join(format!(".tmp-{}-{pid}", pack.id));
    let old = themes.join(format!(".old-{}-{pid}", pack.id));
    std::fs::create_dir_all(&themes).map_err(|e| format!("could not make {}: {e}", themes.display()))?;
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_dir_all(&old);

    let result = (|| {
        let mut zip = open(&pack.zip)?;
        let now = list_files(&mut zip)?;
        if now != pack.files {
            return Err("the pack changed after it was checked".to_string());
        }
        std::fs::create_dir(&tmp).map_err(|e| format!("could not make {}: {e}", tmp.display()))?;
        for (name, size) in &pack.files {
            let bytes = read_entry(&mut zip, name, MAX_ENTRY)?;
            if bytes.len() as u64 != *size {
                return Err(format!("{name} is not the size the zip says"));
            }
            std::fs::write(tmp.join(name), bytes).map_err(|e| format!("could not write {name}: {e}"))?;
        }
        let replaced = dest.exists();
        if replaced {
            std::fs::rename(&dest, &old).map_err(|e| format!("could not replace the old {}: {e}", pack.id))?;
        }
        if let Err(e) = std::fs::rename(&tmp, &dest) {
            if replaced {
                let _ = std::fs::rename(&old, &dest);
            }
            return Err(format!("could not install {}: {e}", pack.id));
        }
        Ok(replaced)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    let replaced = result?;
    let _ = std::fs::remove_dir_all(&old);

    Ok(InstalledTheme {
        files: pack.pictures.iter().map(|p| (p.key.to_string(), dest.join(&p.file))).collect(),
        dir: dest,
        id: pack.id.clone(),
        version: pack.version.clone(),
        name: pack.name.clone(),
        horizon: pack.horizon.map(|h| h.clamp(0.0, 90.0)),
        replaced,
    })
}

/// The version of theme `id` installed in `<cfg_dir>\themes\<id>`, read from the theme.toml
/// that [`install_theme_pack`] keeps there. None when it isn't installed.
pub fn installed_version(cfg_dir: &Path, id: &str) -> Option<String> {
    if !valid_id(id) {
        return None;
    }
    let text = std::fs::read_to_string(cfg_dir.join("themes").join(id).join("theme.toml")).ok()?;
    let t: TomlFile = toml::from_str(&text).ok()?;
    t.theme?.version
}

// ---------------------------------------------------------------- export

/// What to put in a pack made from one of the user's scenes ([`export_theme_pack`]).
#[derive(Debug, Clone)]
pub struct ThemeExport {
    /// `[theme] name`: the scene name.
    pub name: String,
    /// `[theme] author`.
    pub author: String,
    /// `[theme] version` (x.y.z).
    pub version: String,
    /// Scene key (day, dawn, dusk, night, mask) and the picture's full path. Day is required.
    pub pictures: Vec<(String, PathBuf)>,
    /// Where the sky ends, % from the top, when the scene sets it.
    pub horizon: Option<f64>,
}

/// A pack id made from a scene name: lowercase a-z, 0-9 and single dashes ("Cozy Village 2"
/// -> "cozy-village-2"). "my-theme" when nothing usable is left.
pub fn theme_id_from(name: &str) -> String {
    let mut id = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            id.push(c);
        } else if !id.ends_with('-') && !id.is_empty() {
            id.push('-');
        }
    }
    let mut id: String = id.trim_end_matches('-').chars().take(64).collect();
    while id.ends_with('-') {
        id.pop();
    }
    if id.is_empty() { "my-theme".into() } else { id }
}

/// The picture for one key as pack bytes and extension: PNG and JPEG files are copied as they
/// are; other pictures (WebP, BMP) become PNG. Videos can't go in a pack.
fn pack_picture(key: &str, path: &Path) -> Result<(Vec<u8>, &'static str), String> {
    let shown = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
    let bytes = std::fs::read(path).map_err(|e| format!("could not read the {key} picture {shown}: {e}"))?;
    let reader = image::ImageReader::new(Cursor::new(&bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    let out = match reader.format() {
        Some(image::ImageFormat::Png) => (bytes, "png"),
        Some(image::ImageFormat::Jpeg) => (bytes, "jpg"),
        Some(_) => {
            let img = reader.decode().map_err(|e| format!("could not read the {key} picture {shown}: {e}"))?;
            let mut png = Cursor::new(Vec::new());
            img.write_to(&mut png, image::ImageFormat::Png).map_err(|e| format!("could not convert the {key} picture: {e}"))?;
            (png.into_inner(), "png")
        }
        None => return Err(format!("the {key} picture {shown} is not a picture (a video can't go in a theme)")),
    };
    if out.0.len() as u64 > MAX_ENTRY {
        return Err(format!("the {key} picture is bigger than 40 MB"));
    }
    Ok(out)
}

/// Write `spec` as a format-1 theme pack at `out` (a .zip). The pack is written next to `out`
/// first and checked with [`validate_theme_pack`], so `out` only ever holds a pack that RWall
/// (and the importer on another PC) accepts. Returns the checked pack.
pub fn export_theme_pack(spec: &ThemeExport, out: &Path) -> Result<ThemePack, String> {
    use std::io::Write;
    let id = theme_id_from(&spec.name);
    if !spec.pictures.iter().any(|(k, _)| k == "day") {
        return Err("the scene has no Day picture".into());
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut scene = toml::Table::new();
    for key in KEYS {
        let Some((_, path)) = spec.pictures.iter().find(|(k, _)| k == key) else { continue };
        let (bytes, ext) = pack_picture(key, path)?;
        let file = format!("{key}.{ext}");
        scene.insert(key.into(), file.clone().into());
        files.push((file, bytes));
    }
    if let Some(h) = spec.horizon.filter(|h| h.is_finite()) {
        scene.insert("horizon".into(), h.clamp(0.0, 90.0).into());
    }
    let mut theme = toml::Table::new();
    theme.insert("id".into(), id.into());
    theme.insert("name".into(), spec.name.trim().into());
    theme.insert("author".into(), spec.author.trim().into());
    theme.insert("version".into(), spec.version.trim().into());
    let mut root = toml::Table::new();
    root.insert("format".into(), 1.into());
    root.insert("theme".into(), theme.into());
    root.insert("scene".into(), scene.into());
    let text = toml::to_string(&root).map_err(|e| e.to_string())?;

    let tmp = out.with_extension("zip.part");
    let written = (|| {
        let f = std::fs::File::create(&tmp).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
        let mut zip = zip::ZipWriter::new(f);
        let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        // pictures are compressed already
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("theme.toml", deflate).map_err(|e| e.to_string())?;
        zip.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        for (name, bytes) in &files {
            zip.start_file(name.as_str(), stored).map_err(|e| e.to_string())?;
            zip.write_all(bytes).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
        validate_theme_pack(&tmp)
    })();
    match written {
        Ok(_) => {
            std::fs::rename(&tmp, out).map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                format!("could not save {}: {e}", out.display())
            })?;
            let mut pack = validate_theme_pack(out)?;
            pack.zip = out.to_path_buf();
            Ok(pack)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}
