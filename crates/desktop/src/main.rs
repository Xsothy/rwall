#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ambience;
use rwall_core::config; // shared with Settings and the browser: one engine
mod desktop;
use rwall_core::motion;
use rwall_core::sway;
mod record;
mod doc;
use rwall_core::gpu;
mod nettime;
use rwall_core::grade;
mod plugins;
mod settings;
use rwall_core::sky;
mod video;
mod synth;
mod update;
use rwall_core::weather;
mod widget;
mod widget_editor;
mod widgetpack;

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};

/// The graphics instance: DX12 only, since loading Vulkan/GL drivers as well costs ~100 MB of
/// RAM for nothing. Shared with `--record`.
pub(crate) fn dx12_instance() -> wgpu::Instance {
    wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..Default::default()
    })
}

/// A monitor's screen rectangle and DPI scale, in creation order (= GPU screen index).
struct Monitor {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    dpi: f32,
    hwnd: isize,
}

/// Widget click area in screen pixels.
struct ScreenHit<K> {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    kind: K,
}

impl<K> ScreenHit<K> {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// While an interactive audio widget (e.g. Piano) is active, poll mouse this often.
const FAST_POLL: Duration = Duration::from_millis(8);

type ImagePaths = [Option<PathBuf>; 4];

struct App {
    cfg_path: PathBuf,
    cfg_mtime: Option<SystemTime>,
    settings: config::Settings,
    loaded_images: Option<ImagePaths>,
    /// `[images] mask` the motion mask was made from (None = no mask: nothing moves)
    loaded_mask: Option<PathBuf>,
    /// `[effects] pixel_rows` the leaf clumps were cut for
    loaded_rows: f32,
    /// the leaves cut into clumps and posed in the wind (sway.rs); None = no leaves in the mask
    sway: Option<sway::Sway>,
    /// playing clips for picture slots that are videos: (slot, player)
    videos: Vec<(usize, video::Video)>,
    /// per night/dawn/day/dusk picture: how much of its own light it has (grade::light)
    own_light: [f32; 4],
    /// where the sky ends in each picture, found when it loads (sky::horizon)
    sky_horizon: [f32; 4],
    gpu: Option<gpu::Gpu<Arc<Window>>>,
    monitors: Vec<Monitor>,
    time: f32,
    last: Instant,
    next_frame: Instant,
    next_check: Instant,
    paused: bool,
    weather_rx: Option<Receiver<weather::Msg>>,
    weather_cfg: Option<config::WeatherCfg>,
    weather_now: Option<config::WeatherNow>,
    /// weather and time-of-day sounds, while `[sound] enabled`
    ambience: Option<ambience::Ambience>,
    /// the last lightning strike that got its thunder
    last_strike: Option<i64>,
    // time of day
    cfg_mode: String,
    preview: Option<f32>,
    shown_time: f32,
    /// time-lapse: speed (0 = off) and its own running clock (minutes)
    lapse: f32,
    lapse_clock: f32,
    cfg_lapse: f32,
    /// `renderer` as it was when the wallpaper started: changing it needs a restart
    cfg_renderer: String,
    widget_drawn: Instant,
    /// weather look: index into weather::SIMS (0 = live) and the observation actually used
    sim: usize,
    cfg_sim: String,
    sim_day: bool,
    eff_weather: Option<config::WeatherNow>,
    collapsed: bool,
    cfg_collapsed: bool,
    wkey_was_down: bool,
    // widget
    fonts: Option<Rc<widget::Fonts>>,
    fonts_used: Instant,
    widget_dirty: bool,
    widget_slot: i32,
    hits: Vec<ScreenHit<widget::HitKind>>,
    mouse_was_down: bool,
    dragging: bool,
    hotkey_was_down: bool,
    lapse_key_was_down: bool,
    pkey_was_down: bool,
    next_input: Instant,
    // widget packages (widgets/<id>, run by plugins.rs)
    plugins: Vec<WidgetRun>,
    /// the widget being dragged or resized
    plugin_drag: Option<PluginDrag>,
    /// next time we check api-5 widget data files for external edits
    plugin_store_check: Instant,
    nkey_was_down: bool,
    /// widgets that failed (logged once), and the exact files that failed
    plugin_errors: Vec<String>,
    plugin_failed: Vec<(PathBuf, Option<SystemTime>)>,
    /// screens whose desktop is hidden behind windows ([performance] pause_when_covered)
    covered: Vec<bool>,
    /// last frame rate written to the log
    logged_fps: u32,
    /// when this instance started, and whether it is shutting down on purpose
    started: Instant,
    closing: bool,
    restarting: bool,
    /// a newer version is offered (update.rs): the dot on the weather widget, re-read each minute
    update_dot: bool,
    update_next: Instant,
    startup_lock: Option<desktop::StartupLock>,
    render_failures: u32,
    reattach_failures: u32,
}

fn log(msg: &str) {
    let path = std::env::current_exe().map(|p| p.with_file_name("rwall.log")).unwrap_or("rwall.log".into());
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| {
        use std::io::Write;
        writeln!(f, "{msg}")
    });
    eprintln!("{msg}");
}

/// rwall Settings (the Tauri app) when it's installed next to us.
fn settings_app() -> Option<PathBuf> {
    std::env::current_exe().map(|e| e.with_file_name("rwall-settings.exe")).ok().filter(|p| p.exists())
}

/// The arguments rwall Settings starts with: the settings file, then `--page <page>`, then `extra`.
fn settings_args(cfg_path: &Path, page: Option<&str>, extra: &[&str]) -> Vec<std::ffi::OsString> {
    let mut args = vec![cfg_path.as_os_str().to_owned()];
    if let Some(p) = page {
        args.extend(["--page".into(), p.into()]);
    }
    args.extend(extra.iter().map(|a| a.into()));
    args
}

/// Open rwall Settings on `page` (e.g. "updates"). Errors when the app isn't installed.
fn open_settings(cfg_path: &Path, page: Option<&str>, extra: &[&str]) -> Result<(), String> {
    let app = settings_app().ok_or("rwall-settings.exe is not next to rwall.exe")?;
    std::process::Command::new(app)
        .args(settings_args(cfg_path, page, extra))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("settings app: {e}"))
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// A settings file kept from an older version gets what's new once (doc::upgrade), keeping
/// its comments. A file that doesn't parse is left alone (loading it reports the error).
fn upgrade_config(path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let Ok(mut d) = text.parse::<toml_edit::DocumentMut>() else { return };
    let changes = doc::upgrade(&mut d, path.parent().unwrap_or(Path::new(".")));
    if changes.is_empty() {
        return;
    }
    match std::fs::write(path, d.to_string()) {
        Ok(()) => log(&format!("settings updated: {}", changes.join(", "))),
        Err(e) => log(&format!("settings update: {e}")),
    }
}

