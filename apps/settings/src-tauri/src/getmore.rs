//! "Get more": the theme and widget list from the website (rwall-packs), the confirm-then-add
//! flow, and the hand-over of `--add theme:<id>` links. All network goes through this side
//! (the page's CSP allows none), and only when the user opens Get more or presses Add.
//!
//! Nothing is downloaded until the page calls `pack_install`, which it does only after the
//! user pressed Add on a confirm card.

use crate::doc::{scene_names, scenes_mut};
use crate::App;
use rwall_packs::{self as packs, Catalog, InstalledTheme, Item, Kind, ThemePack};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, State};
use toml_edit::{DocumentMut, Item as TItem, Table};

/// A thumbnail may not be bigger than this (it becomes a `data:` URL in the page).
const MAX_THUMB: u64 = 512 * 1024;
/// A hand-over request file older than this is ignored.
const REQUEST_MAX_AGE: Duration = Duration::from_secs(120);
const REQUEST_FILE: &str = "get-more-request.txt";

/// Get-more bits kept for the life of the window.
#[derive(Default)]
pub struct Gm {
    busy: AtomicBool,
    cancel: Arc<AtomicBool>,
    /// The list last loaded (`pack_install` looks ids up here; a link never carries a URL).
    catalog: Mutex<Option<Catalog>>,
    /// A theme that passed every check and waits for the user's choice about a scene name.
    pending: Mutex<Option<Pending>>,
    /// `--add theme:<id>` from the command line (handed to the page once).
    start_add: Mutex<Option<(Kind, String)>>,
}

struct Pending {
    pack: ThemePack,
    tmp: PathBuf,
    cfg_dir: PathBuf,
}

impl Gm {
    pub fn new(add: Option<(Kind, String)>) -> Self {
        Gm { start_add: Mutex::new(add), ..Default::default() }
    }
}

// ---------------------------------------------------------------- pure parts

/// `theme:<id>` / `widget:<id>` (the `--add` value), checked by the same parser as links.
pub fn parse_add(value: &str) -> Option<(Kind, String)> {
    let (kind, id) = value.split_once(':')?;
    let l = packs::parse_link(&format!("rwall://add/{kind}/{id}"))?;
    Some((l.kind, l.id))
}

/// `data:image/...;base64,...` for a PNG, JPEG or WebP, judged by its first bytes (never by
/// what the server says). None for anything else.
pub fn thumb_data_url(bytes: &[u8]) -> Option<String> {
    use base64::Engine as _;
    let mime = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        return None;
    };
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Fetch one thumbnail: a plain GET on the allowed host, no redirects, at most 512 KB.
fn fetch_thumb(url: &str) -> Option<String> {
    use std::io::Read;
    if !url.starts_with(packs::THUMB_PREFIX) || url.contains(['?', '#', '%']) {
        return None;
    }
    let agent = ureq::AgentBuilder::new()
        .user_agent(rwall_update::USER_AGENT)
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(10))
        .redirects(0)
        .build();
    let resp = agent.get(url).call().ok()?;
    if resp.status() != 200 {
        return None;
    }
    let mut buf = Vec::new();
    resp.into_reader().take(MAX_THUMB + 1).read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > MAX_THUMB {
        return None;
    }
    thumb_data_url(&buf)
}

/// The scene name to use when `base` is taken: "Name (2)", "Name (3)"...
pub fn keep_both_name(doc: &DocumentMut, base: &str) -> String {
    let names = scene_names(doc);
    (2..).map(|i| format!("{base} ({i})")).find(|n| !names.contains(n)).unwrap()
}

/// A TOML string in single quotes (a full Windows path needs no escaping); a normal quoted
/// string when the text holds a `'` or a control character.
fn literal(s: &str) -> toml_edit::Value {
    if s.contains('\'') || s.chars().any(|c| c.is_control()) {
        return s.into();
    }
    // parsing keeps the single quotes as written
    format!("'{s}'").parse::<toml_edit::Value>().unwrap_or_else(|_| s.into())
}

/// Write `[scenes."<name>"]` with the installed pictures (full paths, single-quoted) and the
/// horizon when there is one. An existing scene of that name is replaced in its place. The
/// rest of the file, comments included, is untouched. `pixel_rows` is never written.
pub fn write_scene(doc: &mut DocumentMut, t: &InstalledTheme, name: &str) {
    let mut table = Table::new();
    for (key, path) in &t.files {
        table.insert(key, TItem::Value(literal(&path.display().to_string())));
    }
    if let Some(h) = t.horizon {
        table.insert("horizon", TItem::Value(crate::doc::round3(h).into()));
    }
    if let Some(old) = scenes_mut(doc).get(name).and_then(|i| i.as_table()) {
        *table.decor_mut() = old.decor().clone();
    }
    scenes_mut(doc).insert(name, TItem::Table(table));
}

fn plain_kind(kind: &str) -> Result<Kind, String> {
    match kind {
        "theme" => Ok(Kind::Theme),
        "widget" => Ok(Kind::Widget),
        "addon" => Ok(Kind::Addon),
        _ => Err("That is not a theme or a widget.".into()),
    }
}

