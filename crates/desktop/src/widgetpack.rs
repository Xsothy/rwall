//! Widget packages: `widgets/<id>/widget.toml` plus the WebAssembly module it names.
//! The format is described in widgets/README.md. Shared with the settings app, which only
//! lists them; the engine runs them (plugins.rs).

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The interface version this rwall implements (`api` in widget.toml).
/// 2 added internet time, time zones and settings (`utc_ms`, `zone`, `sync`, `setting`).
/// 3 added a feed: one HTTPS URL from widget.toml that rwall fetches for it (`feed`, `feed_status`).
/// 4 added the feed's picture and link: paths on the feed's own site (`feed_image`, `open_link`).
/// 5 added resize (`hit` = 3, `resize`, `bounds`), sandboxed per-instance storage (`store_read`,
///   `store_write`, `edit_store`), and multi-instance widgets (`multiple`, `spawn_copy`, `close_self`).
pub const API: u32 = 5;

/// `[feed]` in widget.toml (api 3): rwall fetches this one URL every `minutes` and hands the
/// widget the text. The widget itself still has no network and can't change the URL.
#[derive(Deserialize, Clone, Debug)]
pub struct Feed {
    /// must be https://
    pub url: String,
    /// a `[[settings]]` key whose value is sent as `Authorization: Bearer <value>` (optional)
    #[serde(default)]
    pub key_setting: String,
    #[serde(default = "fifteen")]
    pub minutes: u32,
}

fn fifteen() -> u32 {
    15
}

/// One `[[settings]]` entry of widget.toml: shown in Settings -> Widgets and saved to
/// `[widgets.<id>].<key>`, where the widget reads it with the `setting` import.
#[derive(Deserialize, Clone, Debug, serde::Serialize)]
pub struct SettingDef {
    pub key: String,
    pub label: String,
    /// "text", "switch", "select" (with `options`), "zones" (a list of time zones)
    #[serde(default = "text", rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub default: Option<toml::Value>,
    #[serde(default)]
    pub help: String,
    #[serde(default)]
    pub options: Vec<String>,
}

fn text() -> String {
    "text".into()
}

#[derive(Deserialize, Clone, Debug)]
#[allow(dead_code)] // description and author are for the settings app
pub struct Manifest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    /// interface version the widget was written for
    #[serde(default = "one")]
    pub api: u32,
    /// the module, relative to the widget's folder
    #[serde(default = "entry")]
    pub entry: String,
    /// used when the module has no `hit` export: drag it anywhere (true) or never (false)
    #[serde(default = "yes")]
    pub draggable: bool,
    /// allow creating multiple desktop instances of this widget (api 5, e.g. sticky notes)
    #[serde(default)]
    pub multiple: bool,
    /// settings the widget offers (api 2)
    #[serde(default)]
    pub settings: Vec<SettingDef>,
    /// data rwall fetches for the widget (api 3)
    #[serde(default)]
    pub feed: Option<Feed>,
}

fn one() -> u32 {
    1
}
fn entry() -> String {
    "widget.wasm".into()
}
fn yes() -> bool {
    true
}

#[derive(Clone, Debug)]
pub struct Package {
    /// the folder name; `[widgets.<id>]` in wallpaper.toml
    pub id: String,
    pub dir: PathBuf,
    pub manifest: Manifest,
}

impl Package {
    pub fn module(&self) -> PathBuf {
        self.dir.join(&self.manifest.entry)
    }
}

/// `widgets` next to the settings file, or in a folder above the exe (the repo layout keeps it
/// in crates/desktop, the exe in target/).
pub fn folder(cfg_dir: &Path) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    std::iter::once(cfg_dir)
        .chain(exe.iter().flat_map(|e| e.ancestors().skip(1).take(5)))
        .flat_map(|d| [d.join("widgets"), d.join("crates").join("desktop").join("widgets")])
        .find(|d| d.is_dir())
}

/// Every widget package in `folder`, sorted by id. Broken ones are returned as errors.
pub fn discover(folder: &Path) -> Vec<Result<Package, String>> {
    let Ok(rd) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.join("widget.toml").is_file()).collect();
    dirs.sort();
    dirs.into_iter().map(|d| load(&d)).collect()
}

pub fn load(dir: &Path) -> Result<Package, String> {
    let id = dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let text = std::fs::read_to_string(dir.join("widget.toml")).map_err(|e| format!("widget {id}: {e}"))?;
    let manifest: Manifest = toml::from_str(&text).map_err(|e| format!("widget {id}: widget.toml: {e}"))?;
    if manifest.api > API {
        return Err(format!("widget {id}: needs a newer rwall (widget api {}, this rwall has {API})", manifest.api));
    }
    if let Some(feed) = &manifest.feed {
        if !feed.url.starts_with("https://") || feed.url.chars().any(char::is_whitespace) {
            return Err(format!("widget {id}: [feed] url must be an https:// address"));
        }
    }
    Ok(Package { id, dir: dir.to_path_buf(), manifest })
}

