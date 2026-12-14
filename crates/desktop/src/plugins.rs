//! Runs widget packages (widgetpack.rs) in a WebAssembly sandbox (wasmi, an interpreter):
//! a widget sees only the `rwall` imports below, can't touch files, the network or other
//! programs, and each call is limited in work (fuel) and memory. Its drawing calls are
//! recorded and then painted with the same canvas as the built-in widgets.
//! The interface is documented in widgets/README.md.

use crate::nettime;
use crate::synth::{Msg as SynthMsg, Synth};
use crate::widget::{Canvas, Face, Fonts, Rgba};
use crate::widget_editor;
use crate::widgetpack::Package;
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use wasmi::{Caller, Config, Engine, Extern, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc};

/// Work allowed per call (wasm instructions, roughly). A clock uses a few thousand.
const FUEL: u64 = 50_000_000;
/// Memory a widget may grow to.
const MEMORY: usize = 16 << 20;
/// Largest canvas, in design pixels.
const MAX_SIZE: f32 = 2000.0;
/// Longest string a widget can pass to `text` / `log`.
const MAX_TEXT: usize = 4096;
/// Largest sandboxed per-instance store (`store_read` / `store_write`, api 5).
const MAX_STORE: usize = 64 << 10;

/// Largest feed body handed to a widget.
const MAX_FEED: u64 = 16 << 10;
/// Largest picture file a feed may name (api 4), and its largest side once decoded.
const MAX_IMAGE_BYTES: u64 = 2 << 20;
const MAX_IMAGE_SIDE: u32 = 2048;

/// A path on the feed's own site, as the feed's `image=` / `link=` lines give it:
/// `/a/b.jpg`, no `//`, `..`, query, or anything but plain URL characters.
fn site_path(v: &str) -> Option<&str> {
    let v = v.trim();
    let ok = v.starts_with('/')
        && !v.starts_with("//")
        && !v.contains("..")
        && v.len() <= 200
        && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.".contains(&b));
    ok.then_some(v)
}

/// `https://host[:port]` of an https URL.
fn origin(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    (end > 0).then(|| &url[..8 + end])
}

/// The value of `key` in a feed's `key=value` lines.
fn feed_field<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    body.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

/// Downloads and decodes the picture at `url` (api 4), within the size limits.
fn fetch_image(agent: &ureq::Agent, url: &str) -> Option<RgbaImage> {
    use std::io::Read;
    let resp = agent.get(url).set("User-Agent", "rwall-widget").call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(MAX_IMAGE_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    reader.limits(limits);
    Some(reader.decode().ok()?.to_rgba8())
}

/// Opens `url` in the default browser (api 4 `open_link`), off the calling thread.
fn open_in_browser(url: String) {
    let _ = std::thread::Builder::new().name("open-link".into()).spawn(move || {
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Shell::ShellExecuteW;
            use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
            let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
            let (verb, target) = (wide("open"), wide(&url));
            unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), target.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        }
    });
}

/// A widget's `[feed]`: fetched on a background thread, read by the `feed` import.
struct FeedShared {
    url: String,
    minutes: u32,
    /// the bearer key (from the setting `key_setting` names); empty = none
    key: Mutex<String>,
    /// the last good body
    body: Mutex<Option<String>>,
    /// 0 waiting, 1 ok, 2 last fetch failed (body is older), 3 key refused (401/403), 4 no key set
    status: AtomicI32,
    /// bumped when the key changes, so the thread fetches again at once
    generation: AtomicU64,
    /// api 4: the picture the feed's `image=` line names (its path, decoded)
    image: Mutex<Option<(String, Arc<RgbaImage>)>>,
}

/// Fetches the feed until the widget is unloaded (the last `Arc` is dropped).
fn feed_thread(feed: Weak<FeedShared>, needs_key: bool) {
    use std::io::Read;
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build();
    loop {
        let Some(f) = feed.upgrade() else { return };
        let generation = f.generation.load(Ordering::SeqCst);
        let key = f.key.lock().map(|k| k.clone()).unwrap_or_default();
        if needs_key && key.is_empty() {
            f.status.store(4, Ordering::SeqCst);
        } else {
            let mut req = agent.get(&f.url).set("Accept", "text/plain").set("User-Agent", "rwall-widget");
            if !key.is_empty() {
                req = req.set("Authorization", &format!("Bearer {key}"));
            }
            let status = match req.call() {
                Ok(resp) => {
                    let mut text = String::new();
                    if resp.into_reader().take(MAX_FEED).read_to_string(&mut text).is_ok() {
                        update_image(&agent, &f, &text);
                        if let Ok(mut b) = f.body.lock() {
                            *b = Some(text);
                        }
                        1
                    } else {
                        2
                    }
                }
                Err(ureq::Error::Status(401 | 403, _)) => 3,
                Err(_) => 2,
            };
            // a key change while fetching: this answer was for the old key
            if f.generation.load(Ordering::SeqCst) == generation {
                f.status.store(status, Ordering::SeqCst);
            }
        }
        let wait = u64::from(f.minutes.clamp(1, 24 * 60)) * 60;
        drop(f);
        for _ in 0..wait {
            std::thread::sleep(Duration::from_secs(1));
            match feed.upgrade() {
                None => return,
                Some(f) if f.generation.load(Ordering::SeqCst) != generation => break,
                Some(_) => {}
            }
        }
    }
}

/// Fetches the picture a new feed body names when it changed (api 4). A failed download
/// leaves the old picture and is tried again with the next feed.
fn update_image(agent: &ureq::Agent, f: &FeedShared, body: &str) {
    let path = feed_field(body, "image").and_then(site_path);
    let have = f.image.lock().ok().and_then(|i| i.as_ref().map(|(p, _)| p.clone()));
    match (path, origin(&f.url)) {
        (Some(path), Some(site)) if have.as_deref() != Some(path) => {
            if let Some(img) = fetch_image(agent, &format!("{site}{path}")) {
                if let Ok(mut i) = f.image.lock() {
                    *i = Some((path.to_string(), Arc::new(img)));
                }
            }
        }
        (None, _) => {
            if let Ok(mut i) = f.image.lock() {
                *i = None;
            }
        }
        _ => {}
    }
}

/// What `hit` answered.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    None,
    Drag,
    Click,
    Resize,
    Pointer,
}

/// Host actions a widget can request inside `click` (api 5).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    EditStore,
    SpawnCopy,
    CloseSelf,
}

