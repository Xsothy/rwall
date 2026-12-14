//! rwall Settings: the Svelte window's Rust side. It edits wallpaper.toml with toml_edit
//! (keeping the file's comments), exactly like the egui window, using the engine's own code
//! for presets, scenes, prompts and sky detection. The running wallpaper reloads the file
//! within a second of every save.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

// the engine's modules, compiled into this app (no wgpu / winit needed for these)
#[path = "../../../../crates/desktop/src/ambience.rs"]
mod ambience;
use rwall_core::config;
#[path = "../../../../crates/desktop/src/desktop.rs"]
mod desktop;
#[path = "../../../../crates/desktop/src/doc.rs"]
mod doc;
use rwall_core::grade;
use rwall_core::sky;
#[path = "../../../../crates/desktop/src/video.rs"]
mod video;
#[path = "../../../../crates/desktop/src/synth.rs"]
mod synth;
use rwall_core::weather;
#[path = "../../../../crates/desktop/src/widget.rs"]
mod widget;
#[path = "../../../../crates/desktop/src/widgetpack.rs"]
mod widgetpack;

mod getmore;
mod updates;

use base64::Engine as _;
use doc::*;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use tauri::State;
use toml_edit::DocumentMut;

/// The engine's modules log through `crate::log`; here that goes next to the settings file.
pub fn log(msg: &str) {
    if let Ok(exe) = std::env::current_exe() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(exe.with_file_name("rwall-settings.log")) {
            let _ = writeln!(f, "{msg}");
        }
    }
}

struct Inner {
    path: PathBuf,
    doc: DocumentMut,
    mtime: Option<SystemTime>,
    can_undo: bool,
    thumbs: HashMap<(PathBuf, u32), Option<String>>,
    horizons: HashMap<PathBuf, f32>,
    /// the weather settings the weather thread was started with
    weather_cfg: Option<config::WeatherCfg>,
}

struct App {
    inner: Mutex<Inner>,
    weather: Arc<Mutex<Option<WeatherInfo>>>,
    /// bumped when the weather settings change; an older weather thread then stops
    weather_gen: Arc<AtomicU64>,
    /// the page from the command line (`--page <name>`, or a bare `whatsnew` / `updates`)
    start_page: Option<String>,
    upd: updates::Upd,
    gm: getmore::Gm,
}

#[derive(Clone, Serialize)]
struct WeatherInfo {
    cond: String,
    temp_c: f32,
    feels_c: f32,
    wind_kmh: f32,
    rain_mm_h: f32,
    humidity: f32,
    cloud_cover: f32,
    sunrise_min: f32,
    sunset_min: f32,
    source: String,
    error: Option<String>,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// rwall.exe: next to this app once installed; in a dev build, the release engine.
fn rwall_exe() -> PathBuf {
    let me = std::env::current_exe().unwrap_or_default();
    let beside = me.with_file_name("rwall.exe");
    if beside.exists() {
        return beside;
    }
    let release = me.parent().and_then(Path::parent).map(|t| t.join("release").join("rwall.exe"));
    release.filter(|p| p.exists()).unwrap_or(beside)
}

impl Inner {
    fn save(&mut self) -> Result<(), String> {
        std::fs::write(&self.path, self.doc.to_string()).map_err(|e| format!("Couldn't save {}: {e}", self.path.display()))?;
        self.mtime = mtime(&self.path);
        Ok(())
    }

    /// Pick up edits made to the file elsewhere (the widget, a text editor). True if reloaded.
    fn reload_if_edited(&mut self) -> bool {
        let m = mtime(&self.path);
        if m == self.mtime {
            return false;
        }
        self.mtime = m;
        match std::fs::read_to_string(&self.path).ok().and_then(|t| t.parse::<DocumentMut>().ok()) {
            Some(d) => {
                self.doc = d;
                true
            }
            None => false,
        }
    }

    fn root(&self) -> toml::Table {
        self.doc.to_string().parse().unwrap_or_default()
    }

    fn preset_names(&self, root: &toml::Table) -> Vec<String> {
        let mut presets = config::builtin_preset_names();
        if let Some(t) = root.get("presets").and_then(|v| v.as_table()) {
            for k in t.keys() {
                if !presets.contains(k) {
                    presets.push(k.clone());
                }
            }
        }
        presets
    }

    /// Effects defaults with the chosen base preset on top (what the Effects page starts from).
    fn base_fx(&self, root: &toml::Table) -> toml::Table {
        let mut base = toml::Table::try_from(config::Effects::default()).unwrap_or_default();
        if let Some(p) = root.get("preset").and_then(|v| v.as_str()).and_then(|n| config::find_preset(root, n)) {
            for (k, v) in p {
                base.insert(k, v);
            }
        }
        base
    }