fn hhmm(t: f32) -> String {
    let m = t.rem_euclid(1440.0).round() as i32 % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// Shortest signed distance from `a` to `b` around the 24 h clock, in minutes.
fn clock_diff(a: f32, b: f32) -> f32 {
    (b - a + 720.0).rem_euclid(1440.0) - 720.0
}

fn load_image(path: &Path, max: u32) -> Option<image::DynamicImage> {
    match video::open_any(path) {
        // No point keeping more pixels than the largest screen shows (+ overscan for zoom).
        Ok(img) if img.width().max(img.height()) > max => Some(img.resize(max, max, image::imageops::FilterType::Triangle)),
        Ok(img) => Some(img),
        Err(e) => {
            log(&format!("image {}: {e}", path.display()));
            None
        }
    }
}

impl App {
    /// Frames per second: `fps`, or with `[performance] smart_fps` 20 for slow looks and the
    /// full rate only where it shows (falling rain and snow, lightning, strong wind).
    fn frame_rate(&self) -> u32 {
        let e = &self.settings.effects;
        let fast = matches!(e.particle_kind(), 1 | 2) || e.lightning > 0.0 || (e.wind_gusts && e.wind.abs() >= 0.8);
        let fps = if self.settings.performance.smart_fps && !fast { self.settings.fps.min(20) } else { self.settings.fps };
        if self.gpu.as_ref().is_some_and(|g| g.on_cpu()) {
            fps.min(self.settings.cpu_fps)
        } else {
            fps
        }
    }

    /// Sunrise and sunset (minutes) from the weather, or 06:00 / 18:00.
    fn sun(&self) -> (f32, f32) {
        self.weather_now.as_ref().map_or((360.0, 1080.0), |w| (w.sunrise_min, w.sunset_min))
    }

    /// The real time of day at the weather location (or this PC's clock).
    fn live_time(&self) -> f32 {
        match &self.weather_now {
            Some(w) => {
                let secs = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
                (secs + w.utc_offset_s).rem_euclid(86400) as f32 / 60.0
            }
            None => desktop::local_minutes(),
        }
    }

    /// `mode` from the config as a fixed time, or None for "auto".
    fn fixed_time(&self) -> Option<f32> {
        let (rise, set) = self.sun();
        match self.settings.images.mode.as_str() {
            "dawn" => Some(rise),
            "day" => Some((rise + set) / 2.0),
            "dusk" => Some(set),
            "night" => Some((set + 180.0).rem_euclid(1440.0)),
            m => m.split_once(':').and_then(|(h, mi)| Some(h.trim().parse::<f32>().ok()? * 60.0 + mi.trim().parse::<f32>().ok()?)),
        }
    }

    fn is_live(&self) -> bool {
        self.lapse == 0.0 && self.preview.is_none() && self.fixed_time().is_none()
    }

    fn target_time(&self) -> f32 {
        if self.lapse > 0.0 {
            return self.lapse_clock;
        }
        self.preview.or_else(|| self.fixed_time()).unwrap_or_else(|| self.live_time())
    }

    /// Start/stop fast-forward. It starts from whatever time is showing.
    fn set_lapse(&mut self, speed: f32) {
        if speed > 0.0 && self.lapse == 0.0 {
            self.lapse_clock = self.target_time();
        }
        if speed != self.lapse {
            self.lapse = speed;
            self.widget_dirty = true;
            log(&format!("time-lapse: {}", if speed > 0.0 { format!("x{speed:.0} (a day in {:.1} min)", 1440.0 / speed) } else { "off".into() }));
        }
    }

    fn next_lapse(&self) -> f32 {
        match self.lapse as u32 {
            0 => 360.0,
            1..=360 => 1440.0,
            _ => 0.0,
        }
    }

    fn set_preview(&mut self, t: Option<f32>) {
        // while fast-forwarding, the timeline jumps the running clock instead
        if self.lapse > 0.0 {
            if let Some(t) = t {
                self.lapse_clock = t.rem_euclid(1440.0);
                self.widget_dirty = true;
            }
            return;
        }
        let t = t.map(|t| ((t / 5.0).round() * 5.0).rem_euclid(1440.0)); // 5-minute steps
        if t != self.preview {
            self.preview = t;
            self.widget_dirty = true;
        }
    }

    /// Is `shown_time` between sunrise and sunset?
    fn is_day_shown(&self) -> bool {
        let (rise, set) = self.sun();
        self.shown_time >= rise && self.shown_time < set
    }

    /// Live weather, or the simulated look picked on the widget / in the config.
    fn compute_weather(&self) -> Option<config::WeatherNow> {
        if self.sim == 0 {
            self.weather_now.clone()
        } else {
            Some(weather::synth(self.sim, self.weather_now.as_ref(), self.is_day_shown()))
        }
    }

    fn set_sim(&mut self, sim: usize) {
        if sim != self.sim {
            self.sim = sim;
            log(&format!("weather look: {}", weather::SIMS[sim]));
            self.reload_config();
        }
    }

    /// The widget's sound button: switch the sounds on or off at once, and save it to the
    /// settings file (comments kept) so Settings shows the same.
    fn toggle_sound(&mut self) {
        let on = !self.settings.sound.enabled;
        self.settings.sound.enabled = on;
        self.widget_dirty = true;
        self.sync_sound();
        let saved = std::fs::read_to_string(&self.cfg_path).map_err(|e| e.to_string()).and_then(|t| {
            let mut d: toml_edit::DocumentMut = t.parse().map_err(|e: toml_edit::TomlError| e.to_string())?;
            doc::set(&mut d, &["sound", "enabled"], on);
            std::fs::write(&self.cfg_path, d.to_string()).map_err(|e| e.to_string())
        });
        match saved {
            // our own write: no need to reload it
            Ok(()) => self.cfg_mtime = mtime(&self.cfg_path),
            Err(e) => log(&format!("sound button: couldn't save the setting: {e}")),
        }
        log(if on { "sound: on (widget)" } else { "sound: off (widget)" });
    }

    fn set_collapsed(&mut self, c: bool) {
        if c != self.collapsed {
            self.collapsed = c;
            self.widget_dirty = true;
        }
    }

    fn reload_config(&mut self) {
        self.sim_day = self.is_day_shown();
        self.eff_weather = self.compute_weather();
        match config::load(&self.cfg_path, self.eff_weather.as_ref()) {
            Ok(s) => self.settings = s,
            Err(e) => log(&format!("config error (keeping previous settings): {e}")),
        }
        if self.settings.simulate != self.cfg_sim {
            self.cfg_sim = self.settings.simulate.clone();
            let i = weather::SIMS.iter().position(|s| *s == self.cfg_sim).unwrap_or(0);
            if i != self.sim {
                self.sim = i;
                return self.reload_config(); // reload with the newly chosen look
            }
        }
        if self.settings.widget.collapsed != self.cfg_collapsed {
            self.cfg_collapsed = self.settings.widget.collapsed;
            self.collapsed = self.cfg_collapsed;
        }
        // editing `mode` in the file wins over an earlier widget/hotkey preview
        if self.settings.images.mode != self.cfg_mode {
            self.cfg_mode = self.settings.images.mode.clone();
            self.preview = None;
        }
        if self.settings.images.timelapse != self.cfg_lapse {
            self.cfg_lapse = self.settings.images.timelapse;
            self.set_lapse(self.cfg_lapse);
        }
        if let Some(g) = self.gpu.as_mut() {
            g.set_scale(self.settings.render_scale);
        }
        self.widget_dirty = true;
        self.sync_images();
        self.sync_weather();
        self.sync_plugins();
    }

    /// Start or stop the sound thread for `[sound] enabled`, and tell it what to play:
    /// the weather shown (live or tried) and the part of the day shown.
    fn sync_sound(&mut self) {
        let sc = self.settings.sound.clone();
        if !sc.enabled {
            self.ambience = None; // fades out and closes the device
            return;
        }
        if self.ambience.is_none() {
            match ambience::Ambience::start() {
                Ok(a) => self.ambience = Some(a),
                Err(e) => {
                    log(&format!("sound: {e}"));
                    self.settings.sound.enabled = false; // don't retry every second
                    return;
                }
            }
        }
        let fullscreen = sc.mute_fullscreen && desktop::fullscreen_app_active();
        let (rise, set) = self.sun();
        // [night, dawn, day, dusk] picture weights: the same day the wallpaper shows
        let [night, dawn, day, dusk] = grade::picture_weights(self.shown_time, rise, set, (self.settings.images.dawn_minutes, self.settings.images.dusk_minutes));
        let w = self.eff_weather.as_ref();
        let cond = w.map_or("clear_day", |w| w.cond);
        let wet = matches!(cond, "rain" | "storm");
        let rain = if wet { (0.3 + w.map_or(0.0, |w| w.rain_mm_h) / 8.0).min(1.0).max(if cond == "storm" { 0.7 } else { 0.0 }) } else { 0.0 };
        let mut wind = ((w.map_or(0.0, |w| w.wind_kmh) - 8.0) / 35.0).clamp(0.0, 1.0);
        if cond == "storm" {
            wind = wind.max(0.45);
        }
        let quiet = (1.0 - rain * 0.85) * if cond == "fog" { 0.6 } else { 1.0 } * if cond == "snow" { 0.2 } else { 1.0 };
        let cold = w.is_some_and(|w| w.temp_c < 10.0);
        let scene = ambience::Scene {
            volume: if fullscreen { 0.0 } else { sc.volume },
            rain: rain * sc.rain,
            wind: wind * sc.wind,
            birds: (dawn + day * 0.5 + dusk * 0.3) * quiet * sc.birds,
            chorus: dawn * quiet * sc.birds,
            night: if cold || cond == "snow" { 0.0 } else { (night + dusk * 0.35) * (1.0 - rain * 0.9) * sc.night },
        };
        if let Some(a) = &self.ambience {
            a.send(ambience::Msg::Scene(scene));
        }
    }

    /// (Re)start or stop the weather poller when `[weather]` changes.
    fn sync_weather(&mut self) {
        let want = Some(self.settings.weather.clone()).filter(|w| w.enabled);
        if want == self.weather_cfg {
            return;
        }
        self.weather_rx = want.clone().map(weather::spawn);
        if want.is_none() && self.weather_now.take().is_some() {
            self.weather_cfg = None;
            self.reload_config(); // drop the weather preset
            return;
        }
        self.weather_cfg = want;
    }

    fn poll_weather(&mut self) {
        let Some(rx) = &self.weather_rx else { return };
        let mut changed = false;
        while let Ok(msg) = rx.try_recv() {
            match msg {
                weather::Msg::Now(now) => {
                    log(&format!(
                        "weather: {} {:.0}°C wind {:.0} km/h rain {:.1} mm/h clouds {:.0}% ({})",
                        now.cond, now.temp_c, now.wind_kmh, now.rain_mm_h, now.cloud_cover, now.source
                    ));
                    self.weather_now = Some(now);
                    changed = true;
                }
                weather::Msg::Error(e) => log(&format!("weather error (retrying in 2 min): {e}")),
            }
        }
        if changed {
            self.reload_config();
        }
    }

    /// Load night/dawn/day/dusk (`[images]`, night falling back to `image`), all matched to one size.
    fn sync_images(&mut self) {
        let Some(gpu) = self.gpu.as_mut() else { return };
        let im = &self.settings.images;
        let want: ImagePaths = [im.night.clone().or_else(|| self.settings.image.clone()), im.dawn.clone(), im.day.clone(), im.dusk.clone()];
        if self.loaded_images.as_ref() == Some(&want) && self.loaded_mask == im.mask && self.loaded_rows == self.settings.effects.pixel_rows {
            return;
        }
        self.loaded_images = Some(want.clone());
        self.loaded_mask = im.mask.clone();
        self.loaded_rows = self.settings.effects.pixel_rows;
        self.videos.clear();
        let max = gpu.max_texture().min((gpu.largest_screen() as f32 * 1.25) as u32).max(512);
        let mut imgs: Vec<Option<image::DynamicImage>> = want.iter().map(|p| p.as_deref().and_then(|p| load_image(p, max))).collect();
        let Some((bw, bh)) = imgs.iter().flatten().next().map(|i| (i.width(), i.height())) else { return };
        // crop/scale the others to exactly the first one's size so they line up when blending
        for img in imgs.iter_mut().flatten() {
            if (img.width(), img.height()) != (bw, bh) {
                *img = img.resize_to_fill(bw, bh, image::imageops::FilterType::Triangle);
            }
        }
        let rgba: Vec<Option<image::RgbaImage>> = imgs.into_iter().map(|i| i.map(|i| i.to_rgba8())).collect();
        self.own_light = std::array::from_fn(|i| rgba[i].as_ref().map_or(0.0, |img| grade::picture_light(img, i)));
        self.sky_horizon = std::array::from_fn(|i| rgba[i].as_ref().map_or(0.0, |img| sky::horizon(&sky::mask(img))));
        if self.sky_horizon.iter().any(|h| *h > 0.0) {
            log(&format!("pictures: sky above {:.0?} % (night, dawn, day, dusk)", self.sky_horizon.map(|h| h * 100.0)));
        }
        // ponds and trees move only where the scene's mask ([images] mask) says, cropped like
        // the pictures so it lines up; without a mask nothing moves
        let mask = self.loaded_mask.as_deref().and_then(|p| {
            let m = match video::open_any(p) {
                Ok(img) => img.resize_to_fill(bw, bh, image::imageops::FilterType::Nearest),
                Err(e) => {
                    log(&format!("image {}: {e}", p.display()));
                    return None;
                }
            };
            log(&format!("motion mask: {}", p.display()));
            Some(m.to_rgba8())
        });
        let motion = mask.as_ref().map_or_else(|| image::RgbaImage::new(1, 1), motion::from_painted);
        // leaves: cut into clumps along the day picture's shading (the clearest drawing)
        let drawn = rgba[2].as_ref().or_else(|| rgba.iter().flatten().next());
        self.sway = mask.as_ref().zip(drawn).and_then(|(m, d)| sway::Sway::build(d, m, self.settings.effects.pixel_rows));
        if let Some(s) = &self.sway {
            log(&format!("leaves: {}", s.summary()));
        }
        gpu.set_images([rgba[0].as_ref(), rgba[1].as_ref(), rgba[2].as_ref(), rgba[3].as_ref()], &motion);
        gpu.set_sway(self.sway.as_ref().map(|s| s.map()));
        for (i, p) in want.iter().enumerate() {
            if let Some(p) = p.as_deref().filter(|p| video::is_video(p) && rgba[i].is_some()) {
                log(&format!("video {}: playing", p.display()));
                self.videos.push((i, video::play(p, (bw, bh), self.settings.fps, gpu::bloom)));
            }
        }
    }

    /// Clicks on the widget (only where the desktop is visible) and Ctrl+Alt+D.
    fn poll_input(&mut self) {
        // hotkey: live -> dawn -> day -> dusk -> night -> live
        let hot = desktop::ctrl_alt(b'D' as u16);
        if hot && !self.hotkey_was_down {
            let (rise, set) = self.sun();
            let stops = [rise, (rise + set) / 2.0, set, (set + 180.0).rem_euclid(1440.0)];
            let next = match self.preview {
                None => Some(stops[0]),
                Some(p) => stops.iter().position(|s| (s - p).abs() < 3.0).and_then(|i| stops.get(i + 1).copied()),
            };
            self.set_preview(next);
            log(&format!("time: {}", next.map_or("live".into(), |t| format!("preview {}", hhmm(t)))));
        }
        self.hotkey_was_down = hot;
        let hot_w = desktop::ctrl_alt(b'W' as u16);
        if hot_w && !self.wkey_was_down {
            self.set_collapsed(!self.collapsed);
        }
        self.wkey_was_down = hot_w;
        let hot_t = desktop::ctrl_alt(b'T' as u16);
        if hot_t && !self.lapse_key_was_down {
            self.set_lapse(self.next_lapse());
        }
        self.lapse_key_was_down = hot_t;
        let hot_p = desktop::ctrl_alt(b'P' as u16);
        if hot_p && !self.pkey_was_down {
            if let Some(i) = self.plugins.iter().position(|r| r.pkg_id == "piano") {
                match self.plugins[i].plugin.toggle() {
                    Ok(true) => self.draw_plugin(i),
                    Ok(false) => {}
                    Err(e) => self.stop_plugin(i, &e),
                }
            }
        }
        self.pkey_was_down = hot_p;
        let hot_n = desktop::ctrl_alt(b'N' as u16);
        if hot_n && !self.nkey_was_down {
            if let Some(i) = self.plugins.iter().rposition(|r| r.pkg_id == "notes" && r.multiple) {
                self.spawn_widget_copy(i);
            }
        }
        self.nkey_was_down = hot_n;

        let down = desktop::left_button_down();
        if self.poll_plugin_mouse(down) {
            self.mouse_was_down = down;
            return;
        }
        if down && (!self.mouse_was_down || self.dragging) {
            let (x, y) = desktop::cursor();
            let (fx, fy) = (x as f32, y as f32);
            if self.dragging {
                if let Some(h) = self.hits.iter().find(|h| matches!(h.kind, widget::HitKind::Timeline)) {
                    let t = ((fx - h.x) / h.w).clamp(0.0, 0.9999) * 1440.0;
                    self.set_preview(Some(t));
                }
            } else if let Some(h) = self.hits.iter().find(|h| h.contains(fx, fy)) {
                if desktop::desktop_at(x, y) {
                    match h.kind {
                        widget::HitKind::Live => {
                            self.set_lapse(0.0);
                            self.set_preview(None);
                            log("time: live");
                        }
                        widget::HitKind::Lapse => self.set_lapse(self.next_lapse()),
                        widget::HitKind::Collapse => self.set_collapsed(true),
                        widget::HitKind::Expand => self.set_collapsed(false),
                        widget::HitKind::Weather(i) => self.set_sim(i),
                        widget::HitKind::Sound => self.toggle_sound(),
                        widget::HitKind::Update => {
                            if let Err(e) = open_settings(&self.cfg_path, Some("updates"), &[]) {
                                log(&format!("update dot: {e}"));
                            }
                        }
                        widget::HitKind::Timeline => {
                            let t = ((fx - h.x) / h.w).clamp(0.0, 0.9999) * 1440.0;
                            self.dragging = true;
                            self.set_preview(Some(t));
                        }
                    }
                }
            }
        }
        if !down && self.dragging {
            self.dragging = false;
            if let Some(t) = self.preview {
                log(&format!("time: preview {}", hhmm(t)));
            }
        }
        self.mouse_was_down = down;
    }

    /// Parse the Segoe UI fonts if they were released. False if they can't be read.
    fn ensure_fonts(&mut self) -> bool {
        if self.fonts.is_none() {
            // a widget package may still hold them
            self.fonts = self.plugins.iter().find_map(|r| r.plugin.fonts());
        }
        if self.fonts.is_none() {
            match widget::Fonts::load() {
                Ok(f) => self.fonts = Some(Rc::new(f)),
                Err(e) => {
                    log(&format!("widgets disabled: {e}"));
                    return false;
                }
            }
        }
        self.fonts_used = Instant::now();
        true
    }

    fn update_widget(&mut self) {
        self.widget_dirty = false;
        self.hits.clear();
        let (rise, set) = self.sun();
        let (time, live, live_time) = (self.target_time(), self.is_live(), self.live_time());
        if self.gpu.is_none() {
            return;
        }
        if !self.settings.widget.enabled || self.monitors.is_empty() || !self.ensure_fonts() {
            if let Some(gpu) = self.gpu.as_mut() {
                gpu.clear_overlay(gpu::OVERLAY_WEATHER);
            }
            return;
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        let wc = &self.settings.widget;
        self.widget_drawn = Instant::now();
        let idx = wc.monitor.min(self.monitors.len() - 1);
        let m = &self.monitors[idx];
        let s = m.dpi * wc.scale;
        let wcfg = &self.settings.weather;
        let place = if !wcfg.city.is_empty() {
            wcfg.city.clone()
        } else {
            wcfg.lat.zip(wcfg.lon).map_or(String::new(), |(a, b)| format!("{a:.2}, {b:.2}"))
        };
        let data = widget::Data {
            place: &place,
            now: self.weather_now.as_ref(),
            weather_on: wcfg.enabled,
            time,
            live,
            live_time,
            sunrise: rise,
            sunset: set,
            lapse: self.lapse,
            sim: self.sim,
            collapsed: self.collapsed,
            sound: self.settings.sound.enabled,
            hold: (self.settings.images.dawn_minutes, self.settings.images.dusk_minutes),
            update: self.update_dot,
        };
        let (img, hits) = widget::draw(self.fonts.as_ref().unwrap(), &data, s);

        // in the chosen corner of the monitor's work area, so the taskbar never covers it
        let area = desktop::work_area(m.x + m.w as i32 / 2, m.y + m.h as i32 / 2);
        let (x, y) = widget::place(&wc.corner, area, (img.width() as f32, img.height() as f32), wc.margin * m.dpi);
        let (x, y) = (x.round(), y.round());
        // overlay coordinates are relative to the monitor; hit areas are in screen pixels
        gpu.set_overlay(gpu::OVERLAY_WEATHER, idx, &img, x - m.x as f32, y - m.y as f32);
        self.hits = hits
            .into_iter()
            .map(|hit| ScreenHit { x: x.round() + hit.x, y: y.round() + hit.y, w: hit.w, h: hit.h, kind: hit.kind })
            .collect();
    }
}

/// Active mouse drag on a widget package (move, api-5 resize, or pointer capture).
enum PluginDrag {
    Move { idx: usize, grab_x: f32, grab_y: f32 },
    Resize { idx: usize, start_mx: f32, start_my: f32, start_w: f32, start_h: f32, scale: f32 },
    Pointer { idx: usize },
}

/// A widget package instance that is switched on and running.
struct WidgetRun {
    id: String,
    /// package folder name (same as `id`, or `cfg.package` for spawned copies)
    pkg_id: String,
    multiple: bool,
    plugin: plugins::Plugin,
    /// the module file and its change time, to load it again when it is rebuilt
    module: (PathBuf, Option<SystemTime>),
    /// last seen mtime of `widgets-data/<id>.txt` (api 5)
    store_mtime: Option<SystemTime>,
    cfg: config::PluginCfg,
    /// top-left in screen pixels, its last drawing and the scale it was drawn at
    pos: (f32, f32),
    img: Option<image::RgbaImage>,
    s: f32,
    next: Instant,
}

/// Overlays 0 and 1 are the weather panel and the piano; widget packages come after.
const FIRST_PLUGIN_OVERLAY: usize = 2;

impl App {
    /// The fonts, shared with the widgets (loaded once, kept while anything uses them).
    fn shared_fonts(&mut self) -> Option<Rc<widget::Fonts>> {
        if !self.ensure_fonts() {
            return None;
        }
        self.fonts.clone()
    }

    /// The monitor holding screen point (x, y), else the first one.
    fn monitor_at(&self, x: f32, y: f32) -> usize {
        self.monitors
            .iter()
            .position(|m| x >= m.x as f32 && y >= m.y as f32 && x < (m.x + m.w as i32) as f32 && y < (m.y + m.h as i32) as f32)
            .unwrap_or(0)
    }

    /// Start, stop or reload widget packages to match `[widgets.<id>]`.
    fn sync_plugins(&mut self) {
        if self.gpu.is_none() || self.monitors.is_empty() {
            return;
        }
        let dir = self.cfg_path.parent().map(Path::to_path_buf).unwrap_or_default();
        let found = widgetpack::folder(&dir).map(|f| widgetpack::discover(&f)).unwrap_or_default();
        let wanted: Vec<config::PluginCfg> = self.settings.plugins.iter().filter(|p| p.enabled).cloned().collect();
        if !wanted.is_empty() {
            nettime::start(Some(dir.clone())); // internet time for the widgets (once)
        }
        let mut next: Vec<WidgetRun> = Vec::new();
        let mut old = std::mem::take(&mut self.plugins);
        for cfg in wanted {
            let pkg_id = cfg.package.as_deref().unwrap_or(&cfg.id);
            let pkg = match found.iter().find(|p| p.as_ref().is_ok_and(|p| p.id == pkg_id)) {
                Some(Ok(p)) => p.clone(),
                _ => {
                    if !self.plugin_errors.contains(&cfg.id) {
                        self.plugin_errors.push(cfg.id.clone());
                        let why = found.iter().filter_map(|p| p.as_ref().err()).find(|e| e.contains(&format!("widget {pkg_id}:")));
                        log(&format!("widget {}: {}", cfg.id, why.map_or("not found in the widgets folder", |s| s.as_str())));
                    }
                    continue;
                }
            };
            let module = (pkg.module(), mtime(&pkg.module()));
            // already running and not rebuilt: keep it, take the new settings
            if let Some(i) = old.iter().position(|r| r.id == cfg.id && r.module == module) {
                let mut r = old.remove(i);
                if self.plugin_drag.is_none() && (cfg.x != r.cfg.x || cfg.y != r.cfg.y) {
                    r.pos = self.default_pos(&cfg, next.len());
                }
                if self.plugin_drag.is_none() && (cfg.w != r.cfg.w || cfg.h != r.cfg.h) {
                    r.plugin.set_bounds(cfg.w.unwrap_or(0.0), cfg.h.unwrap_or(0.0));
                    r.next = Instant::now();
                }
                if cfg.scale != r.cfg.scale {
                    r.next = Instant::now();
                }
                if cfg.options != r.cfg.options {
                    r.plugin.set_options(cfg.options.clone());
                    r.next = Instant::now();
                }
                r.cfg = cfg;
                next.push(r);
                continue;
            }
            if self.plugin_errors.contains(&cfg.id) && old.iter().all(|r| r.id != cfg.id) && self.plugin_failed.contains(&module) {
                continue; // this exact file failed before: don't try (and log) every reload
            }
            let bounds = (cfg.w.unwrap_or(0.0), cfg.h.unwrap_or(0.0));
            let store_path = widget_editor::store_path(&self.cfg_path, &cfg.id);
            let store_mtime = mtime(&store_path);
            match plugins::Plugin::load_instance(&pkg, self.fonts.clone(), cfg.options.clone(), bounds, Some(store_path)) {
                Ok(plugin) => {
                    log(&format!("widget {}: {} {} started", cfg.id, pkg.manifest.name, pkg.manifest.version));
                    self.plugin_errors.retain(|e| *e != cfg.id);
                    let pos = self.default_pos(&cfg, next.len());
                    next.push(WidgetRun {
                        id: cfg.id.clone(),
                        pkg_id: pkg.id.clone(),
                        multiple: pkg.manifest.multiple,
                        plugin,
                        module,
                        store_mtime,
                        cfg,
                        pos,
                        img: None,
                        s: 0.0,
                        next: Instant::now(),
                    });
                }
                Err(e) => {
                    log(&format!("widget {}: {e}", cfg.id));
                    self.plugin_errors.push(cfg.id.clone());
                    self.plugin_failed.push(module);
                }
            }
        }
        self.plugins = next;
        self.plugin_drag = None;
        // overlays follow the list order: redraw all of them in their new slots
        if let Some(gpu) = self.gpu.as_mut() {
            for slot in FIRST_PLUGIN_OVERLAY..FIRST_PLUGIN_OVERLAY + self.plugins.len() + old.len() + 1 {
                gpu.clear_overlay(slot);
            }
        }
        for r in &mut self.plugins {
            r.next = Instant::now();
        }
    }

    /// Where a widget sits: its saved place, else stacked in the main screen's top left.
    fn default_pos(&self, cfg: &config::PluginCfg, nth: usize) -> (f32, f32) {
        if let (Some(x), Some(y)) = (cfg.x, cfg.y) {
            return (x, y);
        }
        let m = &self.monitors[0];
        let (l, t, _, _) = desktop::work_area(m.x + m.w as i32 / 2, m.y + m.h as i32 / 2);
        (l as f32 + 32.0 * m.dpi, t as f32 + (32.0 + 160.0 * nth as f32) * m.dpi)
    }

    /// Draw the widgets that asked for it.
    fn tick_plugins(&mut self, now: Instant) {
        for i in 0..self.plugins.len() {
            if self.plugins.get(i).is_some_and(|r| now >= r.next) {
                self.draw_plugin(i);
            }
        }
    }

    fn draw_plugin(&mut self, i: usize) {
        let Some(fonts) = self.shared_fonts() else { return };
        let (x, y) = self.plugins[i].pos;
        let m = &self.monitors[self.monitor_at(x, y)];
        let s = m.dpi * self.plugins[i].cfg.scale;
        let r = &mut self.plugins[i];
        let result = r.plugin.draw(&fonts, s);
        for line in r.plugin.logs() {
            log(&format!("widget {}: {line}", r.id));
        }
        match result {
            Ok((img, ms)) => {
                r.img = Some(img);
                r.s = s;
                // a widget can't ask for more than 60 redraws a second
                r.next = if ms > 0 { Instant::now() + Duration::from_millis(ms.max(16) as u64) } else { Instant::now() + Duration::from_secs(86400) };
                self.place_plugin(i);
            }
            Err(e) => self.stop_plugin(i, &e),
        }
    }

    /// A widget that broke (trapped, ran too long, too much memory): switch it off.
    fn stop_plugin(&mut self, i: usize, why: &str) {
        let r = self.plugins.remove(i);
        log(&format!("widget {}: stopped: {why}", r.id));
        self.plugin_errors.push(r.id.clone());
        self.plugin_failed.push(r.module.clone());
        self.plugin_drag = None;
        if let Some(gpu) = self.gpu.as_mut() {
            for slot in FIRST_PLUGIN_OVERLAY + i..FIRST_PLUGIN_OVERLAY + self.plugins.len() + 1 {
                gpu.clear_overlay(slot);
            }
        }
        for r in &mut self.plugins[i..] {
            r.next = Instant::now();
        }
    }

    /// Put widget `i`'s last drawing on its screen at its place.
    fn place_plugin(&mut self, i: usize) {
        let (x, y) = self.plugins[i].pos;
        let idx = self.monitor_at(x, y);
        let m = &self.monitors[idx];
        let (mx, my) = (m.x as f32, m.y as f32);
        let Some(gpu) = self.gpu.as_mut() else { return };
        if let Some(img) = &self.plugins[i].img {
            gpu.set_overlay(FIRST_PLUGIN_OVERLAY + i, idx, img, x - mx, y - my);
        }
    }

    /// The widget under screen point (x, y), topmost first, and the point in its design pixels.
    fn plugin_at(&self, x: f32, y: f32) -> Option<(usize, f32, f32)> {
        self.plugins.iter().enumerate().rev().find_map(|(i, r)| {
            let img = r.img.as_ref()?;
            let (lx, ly) = (x - r.pos.0, y - r.pos.1);
            (lx >= 0.0 && ly >= 0.0 && lx < img.width() as f32 && ly < img.height() as f32).then(|| (i, lx / r.s, ly / r.s))
        })
    }

    /// Mouse on widget packages: drag, resize (api 5), or pass clicks to them.
    /// True when the widgets took the mouse, so nothing below reacts.
    fn poll_plugin_mouse(&mut self, down: bool) -> bool {
        let (cx, cy) = desktop::cursor();
        let (fx, fy) = (cx as f32, cy as f32);
        if let Some(drag) = &self.plugin_drag {
            match *drag {
                PluginDrag::Move { idx: i, grab_x: gx, grab_y: gy } => {
                    if down && i < self.plugins.len() {
                        let pos = (fx - gx, fy - gy);
                        if self.plugins[i].pos != pos {
                            self.plugins[i].pos = pos;
                            // over to another screen: drawn again at that screen's scale
                            let s = self.monitors[self.monitor_at(pos.0, pos.1)].dpi * self.plugins[i].cfg.scale;
                            if (s - self.plugins[i].s).abs() > 0.01 {
                                self.draw_plugin(i);
                            } else {
                                self.place_plugin(i);
                            }
                        }
                    } else {
                        self.plugin_drag = None;
                        if i < self.plugins.len() {
                            self.save_plugin_pos(i);
                        }
                    }
                    return true;
                }
                PluginDrag::Resize { idx: i, start_mx, start_my, start_w, start_h, scale } => {
                    if down && i < self.plugins.len() {
                        let nw = (start_w + (fx - start_mx) / scale).clamp(80.0, 2000.0).round();
                        let nh = (start_h + (fy - start_my) / scale).clamp(60.0, 2000.0).round();
                        let (cw, ch) = self.plugins[i].plugin.size();
                        if (cw - nw).abs() >= 1.0 || (ch - nh).abs() >= 1.0 {
                            match self.plugins[i].plugin.resize(nw, nh) {
                                Ok(()) => self.draw_plugin(i),
                                Err(e) => self.stop_plugin(i, &e),
                            }
                        }
                    } else {
                        self.plugin_drag = None;
                        if i < self.plugins.len() {
                            self.save_plugin_size(i);
                        }
                    }
                    return true;
                }
                PluginDrag::Pointer { idx: i } => {
                    if i >= self.plugins.len() {
                        self.plugin_drag = None;
                        return true;
                    }
                    let s = self.plugins[i].s.max(0.1);
                    let (lx, ly) = ((fx - self.plugins[i].pos.0) / s, (fy - self.plugins[i].pos.1) / s);
                    if down {
                        match self.plugins[i].plugin.pointer(1, lx, ly) {
                            Ok(()) => self.draw_plugin(i),
                            Err(e) => self.stop_plugin(i, &e),
                        }
                    } else {
                        self.plugin_drag = None;
                        match self.plugins[i].plugin.pointer(2, lx, ly) {
                            Ok(()) => self.draw_plugin(i),
                            Err(e) => self.stop_plugin(i, &e),
                        }
                    }
                    return true;
                }
            }
        }
        if !down || self.mouse_was_down || self.dragging {
            return false;
        }
        let Some((i, lx, ly)) = self.plugin_at(fx, fy) else { return false };
        if !desktop::desktop_at(cx, cy) {
            return false; // a window is in front of it
        }
        let r = &mut self.plugins[i];
        match r.plugin.hit(lx, ly) {
            Ok(plugins::Hit::Drag) => {
                self.plugin_drag = Some(PluginDrag::Move { idx: i, grab_x: fx - r.pos.0, grab_y: fy - r.pos.1 });
                true
            }
            Ok(plugins::Hit::Resize) => {
                let (w, h) = r.plugin.size();
                let s = r.s.max(0.1);
                self.plugin_drag = Some(PluginDrag::Resize { idx: i, start_mx: fx, start_my: fy, start_w: w, start_h: h, scale: s });
                true
            }
            Ok(plugins::Hit::Pointer) => {
                self.plugin_drag = Some(PluginDrag::Pointer { idx: i });
                match r.plugin.pointer(0, lx, ly) {
                    Ok(()) => self.draw_plugin(i),
                    Err(e) => self.stop_plugin(i, &e),
                }
                true
            }
            Ok(plugins::Hit::Click) => {
                match r.plugin.click(lx, ly) {
                    Ok(()) => {
                        let actions = r.plugin.take_actions();
                        if let Some(p) = r.plugin.store_path() {
                            r.store_mtime = mtime(p);
                        }
                        self.draw_plugin(i);
                        for act in actions {
                            match act {
                                plugins::Action::EditStore => self.open_widget_editor(i),
                                plugins::Action::SpawnCopy => self.spawn_widget_copy(i),
                                plugins::Action::CloseSelf => self.close_widget_instance(i),
                            }
                        }
                    }
                    Err(e) => self.stop_plugin(i, &e),
                }
                true
            }
            Ok(plugins::Hit::None) => false,
            Err(e) => {
                self.stop_plugin(i, &e);
                true
            }
        }
    }

    /// Write a dragged widget's place to `[widgets.<id>]` (keeping the file's comments).
    fn save_plugin_pos(&mut self, i: usize) {
        let (x, y) = (self.plugins[i].pos.0.round() as i64, self.plugins[i].pos.1.round() as i64);
        let id = self.plugins[i].id.clone();
        let res = std::fs::read_to_string(&self.cfg_path)
            .map_err(|e| e.to_string())
            .and_then(|t| t.parse::<toml_edit::DocumentMut>().map_err(|e| e.to_string()))
            .and_then(|mut d| {
                doc::set(&mut d, &["widgets", &id, "x"], x);
                doc::set(&mut d, &["widgets", &id, "y"], y);
                std::fs::write(&self.cfg_path, d.to_string()).map_err(|e| e.to_string())
            });
        match res {
            Ok(()) => {
                // our own change: no need to reload everything for it
                self.cfg_mtime = mtime(&self.cfg_path);
                let r = &mut self.plugins[i];
                (r.cfg.x, r.cfg.y) = (Some(x as f32), Some(y as f32));
                if let Some(p) = self.settings.plugins.iter_mut().find(|p| p.id == id) {
                    (p.x, p.y) = (Some(x as f32), Some(y as f32));
                }
            }
            Err(e) => log(&format!("widget {id}: can't save its place: {e}")),
        }
    }

    /// Write a resized widget's design size to `[widgets.<id>]` (api 5).
    fn save_plugin_size(&mut self, i: usize) {
        let (w, h) = self.plugins[i].plugin.size();
        let (wi, hi) = (w.round() as i64, h.round() as i64);
        let id = self.plugins[i].id.clone();
        let res = std::fs::read_to_string(&self.cfg_path)
            .map_err(|e| e.to_string())
            .and_then(|t| t.parse::<toml_edit::DocumentMut>().map_err(|e| e.to_string()))
            .and_then(|mut d| {
                doc::set(&mut d, &["widgets", &id, "w"], wi);
                doc::set(&mut d, &["widgets", &id, "h"], hi);
                std::fs::write(&self.cfg_path, d.to_string()).map_err(|e| e.to_string())
            });
        match res {
            Ok(()) => {
                self.cfg_mtime = mtime(&self.cfg_path);
                let r = &mut self.plugins[i];
                (r.cfg.w, r.cfg.h) = (Some(wi as f32), Some(hi as f32));
                if let Some(p) = self.settings.plugins.iter_mut().find(|p| p.id == id) {
                    (p.w, p.h) = (Some(wi as f32), Some(hi as f32));
                }
            }
            Err(e) => log(&format!("widget {id}: can't save its size: {e}")),
        }
    }

    fn open_widget_editor(&self, i: usize) {
        let Some(r) = self.plugins.get(i) else { return };
        self.open_widget_editor_id(&r.id, r.pos);
    }

    fn open_widget_editor_id(&self, id: &str, pos: (f32, f32)) {
        let Ok(exe) = std::env::current_exe() else { return };
        if let Err(e) = std::process::Command::new(exe)
            .arg("--edit-widget")
            .arg(id)
            .arg(&self.cfg_path)
            .arg(format!("{:.0}", pos.0))
            .arg(format!("{:.0}", pos.1))
            .spawn()
        {
            log(&format!("widget {id}: editor: {e}"));
        }
    }

    /// Spawn a new copy of a `multiple = true` widget package (`[widgets.<pkg>-<n>]`).
    fn spawn_widget_copy(&mut self, i: usize) {
        let Some(r) = self.plugins.get(i) else { return };
        if !r.multiple {
            return;
        }
        let pkg_id = r.pkg_id.clone();
        let scale = r.cfg.scale;
        let (nx, ny) = ((r.pos.0 + 28.0).round(), (r.pos.1 + 28.0).round());
        let res = std::fs::read_to_string(&self.cfg_path)
            .map_err(|e| e.to_string())
            .and_then(|t| t.parse::<toml_edit::DocumentMut>().map_err(|e| e.to_string()))
            .and_then(|mut d| {
                let existing = d.get("widgets").and_then(|w| w.as_table());
                let new_id = (2u32..)
                    .map(|n| format!("{pkg_id}-{n}"))
                    .find(|cand| existing.is_none_or(|t| !t.contains_key(cand)))
                    .unwrap();
                doc::set(&mut d, &["widgets", &new_id, "package"], pkg_id.as_str());
                doc::set(&mut d, &["widgets", &new_id, "enabled"], true);
                doc::set(&mut d, &["widgets", &new_id, "scale"], doc::round3(scale as f64));
                doc::set(&mut d, &["widgets", &new_id, "x"], nx as i64);
                doc::set(&mut d, &["widgets", &new_id, "y"], ny as i64);
                std::fs::write(&self.cfg_path, d.to_string()).map_err(|e| e.to_string())?;
                Ok(new_id)
            });
        match res {
            Ok(new_id) => {
                self.cfg_mtime = mtime(&self.cfg_path);
                self.reload_config();
                self.open_widget_editor_id(&new_id, (nx, ny));
            }
            Err(e) => log(&format!("widget {pkg_id}: can't create new copy: {e}")),
        }
    }

    /// Close/remove a `multiple = true` widget instance (removes copies; disables the last primary).
    fn close_widget_instance(&mut self, i: usize) {
        let Some(r) = self.plugins.get(i) else { return };
        if !r.multiple {
            return;
        }
        let id = r.id.clone();
        let pkg_id = r.pkg_id.clone();
        let is_copy = r.cfg.package.is_some();
        let others = self.plugins.iter().filter(|o| o.pkg_id == pkg_id && o.id != id).count();
        let remove = is_copy || others > 0;
        let res = std::fs::read_to_string(&self.cfg_path)
            .map_err(|e| e.to_string())
            .and_then(|t| t.parse::<toml_edit::DocumentMut>().map_err(|e| e.to_string()))
            .and_then(|mut d| {
                if remove {
                    if let Some(t) = d.get_mut("widgets").and_then(|w| w.as_table_mut()) {
                        t.remove(&id);
                    }
                } else {
                    doc::set(&mut d, &["widgets", &id, "enabled"], false);
                }
                std::fs::write(&self.cfg_path, d.to_string()).map_err(|e| e.to_string())
            });
        if remove {
            let _ = std::fs::remove_file(widget_editor::store_path(&self.cfg_path, &id));
        }
        match res {
            Ok(()) => {
                self.cfg_mtime = mtime(&self.cfg_path);
                self.reload_config();
            }
            Err(e) => log(&format!("widget {id}: can't close: {e}")),
        }
    }

    /// Check api-5 widget data files and open file pickers for external changes.
    fn poll_plugin_stores(&mut self) {
        for i in 0..self.plugins.len() {
            let changed = self.plugins[i]
                .plugin
                .store_path()
                .map(|p| mtime(p))
                .is_some_and(|m| m != self.plugins[i].store_mtime);
            if changed {
                let p_mtime = self.plugins[i].plugin.store_path().and_then(mtime);
                self.plugins[i].store_mtime = p_mtime;
                self.plugins[i].plugin.reload_store();
                self.plugins[i].next = Instant::now();
            }
            if self.plugins[i].plugin.poll_picker() {
                self.plugins[i].next = Instant::now();
            }
        }
    }

    fn fast_input_needed(&self) -> bool {
        self.plugin_drag.is_some() || self.plugins.iter().any(|r| r.plugin.has_audio())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let mut err = String::new();
        for attempt in 1..=3 {
            self.monitors.clear();
            let mut windows = Vec::new();
            for mon in el.available_monitors() {
                let PhysicalPosition { x, y } = mon.position();
                let PhysicalSize { width, height } = mon.size();
                let attrs = Window::default_attributes()
                    .with_title(desktop::TITLE)
                    .with_decorations(false)
                    .with_visible(false)
                    .with_skip_taskbar(true)
                    .with_position(PhysicalPosition::new(x, y))
                    .with_inner_size(PhysicalSize::new(width, height));
                let window = match el.create_window(attrs) {
                    Ok(w) => Arc::new(w),
                    Err(e) => { log(&format!("create window: {e}")); continue; }
                };
                let mut hwnd = 0isize;
                if let Ok(RawWindowHandle::Win32(h)) = window.window_handle().map(|h| h.as_raw()) {
                    hwnd = h.hwnd.get();
                    if let Err(e) = desktop::attach(hwnd as _, x, y, width as i32, height as i32) {
                        log(&format!("attach to desktop failed: {e}"));
                    }
                }
                self.monitors.push(Monitor { x, y, w: width, h: height, dpi: mon.scale_factor() as f32, hwnd });
                windows.push(window);
            }
            if windows.is_empty() {
                err = "no monitors found".into();
            } else {
                // the last try falls back to the processor: a slow wallpaper beats none
                let cpu = self.settings.renderer == "cpu" || attempt == 3;
                let instance = dx12_instance();
                let targets: Result<Vec<_>, String> = windows
                    .iter()
                    .map(|w| {
                        let size = w.inner_size();
                        let surface = instance.create_surface(w.clone()).map_err(|e| e.to_string())?;
                        Ok((w.clone(), surface, (size.width, size.height)))
                    })
                    .collect();
                match targets.and_then(|t| pollster::block_on(gpu::Gpu::from_surfaces(instance, t, cpu))) {
                    Ok(g) => {
                        self.gpu = Some(g);
                        break;
                    }
                    Err(e) => err = e,
                }
            }
            self.monitors.clear();
            drop(windows);
            if attempt < 3 {
                log(&format!("startup attempt {attempt}/3 failed ({err}); retrying"));
                std::thread::sleep(Duration::from_millis(1500));
            }
        }
        if self.gpu.is_none() {
            log(&format!("GPU init failed: {err}"));
            self.startup_lock = None;
            el.exit();
            return;
        }
        let g = self.gpu.as_ref().unwrap();
        let on = if g.on_cpu() { "the processor" } else { "the graphics chip" };
        log(&format!("started on {} monitor(s), drawing on {on} ({})", self.monitors.len(), g.adapter_name()));
        self.gpu.as_mut().unwrap().set_scale(self.settings.render_scale);
        self.loaded_images = None;
        self.sync_images();
        self.sync_plugins();
        self.shown_time = self.target_time(); // start in the right state, no time-lapse at launch
        if self.settings.images.timelapse > 0.0 {
            self.cfg_lapse = self.settings.images.timelapse;
            self.set_lapse(self.cfg_lapse);
        }
        self.widget_dirty = true;
        self.startup_lock = None;
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.closing = true;
                el.exit();
            }
            // Explorer restarted (or crashed) and took our windows with it: start over cleanly.
            WindowEvent::Destroyed if !self.closing => {
                self.restart_self(el, "desktop was reset (Explorer restarted?)");
            }
            WindowEvent::Resized(s) => {
                if let Some(g) = self.gpu.as_mut() {
                    g.resize(|w| w.id() == id, s.width, s.height);
                }
                self.widget_dirty = true;
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_check {
            self.next_check = now + Duration::from_secs(1);
            let m = mtime(&self.cfg_path);
            if m != self.cfg_mtime {
                self.cfg_mtime = m;
                self.reload_config();
                if self.settings.renderer != self.cfg_renderer {
                    self.restart_self(el, &format!("renderer changed to {}", self.settings.renderer));
                    return;
                }
            }
            self.poll_weather();
            if self.monitors.iter().any(|m| m.hwnd != 0 && !desktop::is_window(m.hwnd as _)) {
                self.restart_self(el, "wallpaper window was destroyed");
                return;
            }
            let mut cur_geom: Vec<(i32, i32, u32, u32)> = el
                .available_monitors()
                .map(|m| {
                    let PhysicalPosition { x, y } = m.position();
                    let PhysicalSize { width, height } = m.size();
                    (x, y, width, height)
                })
                .collect();
            let mut cur_have: Vec<(i32, i32, u32, u32)> = self.monitors.iter().map(|m| (m.x, m.y, m.w, m.h)).collect();
            cur_geom.sort_unstable();
            cur_have.sort_unstable();
            if !cur_geom.is_empty() && cur_geom != cur_have {
                self.restart_self(el, "monitors changed");
                return;
            }
            // Explorer may rebuild the desktop layer after sign-in or a restart: attach again
            let mut attach_issue = false;
            for m in &self.monitors {
                if m.hwnd != 0 && desktop::desktop_ready() && !desktop::still_attached(m.hwnd as _) {
                    attach_issue = true;
                    match desktop::attach(m.hwnd as _, m.x, m.y, m.w as i32, m.h as i32) {
                        Ok(()) => log("desktop layer changed: re-attached the wallpaper"),
                        Err(e) => log(&format!("re-attach failed: {e}")),
                    }
                }
            }
            if attach_issue {
                self.reattach_failures += 1;
                if self.reattach_failures >= 5 {
                    self.restart_self(el, "desktop re-attach stuck");
                    return;
                }
            } else {
                self.reattach_failures = 0;
            }
            // a simulated clear sky flips between day and night presets as the time passes
            if self.sim != 0 && self.is_day_shown() != self.sim_day {
                self.reload_config();
            }
            self.paused = self.settings.pause_on_fullscreen && desktop::fullscreen_app_active();
            // maximized windows hiding the whole desktop: don't draw what nobody sees
            self.covered = if self.settings.performance.pause_when_covered {
                let points: Vec<_> = self.monitors.iter().map(|m| (m.x + m.w as i32 / 2, m.y + m.h as i32 / 2)).collect();
                desktop::covered(&points)
            } else {
                Vec::new()
            };
            if !self.covered.is_empty() && self.covered.iter().all(|c| *c) {
                self.paused = true;
            }
            self.sync_sound();
            // a newer version to offer: the dot on the weather widget (state file, once a minute)
            if now >= self.update_next {
                self.update_next = now + Duration::from_secs(60);
                let dot = update::dot_wanted(&self.cfg_path);
                if dot != self.update_dot {
                    self.update_dot = dot;
                    self.widget_dirty = true;
                }
            }
            // live clock on the widget: refresh every 5 minutes (every second while fast-forwarding)
            let slot = (self.live_time() / 5.0) as i32;
            if slot != self.widget_slot || self.lapse > 0.0 {
                self.widget_slot = slot;
                self.widget_dirty = true;
            }
            // parsed fonts hold every glyph (~80 MB); keep them only while widgets are busy
            if self.fonts.is_some() && !self.dragging && !self.fast_input_needed() && self.fonts_used.elapsed() > Duration::from_secs(10) {
                self.fonts = None;
            }
        }
        // pick up live edits from `--edit-widget` and file pickers quickly (~300 ms)
        if !self.plugins.is_empty() && self.plugin_drag.is_none() && now >= self.plugin_store_check {
            self.plugin_store_check = now + Duration::from_millis(300);
            self.poll_plugin_stores();
        }
        // interactive audio widgets (e.g. piano): sound must follow the click right away
        let fast = self.fast_input_needed();
        if fast && now >= self.next_input {
            self.next_input = now + FAST_POLL;
            self.poll_input();
        }
        let wake = if fast { self.next_check.min(self.next_input) } else { self.next_check };
        if self.paused {
            self.last = now;
            el.set_control_flow(ControlFlow::WaitUntil(wake));
            return;
        }
        if now >= self.next_frame {
            let dt = (now - self.last).as_secs_f32().min(0.1);
            self.last = now;
            self.time += dt * self.settings.effects.speed;
            self.poll_input();
            if self.lapse > 0.0 {
                self.lapse_clock = (self.lapse_clock + dt * self.lapse / 60.0).rem_euclid(1440.0);
            }
            // jumps in time play as a quick time-lapse instead of a cut
            let d = clock_diff(self.shown_time, self.target_time());
            self.shown_time = if d.abs() < 0.5 { self.target_time() } else { (self.shown_time + d * (dt * 3.0).min(1.0)).rem_euclid(1440.0) };
            if self.widget_dirty {
                self.update_widget();
            }
            self.tick_plugins(now);
            let (rise, set) = self.sun();
            let (w, g) = grade::light(self.shown_time, rise, set, (self.settings.images.dawn_minutes, self.settings.images.dusk_minutes), &self.settings.light, self.eff_weather.as_ref(), self.own_light);
            let mut render_ok = true;
            if let Some(gpu) = self.gpu.as_mut() {
                for (slot, v) in &self.videos {
                    while let Some(n) = v.note() {
                        log(&format!("video (slot {slot}): {n}"));
                    }
                    if let Some(f) = v.latest() {
                        gpu.update_picture(*slot, &f.img, f.glow.as_ref());
                    }
                }
                let (flash, strike) = rwall_core::flash::lightning(self.time);
                if self.settings.effects.lightning > 0.0 && strike.is_some() && strike != self.last_strike {
                    self.last_strike = strike;
                    if let Some(a) = &self.ambience {
                        // a random distance; the recordings themselves start ~2 s before the loud part
                        let r = ((strike.unwrap_or(0).wrapping_mul(2654435761) >> 8) & 1023) as f32 / 1023.0;
                        let power = self.settings.sound.thunder * (0.5 + 0.5 * self.settings.effects.lightning.min(1.0));
                        a.send(ambience::Msg::Thunder { delay: 1.5 * r, power });
                    }
                }
                // leaves: the trees' lean and the clumps' poses, every frame
                if let Some(s) = self.sway.as_mut() {
                    let fx = &self.settings.effects;
                    if let Some(m) = s.step(self.time, dt * fx.speed, fx.wind, fx.trees * 2.0) {
                        gpu.set_sway(Some(m));
                    }
                }
                let u = gpu::Uniforms::new(&self.settings.effects, gpu.img_size, self.time, w, &g)
                    .flash(flash)
                    .fast_sampling(self.settings.performance.fast_sampling)
                    .horizon(self.settings.images.horizon.map_or(self.sky_horizon, |h| [h; 4]));
                render_ok = gpu.render(u, &self.covered);
            }
            if render_ok {
                self.render_failures = 0;
            } else {
                self.render_failures += 1;
                if self.render_failures >= 60 {
                    self.restart_self(el, "GPU surface lost");
                    return;
                }
            }
            let fps = self.frame_rate();
            if fps != self.logged_fps {
                self.logged_fps = fps;
                log(&format!("frame rate: {fps} fps"));
            }
            let period = Duration::from_secs_f64(1.0 / fps as f64);
            self.next_frame = (self.next_frame + period).max(now);
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_frame.min(wake)));
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.gpu = None;
        self.startup_lock = None;
        if !self.restarting && !desktop::is_running() {
            desktop::restore_wallpaper();
        }
    }
}

impl App {
    /// Spawn a fresh instance and exit, capped at 3 rapid retries to prevent a crash loop.
    fn restart_self(&mut self, el: &ActiveEventLoop, reason: &str) {
        if self.closing {
            return;
        }
        self.closing = true;
        let prev = if self.started.elapsed() > Duration::from_secs(30) {
            0
        } else {
            std::env::var("RWALL_AUTO_RESTARTS").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0)
        };
        if prev >= 3 {
            log(&format!("{reason}: too many rapid restarts ({prev}), stopping"));
            self.startup_lock = None;
            el.exit();
            return;
        }
        let next = prev + 1;
        log(&format!("{reason}: restarting (attempt {next})"));
        self.restarting = true;
        self.startup_lock = None;
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe)
                .args(std::env::args().skip(1))
                .env("RWALL_AUTO_RESTARTS", next.to_string())
                .spawn();
        }
        el.exit();
    }
}

