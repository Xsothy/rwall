//! Widget packs: verify-only helpers. The install itself is Settings' existing import path.

use crate::catalog::{Item, Kind};
use std::io::Read;
use std::path::Path;

const MAX_ENTRIES: usize = 512;
const MAX_TOTAL: u64 = 64 * 1024 * 1024;
const MAX_TOML: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct WidgetPackInfo {
    /// `name` from widget.toml
    pub name: String,
    /// `api` from widget.toml (the default is 1). widgetpack::install_folder refuses a newer one.
    pub api: u32,
    /// The single top folder holding widget.toml, or None when it sits at the zip root.
    pub folder: Option<String>,
}

fn clean_id(name: &str) -> String {
    let id: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    id.trim_matches('-').to_string()
}

/// Every part of `path` can be a normal file on Windows: not a device name (CON, NUL, COM1...),
/// not ending in a dot or space, none of the characters Windows refuses, and not too long.
fn windows_safe(path: &str) -> bool {
    const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
    path.len() <= 200
        && path.trim_end_matches('/').split('/').all(|part| {
            let stem = part.split('.').next().unwrap_or("").trim_end().to_ascii_lowercase();
            let b = stem.as_bytes();
            let device = DEVICES.contains(&stem.as_str())
                || (b.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && b[3].is_ascii_digit());
            !part.is_empty()
                && !device
                && !part.ends_with(['.', ' '])
                && !part.contains(['<', '>', '"', '|', '?', '*'])
                && !part.chars().any(char::is_control)
        })
}

/// Check a downloaded widget zip before handing it to Settings' importer: entry count and
/// size caps, no absolute or `..` paths, widget.toml at the root or in one top folder and
/// readable, and the id the importer will install it under equals `item.id` (the zip's file
/// name `<id>.zip` when widget.toml is at the root, otherwise the top folder's name).
pub fn verify_widget_pack(zip_path: &Path, item: &Item) -> Result<WidgetPackInfo, String> {
    if item.kind != Kind::Widget {
        return Err("that is not a widget".into());
    }
    let f = std::fs::File::open(zip_path).map_err(|e| format!("could not open {}: {e}", zip_path.display()))?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| format!("this is not a widget pack (not a zip): {e}"))?;
    if zip.len() > MAX_ENTRIES {
        return Err(format!("the pack has {} files; at most {MAX_ENTRIES} are allowed", zip.len()));
    }
    let mut total = 0u64;
    let mut toml_at: Option<String> = None;
    for i in 0..zip.len() {
        let e = zip.by_index_raw(i).map_err(|e| format!("could not read the zip: {e}"))?;
        if e.enclosed_name().is_none() || e.name().contains(['\\', ':']) || !windows_safe(e.name()) {
            return Err(format!("the pack has an unsafe path: {:?}", e.name()));
        }
        if e.encrypted() {
            return Err("the pack is password protected".into());
        }
        total += e.size();
        if total > MAX_TOTAL {
            return Err("the pack unpacks to more than 64 MB".into());
        }
        let n = e.name();
        if n == "widget.toml" || (n.ends_with("/widget.toml") && n.matches('/').count() == 1) {
            if toml_at.is_some() {
                return Err("the pack holds several widgets".into());
            }
            toml_at = Some(n.to_string());
        }
    }
    let at = toml_at.ok_or("there is no widget.toml in the pack")?;
    let mut text = Vec::new();
    zip.by_name(&at)
        .map_err(|e| e.to_string())?
        .take(MAX_TOML + 1)
        .read_to_end(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() as u64 > MAX_TOML {
        return Err("widget.toml is too big".into());
    }
    let v: toml::Value = toml::from_str(&String::from_utf8(text).map_err(|_| "widget.toml is not text")?)
        .map_err(|e| format!("widget.toml: {}", e.message()))?;
    let name = v.get("name").and_then(|n| n.as_str()).ok_or("widget.toml: name is missing")?.to_string();
    let api = v.get("api").and_then(|a| a.as_integer()).unwrap_or(1).clamp(0, u32::MAX as i64) as u32;
    let folder = at.split_once('/').map(|(d, _)| d.to_string());
    let installs_as = match &folder {
        Some(d) => clean_id(d),
        None => clean_id(zip_path.file_stem().and_then(|s| s.to_str()).unwrap_or("")),
    };
    if installs_as != item.id {
        return Err(format!("the pack would install as {installs_as:?}, not {:?}", item.id));
    }
    Ok(WidgetPackInfo { name, api, folder })
}