/// One card for the page. `installed` = the version on this PC, if any.
fn item_json(item: &Item, installed: Option<String>, thumb: Option<String>) -> Value {
    let state = if !packs::is_installable(item, packs::CURRENT_VERSION) {
        "newer"
    } else {
        match &installed {
            None => "add",
            Some(v) if rwall_update::is_newer(&item.version, v) => "update",
            Some(_) => "added",
        }
    };
    json!({
        "kind": item.kind.word(), "id": item.id, "name": item.name, "author": item.author, "version": item.version,
        "blurb": item.blurb, "size": item.size, "thumb": thumb, "state": state, "installed": installed,
        "min_version": item.min_version,
    })
}

/// Every string value in the [scenes] tables (the picture paths), lower-cased.
fn scene_paths(doc: &DocumentMut) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(scenes) = doc.get("scenes").and_then(|i| i.as_table_like()) {
        for (_, scene) in scenes.iter() {
            if let Some(t) = scene.as_table_like() {
                for (_, v) in t.iter() {
                    if let Some(s) = v.as_str() {
                        out.push(s.replace('/', "\\").to_lowercase());
                    }
                }
            }
        }
    }
    out
}

/// A theme counts as added only while a scene still uses a picture from its folder.
fn theme_in_use(paths: &[String], cfg_dir: &Path, id: &str) -> bool {
    let full = cfg_dir.join("themes").join(id).display().to_string().to_lowercase() + "\\";
    let rel = format!("themes\\{id}\\");
    paths.iter().any(|p| p.starts_with(&full) || p.starts_with(&rel))
}

fn installed_widget_version(widgets: Option<&Path>, id: &str) -> Option<String> {
    let dir = widgets?.join(id);
    crate::widgetpack::load(&dir).ok().map(|p| p.manifest.version)
}