/// `--settings pictures` opens on that page.
fn settings_page(args: &[String]) -> Option<&String> {
    args.iter().skip_while(|a| *a != "--settings").nth(1).filter(|a| is_page(a))
}

/// An `rwall://` link (how Windows passes a URL protocol click). Never a page or a settings file.
fn is_link(a: &str) -> bool {
    a.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("rwall://"))
}

/// What to do with a link on the command line: `Some(Ok("theme:<id>"))` hands it to Settings,
/// `Some(Err(..))` is an invalid link (log it and exit), `None` means no link was given.
/// The link never carries a URL: Settings looks the id up in the catalog and always asks first.
fn link_request(args: &[String]) -> Option<Result<String, String>> {
    let a = args.iter().find(|a| is_link(a))?;
    Some(match rwall_packs::parse_link(a) {
        Some(l) => Ok(format!("{}:{}", l.kind.word(), l.id)),
        None => Err(format!("ignored a link that is not valid: {}", a.chars().take(60).collect::<String>())),
    })
}

/// A page name, not a flag and not a settings file (`--settings my.toml` still works).
fn is_page(a: &str) -> bool {
    !is_link(a) && !a.starts_with("--") && !a.to_ascii_lowercase().ends_with(".toml") && !a.contains(['\\', '/'])
}