enum Cmd {
    Rect(f32, f32, f32, f32, f32, u32),
    Circle(f32, f32, f32, u32),
    Ring(f32, f32, f32, f32, u32),
    Line(f32, f32, f32, f32, f32, u32),
    Text { s: String, x: f32, y: f32, px: f32, col: u32, align: i32, face: i32 },
    Image(f32, f32, f32, f32, f32, Arc<RgbaImage>),
}

struct Host {
    size: (f32, f32),
    cmds: Vec<Cmd>,
    fonts: Option<Rc<Fonts>>,
    limits: StoreLimits,
    logs: Vec<String>,
    /// `[widgets.<id>]` from wallpaper.toml, for the `setting` import
    options: toml::Table,
    /// widget.toml `[[settings]]`: their defaults fill keys the file leaves out
    defaults: Vec<crate::widgetpack::SettingDef>,
    /// widget.toml `[feed]` (api 3)
    feed: Option<Arc<FeedShared>>,
    /// the setting holding the feed's key
    feed_key_setting: String,
    /// true while `click` runs: `open_link`, `edit_store`, `spawn_copy`, `close_self` work only then
    in_click: bool,
    /// the last address `open_link` opened
    opened: Option<String>,
    /// api 5: saved design size from `[widgets.<id>]` `w` / `h` (0 = unset)
    bounds: (f32, f32),
    /// api 5: sandboxed per-instance store (`widgets-data/<id>.txt`) and its cached content
    store_path: Option<PathBuf>,
    store_cache: String,
    /// api 5: whether `widget.toml` allows spawning copies (`multiple = true`)
    multiple: bool,
    /// api 5: actions requested during the last `click`
    actions: Vec<Action>,
    /// api 5: optional piano audio synth (lazily started on `note_on`, freed on `audio_stop`)
    samples_dir: Option<PathBuf>,
    synth: Option<Synth>,
    /// api 5: sandboxed user-picked text file (`pick_text_file` / `picked_file`)
    sheets_dir: Option<PathBuf>,
    picker: Option<Receiver<Option<(String, String)>>>,
    picked: Option<(String, String)>,
}

/// A feed picture already scaled for the canvas: (the picture, device w, device h, scaled).
type Scaled = (Arc<RgbaImage>, u32, u32, RgbaImage);

pub struct Plugin {
    store: Store<Host>,
    draw: TypedFunc<(), i32>,
    hit: Option<TypedFunc<(f32, f32), i32>>,
    click: Option<TypedFunc<(f32, f32), ()>>,
    resize: Option<TypedFunc<(f32, f32), ()>>,
    pointer: Option<TypedFunc<(i32, f32, f32), ()>>,
    toggle: Option<TypedFunc<(), ()>>,
    draggable: bool,
    /// the last scaled feed picture, reused while picture and size stay the same
    scaled: Option<Scaled>,
}

