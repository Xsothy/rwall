//! catalog.json (schema 1): parse, validate, fetch.

use crate::net;
use serde::Deserialize;
use std::collections::HashSet;

/// Where the list lives. Fetch it only when the user opens "Get more".
pub const CATALOG_URL: &str = "https://rwall.lorsothy.app/catalog.json";
pub const THEME_PREFIX: &str = "https://s3.lorsothy.app/rwall/themes/";
pub const WIDGET_PREFIX: &str = "https://s3.lorsothy.app/rwall/widgets/";
/// Add-ons that are neither themes nor widgets, like the piano recordings (since 0.9.4).
pub const ADDON_PREFIX: &str = "https://s3.lorsothy.app/rwall/addons/";
pub const THUMB_PREFIX: &str = "https://rwall.lorsothy.app/";
/// catalog.json may not be bigger than this.
pub const MAX_CATALOG: u64 = 256 * 1024;
/// A pack may not be bigger than this (also the cap for `Item::size`).
pub const MAX_PACK: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Theme,
    Widget,
    /// A part of RWall added on demand (`piano`: the recorded notes). Listed under `addons`,
    /// which RWall 0.9.3 and older ignore.
    Addon,
}

impl Kind {
    /// "theme" or "widget" (the word used in rwall:// links).
    pub fn word(self) -> &'static str {
        match self {
            Kind::Theme => "theme",
            Kind::Widget => "widget",
            Kind::Addon => "addon",
        }
    }
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            Kind::Theme => THEME_PREFIX,
            Kind::Widget => WIDGET_PREFIX,
            Kind::Addon => ADDON_PREFIX,
        }
    }
}

/// One theme or widget in the list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    #[serde(default)]
    pub blurb: String,
    pub file: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub thumb: String,
    #[serde(default)]
    pub min_version: Option<String>,
    /// Set by [`parse_catalog`] from the list the item came from.
    #[serde(skip, default = "default_kind")]
    pub kind: Kind,
}

fn default_kind() -> Kind {
    Kind::Theme
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Raw {
    schema: u32,
    #[serde(default)]
    themes: Vec<Item>,
    #[serde(default)]
    widgets: Vec<Item>,
    #[serde(default)]
    addons: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Catalog {
    pub themes: Vec<Item>,
    pub widgets: Vec<Item>,
    pub addons: Vec<Item>,
}

impl Catalog {
    /// Look an id up (what an `rwall://add/...` link needs).
    pub fn find(&self, kind: Kind, id: &str) -> Option<&Item> {
        let list = match kind {
            Kind::Theme => &self.themes,
            Kind::Widget => &self.widgets,
            Kind::Addon => &self.addons,
        };
        list.iter().find(|i| i.id == id)
    }
}

/// Is `id` 1 to 64 characters of a-z, 0-9 and `-`?
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Can `item` be installed by the running app (`current` = "0.9.0")? False when its
/// `min_version` is newer than `current`. Show those as "needs a newer RWall".
pub fn is_installable(item: &Item, current: &str) -> bool {
    match &item.min_version {
        None => true,
        Some(min) => !rwall_update::is_newer(min, current),
    }
}

/// `url` starts with `prefix` and nothing in the rest can change where it points.
fn safe_url(url: &str, prefix: &str) -> bool {
    let Some(rest) = url.strip_prefix(prefix) else { return false };
    !rest.is_empty()
        && url.len() < 512
        && !rest.contains(['@', '\\', '#', '?', '%'])
        && !rest.chars().any(|c| c.is_whitespace() || c.is_control())
        && !rest.split('/').any(|seg| seg.is_empty() || seg == ".." || seg == ".")
}

pub(crate) fn url_ok(kind: Kind, url: &str) -> bool {
    safe_url(url, kind.prefix()) && url.to_ascii_lowercase().ends_with(".zip")
}

fn check_item(item: &mut Item, kind: Kind) -> Result<(), String> {
    item.kind = kind;
    let w = kind.word();
    let id = item.id.clone();
    let bad = |what: &str| format!("{w} {id:?}: {what}");
    if !valid_id(&item.id) {
        return Err(bad("the id must be 1 to 64 characters of a-z, 0-9 and -"));
    }
    for (label, v, max) in [("name", &item.name, 100), ("author", &item.author, 100), ("blurb", &item.blurb, 1000)] {
        if v.chars().count() > max || v.chars().any(char::is_control) {
            return Err(bad(&format!("{label} is too long or has odd characters")));
        }
    }
    if item.name.trim().is_empty() || item.author.trim().is_empty() {
        return Err(bad("name and author can't be empty"));
    }
    rwall_update::Version::parse(&item.version).map_err(|e| bad(&e))?;
    if let Some(min) = &item.min_version {
        rwall_update::Version::parse(min).map_err(|e| bad(&format!("min_version: {e}")))?;
    }
    if !url_ok(kind, &item.url) {
        return Err(bad(&format!("url is not a .zip under {}", kind.prefix())));
    }
    if !safe_url(&item.thumb, THUMB_PREFIX) {
        return Err(bad(&format!("thumb is not under {THUMB_PREFIX}")));
    }
    let last = item.url.rsplit('/').next().unwrap_or("");
    if item.file != last || !item.file.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')) {
        return Err(bad("file must be the last part of url"));
    }
    if item.size == 0 || item.size > MAX_PACK {
        return Err(bad(&format!("size {} is not allowed", item.size)));
    }
    if item.sha256.len() != 64 || !item.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(bad("sha256 must be 64 lowercase hex characters"));
    }
    Ok(())
}

/// Parse and check catalog.json. Anything wrong anywhere refuses the whole file, so a site
/// mistake is loud instead of half-shown. Unknown fields are ignored.
pub fn parse_catalog(bytes: &[u8]) -> Result<Catalog, String> {
    if bytes.len() as u64 > MAX_CATALOG {
        return Err(format!("catalog.json is too big ({} bytes)", bytes.len()));
    }
    let mut raw: Raw = serde_json::from_slice(bytes).map_err(|e| format!("catalog.json is not valid: {e}"))?;
    if raw.schema != 1 {
        return Err(format!("catalog.json schema {} is not supported", raw.schema));
    }
    for (list, kind) in [(&mut raw.themes, Kind::Theme), (&mut raw.widgets, Kind::Widget), (&mut raw.addons, Kind::Addon)] {
        let mut seen = HashSet::new();
        for item in list.iter_mut() {
            check_item(item, kind)?;
            if !seen.insert(item.id.clone()) {
                return Err(format!("{} {:?} is listed twice", kind.word(), item.id));
            }
        }
    }
    Ok(Catalog { themes: raw.themes, widgets: raw.widgets, addons: raw.addons })
}

/// Download and check the list from the website. One plain GET, nothing sent about the user.
pub fn fetch_catalog() -> Result<Catalog, String> {
    fetch_catalog_from(CATALOG_URL)
}

/// [`fetch_catalog`] from another URL (tests).
pub fn fetch_catalog_from(url: &str) -> Result<Catalog, String> {
    let agent = net::agent(std::time::Duration::from_secs(20));
    parse_catalog(&net::get_limited(&agent, url, MAX_CATALOG)?)
}