/// The settings file: any argument that isn't a flag or the page after --settings.
fn cfg_arg(args: &[String]) -> Option<&String> {
    let page_arg = args
        .iter()
        .position(|a| a == "--settings")
        .map(|i| i + 1)
        .filter(|i| args.get(*i).is_some_and(|a| is_page(a)));
    args.iter().enumerate().find(|(i, a)| !a.starts_with("--") && !is_link(a) && Some(*i) != page_arg).map(|(_, a)| a)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // rwall://add/theme/<id>: open Settings on Get more and stop. The wallpaper is not started.
    // Handled first and on its own: Windows passes only the link, so any other argument next to
    // it (a flag, a settings file) is ignored and can't act.
    if let Some(req) = link_request(&args) {
        let cfg_path = std::env::current_exe().map(|p| p.with_file_name("wallpaper.toml")).unwrap_or("wallpaper.toml".into());
        match req {
            Ok(_) if args.len() != 1 => log("ignored a link that came with other arguments"),
            Ok(what) => {
                if !cfg_path.exists() {
                    let _ = std::fs::write(&cfg_path, config::TEMPLATE);
                }
                if let Err(e) = open_settings(&cfg_path, Some("getmore"), &["--add", &what]) {
                    log(&format!("link: {e}"));
                }
            }
            Err(e) => log(&e),
        }
        return;
    }
    if args.iter().any(|a| a == "--quit") {
        desktop::quit_running();
        return;
    }
    // --record out.mp4 [...]: render the scene to a video (record.rs); --config picks the file
    if args.iter().any(|a| a == "--record" || a == "--clumps" || a == "--check-mask") {
        let cfg = args.iter().position(|a| a == "--config").and_then(|i| args.get(i + 1)).map(PathBuf::from).unwrap_or_else(|| {
            std::env::current_exe().map(|p| p.with_file_name("wallpaper.toml")).unwrap_or("wallpaper.toml".into())
        });
        match record::run(&cfg, &args) {
            Ok(p) => log(&format!("recorded {}", p.display())),
            Err(e) => { log(&format!("record: {e}")); std::process::exit(1); }
        }
        return;
    }
    let cfg_path = cfg_arg(&args).map(PathBuf::from).unwrap_or_else(|| {
        std::env::current_exe().map(|p| p.with_file_name("wallpaper.toml")).unwrap_or("wallpaper.toml".into())
    });
    if !cfg_path.exists() {
        let _ = std::fs::write(&cfg_path, config::TEMPLATE);
    }
    if let Some(pos) = args.iter().position(|a| a == "--edit-widget") {
        let Some(instance_id) = args.get(pos + 1).cloned() else { return };
        let cfg = args
            .get(pos + 2)
            .filter(|a| !a.starts_with("--"))
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_exe().map(|p| p.with_file_name("wallpaper.toml")).unwrap_or("wallpaper.toml".into()));
        let win_pos = args.get(pos + 3).and_then(|s| s.parse::<f32>().ok()).zip(args.get(pos + 4).and_then(|s| s.parse::<f32>().ok()));
        if let Err(e) = widget_editor::run(cfg, instance_id, win_pos) {
            log(&format!("widget editor: {e}"));
        }
        return;
    }
    if args.iter().any(|a| a == "--settings") {
        let page = settings_page(&args);
        // the Tauri + Svelte settings app when it's installed next to us; `--egui` (or a
        // missing app) opens the built-in window instead
        // (the installer runs `rwall.exe --settings whatsnew` after an update)
        if settings_app().is_some() && !args.iter().any(|a| a == "--egui") {
            match open_settings(&cfg_path, page.map(String::as_str), &[]) {
                Ok(()) => return,
                Err(e) => log(&format!("{e}; opening the built-in window")),
            }
        }
        if let Err(e) = settings::run(cfg_path, page.map(String::as_str)) {
            log(&format!("settings: {e}"));
        }
        return;
    }
    // Only one instance: serialize overlapping launches and wait for any old instance to exit.
    let startup_lock = desktop::acquire_startup_lock(10_000);
    if desktop::is_running() {
        desktop::quit_running();
        let quit_wait = Instant::now();
        let mut last_post = quit_wait;
        while desktop::is_running() && quit_wait.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(100));
            if last_post.elapsed() >= Duration::from_millis(500) {
                desktop::quit_running();
                last_post = Instant::now();
            }
        }
        // let the previous instance finish DX12 teardown and restore_wallpaper()
        std::thread::sleep(Duration::from_millis(300));
    }
    // Started with Windows, we can be early: wait until Explorer's desktop exists, or the
    // wallpaper would attach to nothing and stay invisible.
    let wait = Instant::now();
    while !desktop::desktop_ready() && wait.elapsed() < Duration::from_secs(120) {
        std::thread::sleep(Duration::from_millis(500));
    }
    if wait.elapsed() > Duration::from_secs(1) {
        log(&format!("waited {:.0} s for the desktop to start", wait.elapsed().as_secs_f32()));
        std::thread::sleep(Duration::from_secs(2)); // let Explorer settle
    }
    upgrade_config(&cfg_path);
    let settings = match config::load(&cfg_path, None) {
        Ok(s) => s,
        Err(e) => { log(&format!("config error, using defaults: {e}")); config::load_defaults() }
    };

    let now = Instant::now();
    let mut app = App {
        cfg_mtime: mtime(&cfg_path),
        cfg_path,
        cfg_mode: settings.images.mode.clone(),
        cfg_lapse: 0.0,
        cfg_renderer: settings.renderer.clone(),
        lapse: 0.0,
        lapse_clock: 0.0,
        widget_drawn: now,
        lapse_key_was_down: false,
        sim: 0,
        cfg_sim: "live".into(),
        sim_day: true,
        eff_weather: None,
        collapsed: false,
        cfg_collapsed: false,
        wkey_was_down: false,
        settings,
        loaded_images: None,
        loaded_mask: None,
        loaded_rows: 0.0,
        sway: None,
        videos: Vec::new(),
        own_light: [0.0; 4],
        sky_horizon: [0.0; 4],
        gpu: None,
        monitors: Vec::new(),
        time: 0.0,
        last: now,
        next_frame: now,
        next_check: now + Duration::from_secs(1),
        paused: false,
        weather_rx: None,
        weather_cfg: None,
        weather_now: None,
        ambience: None,
        last_strike: None,
        preview: None,
        shown_time: 0.0,
        fonts: None,
        fonts_used: now,
        plugins: Vec::new(),
        plugin_drag: None,
        plugin_store_check: now,
        nkey_was_down: false,
        plugin_errors: Vec::new(),
        plugin_failed: Vec::new(),
        widget_dirty: true,
        widget_slot: -1,
        hits: Vec::new(),
        mouse_was_down: false,
        dragging: false,
        hotkey_was_down: false,
        pkey_was_down: false,
        next_input: now,
        started: now,
        closing: false,
        restarting: false,
        update_dot: false,
        update_next: now,
        startup_lock,
        render_failures: 0,
        reattach_failures: 0,
        covered: Vec::new(),
        logged_fps: 0,
    };
    app.sync_weather();
    // looks for a newer RWall ~4 minutes from now, then once a day ([updates] check)
    update::start(app.cfg_path.clone());
    let el = EventLoop::new().expect("event loop");
    if let Err(e) = el.run_app(&mut app) {
        log(&format!("event loop: {e}"));
    }
}