fn rgba(c: u32) -> Rgba {
    [(c >> 24) as f32 / 255.0, ((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

fn face(w: i32) -> Face {
    if w == 1 { Face::Semibold } else { Face::Regular }
}

/// UTF-8 text the widget passed as (ptr, len), checked against its memory.
fn read_str_max(caller: &Caller<'_, Host>, ptr: i32, len: i32, max: usize) -> Option<String> {
    let mem = caller.get_export("memory").and_then(Extern::into_memory)?;
    let data = mem.data(caller);
    let (p, n) = (usize::try_from(ptr).ok()?, usize::try_from(len).ok()?.min(max));
    let bytes = data.get(p..p.checked_add(n)?)?;
    Some(String::from_utf8_lossy(bytes).into_owned())
}

fn read_str(caller: &Caller<'_, Host>, ptr: i32, len: i32) -> Option<String> {
    read_str_max(caller, ptr, len, MAX_TEXT)
}

/// Local time from the internet-corrected clock (nettime.rs): year, month, day, hour,
/// minute, second, millisecond, weekday (0 = Sunday).
pub fn local_time() -> [i32; 8] {
    nettime::fields(nettime::utc_ms(), nettime::local_offset())
}

/// Write `i32`s to the widget's memory at `ptr` (out of bounds: ignored).
fn write_i32s(c: &mut Caller<'_, Host>, ptr: i32, vals: &[i32]) {
    let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return };
    let bytes: Vec<u8> = vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let _ = mem.write(c, ptr.max(0) as usize, &bytes);
}

/// The widget's settings with widget.toml defaults for the keys that aren't set.
fn with_defaults(mut options: toml::Table, defs: &[crate::widgetpack::SettingDef]) -> toml::Table {
    for d in defs {
        if let (false, Some(v)) = (options.contains_key(&d.key), &d.default) {
            options.insert(d.key.clone(), v.clone());
        }
    }
    options
}

/// A setting as text: strings as they are, lists joined with commas, the rest as TOML.
fn setting_text(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) => s.clone(),
        toml::Value::Array(a) => a.iter().map(setting_text).collect::<Vec<_>>().join(","),
        other => other.to_string(),
    }
}

/// The feed's bearer key from the widget's settings (trimmed; empty when not set).
fn feed_key(options: &toml::Table, setting: &str) -> String {
    if setting.is_empty() {
        return String::new();
    }
    options.get(setting).map(setting_text).unwrap_or_default().trim().to_string()
}

fn linker(engine: &Engine) -> Result<Linker<Host>, wasmi::Error> {
    let mut l = Linker::<Host>::new(engine);
    l.func_wrap("rwall", "size", |mut c: Caller<'_, Host>, w: f32, h: f32| {
        let clamp = |v: f32| if v.is_finite() { v.clamp(1.0, MAX_SIZE) } else { 1.0 };
        c.data_mut().size = (clamp(w), clamp(h));
    })?;
    l.func_wrap("rwall", "rect", |mut c: Caller<'_, Host>, x: f32, y: f32, w: f32, h: f32, r: f32, col: i32| {
        c.data_mut().cmds.push(Cmd::Rect(x, y, w, h, r, col as u32));
    })?;
    l.func_wrap("rwall", "circle", |mut c: Caller<'_, Host>, x: f32, y: f32, r: f32, col: i32| {
        c.data_mut().cmds.push(Cmd::Circle(x, y, r, col as u32));
    })?;
    l.func_wrap("rwall", "ring", |mut c: Caller<'_, Host>, x: f32, y: f32, r: f32, w: f32, col: i32| {
        c.data_mut().cmds.push(Cmd::Ring(x, y, r, w, col as u32));
    })?;
    l.func_wrap("rwall", "line", |mut c: Caller<'_, Host>, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, col: i32| {
        c.data_mut().cmds.push(Cmd::Line(x1, y1, x2, y2, w, col as u32));
    })?;
    l.func_wrap(
        "rwall",
        "text",
        |mut c: Caller<'_, Host>, ptr: i32, len: i32, x: f32, y: f32, px: f32, col: i32, align: i32, weight: i32| {
            if let Some(s) = read_str(&c, ptr, len) {
                c.data_mut().cmds.push(Cmd::Text { s, x, y, px, col: col as u32, align, face: weight });
            }
        },
    )?;
    l.func_wrap("rwall", "text_width", |c: Caller<'_, Host>, ptr: i32, len: i32, px: f32, weight: i32| -> f32 {
        let (Some(s), Some(fonts)) = (read_str(&c, ptr, len), c.data().fonts.clone()) else { return 0.0 };
        Canvas::new(1.0, 1.0, &fonts, 1.0).width(face(weight), &s, px.clamp(1.0, 500.0))
    })?;
    l.func_wrap("rwall", "time", |mut c: Caller<'_, Host>, ptr: i32| {
        write_i32s(&mut c, ptr, &local_time());
    })?;
    // api 2: internet time, time zones, settings
    l.func_wrap("rwall", "utc_ms", || -> f64 { nettime::utc_ms() as f64 })?;
    l.func_wrap("rwall", "zone", |mut c: Caller<'_, Host>, name_ptr: i32, name_len: i32, out: i32| -> i32 {
        let Some(name) = read_str(&c, name_ptr, name_len.min(64)) else { return 0 };
        let Some(off) = nettime::zone_offset(&name) else { return 0 };
        let mut v = nettime::fields(nettime::utc_ms(), off).to_vec();
        v.push(off / 60);
        write_i32s(&mut c, out, &v);
        1
    })?;
    l.func_wrap("rwall", "sync", |mut c: Caller<'_, Host>, out: i32| {
        let (state, off, age) = nettime::status();
        let clamp = |v: i64| v.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        write_i32s(&mut c, out, &[state, clamp(off), clamp(age)]);
    })?;
    l.func_wrap("rwall", "setting", |mut c: Caller<'_, Host>, key_ptr: i32, key_len: i32, out: i32, cap: i32| -> i32 {
        let Some(key) = read_str(&c, key_ptr, key_len.min(64)) else { return -1 };
        let Some(text) = c.data().options.get(&key).map(setting_text) else { return -1 };
        let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return -1 };
        let n = text.len().min(cap.max(0) as usize);
        if mem.write(&mut c, out.max(0) as usize, &text.as_bytes()[..n]).is_err() {
            return -1;
        }
        text.len().min(i32::MAX as usize) as i32
    })?;
    // api 3: the feed rwall fetches for the widget
    l.func_wrap("rwall", "feed", |mut c: Caller<'_, Host>, out: i32, cap: i32| -> i32 {
        let Some(text) = c.data().feed.as_ref().and_then(|f| f.body.lock().ok().and_then(|b| b.clone())) else { return -1 };
        let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return -1 };
        let n = text.len().min(cap.max(0) as usize);
        if mem.write(&mut c, out.max(0) as usize, &text.as_bytes()[..n]).is_err() {
            return -1;
        }
        text.len() as i32
    })?;
    l.func_wrap("rwall", "feed_status", |c: Caller<'_, Host>| -> i32 {
        c.data().feed.as_ref().map_or(0, |f| f.status.load(Ordering::SeqCst))
    })?;
    // api 4: the feed's picture, and its link opened from a click
    l.func_wrap("rwall", "feed_image", |mut c: Caller<'_, Host>, x: f32, y: f32, w: f32, h: f32, r: f32| -> i32 {
        let Some(img) = c.data().feed.as_ref().and_then(|f| f.image.lock().ok().and_then(|i| i.as_ref().map(|(_, img)| img.clone()))) else {
            return 0;
        };
        if ![x, y, w, h, r].iter().all(|v| v.is_finite()) {
            return 0;
        }
        if w < 1.0 || h < 1.0 {
            return 1; // only asked whether there is one
        }
        c.data_mut().cmds.push(Cmd::Image(x, y, w.min(MAX_SIZE), h.min(MAX_SIZE), r, img));
        1
    })?;
    l.func_wrap("rwall", "open_link", |mut c: Caller<'_, Host>| -> i32 {
        let h = c.data();
        if !h.in_click {
            return 0;
        }
        let Some(f) = h.feed.as_ref() else { return 0 };
        let body = f.body.lock().ok().and_then(|b| b.clone()).unwrap_or_default();
        let Some(url) = feed_field(&body, "link").and_then(site_path).zip(origin(&f.url)).map(|(path, site)| format!("{site}{path}")) else {
            return 0;
        };
        #[cfg(not(test))]
        open_in_browser(url.clone());
        c.data_mut().opened = Some(url);
        1
    })?;
    // api 5: saved bounds, sandboxed per-instance storage, editor & multi-instance controls
    l.func_wrap("rwall", "bounds", |mut c: Caller<'_, Host>, out: i32| {
        let (w, h) = c.data().bounds;
        let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return };
        let mut bytes = [0u8; 8];
        bytes[..4].copy_from_slice(&w.to_le_bytes());
        bytes[4..].copy_from_slice(&h.to_le_bytes());
        let _ = mem.write(&mut c, out.max(0) as usize, &bytes);
    })?;
    l.func_wrap("rwall", "store_read", |mut c: Caller<'_, Host>, out: i32, cap: i32| -> i32 {
        let text = c.data().store_cache.clone();
        if text.is_empty() {
            return -1;
        }
        let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return -1 };
        let n = text.len().min(cap.max(0) as usize);
        if mem.write(&mut c, out.max(0) as usize, &text.as_bytes()[..n]).is_err() {
            return -1;
        }
        text.len().min(i32::MAX as usize) as i32
    })?;
    l.func_wrap("rwall", "store_write", |mut c: Caller<'_, Host>, ptr: i32, len: i32| -> i32 {
        let Some(text) = read_str_max(&c, ptr, len, MAX_STORE) else { return 0 };
        let path = c.data().store_path.clone();
        if let Some(p) = path {
            if widget_editor::write_atomic(&p, &text).is_err() {
                return 0;
            }
        }
        c.data_mut().store_cache = text;
        1
    })?;
    l.func_wrap("rwall", "edit_store", |mut c: Caller<'_, Host>| -> i32 {
        if !c.data().in_click {
            return 0;
        }
        c.data_mut().actions.push(Action::EditStore);
        1
    })?;
    l.func_wrap("rwall", "spawn_copy", |mut c: Caller<'_, Host>| -> i32 {
        let h = c.data();
        if !h.in_click || !h.multiple {
            return 0;
        }
        c.data_mut().actions.push(Action::SpawnCopy);
        1
    })?;
    l.func_wrap("rwall", "close_self", |mut c: Caller<'_, Host>| -> i32 {
        let h = c.data();
        if !h.in_click || !h.multiple {
            return 0;
        }
        c.data_mut().actions.push(Action::CloseSelf);
        1
    })?;
    // api 5: piano audio (`note_on` / `note_off` / `audio_stop`) and user file picker
    l.func_wrap("rwall", "note_on", |mut c: Caller<'_, Host>, midi: i32, vol: f32| {
        if !(0..=127).contains(&midi) || !vol.is_finite() {
            return;
        }
        let h = c.data_mut();
        if !cfg!(test) && h.synth.is_none() {
            match Synth::start(h.samples_dir.clone()) {
                Ok(s) => h.synth = Some(s),
                Err(e) => {
                    if h.logs.len() < 20 {
                        h.logs.push(format!("audio: {e}"));
                    }
                }
            }
        }
        if let Some(s) = &h.synth {
            s.send(SynthMsg::On(midi as u8, vol.clamp(0.0, 1.0)));
        }
    })?;
    l.func_wrap("rwall", "note_off", |c: Caller<'_, Host>, midi: i32| {
        if !(0..=127).contains(&midi) {
            return;
        }
        if let Some(s) = &c.data().synth {
            s.send(SynthMsg::Off(midi as u8));
        }
    })?;
    l.func_wrap("rwall", "audio_stop", |mut c: Caller<'_, Host>| {
        c.data_mut().synth = None;
    })?;
    l.func_wrap("rwall", "pick_text_file", |mut c: Caller<'_, Host>| -> i32 {
        let h = c.data_mut();
        if !h.in_click || h.picker.is_some() {
            return 0;
        }
        let dir = h.sheets_dir.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        #[cfg(not(test))]
        std::thread::spawn(move || {
            let picked = crate::desktop::pick_file("Choose a file", dir.as_deref()).and_then(|p| {
                let name = p.file_stem().map_or("File".into(), |s| s.to_string_lossy().into_owned());
                let text = std::fs::read_to_string(&p).ok()?;
                let text = if text.len() > MAX_STORE {
                    let mut end = MAX_STORE;
                    while end > 0 && !text.is_char_boundary(end) {
                        end -= 1;
                    }
                    text[..end].to_string()
                } else {
                    text
                };
                Some((name, text))
            });
            let _ = tx.send(picked);
        });
        #[cfg(test)]
        {
            let _ = dir;
            let _ = tx.send(None);
        }
        h.picker = Some(rx);
        1
    })?;
    l.func_wrap(
        "rwall",
        "picked_file",
        |mut c: Caller<'_, Host>, out_ptr: i32, cap: i32, name_ptr: i32, name_cap: i32| -> i32 {
            // Drain finished dialog if ready
            if let Some(rx) = c.data().picker.as_ref() {
                match rx.try_recv() {
                    Ok(res) => {
                        let h = c.data_mut();
                        h.picker = None;
                        h.picked = res;
                    }
                    Err(TryRecvError::Empty) => return -1,
                    Err(TryRecvError::Disconnected) => c.data_mut().picker = None,
                }
            }
            let Some((name, text)) = c.data_mut().picked.take() else { return 0 };
            let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else { return 0 };
            let nn = name.len().min(name_cap.max(0) as usize);
            let _ = mem.write(&mut c, name_ptr.max(0) as usize, &name.as_bytes()[..nn]);
            let tn = text.len().min(cap.max(0) as usize);
            if mem.write(&mut c, out_ptr.max(0) as usize, &text.as_bytes()[..tn]).is_err() {
                return 0;
            }
            text.len().min(i32::MAX as usize) as i32
        },
    )?;
    l.func_wrap("rwall", "log", |mut c: Caller<'_, Host>, ptr: i32, len: i32| {
        if let Some(s) = read_str(&c, ptr, len) {
            let logs = &mut c.data_mut().logs;
            if logs.len() < 20 {
                logs.push(s);
            }
        }
    })?;
    Ok(l)
}