fn cfg_dir(app: &App) -> PathBuf {
    app.inner.lock().unwrap().path.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Words for the page when the list can't be loaded.
fn load_error(e: &str) -> String {
    format!("RWall couldn't load the list. Check your internet connection and try again. ({e})")
}

// ---------------------------------------------------------------- hand-over of --add

/// Second copy of Settings: leave the link where the open window will find it.
pub fn write_request(cfg_dir: &Path, kind: Kind, id: &str) {
    let _ = std::fs::write(cfg_dir.join(REQUEST_FILE), format!("rwall://add/{}/{id}", kind.word()));
}

/// Read and delete the request file. Checked again here: small, fresh, and a valid link.
pub fn take_request(cfg_dir: &Path) -> Option<(Kind, String)> {
    let p = cfg_dir.join(REQUEST_FILE);
    let meta = std::fs::metadata(&p).ok()?;
    let fresh = meta.modified().ok().and_then(|m| SystemTime::now().duration_since(m).ok()).map_or(true, |d| d <= REQUEST_MAX_AGE);
    let text = if meta.is_file() && meta.len() <= 256 && fresh { std::fs::read_to_string(&p).ok() } else { None };
    let _ = std::fs::remove_file(&p);
    let l = packs::parse_link(text?.trim())?;
    Some((l.kind, l.id))
}

// ---------------------------------------------------------------- commands

/// `{ kind, id }` when Settings was started with `--add`, or null.
#[tauri::command]
pub fn add_requested(app: State<App>) -> Value {
    match app.gm.start_add.lock().unwrap().take() {
        Some((k, id)) => json!({ "kind": k.word(), "id": id }),
        None => Value::Null,
    }
}

/// Fetch the list (one plain GET) and the thumbnails, and mark what is already added.
#[tauri::command]
pub async fn catalog_load(app: State<'_, App>) -> Result<Value, String> {
    let dir = cfg_dir(&app);
    // only looked at: opening Get more never creates the widgets folder
    let widgets = crate::widgetpack::folder(&dir);
    // every picture path the scenes use, so a theme whose scene was deleted can be added again
    let scene_paths = scene_paths(&app.inner.lock().unwrap().doc);
    let piano_on = piano_enabled(&app.inner.lock().unwrap().doc);
    let notes_on = notes_enabled(&app.inner.lock().unwrap().doc);
    let (cat, thumbs) = tauri::async_runtime::spawn_blocking(move || {
        let cat = packs::fetch_catalog().map_err(|e| load_error(&e))?;
        let all: Vec<&Item> = cat.themes.iter().chain(cat.widgets.iter()).collect();
        let mut thumbs: Vec<Option<String>> = vec![None; all.len()];
        // a few at a time
        for (items, out) in all.chunks(6).zip(thumbs.chunks_mut(6)) {
            std::thread::scope(|s| {
                for (it, slot) in items.iter().zip(out.iter_mut()) {
                    s.spawn(move || *slot = fetch_thumb(&it.thumb));
                }
            });
        }
        Ok::<_, String>((cat, thumbs))
    })
    .await
    .map_err(|e| e.to_string())??;
    let mut thumbs = thumbs.into_iter();
    let mut card = |item: &Item| {
        let installed = match item.kind {
            Kind::Theme => packs::installed_version(&dir, &item.id).filter(|_| theme_in_use(&scene_paths, &dir, &item.id)),
            Kind::Widget => installed_widget_version(widgets.as_deref(), &item.id),
            // the piano counts as added while it has its notes and is switched on
            Kind::Addon => packs::piano_version(&dir).filter(|_| item.id == "piano" && piano_on),
        };
        item_json(item, installed, thumbs.next().flatten())
    };
    let themes: Vec<Value> = cat.themes.iter().map(&mut card).collect();
    let widgets: Vec<Value> = cat.widgets.iter().map(&mut card).collect();
    let mut addons: Vec<Value> = cat.addons.iter().map(&mut card).collect();
    if !addons.iter().any(|a| a.get("id").and_then(|v| v.as_str()) == Some("notes")) {
        addons.insert(0, notes_builtin_card(notes_on));
    }
    *app.gm.catalog.lock().unwrap() = Some(cat);
    Ok(json!({ "themes": themes, "widgets": widgets, "addons": addons, "current": packs::CURRENT_VERSION }))
}

/// Add a theme or widget from the loaded list. Call it only after the confirm card's Add.
/// Returns a fresh snapshot plus `pack` = { state: "done" | "clash", kind, id, name, replaced?,
/// warnings? }. "clash": a scene of that name exists; answer with `pack_theme_choice`.
/// Progress arrives as `pack-progress` events { done, total }.
#[tauri::command]
pub async fn pack_install(handle: AppHandle, app: State<'_, App>, kind: String, id: String) -> Result<Value, String> {
    let kind = plain_kind(&kind)?;
    // Notes is built into RWall: no download needed, just enable it in wallpaper.toml.
    if kind == Kind::Addon && id == "notes" {
        return finish_notes(&app);
    }
    let item = {
        let c = app.gm.catalog.lock().unwrap();
        let cat = c.as_ref().ok_or("Open Get more again to load the list first.")?;
        cat.find(kind, &id).cloned().ok_or("That isn't in the list any more.")?
    };
    if !packs::is_installable(&item, packs::CURRENT_VERSION) {
        return Err("This needs a newer RWall. Update RWall first.".into());
    }
    if app.gm.busy.swap(true, Ordering::SeqCst) {
        return Err("Something is already being added. Wait for it to finish.".into());
    }
    app.gm.cancel.store(false, Ordering::SeqCst);
    // a theme still waiting for an answer is dropped
    discard_pending(&app);
    let result = run_install(&handle, &app, item.clone()).await;
    app.gm.busy.store(false, Ordering::SeqCst);
    result
}

/// `[piano] enabled` (off when the key is missing: since 0.9.4 the piano is an add-on).
fn piano_enabled(doc: &DocumentMut) -> bool {
    doc.get("piano").and_then(|p| p.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// `[notes] enabled` (off when the key is missing).
fn notes_enabled(doc: &DocumentMut) -> bool {
    doc.get("notes").and_then(|n| n.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Built-in Notes card shown in Get more -> Widgets.
fn notes_builtin_card(enabled: bool) -> Value {
    use base64::Engine as _;
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 180">
  <defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#1c2233"/><stop offset="100%" stop-color="#111622"/></linearGradient></defs>
  <rect width="320" height="180" fill="url(#bg)"/>
  <rect x="44" y="22" width="166" height="134" rx="12" fill="#221c12" stroke="#f6c453" stroke-opacity="0.45" stroke-width="1.5"/>
  <rect x="45" y="23" width="164" height="28" rx="11" fill="#382c15"/>
  <circle cx="59" cy="37" r="4" fill="#f6c453"/>
  <rect x="69" y="33" width="56" height="7" rx="3.5" fill="#fff" fill-opacity="0.85"/>
  <rect x="172" y="30" width="14" height="14" rx="4" fill="#fff" fill-opacity="0.14"/>
  <rect x="190" y="30" width="14" height="14" rx="4" fill="#fff" fill-opacity="0.14"/>
  <rect x="56" y="62" width="132" height="6" rx="3" fill="#fff" fill-opacity="0.72"/>
  <rect x="56" y="74" width="102" height="6" rx="3" fill="#fff" fill-opacity="0.52"/>
  <line x1="56" y1="90" x2="196" y2="90" stroke="#fff" stroke-opacity="0.15"/>
  <rect x="56" y="100" width="12" height="12" rx="3" fill="#f6c453"/>
  <rect x="75" y="103" width="84" height="6" rx="3" fill="#fff" fill-opacity="0.45"/>
  <rect x="56" y="120" width="12" height="12" rx="3" fill="none" stroke="#fff" stroke-opacity="0.45" stroke-width="1.5"/>
  <rect x="75" y="123" width="96" height="6" rx="3" fill="#fff" fill-opacity="0.82"/>
  <rect x="166" y="54" width="114" height="106" rx="11" fill="#121e28" stroke="#60b8ff" stroke-opacity="0.45" stroke-width="1.5"/>
  <rect x="167" y="55" width="112" height="24" rx="10" fill="#192c3e"/>
  <circle cx="180" cy="67" r="3.5" fill="#60b8ff"/>
  <rect x="189" y="64" width="44" height="6" rx="3" fill="#fff" fill-opacity="0.85"/>
  <rect x="177" y="90" width="84" height="5" rx="2.5" fill="#fff" fill-opacity="0.7"/>
  <rect x="177" y="102" width="66" height="5" rx="2.5" fill="#fff" fill-opacity="0.5"/>
  <rect x="177" y="120" width="10" height="10" rx="2.5" fill="#60b8ff"/>
  <rect x="193" y="122" width="62" height="5" rx="2.5" fill="#fff" fill-opacity="0.65"/>
</svg>"##;
    let thumb = format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg.as_bytes()));
    let ver = packs::CURRENT_VERSION.to_string();
    json!({
        "kind": "addon",
        "id": "notes",
        "name": "Notes",
        "author": "RWall",
        "version": ver,
        "blurb": "Movable, resizable sticky notes on your desktop with normal text and interactive todo lists. Create as many notes as you like.",
        "size": 0,
        "thumb": thumb,
        "state": if enabled { "added" } else { "add" },
        "installed": if enabled { Some(ver) } else { None },
        "min_version": null,
    })
}

/// Enable the built-in Notes widget and answer the page.
fn finish_notes(app: &State<'_, App>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    crate::doc::set(&mut g.doc, &["notes", "enabled"], true);
    g.save()?;
    let mut snap = g.snapshot();
    snap["pack"] = json!({ "state": "done", "kind": "addon", "id": "notes", "name": "Notes", "replaced": false });
    Ok(snap)
}

/// The piano's notes are in place: switch it on and answer the page.
fn finish_piano(app: &State<'_, App>, item: &Item) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    crate::doc::set(&mut g.doc, &["piano", "enabled"], true);
    g.save()?;
    let mut snap = g.snapshot();
    snap["pack"] = json!({ "state": "done", "kind": "addon", "id": item.id, "name": item.name, "replaced": false });
    Ok(snap)
}

async fn run_install(handle: &AppHandle, app: &State<'_, App>, item: Item) -> Result<Value, String> {
    let cfg = cfg_dir(app);
    // the notes are already here (an older installer put them there, or the piano was
    // switched off): just switch it on, no download
    if item.kind == Kind::Addon && packs::piano_version(&cfg).is_some_and(|v| !rwall_update::is_newer(&item.version, &v)) {
        return finish_piano(app, &item);
    }
    let tmp = std::env::temp_dir().join(format!("rwall-getmore-{}", std::process::id()));
    let h = handle.clone();
    let it = item.clone();
    let (t2, c2) = (tmp.clone(), cfg.clone());
    // download and check, on a worker thread
    let cancel = app.gm.cancel.clone();
    let checked = tauri::async_runtime::spawn_blocking(move || download_and_check(&h, &it, &t2, &c2, &cancel))
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    match checked {
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            Err(e)
        }
        Ok(Checked::Addon { zip }) => {
            let r = packs::install_piano(&zip, &cfg, &item.version).map_err(|e| format!("The piano can't be added. Nothing was changed. ({e})"));
            let _ = std::fs::remove_dir_all(&tmp);
            r?;
            finish_piano(app, &item)
        }
        Ok(Checked::Widget { zip, name }) => {
            let r = install_widget(app, &zip, &tmp, &item);
            let _ = std::fs::remove_dir_all(&tmp);
            let (pkg, replaced) = r?;
            let mut g = app.inner.lock().unwrap();
            g.reload_if_edited();
            let mut snap = g.snapshot();
            snap["pack"] = json!({ "state": "done", "kind": "widget", "id": pkg.id, "name": name, "replaced": replaced });
            Ok(snap)
        }
        Ok(Checked::Theme(pack)) => {
            let name = pack.name.clone();
            let clash = {
                let mut g = app.inner.lock().unwrap();
                g.reload_if_edited();
                scene_names(&g.doc).contains(&name)
            };
            if clash {
                *app.gm.pending.lock().unwrap() = Some(Pending { pack, tmp, cfg_dir: cfg });
                let g = app.inner.lock().unwrap();
                let mut snap = g.snapshot();
                snap["pack"] = json!({ "state": "clash", "kind": "theme", "id": item.id, "name": name });
                return Ok(snap);
            }
            let r = finish_theme(app, &pack, &cfg, ThemeChoice::Replace);
            let _ = std::fs::remove_dir_all(&tmp);
            r
        }
    }
}

enum Checked {
    Theme(ThemePack),
    Widget { zip: PathBuf, name: String },
    Addon { zip: PathBuf },
}

fn download_and_check(h: &AppHandle, item: &Item, tmp: &Path, _cfg: &Path, cancel: &AtomicBool) -> Result<Checked, String> {
    let _ = std::fs::remove_dir_all(tmp);
    std::fs::create_dir_all(tmp).map_err(|e| format!("Couldn't make a folder for the download: {e}"))?;
    let mut last = std::time::Instant::now() - Duration::from_secs(1);
    let mut progress = |done: u64, total: u64| {
        if done == total || last.elapsed() >= Duration::from_millis(150) {
            last = std::time::Instant::now();
            let _ = h.emit("pack-progress", json!({ "done": done, "total": total }));
        }
    };
    let zip = packs::download_item(item, tmp, &mut progress, cancel).map_err(|e| {
        if e.contains("cancel") { "Cancelled. Nothing was added.".to_string() } else { format!("The download failed. Nothing was added. ({e})") }
    })?;
    match item.kind {
        Kind::Theme => {
            let pack = packs::validate_theme_pack_for(&zip, item).map_err(|e| format!("This theme can't be added. Nothing was changed. ({e})"))?;
            Ok(Checked::Theme(pack))
        }
        Kind::Widget => {
            let info = packs::verify_widget_pack(&zip, item).map_err(|e| format!("This widget can't be added. Nothing was changed. ({e})"))?;
            if info.api > 3 {
                return Err("This widget needs a newer RWall. Update RWall first.".into());
            }
            Ok(Checked::Widget { zip, name: info.name })
        }
        Kind::Addon => {
            packs::verify_piano_pack(&zip, item).map_err(|e| format!("The piano can't be added. Nothing was changed. ({e})"))?;
            Ok(Checked::Addon { zip })
        }
    }
}

fn install_widget(app: &State<'_, App>, zip: &Path, tmp: &Path, item: &Item) -> Result<(crate::widgetpack::Package, bool), String> {
    let widgets = {
        let g = app.inner.lock().unwrap();
        crate::widgets_dir(&g)?
    };
    let (pkg, replaced) = crate::install_widget_source(zip, &widgets, &tmp.join("work")).map_err(|e| format!("This widget can't be added. Nothing was changed. ({e})"))?;
    if pkg.id != item.id {
        // verify_widget_pack makes this impossible; never leave a stray widget if it happens
        let _ = std::fs::remove_dir_all(&pkg.dir);
        return Err("This widget doesn't match the list. Nothing was added.".into());
    }
    Ok((pkg, replaced))
}

#[derive(Clone, Copy, PartialEq)]
enum ThemeChoice {
    /// write over the scene of that name (or add it when there is none)
    Replace,
    /// add it as "Name (2)"
    KeepBoth,
}

/// Unpack the theme into themes\<id> and write its scene.
fn finish_theme(app: &State<'_, App>, pack: &ThemePack, cfg: &Path, choice: ThemeChoice) -> Result<Value, String> {
    let installed = packs::install_theme_pack(pack, cfg).map_err(|e| format!("This theme can't be added. Nothing was changed. ({e})"))?;
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    let name = match choice {
        ThemeChoice::KeepBoth if scene_names(&g.doc).contains(&installed.name) => keep_both_name(&g.doc, &installed.name),
        _ => installed.name.clone(),
    };
    write_scene(&mut g.doc, &installed, &name);
    g.save()?;
    g.thumbs.clear();
    let mut snap = g.snapshot();
    snap["pack"] = json!({ "state": "done", "kind": "theme", "id": installed.id, "name": name, "replaced": installed.replaced, "warnings": pack.warnings });
    Ok(snap)
}

fn discard_pending(app: &App) {
    if let Some(p) = app.gm.pending.lock().unwrap().take() {
        let _ = std::fs::remove_dir_all(&p.tmp);
    }
}

/// The answer to a scene-name clash: "replace", "keep" (add as "Name (2)") or "cancel".
#[tauri::command]
pub fn pack_theme_choice(app: State<App>, choice: String) -> Result<Value, String> {
    // never while another add runs: it shares the download folder this one deletes at the end
    if app.gm.busy.swap(true, Ordering::SeqCst) {
        return Err("Something is already being added. Wait for it to finish.".into());
    }
    let r = theme_choice(&app, &choice);
    app.gm.busy.store(false, Ordering::SeqCst);
    r
}

fn theme_choice(app: &State<App>, choice: &str) -> Result<Value, String> {
    let pending = app.gm.pending.lock().unwrap().take();
    let Some(p) = pending else { return Err("There is nothing waiting for an answer.".into()) };
    let r = match choice {
        "replace" => finish_theme(app, &p.pack, &p.cfg_dir, ThemeChoice::Replace),
        "keep" => finish_theme(app, &p.pack, &p.cfg_dir, ThemeChoice::KeepBoth),
        _ => {
            let g = app.inner.lock().unwrap();
            let mut snap = g.snapshot();
            snap["pack"] = json!({ "state": "cancelled", "kind": "theme", "id": p.pack.id, "name": p.pack.name });
            Ok(snap)
        }
    };
    let _ = std::fs::remove_dir_all(&p.tmp);
    r
}

#[tauri::command]
pub fn pack_cancel(app: State<App>) {
    app.gm.cancel.store(true, Ordering::SeqCst);
}

// ---------------------------------------------------------------- export and import a theme pack

/// The pictures and horizon of a scene (`[scenes."<name>"]`, or `[images]` when there are no
/// scenes), as full paths. Relative paths are next to wallpaper.toml, as the engine reads them.
fn scene_export(doc: &DocumentMut, cfg: &Path, name: Option<&str>) -> Result<packs::ThemeExport, String> {
    let (base, name): (Vec<&str>, String) = match name {
        Some(n) if scene_names(doc).iter().any(|s| s == n) => (vec!["scenes", n], n.to_string()),
        Some(_) => return Err("That scene is gone.".into()),
        None => (vec!["images"], "My wallpaper".to_string()),
    };
    let mut pictures = Vec::new();
    for key in ["day", "dawn", "dusk", "night", "mask"] {
        let path: Vec<&str> = base.iter().copied().chain([key]).collect();
        let Some(v) = crate::doc::get_s(doc, &path).filter(|v| !v.trim().is_empty()) else { continue };
        let p = PathBuf::from(v.trim());
        pictures.push((key.to_string(), if p.is_relative() { cfg.join(p) } else { p }));
    }
    if !pictures.iter().any(|(k, _)| k == "day") {
        return Err(format!("“{name}” has no Day picture. Choose one first: a theme needs it."));
    }
    let hz: Vec<&str> = base.iter().copied().chain(["horizon"]).collect();
    let horizon = crate::doc::get(doc, &hz).and_then(|i| i.as_float().or_else(|| i.as_integer().map(|n| n as f64)));
    Ok(packs::ThemeExport { name, author: String::new(), version: "1.0.0".into(), pictures, horizon })
}

/// The Downloads folder, where a saved theme is easy to find and send.
fn downloads_dir() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var_os("USERPROFILE")?).join("Downloads");
    d.is_dir().then_some(d)
}