#[cfg(test)]
mod launch_tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    /// The installer runs `rwall.exe --settings whatsnew` after an update (/WHATSNEW=1).
    #[test]
    fn settings_opens_on_the_page_after_the_flag() {
        let a = args(&["--settings", "whatsnew"]);
        assert_eq!(settings_page(&a).map(String::as_str), Some("whatsnew"));
        assert_eq!(cfg_arg(&a), None, "the page is not the settings file");
        let a = args(&[r"C:\x\wallpaper.toml", "--settings", "updates"]);
        assert_eq!(settings_page(&a).map(String::as_str), Some("updates"));
        assert_eq!(cfg_arg(&a).map(String::as_str), Some(r"C:\x\wallpaper.toml"));
        let a = args(&["--settings", "--egui"]);
        assert_eq!(settings_page(&a), None);
        assert_eq!(settings_page(&args(&["my.toml"])), None);
    }

    #[test]
    fn links_are_never_a_page_or_a_settings_file() {
        let a = args(&["rwall://add/theme/retro"]);
        assert_eq!(cfg_arg(&a), None);
        assert!(!is_page("rwall://add/theme/retro"));
        assert!(!is_page("RWALL://add/theme/retro"));
        let a = args(&["--settings", "rwall://add/theme/retro"]);
        assert_eq!(settings_page(&a), None);
        assert_eq!(cfg_arg(&a), None);
        let a = args(&[r"C:\x\wallpaper.toml", "rwall://add/widget/clock"]);
        assert_eq!(cfg_arg(&a).map(String::as_str), Some(r"C:\x\wallpaper.toml"));
    }

    #[test]
    fn a_valid_link_goes_to_settings_and_a_bad_one_is_dropped() {
        assert_eq!(link_request(&args(&["rwall://add/theme/retro-1"])), Some(Ok("theme:retro-1".into())));
        assert_eq!(link_request(&args(&["RWALL://add/widget/clock/"])), Some(Ok("widget:clock".into())));
        for bad in ["rwall://add/theme/", "rwall://add/theme/a?x=1", "rwall://add/theme/A", "rwall://add/other/a",
                    "rwall://add/theme/a/b", "rwall://add/theme/https://evil.example/x.zip", "rwall://"] {
            assert!(matches!(link_request(&args(&[bad])), Some(Err(_))), "{bad}");
        }
        assert_eq!(link_request(&args(&["--settings", "updates"])), None);
        assert_eq!(link_request(&args(&["wallpaper.toml"])), None);
    }

    #[test]
    fn settings_gets_the_file_the_page_and_extra_flags() {
        let got = settings_args(Path::new(r"C:\x\wallpaper.toml"), Some("updates"), &["--update-now"]);
        let want: Vec<std::ffi::OsString> = [r"C:\x\wallpaper.toml", "--page", "updates", "--update-now"].iter().map(|s| s.into()).collect();
        assert_eq!(got, want);
        assert_eq!(settings_args(Path::new("a.toml"), None, &[]), vec![std::ffi::OsString::from("a.toml")]);
    }
}
