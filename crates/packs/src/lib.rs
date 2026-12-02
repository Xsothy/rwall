//! rwall-packs: RWall's theme and widget list, shared by rwall.exe and Settings.
//! Plan: docs/plan-app-site.md, Phase 2. Pack format: apps/site/docs/theme-pack-format.md.
//!
//! # Flow
//!
//! 1. The user opens "Get more" (or an `rwall://add/...` link arrives).
//!    [`fetch_catalog`] -> [`Catalog`]. Never at boot, never in the background.
//! 2. A link goes through [`parse_link`], then `Catalog::find(kind, id)`. The link never
//!    carries a URL. Items where `!is_installable(item, CURRENT_VERSION)` are shown as
//!    "needs a newer RWall".
//! 3. ALWAYS show the confirm card ("Add <name> by <author>, <size>?") before downloading.
//! 4. [`download_item`] -> `<dir>\<id>.zip`.
//! 5. Themes: [`validate_theme_pack_for`], then [`install_theme_pack`], then Settings writes
//!    `[scenes."<name>"]` through its Settings doc module (single-quoted full paths, asks
//!    Replace / Keep both when the name exists, `pixel_rows` is not applied) and offers
//!    "Use it now" (`[images] scene`). Widgets: [`verify_widget_pack`], then the existing
//!    importer (see [`widget`]).
//! 6. Delete the downloaded zip afterwards.
//!
//! # Privacy and trust
//!
//! Plain GETs, User-Agent `RWall` (no version), no query string, no redirects, no cookies.
//! There is no signature: packs are data and sandboxed wasm. Integrity is HTTPS, the host
//! allow-list (`https://s3.lorsothy.app/rwall/themes/` or `.../widgets/`), the sha256 and
//! exact size in the catalog, strict pack validation and the user's confirmation.
//!
//! All functions return `Result<_, String>`; the text is plain English, fit for the UI.

mod addon;
mod catalog;
mod link;
mod net;
mod theme;
mod widget;

pub use catalog::{
    fetch_catalog, fetch_catalog_from, is_installable, parse_catalog, valid_id, Catalog, Item, Kind, CATALOG_URL,
    MAX_CATALOG, MAX_PACK, ADDON_PREFIX, THEME_PREFIX, THUMB_PREFIX, WIDGET_PREFIX,
};
pub use addon::{install_piano, piano_version, verify_piano_pack, PIANO_DIR};
pub use link::{parse_link, Link};
pub use net::download_item;
pub use theme::{
    export_theme_pack, install_theme_pack, installed_version, theme_id_from, validate_theme_pack, validate_theme_pack_for,
    InstalledTheme, Picture, ThemeExport, ThemePack,
};
pub use widget::{verify_widget_pack, WidgetPackInfo};

/// The version of the program using this crate (the workspace version), for [`is_installable`].
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[doc(hidden)]
pub use net::download_from;

#[cfg(test)]
mod tests;