    fn snapshot(&self) -> Value {
        let root = self.root();
        let base = self.base_fx(&root);
        // each weather look: Effects defaults <- base preset <- [effects] <- its preset
        let looks: Vec<Value> = LOOKS.iter().map(|&(key, label, builtin, sim)| {
            let name = root.get("weather").and_then(|w| w.get(key)).and_then(|v| v.as_str()).unwrap_or(builtin).to_string();
            let mut eff = base.clone();
            if let Some(t) = root.get("effects").and_then(|v| v.as_table()) {
                for (k, v) in t {
                    eff.insert(k.clone(), v.clone());
                }
            }
            if let Some(t) = config::find_preset(&root, &name) {
                for (k, v) in t {
                    eff.insert(k, v);
                }
            }
            json!({ "key": key, "label": label, "builtin": builtin, "sim": weather::SIMS[sim], "preset": name, "eff": eff })
        }).collect();
        let moments: Vec<Value> = grade::moment_defaults().into_iter().map(|(name, tint, strength, exposure, contrast, sat)| {
            json!({ "name": name, "tint": tint, "strength": strength, "exposure": exposure, "contrast": contrast, "saturation": sat })
        }).collect();
        let tones: Vec<Value> = grade::TONES.iter().map(|&(cond, sh, hi, tone, local, night)| {
            json!({ "cond": cond, "shadows": sh, "highlights": hi, "tone": tone, "local": local, "night": night })
        }).collect();
        // widget packages in the widgets folder (widgets/<id>/widget.toml)
        let dir = self.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let plugins: Vec<Value> = widgetpack::folder(&dir)
            .map(|f| widgetpack::discover(&f))
            .unwrap_or_default()
            .into_iter()
            .map(|p| match p {
                Ok(p) => json!({ "id": p.id, "name": p.manifest.name, "description": p.manifest.description,
                                 "version": p.manifest.version, "author": p.manifest.author,
                                 "multiple": p.manifest.multiple,
                                 "settings": p.manifest.settings }),
                Err(e) => json!({ "error": e }),
            })
            .collect();
        json!({
            "path": self.path.display().to_string(),
            "plugins": plugins,
            "doc": root,
            "base_fx": base,
            "presets": self.preset_names(&root),
            "looks": looks,
            "moments": moments,
            "tones": tones,
            "scenes": scene_names(&self.doc),
            "active_scene": active_scene(&self.doc),
            "default_idea": DEFAULT_IDEA,
            // a fresh install, so the orange dots mean "changed since installing"
            "fresh": config::TEMPLATE.parse::<toml::Table>().unwrap_or_default(),
            "can_undo": self.can_undo,
        })
    }
}

/// The weathers that have their own look: config key, label, built-in preset, weather::SIMS index.
const LOOKS: [(&str, &str, &str, usize); 5] = [
    ("clear_day", "Clear day", "sunny", 1),
    ("clear_night", "Clear night", "night", 1),
    ("rain", "Rain", "rain", 2),
    ("storm", "Storm", "storm", 3),
    ("snow", "Snow", "snowfall", 4),
];

/// `float`: save a whole number as 1.0, for settings the engine reads as decimals.
fn to_value(v: &Value, float: bool) -> Result<toml_edit::Value, String> {
    Ok(match v {
        Value::Bool(b) => (*b).into(),
        Value::Number(n) if n.is_i64() && !float => n.as_i64().unwrap().into(),
        Value::Number(n) => round3(n.as_f64().unwrap_or(0.0)).into(),
        Value::String(s) => s.as_str().into(),
        _ => return Err("Only numbers, text and on/off can be saved".into()),
    })
}

fn path_refs(p: &[String]) -> Vec<&str> {
    p.iter().map(String::as_str).collect()
}

/// Start the weather thread (again) when the weather settings change, so the live card is current.
fn sync_weather(app: &App, inner: &mut Inner) {
    let cfg = config::load(&inner.path, None).map(|s| s.weather).ok();
    if cfg == inner.weather_cfg {
        return;
    }
    inner.weather_cfg = cfg.clone();
    *app.weather.lock().unwrap() = None;
    app.weather_gen.fetch_add(1, Ordering::SeqCst);
    let Some(cfg) = cfg.filter(|c| c.enabled) else { return };
    let slot = app.weather.clone();
    let gen = app.weather_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let current = app.weather_gen.clone();
    std::thread::spawn(move || {
        let rx = weather::spawn(cfg.clone());
        while let Ok(msg) = rx.recv() {
            if current.load(Ordering::SeqCst) != gen {
                break;
            }
            let mut g = slot.lock().unwrap();
            match msg {
                weather::Msg::Now(w) => {
                    *g = Some(WeatherInfo {
                        cond: w.cond.into(), temp_c: w.temp_c, feels_c: w.feels_c, wind_kmh: w.wind_kmh, rain_mm_h: w.rain_mm_h,
                        humidity: w.humidity, cloud_cover: w.cloud_cover, sunrise_min: w.sunrise_min, sunset_min: w.sunset_min,
                        source: w.source.clone(), error: None,
                    })
                }
                weather::Msg::Error(e) => match g.as_mut() {
                    Some(w) => w.error = Some(e),
                    None => {
                        *g = Some(WeatherInfo {
                            cond: String::new(), temp_c: 0.0, feels_c: 0.0, wind_kmh: 0.0, rain_mm_h: 0.0, humidity: 0.0, cloud_cover: 0.0,
                            sunrise_min: 0.0, sunset_min: 0.0, source: String::new(), error: Some(e),
                        })
                    }
                },
            }
            drop(g);
        }
    });
}

// ---------------- commands ----------------

#[tauri::command]
fn snapshot(app: State<App>) -> Value {
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    sync_weather(&app, &mut g);
    g.snapshot()
}

/// Polled every second or two: wallpaper running, the weather, and whether the file changed elsewhere.
#[tauri::command]
fn status(app: State<App>) -> Value {
    let reloaded = {
        let mut g = app.inner.lock().unwrap();
        let r = g.reload_if_edited();
        if r {
            sync_weather(&app, &mut g);
        }
        r
    };
    let w = app.weather.lock().unwrap().clone();
    // a second Settings started with --add leaves its request in a file (checked again there)
    let dir = app.inner.lock().unwrap().path.parent().map(Path::to_path_buf).unwrap_or_default();
    let add = getmore::take_request(&dir).map(|(k, id)| json!({ "kind": k.word(), "id": id }));
    json!({ "running": desktop::is_running(), "startup": desktop::startup_enabled(), "reloaded": reloaded, "weather": w, "add": add })
}

#[tauri::command]
fn set_value(app: State<App>, path: Vec<String>, value: Value, float: Option<bool>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    let v = to_value(&value, float.unwrap_or(false))?;
    set(&mut g.doc, &path_refs(&path), v);
    g.save()?;
    if path.first().map(String::as_str) == Some("weather") {
        sync_weather(&app, &mut g);
    }
    Ok(g.snapshot())
}

/// The widgets folder rwall reads, created next to the settings file when there is none.
fn widgets_dir(inner: &Inner) -> Result<PathBuf, String> {
    let dir = inner.path.parent().map(Path::to_path_buf).unwrap_or_default();
    if let Some(f) = widgetpack::folder(&dir) {
        return Ok(f);
    }
    let f = dir.join("widgets");
    std::fs::create_dir_all(&f).map_err(|e| format!("can't make {}: {e}", f.display()))?;
    Ok(f)
}

/// Unpack a widget .zip into a temporary folder; returns the folder holding widget.toml
/// (the zip's root or its single top folder) and the id to install it as.
fn unzip_widget(zip_path: &Path, tmp: &Path) -> Result<(PathBuf, String), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("not a zip file: {e}"))?;
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        // no absolute paths or ../ (zip slip), and no zip bombs
        let Some(rel) = entry.enclosed_name() else { continue };
        total += entry.size();
        if total > 64 << 20 {
            return Err("the zip unpacks to more than 64 MB; a widget is much smaller".into());
        }
        let out = tmp.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let mut f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
        }
    }
    let stem = zip_path.file_stem().and_then(|s| s.to_str()).unwrap_or("widget").to_string();
    if tmp.join("widget.toml").is_file() {
        return Ok((tmp.to_path_buf(), stem));
    }
    let dirs: Vec<PathBuf> = std::fs::read_dir(tmp).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| p.join("widget.toml").is_file()).collect();
    match dirs.as_slice() {
        [one] => Ok((one.clone(), one.file_name().and_then(|s| s.to_str()).unwrap_or(&stem).to_string())),
        [] => Err("there is no widget.toml in this zip".into()),
        _ => Err("this zip holds several widgets; import them one at a time".into()),
    }
}