/// Save a scene as a theme pack (.zip, format 1: its pictures, the mask and the horizon) that
/// anyone can add with "Import theme…", or send to be listed on the website.
/// `name`: the scene (None = the pictures under [images]). Asks where to save; returns
/// { saved: false } when the person cancels, else { saved: true, path, file, id, warnings }.
#[tauri::command]
pub async fn theme_export(app: State<'_, App>, name: Option<String>, author: String) -> Result<Value, String> {
    let author = author.trim().to_string();
    if author.is_empty() || author.chars().count() > 100 || author.chars().any(char::is_control) {
        return Err("Type your name (up to 100 letters) to put on the theme.".into());
    }
    let cfg = cfg_dir(&app);
    let mut spec = {
        let mut g = app.inner.lock().unwrap();
        g.reload_if_edited();
        scene_export(&g.doc, &cfg, name.as_deref())?
    };
    spec.author = author;
    let id = packs::theme_id_from(&spec.name);
    let file = format!("rwall-theme-{id}-{}.zip", spec.version);
    // a thread of its own: the dialog needs a thread whose COM mode nobody else has set
    let picked = std::thread::spawn(move || {
        let mut dlg = rfd::FileDialog::new().set_file_name(&file).add_filter("Theme pack", &["zip"]);
        if let Some(dir) = downloads_dir() {
            dlg = dlg.set_directory(dir);
        }
        dlg.save_file()
    })
    .join()
    .unwrap_or(None);
    let Some(mut out) = picked else { return Ok(json!({ "saved": false })) };
    if out.extension().is_none_or(|e| !e.eq_ignore_ascii_case("zip")) {
        out.set_extension("zip");
    }
    let o2 = out.clone();
    let pack = tauri::async_runtime::spawn_blocking(move || packs::export_theme_pack(&spec, &o2))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("The theme couldn't be saved. ({e})"))?;
    Ok(json!({
        "saved": true,
        "path": out.display().to_string(),
        "file": out.file_name().map(|f| f.to_string_lossy().into_owned()),
        "id": pack.id,
        "warnings": pack.warnings,
    }))
}

