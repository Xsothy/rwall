//! Runs widget packages (widgetpack.rs) in a WebAssembly sandbox (wasmi, an interpreter):
//! a widget sees only the `rwall` imports below, can't touch files, the network or other
//! programs, and each call is limited in work (fuel) and memory. Its drawing calls are
//! recorded and then painted with the same canvas as the built-in widgets.
//! The interface is documented in widgets/README.md.

use crate::nettime;
use crate::widget::{Canvas, Face, Fonts, Rgba};
use crate::widgetpack::Package;
use image::RgbaImage;
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use wasmi::{Caller, Config, Engine, Extern, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc};

/// Work allowed per call (wasm instructions, roughly). A clock uses a few thousand.
const FUEL: u64 = 50_000_000;
/// Memory a widget may grow to.
const MEMORY: usize = 16 << 20;
/// Largest canvas, in design pixels.
const MAX_SIZE: f32 = 2000.0;
/// Longest string a widget can pass.
const MAX_TEXT: usize = 4096;

/// Largest feed body handed to a widget.
const MAX_FEED: u64 = 16 << 10;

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

/// What `hit` answered.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    None,
    Drag,
    Click,
}

enum Cmd {
    Rect(f32, f32, f32, f32, f32, u32),
    Circle(f32, f32, f32, u32),
    Ring(f32, f32, f32, f32, u32),
    Line(f32, f32, f32, f32, f32, u32),
    Text { s: String, x: f32, y: f32, px: f32, col: u32, align: i32, face: i32 },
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
}

pub struct Plugin {
    store: Store<Host>,
    draw: TypedFunc<(), i32>,
    hit: Option<TypedFunc<(f32, f32), i32>>,
    click: Option<TypedFunc<(f32, f32), ()>>,
    draggable: bool,
}

fn rgba(c: u32) -> Rgba {
    [(c >> 24) as f32 / 255.0, ((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

fn face(w: i32) -> Face {
    if w == 1 { Face::Semibold } else { Face::Regular }
}

/// UTF-8 text the widget passed as (ptr, len), checked against its memory.
fn read_str(caller: &Caller<'_, Host>, ptr: i32, len: i32) -> Option<String> {
    let mem = caller.get_export("memory").and_then(Extern::into_memory)?;
    let data = mem.data(caller);
    let (p, n) = (usize::try_from(ptr).ok()?, usize::try_from(len).ok()?.min(MAX_TEXT));
    let bytes = data.get(p..p.checked_add(n)?)?;
    Some(String::from_utf8_lossy(bytes).into_owned())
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

impl Plugin {
    #[allow(dead_code)]
    pub fn load(pkg: &Package, fonts: Option<Rc<Fonts>>) -> Result<Self, String> {
        Self::load_with(pkg, fonts, toml::Table::new())
    }

    /// Load with the widget's `[widgets.<id>]` table (read by `setting`, also during `init`).
    pub fn load_with(pkg: &Package, fonts: Option<Rc<Fonts>>, options: toml::Table) -> Result<Self, String> {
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
            });
            let weak = Arc::downgrade(&shared);
            let needs_key = !feed_key_setting.is_empty();
            let _ = std::thread::Builder::new().name(format!("feed-{}", pkg.id)).spawn(move || feed_thread(weak, needs_key));
            shared
        });
        let host = Host { size: (100.0, 100.0), cmds: Vec::new(), fonts, limits: StoreLimitsBuilder::new().memory_size(MEMORY).build(), logs: Vec::new(), options, defaults: pkg.manifest.settings.clone(), feed, feed_key_setting };
        let mut store = Store::new(&engine, host);
        store.limiter(|h| &mut h.limits);
        store.set_fuel(FUEL).map_err(|e| e.to_string())?;
        let instance = linker(&engine)
            .and_then(|l| l.instantiate_and_start(&mut store, &module))
            .map_err(|e| format!("can't start: {e}"))?;
        let draw = instance.get_typed_func::<(), i32>(&store, "draw").map_err(|_| "no `draw` export (see widgets/README.md)".to_string())?;
        let hit = instance.get_typed_func::<(f32, f32), i32>(&store, "hit").ok();
        let click = instance.get_typed_func::<(f32, f32), ()>(&store, "click").ok();
        let init = instance.get_typed_func::<(), ()>(&store, "init").ok();
        let mut p = Self { store, draw, hit, click, draggable: pkg.manifest.draggable };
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
            _ => Hit::None,
        })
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
        f.call(&mut self.store, (x, y)).map_err(|e| format!("click: {e}"))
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
}