/// Import a widget from a folder or a .zip (`kind`: "folder" or "zip"), picked in a dialog.
/// Returns a fresh snapshot plus `imported` = { id, name, replaced }, or null when cancelled.
#[tauri::command]
async fn import_widget(app: State<'_, App>, kind: String) -> Result<Value, String> {
    let picked = std::thread::spawn(move || {
        let dlg = rfd::FileDialog::new().set_title("Import a widget");
        if kind == "zip" { dlg.add_filter("Widget package", &["zip"]).pick_file() } else { dlg.pick_folder() }
    })
    .join()
    .unwrap_or(None);
    let Some(src) = picked else { return Ok(Value::Null) };
    let mut g = app.inner.lock().unwrap();
    let widgets = widgets_dir(&g)?;
    let tmp = std::env::temp_dir().join(format!("rwall-widget-import-{}", std::process::id()));
    let result = install_widget_source(&src, &widgets, &tmp);
    let (pkg, replaced) = result?;
    g.reload_if_edited();
    let mut snap = g.snapshot();
    snap["imported"] = json!({ "id": pkg.id, "name": pkg.manifest.name, "replaced": replaced });
    Ok(snap)
}

/// Install a widget from a folder or a .zip into `widgets`, staging in `tmp` (made fresh and
/// removed again). A zip named `<id>.zip` with widget.toml at its root installs as `<id>`.
fn install_widget_source(src: &Path, widgets: &Path, tmp: &Path) -> Result<(widgetpack::Package, bool), String> {
    let _ = std::fs::remove_dir_all(tmp);
    let result = (|| {
        let (folder, name) = if src.is_dir() {
            (src.to_path_buf(), src.file_name().and_then(|s| s.to_str()).unwrap_or("widget").to_string())
        } else {
            // unpack beside (not above) the staging folder below: copying a folder into
            // itself never ends (it overflowed the stack for zips with files at the root)
            let unpacked = tmp.join("unpacked");
            std::fs::create_dir_all(&unpacked).map_err(|e| e.to_string())?;
            unzip_widget(src, &unpacked)?
        };
        // install under the cleaned name: copy into a folder of that name first
        let id = widgetpack::clean_id(&name);
        let staged = if folder.file_name().and_then(|s| s.to_str()) == Some(id.as_str()) {
            folder
        } else {
            let s = tmp.join("named").join(&id);
            let _ = std::fs::remove_dir_all(&s);
            copy_tree(&folder, &s).map_err(|e| e.to_string())?;
            s
        };
        widgetpack::install_folder(&staged, widgets)
    })();
    let _ = std::fs::remove_dir_all(tmp);
    result
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)?.flatten() {
        let (ty, to) = (e.file_type()?, dst.join(e.file_name()));
        if ty.is_dir() {
            if e.file_name() != "target" && e.file_name() != ".git" {
                copy_tree(&e.path(), &to)?;
            }
        } else if ty.is_file() {
            std::fs::copy(e.path(), to)?;
        }
    }
    Ok(())
}