/// Locate a sibling resource folder (e.g. `piano-samples` or `sheets`) above the widget or exe.
fn find_sibling_dir(widget_dir: &Path, name: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    widget_dir
        .ancestors()
        .take(5)
        .chain(exe.iter().flat_map(|e| e.ancestors().skip(1).take(5)))
        .flat_map(|d| [d.join(name), d.join("crates").join("desktop").join(name)])
        .find(|d| d.is_dir())
}

impl Plugin {
    #[allow(dead_code)]
    pub fn load(pkg: &Package, fonts: Option<Rc<Fonts>>) -> Result<Self, String> {
        Self::load_with(pkg, fonts, toml::Table::new())
    }

    /// Load with the widget's `[widgets.<id>]` table (read by `setting`, also during `init`).
    pub fn load_with(pkg: &Package, fonts: Option<Rc<Fonts>>, options: toml::Table) -> Result<Self, String> {
        Self::load_instance(pkg, fonts, options, (0.0, 0.0), None)
    }

    /// Load an instance with saved design bounds `(w, h)` and sandboxed store file (api 5).
    pub fn load_instance(
        pkg: &Package,
        fonts: Option<Rc<Fonts>>,
        options: toml::Table,
        bounds: (f32, f32),
        store_path: Option<PathBuf>,
    ) -> Result<Self, String> {
        let wasm = std::fs::read(pkg.module()).map_err(|e| format!("{}: {e}", pkg.module().display()))?;
        let mut cfg = Config::default();
        cfg.consume_fuel(true);
        let engine = Engine::new(&cfg);
        let module = Module::new(&engine, &wasm).map_err(|e| format!("not a valid WebAssembly module: {e}"))?;
        let options = with_defaults(options, &pkg.manifest.settings);
        let feed_key_setting = pkg.manifest.feed.as_ref().map(|f| f.key_setting.clone()).unwrap_or_default();
        let feed = pkg.manifest.feed.as_ref().map(|f| {
            let shared = Arc::new(FeedShared {
                url: f.url.clone(),
                minutes: f.minutes,
                key: Mutex::new(feed_key(&options, &feed_key_setting)),
                body: Mutex::new(None),
                status: AtomicI32::new(0),
                generation: AtomicU64::new(0),
                image: Mutex::new(None),
            });
            let weak = Arc::downgrade(&shared);
            let needs_key = !feed_key_setting.is_empty();
            let _ = std::thread::Builder::new().name(format!("feed-{}", pkg.id)).spawn(move || feed_thread(weak, needs_key));
            shared
        });
        let store_cache = store_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| {
                if s.len() > MAX_STORE {
                    let mut end = MAX_STORE;
                    while end > 0 && !s.is_char_boundary(end) {
                        end -= 1;
                    }
                    s[..end].to_string()
                } else {
                    s
                }
            })
            .unwrap_or_default();
        let samples_dir = find_sibling_dir(&pkg.dir, "piano-samples");
        let sheets_dir = find_sibling_dir(&pkg.dir, "sheets");
        let host = Host {
            size: (100.0, 100.0),
            cmds: Vec::new(),
            fonts,
            limits: StoreLimitsBuilder::new().memory_size(MEMORY).build(),
            logs: Vec::new(),
            options,
            defaults: pkg.manifest.settings.clone(),
            feed,
            feed_key_setting,
            in_click: false,
            opened: None,
            bounds,
            store_path,
            store_cache,
            multiple: pkg.manifest.multiple,
            actions: Vec::new(),
            samples_dir,
            synth: None,
            sheets_dir,
            picker: None,
            picked: None,
        };
        let mut store = Store::new(&engine, host);
        store.limiter(|h| &mut h.limits);
        store.set_fuel(FUEL).map_err(|e| e.to_string())?;
        let instance = linker(&engine)
            .and_then(|l| l.instantiate_and_start(&mut store, &module))
            .map_err(|e| format!("can't start: {e}"))?;
        let draw = instance.get_typed_func::<(), i32>(&store, "draw").map_err(|_| "no `draw` export (see widgets/README.md)".to_string())?;
        let hit = instance.get_typed_func::<(f32, f32), i32>(&store, "hit").ok();
        let click = instance.get_typed_func::<(f32, f32), ()>(&store, "click").ok();
        let resize = instance.get_typed_func::<(f32, f32), ()>(&store, "resize").ok();
        let pointer = instance.get_typed_func::<(i32, f32, f32), ()>(&store, "pointer").ok();
        let toggle = instance.get_typed_func::<(), ()>(&store, "toggle").ok();
        let init = instance.get_typed_func::<(), ()>(&store, "init").ok();
        let mut p = Self { store, draw, hit, click, resize, pointer, toggle, draggable: pkg.manifest.draggable, scaled: None };
        if let Some(init) = init {
            p.refuel()?;
            init.call(&mut p.store, ()).map_err(|e| format!("init: {e}"))?;
        }
        Ok(p)
    }

    fn refuel(&mut self) -> Result<(), String> {
        self.store.set_fuel(FUEL).map_err(|e| e.to_string())
    }

    /// New `[widgets.<id>]` settings; the next `draw` sees them.
    pub fn set_options(&mut self, options: toml::Table) {
        let h = self.store.data_mut();
        h.options = with_defaults(options, &h.defaults);
        if let Some(f) = &h.feed {
            let key = feed_key(&h.options, &h.feed_key_setting);
            if let Ok(mut k) = f.key.lock() {
                if *k != key {
                    *k = key;
                    f.status.store(0, Ordering::SeqCst);
                    f.generation.fetch_add(1, Ordering::SeqCst);
                }
            }
        }
    }

    pub fn fonts(&self) -> Option<Rc<Fonts>> {
        self.store.data().fonts.clone()
    }

    pub fn set_fonts(&mut self, fonts: Rc<Fonts>) {
        self.store.data_mut().fonts = Some(fonts);
    }

    /// Lines the widget logged since the last call.
    pub fn logs(&mut self) -> Vec<String> {
        std::mem::take(&mut self.store.data_mut().logs)
    }

    /// Run `draw` and paint what it asked for at device scale `s`.
    /// Returns the image and the ms until it wants to draw again (<= 0: not by itself).
    pub fn draw(&mut self, fonts: &Rc<Fonts>, s: f32) -> Result<(RgbaImage, i32), String> {
        self.set_fonts(fonts.clone());
        self.store.data_mut().cmds.clear();
        self.refuel()?;
        let next = self.draw.call(&mut self.store, ()).map_err(|e| format!("draw: {e}"))?;
        let h = self.store.data_mut();
        let (w, ht) = h.size;
        let mut c = Canvas::new(w, ht, fonts, s);
        let scaled = &mut self.scaled;
        for cmd in h.cmds.drain(..) {
            match cmd {
                Cmd::Rect(x, y, w, ht, r, col) => c.rrect(x, y, w, ht, r.clamp(0.0, w.min(ht) / 2.0), rgba(col)),
                Cmd::Circle(x, y, r, col) => c.circle(x, y, r, rgba(col)),
                Cmd::Ring(x, y, r, lw, col) => c.ring(x, y, r, lw, rgba(col)),
                Cmd::Line(x1, y1, x2, y2, lw, col) => c.line(x1, y1, x2, y2, lw, rgba(col)),
                Cmd::Text { s: t, x, y, px, col, align, face: f } => {
                    let px = px.clamp(1.0, 500.0);
                    let x = match align {
                        1 => x - c.width(face(f), &t, px) / 2.0,
                        2 => x - c.width(face(f), &t, px),
                        _ => x,
                    };
                    c.text(face(f), &t, x, y, px, rgba(col));
                }
                Cmd::Image(x, y, iw, ih, r, img) => {
                    let (dw, dh) = ((iw * s).round().max(1.0) as u32, (ih * s).round().max(1.0) as u32);
                    let fresh = !matches!(scaled, Some((i, w0, h0, _)) if Arc::ptr_eq(i, &img) && (*w0, *h0) == (dw, dh));
                    if fresh {
                        *scaled = Some((img.clone(), dw, dh, crate::widget::cover(&img, dw, dh)));
                    }
                    if let Some((_, _, _, pic)) = scaled.as_ref() {
                        c.picture(pic, x, y, r.clamp(0.0, iw.min(ih) / 2.0));
                    }
                }
            }
        }
        Ok((c.img, next))
    }

    /// What the mouse going down at (x, y), in design pixels, means to the widget.
    pub fn hit(&mut self, x: f32, y: f32) -> Result<Hit, String> {
        let Some(f) = self.hit else {
            return Ok(if self.draggable { Hit::Drag } else { Hit::None });
        };
        self.refuel()?;
        Ok(match f.call(&mut self.store, (x, y)).map_err(|e| format!("hit: {e}"))? {
            1 => Hit::Drag,
            2 => Hit::Click,
            3 => Hit::Resize,
            4 => Hit::Pointer,
            _ => Hit::None,
        })
    }

    pub fn pointer(&mut self, kind: i32, x: f32, y: f32) -> Result<(), String> {
        let Some(f) = self.pointer else { return Ok(()) };
        self.refuel()?;
        f.call(&mut self.store, (kind, x, y)).map_err(|e| format!("pointer: {e}"))
    }

    pub fn toggle(&mut self) -> Result<bool, String> {
        let Some(f) = self.toggle else { return Ok(false) };
        self.refuel()?;
        f.call(&mut self.store, ()).map_err(|e| format!("toggle: {e}"))?;
        Ok(true)
    }

    pub fn has_audio(&self) -> bool {
        self.store.data().synth.is_some()
    }

    /// Check if an open file dialog finished; returns true when the widget should redraw.
    pub fn poll_picker(&mut self) -> bool {
        let done = match self.store.data().picker.as_ref() {
            Some(rx) => match rx.try_recv() {
                Ok(res) => Some(res),
                Err(TryRecvError::Disconnected) => Some(None),
                Err(TryRecvError::Empty) => None,
            },
            None => return false,
        };
        if let Some(res) = done {
            let h = self.store.data_mut();
            h.picker = None;
            h.picked = res;
            return true;
        }
        false
    }

    pub fn size(&self) -> (f32, f32) {
        self.store.data().size
    }

    pub fn set_bounds(&mut self, w: f32, h: f32) {
        self.store.data_mut().bounds = (w, h);
    }

    pub fn resize(&mut self, w: f32, h: f32) -> Result<(), String> {
        let clamp = |v: f32| if v.is_finite() { v.clamp(1.0, MAX_SIZE) } else { 100.0 };
        let (w, h) = (clamp(w), clamp(h));
        self.store.data_mut().bounds = (w, h);
        let Some(f) = self.resize else { return Ok(()) };
        self.refuel()?;
        f.call(&mut self.store, (w, h)).map_err(|e| format!("resize: {e}"))
    }

    pub fn store_path(&self) -> Option<&Path> {
        self.store.data().store_path.as_deref()
    }

    /// Re-read the widget's sandboxed store file after an external edit (e.g. `--edit-widget`).
    pub fn reload_store(&mut self) {
        let Some(p) = self.store.data().store_path.clone() else { return };
        if let Ok(s) = std::fs::read_to_string(&p) {
            let trimmed = if s.len() > MAX_STORE {
                let mut end = MAX_STORE;
                while end > 0 && !s.is_char_boundary(end) {
                    end -= 1;
                }
                s[..end].to_string()
            } else {
                s
            };
            self.store.data_mut().store_cache = trimmed;
        }
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.store.data_mut().actions)
    }

    /// Tests: what the feed thread would have fetched.
    #[cfg(test)]
    fn put_feed(&mut self, status: i32, body: Option<&str>) {
        let f = self.store.data().feed.clone().expect("widget has a [feed]");
        *f.body.lock().unwrap() = body.map(str::to_string);
        f.status.store(status, Ordering::SeqCst);
    }

    pub fn click(&mut self, x: f32, y: f32) -> Result<(), String> {
        let Some(f) = self.click else { return Ok(()) };
        self.refuel()?;
        self.store.data_mut().in_click = true;
        let done = f.call(&mut self.store, (x, y)).map_err(|e| format!("click: {e}"));
        self.store.data_mut().in_click = false;
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgetpack;
    use std::path::Path;

    fn pkg_from_wat(name: &str, wat: &str, draggable: bool) -> Package {
        let dir = std::env::temp_dir().join(format!("rwall-widget-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("widget.toml"), format!("name = \"{name}\"\ndraggable = {draggable}\n")).unwrap();
        std::fs::write(dir.join("widget.wasm"), wat::parse_str(wat).unwrap()).unwrap();
        widgetpack::load(&dir).unwrap()
    }

    fn fonts() -> Rc<Fonts> {
        Rc::new(Fonts::load().unwrap())
    }

    #[test]
    fn clock_draws_and_drags() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("widgets/clock");
        let pkg = widgetpack::load(&dir).unwrap();
        let f = fonts();
        // no other zones: those default ones would need the internet
        let mut p = Plugin::load_with(&pkg, None, toml::from_str("zones = \"\"").unwrap()).unwrap();
        let (img, next) = p.draw(&f, 1.0).unwrap();
        assert_eq!(img.dimensions(), (280, 116));
        assert!((1..=1000).contains(&next), "redraws at the next second, got {next}");
        assert!(img.pixels().filter(|p| p[0] > 200 && p[3] > 200).count() > 300, "the time is drawn in white");
        let (big, _) = p.draw(&f, 2.0).unwrap();
        assert_eq!(big.dimensions(), (560, 232), "drawn at the screen's scale");
        assert_eq!(p.hit(10.0, 10.0).unwrap(), Hit::Drag);
        if let Ok(out) = std::env::var("RWALL_WIDGET_PNG") {
            big.save(out).unwrap();
        }
    }

    #[test]
    fn clock_shows_other_zones_from_its_settings() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("widgets/clock");
        let pkg = widgetpack::load(&dir).unwrap();
        assert_eq!(pkg.manifest.api, 2);
        assert!(pkg.manifest.settings.iter().any(|s| s.key == "zones" && s.kind == "zones"));
        // fixed offsets need no internet
        let opts: toml::Table = toml::from_str("zones = \"UTC, UTC+7=Phnom Penh, UTC-3:30\"\nh24 = false\nseconds = false").unwrap();
        let f = fonts();
        let mut p = Plugin::load_with(&pkg, None, opts).unwrap();
        let (img, next) = p.draw(&f, 1.0).unwrap();
        assert_eq!(img.height(), 116 + 6 + 3 * 32, "one row per zone");
        assert!(next > 0 && next <= 60_000, "without seconds: the next minute, got {next}");
        // settings change while running: one zone
        p.set_options(toml::from_str("zones = [\"UTC\"]").unwrap());
        assert_eq!(p.draw(&f, 1.0).unwrap().0.height(), 116 + 6 + 32);
        if let Ok(out) = std::env::var("RWALL_ZONES_PNG") {
            p.set_options(toml::from_str("zones = \"UTC=London (UTC), UTC+7=Phnom Penh, UTC+9=Tokyo, UTC-5=New York\"").unwrap());
            p.draw(&f, 2.0).unwrap().0.save(out).unwrap();
        }
    }

    #[test]
    fn a_feed_reaches_the_widget() {
        // draw returns feed(...) * 10 + feed_status()
        let wat = r#"(module
            (import "rwall" "feed" (func $feed (param i32 i32) (result i32)))
            (import "rwall" "feed_status" (func $status (result i32)))
            (memory (export "memory") 1)
            (func (export "draw") (result i32)
              (i32.add (i32.mul (call $feed (i32.const 0) (i32.const 64)) (i32.const 10)) (call $status))))"#;
        let dir = std::env::temp_dir().join(format!("rwall-widget-feed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("widget.toml"),
            "name = \"f\"\napi = 3\n[feed]\nurl = \"https://example.invalid/x\"\nkey_setting = \"key\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("widget.wasm"), wat::parse_str(wat).unwrap()).unwrap();
        let pkg = widgetpack::load(&dir).unwrap();
        let f = fonts();
        let mut p = Plugin::load_with(&pkg, None, toml::Table::new()).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(p.draw(&f, 1.0).unwrap().1, -10 + 4, "no body yet, no key set");
        p.put_feed(1, Some("hello"));
        assert_eq!(p.draw(&f, 1.0).unwrap().1, 50 + 1, "the body's length, ok");
        p.put_feed(3, Some("hello"));
        assert_eq!(p.draw(&f, 1.0).unwrap().1, 50 + 3, "key refused, older body kept");
    }

    /// A widget whose feed is https://savings.example/api/widget: `draw` shows the feed's
    /// picture over the whole 40 x 30 canvas and returns what `feed_image` answered;
    /// `click` calls `open_link` and keeps its answer at memory[0].
    fn picture_widget(name: &str) -> Plugin {
        let wat = r#"(module
            (import "rwall" "size" (func $size (param f32 f32)))
            (import "rwall" "feed_image" (func $img (param f32 f32 f32 f32 f32) (result i32)))
            (import "rwall" "open_link" (func $open (result i32)))
            (memory (export "memory") 1)
            (func (export "draw") (result i32)
              (call $size (f32.const 40) (f32.const 30))
              (call $img (f32.const 0) (f32.const 0) (f32.const 40) (f32.const 30) (f32.const 0)))
            (func (export "hit") (param f32 f32) (result i32) (i32.const 2))
            (func (export "click") (param f32 f32) (i32.store (i32.const 0) (call $open)))
            (func (export "opened") (result i32) (i32.load (i32.const 0))))"#;
        let dir = std::env::temp_dir().join(format!("rwall-widget-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("widget.toml"), "name = \"p\"
api = 4
[feed]
url = \"https://savings.example/api/widget\"
").unwrap();
        std::fs::write(dir.join("widget.wasm"), wat::parse_str(wat).unwrap()).unwrap();
        Plugin::load_with(&widgetpack::load(&dir).unwrap(), None, toml::Table::new()).unwrap()
    }

    #[test]
    fn feed_paths_stay_on_the_feed_site() {
        assert_eq!(origin("https://saving.lorsothy.app/api/savings/widget"), Some("https://saving.lorsothy.app"));
        assert_eq!(origin("https://host:8443?x"), Some("https://host:8443"));
        assert_eq!(origin("http://host/x"), None);
        assert_eq!(site_path(" /widget/island/round.jpg "), Some("/widget/island/round.jpg"));
        for bad in ["//evil.example/x.jpg", "https://evil.example/x.jpg", "/a/../b", "/x?y=1", "x.jpg", "/a b", "/@evil", ""] {
            assert_eq!(site_path(bad), None, "{bad}");
        }
        assert_eq!(feed_field("ok=1
image=/a.jpg
images=no", "image"), Some("/a.jpg"));
    }

    #[test]
    fn the_feed_picture_is_drawn_once_fetched() {
        let f = fonts();
        let mut p = picture_widget("picture");
        assert_eq!(p.draw(&f, 1.0).unwrap().1, 0, "no picture yet: the widget draws its own");
        let mut pic = RgbaImage::from_pixel(80, 40, image::Rgba([0, 0, 255, 255]));
        for y in 0..40 {
            for x in 20..60 {
                pic.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
        let feed = p.store.data().feed.clone().unwrap();
        *feed.image.lock().unwrap() = Some(("/a.jpg".into(), Arc::new(pic)));
        let (img, answer) = p.draw(&f, 2.0).unwrap();
        assert_eq!(answer, 1);
        assert_eq!(img.dimensions(), (80, 60));
        // 80 x 40 covers 80 x 60 by growing to 120 x 60 and cutting 20 px off each side:
        // the red middle stays in the middle, the blue sides shrink to 10 px strips
        assert_eq!(img.get_pixel(40, 30).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(2, 30).0, [0, 0, 255, 255]);
        assert_eq!(img.get_pixel(20, 30).0, [255, 0, 0, 255]);
    }

    #[test]
    fn the_link_opens_only_from_a_click_and_only_on_the_feed_site() {
        let f = fonts();
        let mut p = picture_widget("link");
        p.put_feed(1, Some("ok=1
link=/tree
"));
        p.draw(&f, 1.0).unwrap();
        assert_eq!(p.store.data().opened, None, "drawing never opens it");
        assert_eq!(p.hit(1.0, 1.0).unwrap(), Hit::Click);
        p.click(1.0, 1.0).unwrap();
        assert_eq!(p.store.data().opened.as_deref(), Some("https://savings.example/tree"));

        p.store.data_mut().opened = None;
        p.put_feed(1, Some("ok=1
link=//evil.example/tree
"));
        p.click(1.0, 1.0).unwrap();
        assert_eq!(p.store.data().opened, None, "another site is refused");
    }

    #[test]
    fn a_feed_must_be_https() {
        let dir = std::env::temp_dir().join(format!("rwall-widget-httpfeed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("widget.toml"), "name = \"x\"\napi = 3\n[feed]\nurl = \"http://example.com/\"\n").unwrap();
        assert!(widgetpack::load(&dir).unwrap_err().contains("https"));
    }

    #[test]
    fn endless_loop_is_stopped() {
        let pkg = pkg_from_wat("spin", r#"(module (memory (export "memory") 1)
            (func (export "draw") (result i32) (loop (br 0)) (i32.const 0)))"#, true);
        let mut p = Plugin::load(&pkg, None).unwrap();
        let t = std::time::Instant::now();
        let err = p.draw(&fonts(), 1.0).unwrap_err();
        assert!(err.contains("draw"), "{err}");
        // the shipped (optimised) build stops it in well under a second; an unoptimised test
        // build runs widgets ~50x slower, so it gets more time
        let limit = if cfg!(debug_assertions) { 60 } else { 5 };
        assert!(t.elapsed().as_secs() < limit, "stopped quickly: {:?}", t.elapsed());
    }

    #[test]
    fn memory_hog_is_refused() {
        // asks for 1024 pages = 64 MB
        let pkg = pkg_from_wat("hog", r#"(module (memory (export "memory") 1)
            (func (export "draw") (result i32) (drop (memory.grow (i32.const 1024))) (i32.const 0)))"#, true);
        let mut p = Plugin::load(&pkg, None).unwrap();
        p.draw(&fonts(), 1.0).unwrap(); // grow fails (returns -1), the widget carries on
        let pkg = pkg_from_wat("big", r#"(module (memory (export "memory") 2000)
            (func (export "draw") (result i32) (i32.const 0)))"#, true);
        assert!(Plugin::load(&pkg, None).is_err(), "a module needing 125 MB up front is refused");
    }

    #[test]
    fn no_hit_export_uses_the_manifest_and_bad_pointers_are_ignored() {
        let wat = r#"(module (import "rwall" "text" (func $t (param i32 i32 f32 f32 f32 i32 i32 i32)))
            (memory (export "memory") 1)
            (func (export "draw") (result i32)
              (call $t (i32.const 65530) (i32.const 4000) (f32.const 0) (f32.const 10) (f32.const 12) (i32.const -1) (i32.const 0) (i32.const 0))
              (call $t (i32.const -5) (i32.const 3) (f32.const 0) (f32.const 10) (f32.const 12) (i32.const -1) (i32.const 0) (i32.const 0))
              (i32.const 0)))"#;
        let mut p = Plugin::load(&pkg_from_wat("fixed", wat, false), None).unwrap();
        assert_eq!(p.hit(1.0, 1.0).unwrap(), Hit::None);
        p.draw(&fonts(), 1.0).unwrap();
        let mut p = Plugin::load(&pkg_from_wat("free", wat, true), None).unwrap();
        assert_eq!(p.hit(1.0, 1.0).unwrap(), Hit::Drag);
    }

    #[test]
    fn notes_widget_draws_resizes_toggles_todos_and_spawns() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("widgets/notes");
        let pkg = widgetpack::load(&dir).unwrap();
        assert_eq!(pkg.manifest.api, 5);
        assert!(pkg.manifest.multiple);
        let store = std::env::temp_dir().join(format!("rwall-notes-wasm-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&store);
        let f = fonts();
        let mut p = Plugin::load_instance(&pkg, None, toml::Table::new(), (0.0, 0.0), Some(store.clone())).unwrap();
        let (img, next) = p.draw(&f, 1.0).unwrap();
        assert_eq!(img.dimensions(), (300, 270));
        assert_eq!(next, 0, "notes redraws only on interaction");
        assert!(store.is_file(), "starter note was written to its sandboxed store");

        // Header drags, bottom-right corner resizes, buttons click
        assert_eq!(p.hit(40.0, 16.0).unwrap(), Hit::Drag);
        assert_eq!(p.hit(290.0, 260.0).unwrap(), Hit::Resize);
        assert_eq!(p.hit(270.0, 16.0).unwrap(), Hit::Click); // delete button

        // Resize live
        p.resize(360.0, 320.0).unwrap();
        let (bigger, _) = p.draw(&f, 1.0).unwrap();
        assert_eq!(bigger.dimensions(), (360, 320));

        // Click '+' button -> SpawnCopy
        let del_x = 360.0 - 14.0 - 22.0;
        let edit_x = del_x - 5.0 - 36.0;
        let add_x = edit_x - 5.0 - 22.0;
        p.click(add_x + 10.0, 16.0).unwrap();
        assert_eq!(p.take_actions(), vec![Action::SpawnCopy]);

        // Click 'Edit' button -> EditStore
        p.click(edit_x + 10.0, 16.0).unwrap();
        assert_eq!(p.take_actions(), vec![Action::EditStore]);

        // Click first todo row -> toggles '- [ ]' to '- [x]' in store
        let before = std::fs::read_to_string(&store).unwrap();
        assert!(before.contains("- [ ] Click a checkbox"));
        // Find where the first todo row sits by clicking down the body until store changes
        for y in (90..220).step_by(10) {
            p.click(40.0, y as f32).unwrap();
            if std::fs::read_to_string(&store).unwrap().contains("- [x] Click a checkbox") {
                break;
            }
        }
        let after = std::fs::read_to_string(&store).unwrap();
        assert!(after.contains("- [x] Click a checkbox"), "todo checkbox toggled in store:\n{after}");

        if let Ok(out) = std::env::var("RWALL_NOTES_PNG") {
            p.resize(320.0, 260.0).unwrap();
            p.draw(&f, 2.0).unwrap().0.save(out).unwrap();
        }
        let _ = std::fs::remove_file(&store);
    }

    #[test]
    fn piano_widget_opens_plays_keys_and_drags() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("widgets/piano");
        let pkg = widgetpack::load(&dir).unwrap();
        assert_eq!(pkg.manifest.api, 5);
        let f = fonts();
        let mut p = Plugin::load_with(&pkg, None, toml::Table::new()).unwrap();
        // Starts collapsed as a small pill
        let (pill, _) = p.draw(&f, 1.0).unwrap();
        assert_eq!(pill.dimensions(), (104, 34));
        assert_eq!(p.hit(20.0, 16.0).unwrap(), Hit::Click);
        // Click pill to open keyboard
        p.click(20.0, 16.0).unwrap();
        let (open, _) = p.draw(&f, 1.0).unwrap();
        assert!(open.width() >= 640 && open.height() > 200, "keyboard opened: {:?}", open.dimensions());
        // Empty header drags, keys capture pointer
        assert_eq!(p.hit(5.0, 5.0).unwrap(), Hit::Drag);
        assert_eq!(p.hit(100.0, 140.0).unwrap(), Hit::Pointer);
        // Press and release a key
        p.pointer(0, 100.0, 140.0).unwrap();
        let (lit, _) = p.draw(&f, 1.0).unwrap();
        assert_ne!(open.as_raw(), lit.as_raw(), "pressing a key lights it up");
        p.pointer(2, 100.0, 140.0).unwrap();
        if let Ok(out) = std::env::var("RWALL_PIANO_PNG") {
            p.pointer(0, 220.0, 160.0).unwrap();
            p.draw(&f, 2.0).unwrap().0.save(out).unwrap();
            p.pointer(2, 220.0, 160.0).unwrap();
        }
        // Toggle closes it back to pill
        assert!(p.toggle().unwrap());
        let (closed, _) = p.draw(&f, 1.0).unwrap();
        assert_eq!(closed.dimensions(), (104, 34));
    }
}