/// Add a theme pack (.zip) from this PC: the same checks and the same Replace / Keep both
/// question as Get more (answer a "clash" with `pack_theme_choice`). Returns a snapshot plus
/// `pack` = { state: "done" | "clash" | "none", kind: "theme", id, name, replaced?, warnings? };
/// "none" when the person closes the file dialog.
#[tauri::command]
pub async fn theme_import(app: State<'_, App>) -> Result<Value, String> {
    if app.gm.busy.swap(true, Ordering::SeqCst) {
        return Err("Something is already being added. Wait for it to finish.".into());
    }
    discard_pending(&app);
    let r = run_import(&app).await;
    app.gm.busy.store(false, Ordering::SeqCst);
    r
}

async fn run_import(app: &State<'_, App>) -> Result<Value, String> {
    let picked = std::thread::spawn(|| {
        let mut dlg = rfd::FileDialog::new().add_filter("Theme pack", &["zip"]);
        if let Some(dir) = downloads_dir() {
            dlg = dlg.set_directory(dir);
        }
        dlg.pick_file()
    })
    .join()
    .unwrap_or(None);
    let Some(src) = picked else {
        let g = app.inner.lock().unwrap();
        let mut snap = g.snapshot();
        snap["pack"] = json!({ "state": "none", "kind": "theme" });
        return Ok(snap);
    };
    let cfg = cfg_dir(app);
    let tmp = std::env::temp_dir().join(format!("rwall-import-{}", std::process::id()));
    // work on a copy: the chosen file may change or vanish while the person answers
    let t2 = tmp.clone();
    let checked = tauri::async_runtime::spawn_blocking(move || -> Result<ThemePack, String> {
        let _ = std::fs::remove_dir_all(&t2);
        std::fs::create_dir_all(&t2).map_err(|e| format!("couldn't make a work folder: {e}"))?;
        let size = std::fs::metadata(&src).map_err(|e| e.to_string())?.len();
        if size > packs::MAX_PACK {
            return Err(format!("the file is {} MB; a theme pack is at most {} MB", size >> 20, packs::MAX_PACK >> 20));
        }
        let zip = t2.join("pack.zip");
        std::fs::copy(&src, &zip).map_err(|e| format!("could not read {}: {e}", src.display()))?;
        packs::validate_theme_pack(&zip)
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r.map_err(|e| format!("This file can't be added as a theme. Nothing was changed. ({e})")));
    let pack = match checked {
        Ok(p) => p,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    let name = pack.name.clone();
    let clash = {
        let mut g = app.inner.lock().unwrap();
        g.reload_if_edited();
        scene_names(&g.doc).contains(&name)
    };
    if clash {
        let id = pack.id.clone();
        *app.gm.pending.lock().unwrap() = Some(Pending { pack, tmp, cfg_dir: cfg });
        let g = app.inner.lock().unwrap();
        let mut snap = g.snapshot();
        snap["pack"] = json!({ "state": "clash", "kind": "theme", "id": id, "name": name });
        return Ok(snap);
    }
    let r = finish_theme(app, &pack, &cfg, ThemeChoice::Replace);
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_value_is_checked_like_a_link() {
        assert_eq!(parse_add("theme:retro-1"), Some((Kind::Theme, "retro-1".into())));
        assert_eq!(parse_add("widget:clock"), Some((Kind::Widget, "clock".into())));
        for bad in ["", "theme", "theme:", "theme:Retro", "theme:a/b", "theme:a?b", "scene:x", "theme:a b", "https://x", "theme:%41"] {
            assert_eq!(parse_add(bad), None, "{bad}");
        }
        assert_eq!(parse_add(&format!("theme:{}", "a".repeat(65))), None);
    }

    #[test]
    fn thumbs_must_look_like_pictures() {
        assert!(thumb_data_url(&[0x89, b'P', b'N', b'G', 1, 2]).unwrap().starts_with("data:image/png;base64,"));
        assert!(thumb_data_url(&[0xFF, 0xD8, 0xFF, 0xE0]).unwrap().starts_with("data:image/jpeg;base64,"));
        assert!(thumb_data_url(b"RIFF\0\0\0\0WEBPVP8 ").unwrap().starts_with("data:image/webp;base64,"));
        assert_eq!(thumb_data_url(b"<svg xmlns='http://www.w3.org/2000/svg'/>"), None);
        assert_eq!(thumb_data_url(b"<html>"), None);
        assert_eq!(thumb_data_url(b""), None);
        // not fetched at all from another host or with a query
        assert_eq!(fetch_thumb("http://rwall.lorsothy.app/a.png"), None);
        assert_eq!(fetch_thumb("https://evil.example/a.png"), None);
        assert_eq!(fetch_thumb("https://rwall.lorsothy.app/a.png?x=1"), None);
    }

    #[test]
    fn a_theme_counts_as_added_only_while_a_scene_uses_it() {
        let doc: DocumentMut = r"[scenes.Retro]
day = 'C:\cfg\themes\retro\day.png'
[scenes.Mine]
day = 'themes/lake/day.png'
".parse().unwrap();
        let p = scene_paths(&doc);
        let cfg = Path::new(r"C:\cfg");
        assert!(theme_in_use(&p, cfg, "retro"));
        assert!(theme_in_use(&p, cfg, "lake"));
        assert!(!theme_in_use(&p, cfg, "forest"));
        assert!(!theme_in_use(&p, cfg, "retr"));
    }

    fn installed(files: &[(&str, &str)], horizon: Option<f64>) -> InstalledTheme {
        InstalledTheme {
            dir: PathBuf::from("C:\\cfg\\themes\\retro"),
            id: "retro".into(),
            version: "1.0.0".into(),
            name: "Retro".into(),
            files: files.iter().map(|(k, p)| (k.to_string(), PathBuf::from(p))).collect(),
            horizon,
            replaced: false,
        }
    }

    const FILE: &str = "# my settings\nfps = 30  # smooth\n\n[images]\nscene = \"A\"\n\n# the first scene\n[scenes.A]\nday = \"a.jpg\"\n\n[scenes.B]\nday = \"b.jpg\"\n\n# the end\n[weather]\ncity = \"Paris\"\n";

    #[test]
    fn scene_is_written_with_single_quoted_paths_and_comments_kept() {
        let mut doc: DocumentMut = FILE.parse().unwrap();
        let t = installed(&[("day", "C:\\cfg\\themes\\retro\\day.png"), ("night", "C:\\cfg\\themes\\retro\\night.png")], Some(42.0));
        write_scene(&mut doc, &t, "Retro");
        let out = doc.to_string();
        assert!(out.contains("[scenes.Retro]\nday = 'C:\\cfg\\themes\\retro\\day.png'\nnight = 'C:\\cfg\\themes\\retro\\night.png'\nhorizon = 42.0\n"), "{out}");
        for keep in ["# my settings", "fps = 30  # smooth", "# the first scene", "# the end", "city = \"Paris\"", "scene = \"A\""] {
            assert!(out.contains(keep), "{keep} lost:\n{out}");
        }
        // it reads back, and the active scene was not changed
        let root: toml::Table = out.parse().unwrap();
        assert_eq!(root["scenes"]["Retro"]["day"].as_str(), Some("C:\\cfg\\themes\\retro\\day.png"));
        assert_eq!(root["images"]["scene"].as_str(), Some("A"));
        assert!(root["scenes"]["Retro"].get("pixel_rows").is_none());
    }

    #[test]
    fn names_with_odd_characters_still_make_valid_toml() {
        let mut doc: DocumentMut = FILE.parse().unwrap();
        let t = installed(&[("day", "C:\\Users\\O'Brien\\themes\\retro\\day.png")], None);
        write_scene(&mut doc, &t, "My \"Retro\" theme");
        let root: toml::Table = doc.to_string().parse().unwrap();
        assert_eq!(root["scenes"]["My \"Retro\" theme"]["day"].as_str(), Some("C:\\Users\\O'Brien\\themes\\retro\\day.png"));
        assert!(root["scenes"]["My \"Retro\" theme"].get("horizon").is_none());
    }

    #[test]
    fn replace_keeps_the_scene_in_place_and_keep_both_picks_a_free_name() {
        let mut doc: DocumentMut = FILE.parse().unwrap();
        let t = installed(&[("day", "C:\\new\\day.png")], None);
        write_scene(&mut doc, &t, "A");
        assert_eq!(scene_names(&doc), vec!["A", "B"]);
        let root: toml::Table = doc.to_string().parse().unwrap();
        assert_eq!(root["scenes"]["A"]["day"].as_str(), Some("C:\\new\\day.png"));
        assert!(doc.to_string().contains("# the first scene"));

        assert_eq!(keep_both_name(&doc, "A"), "A (2)");
        write_scene(&mut doc, &t, "A (2)");
        assert_eq!(keep_both_name(&doc, "A"), "A (3)");
        assert_eq!(scene_names(&doc), vec!["A", "B", "A (2)"]);
    }

    #[test]
    fn request_file_is_validated_and_deleted() {
        let dir = std::env::temp_dir().join(format!("rwall-gm-req-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(take_request(&dir), None);
        write_request(&dir, Kind::Theme, "retro");
        assert!(dir.join(REQUEST_FILE).exists());
        assert_eq!(take_request(&dir), Some((Kind::Theme, "retro".into())));
        assert!(!dir.join(REQUEST_FILE).exists(), "deleted after reading");
        // junk, a URL, and an oversize file are refused (and still deleted)
        for junk in ["rwall://add/theme/Bad", "https://s3.lorsothy.app/x.zip", "rwall://add/theme/x/../y", &"a".repeat(1000)] {
            std::fs::write(dir.join(REQUEST_FILE), junk).unwrap();
            assert_eq!(take_request(&dir), None, "{junk}");
            assert!(!dir.join(REQUEST_FILE).exists());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn card_states() {
        let mut it = Item {
            id: "a".into(), name: "A".into(), author: "x".into(), version: "1.1.0".into(), blurb: String::new(), file: "a.zip".into(),
            url: String::new(), size: 10, sha256: String::new(), thumb: String::new(), min_version: None, kind: Kind::Theme,
        };
        let st = |it: &Item, inst: Option<&str>| item_json(it, inst.map(String::from), None)["state"].as_str().unwrap().to_string();
        assert_eq!(st(&it, None), "add");
        assert_eq!(st(&it, Some("1.0.0")), "update");
        assert_eq!(st(&it, Some("1.1.0")), "added");
        assert_eq!(st(&it, Some("2.0.0")), "added");
        it.min_version = Some("99.0.0".into());
        assert_eq!(st(&it, None), "newer");
        assert_eq!(st(&it, Some("1.0.0")), "newer");
    }
}