/// Delete widget `id` from the widgets folder and its `[widgets.<id>]` settings (and any copies).
#[tauri::command]
fn remove_widget(app: State<App>, id: String) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    if id.is_empty() || widgetpack::clean_id(&id) != id {
        return Err("not a widget id".into());
    }
    let dir = widgets_dir(&g)?.join(&id);
    if dir.join("widget.toml").is_file() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("can't delete {}: {e}", dir.display()))?;
    }
    let data_dir = g.path.parent().unwrap_or(Path::new(".")).join("widgets-data");
    let copies: Vec<String> = g
        .doc
        .get("widgets")
        .and_then(|w| w.as_table())
        .map(|t| {
            t.iter()
                .filter(|(_, v)| v.as_table().and_then(|t| t.get("package")).and_then(|p| p.as_str()) == Some(id.as_str()))
                .map(|(k, _)| k.to_string())
                .collect()
        })
        .unwrap_or_default();
    for copy_id in &copies {
        unset(&mut g.doc, &["widgets", copy_id]);
        let _ = std::fs::remove_file(data_dir.join(format!("{}.txt", widgetpack::clean_id(copy_id))));
    }
    unset(&mut g.doc, &["widgets", &id]);
    let _ = std::fs::remove_file(data_dir.join(format!("{}.txt", widgetpack::clean_id(&id))));
    g.save()?;
    Ok(g.snapshot())
}

/// Spawn a new desktop instance of a `multiple = true` widget (`[widgets.<id>-<n>]`).
#[tauri::command]
fn add_widget_copy(app: State<App>, id: String) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    if id.is_empty() || widgetpack::clean_id(&id) != id {
        return Err("not a widget id".into());
    }
    // If the primary instance is currently off, turn it on instead of spawning a second one
    let primary_on = get_b(&g.doc, &["widgets", &id, "enabled"]).unwrap_or(false);
    let target_id = if !primary_on {
        set(&mut g.doc, &["widgets", &id, "enabled"], true);
        id.clone()
    } else {
        let existing = g.doc.get("widgets").and_then(|w| w.as_table());
        let new_id = (2u32..)
            .map(|n| format!("{id}-{n}"))
            .find(|cand| existing.is_none_or(|t| !t.contains_key(cand)))
            .unwrap();
        let bx = get_f(&g.doc, &["widgets", &id, "x"]).unwrap_or(80.0);
        let by = get_f(&g.doc, &["widgets", &id, "y"]).unwrap_or(80.0);
        let scale = get_f(&g.doc, &["widgets", &id, "scale"]).unwrap_or(1.0);
        set(&mut g.doc, &["widgets", &new_id, "package"], id.as_str());
        set(&mut g.doc, &["widgets", &new_id, "enabled"], true);
        set(&mut g.doc, &["widgets", &new_id, "scale"], round3(scale));
        set(&mut g.doc, &["widgets", &new_id, "x"], (bx + 28.0).round() as i64);
        set(&mut g.doc, &["widgets", &new_id, "y"], (by + 28.0).round() as i64);
        new_id
    };
    g.save()?;
    let cfg = g.path.clone();
    let _ = std::process::Command::new(rwall_exe())
        .arg("--edit-widget")
        .arg(&target_id)
        .arg(&cfg)
        .spawn();
    Ok(g.snapshot())
}