/// A widget id from a folder or file name: letters, digits, `-` and `_`.
#[allow(dead_code)] // used by the settings app
pub fn clean_id(name: &str) -> String {
    let id: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let id = id.trim_matches('-').to_string();
    if id.is_empty() { "widget".into() } else { id }
}

/// Copy a widget folder (one holding widget.toml) into `widgets` as `widgets/<id>`,
/// replacing an older copy. Checks it first. Returns the installed package and whether
/// it replaced one.
#[allow(dead_code)]
pub fn install_folder(src: &Path, widgets: &Path) -> Result<(Package, bool), String> {
    let checked = load(src)?;
    std::fs::metadata(checked.module()).map_err(|_| format!("{} is missing (widget.toml says entry = \"{}\")", checked.manifest.entry, checked.manifest.entry))?;
    let id = clean_id(&checked.id);
    let dest = widgets.join(&id);
    if dest.canonicalize().ok().is_some_and(|d| src.canonicalize().ok().as_ref() == Some(&d)) {
        return Ok((checked, true)); // it is already there
    }
    let replaced = dest.exists();
    // into a temporary folder first, so a failed copy leaves the old one alone
    let tmp = widgets.join(format!(".import-{id}"));
    let _ = std::fs::remove_dir_all(&tmp);
    copy_dir(src, &tmp, 0).map_err(|e| format!("can't copy the widget: {e}"))?;
    if replaced {
        std::fs::remove_dir_all(&dest).map_err(|e| format!("can't replace the old {id}: {e}"))?;
    }
    std::fs::rename(&tmp, &dest).map_err(|e| format!("can't install {id}: {e}"))?;
    Ok((load(&dest)?, replaced))
}

#[allow(dead_code)]
fn copy_dir(src: &Path, dst: &Path, depth: u32) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)?.flatten() {
        let name = e.file_name();
        let ty = e.file_type()?;
        // skip build output and VCS folders: only the package matters
        if ty.is_dir() && ["target", ".git", "node_modules"].iter().any(|n| name == *n) {
            continue;
        }
        if ty.is_dir() && depth < 8 {
            copy_dir(&e.path(), &dst.join(&name), depth + 1)?;
        } else if ty.is_file() {
            std::fs::copy(e.path(), dst.join(&name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids_are_cleaned() {
        assert_eq!(super::clean_id("World Clock v2"), "world-clock-v2");
        assert_eq!(super::clean_id("../.."), "widget");
    }

    #[test]
    fn settings_parse() {
        let m: super::Manifest = toml::from_str(
            "name = \"C\"\napi = 2\n[[settings]]\nkey = \"zones\"\nlabel = \"Zones\"\ntype = \"zones\"\ndefault = \"Asia/Tokyo\"\n",
        )
        .unwrap();
        assert_eq!((m.settings[0].kind.as_str(), m.settings[0].key.as_str()), ("zones", "zones"));
    }

    #[test]
    fn feed_parses_with_defaults() {
        let m: super::Manifest = toml::from_str("name = \"S\"\napi = 3\n[feed]\nurl = \"https://example.com/x\"\n").unwrap();
        let f = m.feed.unwrap();
        assert_eq!((f.url.as_str(), f.minutes, f.key_setting.as_str()), ("https://example.com/x", 15, ""));
    }

    #[test]
    fn manifest_defaults() {
        let m: super::Manifest = toml::from_str("name = \"Clock\"").unwrap();
        assert_eq!((m.api, m.entry.as_str(), m.draggable), (1, "widget.wasm", true));
    }
}

#[cfg(test)]
mod install_tests {
    use std::path::Path;

    #[test]
    fn importing_copies_checks_and_updates() {
        // found upwards (crates/desktop has it), so it works from rwall and from the settings app,
        // which borrows this file
        let clock = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().flat_map(|a| [a.join("widgets"), a.join("crates/desktop/widgets")]).map(|w| w.join("clock")).find(|p| p.is_dir()).expect("the widgets/clock folder");
        let widgets = std::env::temp_dir().join(format!("rwall-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&widgets);
        std::fs::create_dir_all(&widgets).unwrap();
        let (pkg, replaced) = super::install_folder(&clock, &widgets).unwrap();
        assert_eq!((pkg.id.as_str(), replaced), ("clock", false));
        assert!(widgets.join("clock/widget.wasm").is_file());
        assert!(!widgets.join("clock/target").exists(), "build output is left behind");
        let (_, replaced) = super::install_folder(&clock, &widgets).unwrap();
        assert!(replaced, "a second import updates it");
        // no widget.toml: refused, nothing installed
        let bad = widgets.join("../rwall-install-bad");
        std::fs::create_dir_all(&bad).unwrap();
        assert!(super::install_folder(&bad, &widgets).is_err());
        assert_eq!(super::discover(&widgets).len(), 1);
        let _ = std::fs::remove_dir_all(&widgets);
        let _ = std::fs::remove_dir_all(&bad);
    }
}