/// Show the widgets folder in Explorer.
#[tauri::command]
fn open_widgets_folder(app: State<App>) -> Result<(), String> {
    let dir = widgets_dir(&app.inner.lock().unwrap())?;
    std::process::Command::new("explorer").arg(&dir).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn unset_value(app: State<App>, path: Vec<String>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    unset(&mut g.doc, &path_refs(&path));
    g.save()?;
    Ok(g.snapshot())
}

#[tauri::command]
fn scene(app: State<App>, action: String, name: Option<String>, to: Option<String>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    let name = name.unwrap_or_default();
    let done = match action.as_str() {
        "new" => new_scene(&mut g.doc),
        "show" => {
            set(&mut g.doc, &["images", "scene"], name.clone());
            name
        }
        "duplicate" => duplicate_scene(&mut g.doc, &name).ok_or("That scene is gone")?,
        "rename" => {
            let to = to.unwrap_or_default();
            rename_scene(&mut g.doc, &name, &to)?;
            to.trim().to_string()
        }
        "delete" => {
            delete_scene(&mut g.doc, &name);
            name
        }
        _ => return Err(format!("Unknown scene action {action}")),
    };
    g.save()?;
    let mut snap = g.snapshot();
    snap["done"] = json!(done);
    Ok(snap)
}

/// A file dialog. kind: "picture", "sheet" or "folder". Returns the chosen path.
#[tauri::command]
async fn pick(app: State<'_, App>, kind: String, start: Option<String>) -> Result<Option<String>, ()> {
    let start = start.map(|s| resolve(&app, &s));
    // a thread of its own: the dialog needs a thread whose COM mode nobody else has set
    let picked = std::thread::spawn(move || {
        let mut dlg = rfd::FileDialog::new();
        if let Some(d) = start.as_deref().and_then(|p| if p.is_dir() { Some(p) } else { p.parent() }).filter(|d| d.is_dir()) {
            dlg = dlg.set_directory(d);
        }
        match kind.as_str() {
            "picture" => dlg.add_filter("Pictures and videos", &["png", "jpg", "jpeg", "webp", "bmp", "mp4", "m4v", "mov", "wmv", "avi", "mkv", "webm"]).pick_file(),
            "sheet" => dlg.add_filter("Piano sheet", &["txt"]).pick_file(),
            _ => dlg.pick_folder(),
        }
    })
    .join()
    .unwrap_or(None);
    Ok(picked.map(|p| p.display().to_string()))
}

/// A picture path from the file: relative ones are next to the settings file, like the engine reads them.
fn resolve(app: &App, path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.is_relative() {
        if let Some(dir) = app.inner.lock().unwrap().path.parent() {
            return dir.join(p);
        }
    }
    p
}

/// A small JPEG of a picture as a data: URL (None if it can't be opened).
#[tauri::command]
async fn thumb(app: State<'_, App>, path: String, width: u32) -> Result<Option<String>, ()> {
    let path = resolve(&app, &path);
    let key = (path.clone(), width);
    if let Some(t) = app.inner.lock().unwrap().thumbs.get(&key) {
        return Ok(t.clone());
    }
    let out = video::open_any(&path).ok().and_then(|img| {
        let img = img.thumbnail(width, width * 9 / 16 + 1).to_rgb8();
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Jpeg).ok()?;
        Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(buf.into_inner())))
    });
    app.inner.lock().unwrap().thumbs.insert(key, out.clone());
    Ok(out)
}

/// Where the sky ends in a picture, 0..1 from the top (0 = no sky).
#[tauri::command]
async fn horizon(app: State<'_, App>, path: String) -> Result<f32, ()> {
    let p = resolve(&app, &path);
    if let Some(h) = app.inner.lock().unwrap().horizons.get(&p) {
        return Ok(*h);
    }
    let h = video::open_any(&p).map_or(0.0, |img| {
        let img = img.resize(960, 960, image::imageops::FilterType::Triangle).to_rgba8();
        sky::horizon(&sky::mask(&img))
    });
    app.inner.lock().unwrap().horizons.insert(p, h);
    Ok(h)
}

#[tauri::command]
fn prompts(idea: String) -> Vec<String> {
    let idea = if idea.trim().is_empty() { DEFAULT_IDEA.to_string() } else { idea.trim().to_string() };
    (0..4).map(|t| prompt_for(&idea, t)).collect()
}

#[tauri::command]
fn wallpaper(app: State<App>, action: String) -> Result<(), String> {
    let cfg = app.inner.lock().unwrap().path.clone();
    match action.as_str() {
        "stop" => {
            desktop::quit_running();
            Ok(())
        }
        // starting again replaces a running copy, so this is also Restart
        _ => {
            let exe = rwall_exe();
            std::process::Command::new(&exe).arg(&cfg).spawn().map(|_| ()).map_err(|e| format!("Couldn't start {}: {e}", exe.display()))
        }
    }
}

#[tauri::command]
fn set_startup(on: bool) -> Result<bool, String> {
    desktop::set_startup_for(on, &rwall_exe())?;
    Ok(desktop::startup_enabled())
}

#[tauri::command]
fn reset_all(app: State<App>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    let bak = g.path.with_extension("toml.bak");
    std::fs::copy(&g.path, &bak).map_err(|e| format!("Not reset: couldn't make a backup ({e})"))?;
    g.doc = config::TEMPLATE.parse().map_err(|e| format!("{e}"))?;
    g.save()?;
    g.can_undo = true;
    g.thumbs.clear();
    Ok(g.snapshot())
}

#[tauri::command]
fn undo_reset(app: State<App>) -> Result<Value, String> {
    let mut g = app.inner.lock().unwrap();
    let old = std::fs::read_to_string(g.path.with_extension("toml.bak")).map_err(|e| format!("Couldn't read the backup: {e}"))?;
    g.doc = old.parse().map_err(|e| format!("The backup isn't valid: {e}"))?;
    g.save()?;
    g.can_undo = false;
    Ok(g.snapshot())
}

/// Settings backup: save the whole settings file somewhere else. Returns { saved: file name },
/// or null when cancelled.
#[tauri::command]
async fn settings_export(app: State<'_, App>) -> Result<Value, String> {
    let text = {
        let mut g = app.inner.lock().unwrap();
        g.reload_if_edited();
        g.doc.to_string()
    };
    let picked = std::thread::spawn(|| {
        rfd::FileDialog::new()
            .set_title("Export settings")
            .set_file_name("rwall-settings.toml")
            .add_filter("RWall settings", &["toml"])
            .save_file()
    })
    .join()
    .unwrap_or(None);
    let Some(dst) = picked else { return Ok(Value::Null) };
    std::fs::write(&dst, text).map_err(|e| format!("Couldn't save {}: {e}", dst.display()))?;
    let file = dst.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(json!({ "saved": file }))
}

/// Settings backup: load a settings file saved with Export. The current settings are kept as a
/// backup first, so Undo brings them back. Returns a fresh snapshot plus `imported` =
/// { missing: pictures it names that aren't on this PC }, or null when cancelled.
#[tauri::command]
async fn settings_import(app: State<'_, App>) -> Result<Value, String> {
    let picked = std::thread::spawn(|| {
        rfd::FileDialog::new().set_title("Import settings").add_filter("RWall settings", &["toml"]).pick_file()
    })
    .join()
    .unwrap_or(None);
    let Some(src) = picked else { return Ok(Value::Null) };
    let text = std::fs::read_to_string(&src).map_err(|e| format!("Couldn't read {}: {e}", src.display()))?;
    let doc: DocumentMut = text.parse().map_err(|_| "Not imported: this isn't an RWall settings file".to_string())?;
    let mut g = app.inner.lock().unwrap();
    let dir = g.path.parent().map(Path::to_path_buf).unwrap_or_default();
    config::load_str(&text, &dir, None).map_err(|e| format!("Not imported: {e}"))?;
    let bak = g.path.with_extension("toml.bak");
    std::fs::copy(&g.path, &bak).map_err(|e| format!("Not imported: couldn't back up your settings ({e})"))?;
    let missing = missing_pictures(&doc, &dir);
    g.doc = doc;
    g.save()?;
    g.can_undo = true;
    g.thumbs.clear();
    let mut snap = g.snapshot();
    snap["imported"] = json!({ "missing": missing });
    Ok(snap)
}

/// How many pictures the settings name ([images] and every [scenes.*]) that aren't on this PC.
fn missing_pictures(doc: &DocumentMut, dir: &Path) -> usize {
    let mut tables = vec![];
    if let Some(t) = doc.get("images").and_then(|i| i.as_table_like()) {
        tables.push(t);
    }
    if let Some(sc) = doc.get("scenes").and_then(|i| i.as_table_like()) {
        tables.extend(sc.iter().filter_map(|(_, v)| v.as_table_like()));
    }
    tables
        .iter()
        .flat_map(|t| t.iter().filter_map(|(_, v)| v.as_str().map(str::to_string)).collect::<Vec<_>>())
        .filter(|p| Path::new(p).extension().is_some())
        .filter(|p| {
            let p = Path::new(p);
            !(if p.is_absolute() { p.to_path_buf() } else { dir.join(p) }).exists()
        })
        .count()
}

/// The page to open on, from `rwall.exe --settings <page>`.
#[tauri::command]
fn start_page(app: State<App>) -> Option<String> {
    app.start_page.clone()
}

/// Pages that may also be given without `--page` (`rwall-settings.exe whatsnew`).
const BARE_PAGES: [&str; 2] = ["whatsnew", "updates"];

#[derive(Debug, Default, PartialEq)]
struct Args {
    config: Option<PathBuf>,
    page: Option<String>,
    update_now: bool,
    /// `--add theme:<id>` / `--add widget:<id>`: opens Get more and asks before adding it
    add: Option<(rwall_packs::Kind, String)>,
}

/// rwall-settings.exe [wallpaper.toml] [--page <name>] [--update-now] [whatsnew|updates].
/// `exists` says whether a file is there (a bare page name only counts when no such file exists).
fn parse_args(args: &[String], exists: impl Fn(&Path) -> bool) -> Args {
    let mut out = Args::default();
    let page_at = args.iter().position(|a| a == "--page").map(|i| i + 1);
    out.page = page_at.and_then(|i| args.get(i)).filter(|p| !p.starts_with("--")).cloned();
    out.update_now = args.iter().any(|a| a == "--update-now");
    // --add <kind>:<id> or --add=<kind>:<id>; anything that isn't a plain theme/widget id is dropped
    let add_at = args.iter().position(|a| a == "--add").map(|i| i + 1);
    out.add = add_at
        .and_then(|i| args.get(i))
        .and_then(|v| getmore::parse_add(v))
        .or_else(|| args.iter().find_map(|a| a.strip_prefix("--add=")).and_then(getmore::parse_add));
    for (i, a) in args.iter().enumerate() {
        // an rwall:// link is never the settings file (rwall.exe turns links into --add)
        let link = a.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("rwall://"));
        if link || a.starts_with("--") || (Some(i) == page_at && out.page.is_some()) || Some(i) == add_at {
            continue;
        }
        let bare = BARE_PAGES.iter().any(|p| a.eq_ignore_ascii_case(p)) && !exists(Path::new(a));
        if bare {
            out.page.get_or_insert_with(|| a.to_ascii_lowercase());
        } else if out.config.is_none() {
            out.config = Some(PathBuf::from(a));
        }
    }
    if out.add.is_some() && out.page.is_none() {
        out.page = Some("getmore".into());
    }
    if out.update_now && out.page.is_none() {
        out.page = Some("updates".into());
    }
    out
}

/// One Settings window at a time (Start menu, the notification's buttons, the widget dot).
/// When one is already open it is brought to the front and this copy quits, so two windows
/// can't edit the settings or start an update at the same time.
#[cfg(windows)]
fn already_open(before_front: impl FnOnce()) -> bool {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let name = wide("Local\\rwall-settings-window");
    // kept for the life of the process; Windows frees it when the process ends
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return false;
    }
    // hand over the request first, so the window finds it when it comes to the front
    before_front();
    let title = wide("rwall Settings");
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if !hwnd.is_null() {
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }
    true
}

#[cfg(not(windows))]
fn already_open(_before_front: impl FnOnce()) -> bool {
    false
}

fn main() {
    let args = parse_args(&std::env::args().skip(1).collect::<Vec<_>>(), |p| p.exists());
    let path = args.config.clone().unwrap_or_else(|| rwall_exe().with_file_name("wallpaper.toml"));
    let handover = || {
        if let (Some((kind, id)), Some(dir)) = (&args.add, path.parent()) {
            getmore::write_request(dir, *kind, id);
        }
    };
    if already_open(handover) {
        return;
    }
    if !path.exists() {
        let _ = std::fs::write(&path, config::TEMPLATE);
    }
    let doc = std::fs::read_to_string(&path).ok().and_then(|t| t.parse::<DocumentMut>().ok()).unwrap_or_default();
    let app = App {
        inner: Mutex::new(Inner { mtime: mtime(&path), path, doc, can_undo: false, thumbs: HashMap::new(), horizons: HashMap::new(), weather_cfg: None }),
        weather: Arc::new(Mutex::new(None)),
        weather_gen: Arc::new(AtomicU64::new(0)),
        start_page: args.page.clone(),
        upd: updates::Upd::new(args.update_now),
        gm: getmore::Gm::new(args.add.clone()),
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            snapshot, status, set_value, unset_value, scene, pick, thumb, horizon, prompts, wallpaper, set_startup, reset_all, undo_reset, start_page, settings_export, settings_import,
            import_widget, remove_widget, add_widget_copy, open_widgets_folder,
            updates::update_status, updates::update_check, updates::update_later, updates::update_skip, updates::update_skip_patches, updates::update_set_check,
            updates::update_install, updates::update_cancel, updates::update_now_requested, updates::open_link,
            getmore::add_requested, getmore::catalog_load, getmore::pack_install, getmore::pack_theme_choice, getmore::pack_cancel,
            getmore::theme_export, getmore::theme_import
        ])
        .run(tauri::generate_context!())
        .expect("rwall settings");
}

#[cfg(test)]
mod backup_tests {
    #[test]
    fn missing_pictures_counted() {
        let dir = std::env::temp_dir().join(format!("rwall-backup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("day.png"), b"x").unwrap();
        let doc: toml_edit::DocumentMut = "[images]
scene = \"Home\"
day = \"day.png\"
night = \"C:\\nope\\night.png\"
[scenes.Home]
day = \"gone.jpg\"
mask = \"day.png\"
".parse().unwrap();
        assert_eq!(super::missing_pictures(&doc, &dir), 2);
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[cfg(test)]
mod arg_tests {
    use super::*;

    fn parse(a: &[&str]) -> Args {
        parse_args(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>(), |p| p.to_str() == Some("C:\\x\\wallpaper.toml"))
    }

    #[test]
    fn page_and_config() {
        let a = parse(&["C:\\x\\wallpaper.toml", "--page", "weather"]);
        assert_eq!(a.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
        assert_eq!(a.page.as_deref(), Some("weather"));
        assert!(!a.update_now);
        assert_eq!(parse(&[]), Args::default());
    }

    #[test]
    fn update_now_opens_updates() {
        let a = parse(&["C:\\x\\wallpaper.toml", "--page", "updates", "--update-now"]);
        assert!(a.update_now);
        assert_eq!(a.page.as_deref(), Some("updates"));
        assert_eq!(a.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
        let b = parse(&["--update-now", "C:\\x\\wallpaper.toml"]);
        assert_eq!(b.page.as_deref(), Some("updates"));
        assert_eq!(b.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
    }

    #[test]
    fn add_request() {
        use rwall_packs::Kind;
        let a = parse(&["C:\\x\\wallpaper.toml", "--add", "theme:retro-1"]);
        assert_eq!(a.add, Some((Kind::Theme, "retro-1".into())));
        assert_eq!(a.page.as_deref(), Some("getmore"));
        assert_eq!(a.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
        // before the file name, and the = form
        let b = parse(&["--add", "widget:clock", "C:\\x\\wallpaper.toml"]);
        assert_eq!(b.add, Some((Kind::Widget, "clock".into())));
        assert_eq!(b.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
        assert_eq!(parse(&["--add=theme:a"]).add, Some((Kind::Theme, "a".into())));
        // an explicit page still wins; the request stays
        assert_eq!(parse(&["--add", "theme:a", "--page", "weather"]).page.as_deref(), Some("weather"));
        // anything that is not a plain theme/widget id is dropped, and is not taken for the file
        for bad in ["theme:A", "theme:a/b", "theme:", "scene:a", "https://s3.lorsothy.app/rwall/themes/a.zip", "rwall://add/theme/a", "theme:a?x=1"] {
            let c = parse(&["--add", bad]);
            assert_eq!((c.add, c.page, c.config), (None, None, None), "{bad}");
        }
        assert_eq!(parse(&["--add"]), Args::default());
        // a raw link is not taken for the settings file
        assert_eq!(parse(&["rwall://add/theme/a"]).config, None);
        // no add: nothing changes
        assert_eq!(parse(&["--page", "weather"]).add, None);
    }

    #[test]
    fn bare_page_names() {
        let a = parse(&["C:\\x\\wallpaper.toml", "whatsnew"]);
        assert_eq!(a.page.as_deref(), Some("whatsnew"));
        assert_eq!(a.config, Some(PathBuf::from("C:\\x\\wallpaper.toml")));
        let b = parse(&["Updates"]);
        assert_eq!(b.page.as_deref(), Some("updates"));
        assert_eq!(b.config, None);
        // --page wins over a bare name
        assert_eq!(parse(&["whatsnew", "--page", "weather"]).page.as_deref(), Some("weather"));
        // any other word is still the settings file
        assert_eq!(parse(&["other.toml"]).config, Some(PathBuf::from("other.toml")));
    }
}
