//! RWall in a browser: the desktop wallpaper's own frame, drawn into a <canvas>.
//!
//! Everything comes from rwall-core, the same code rwall.exe runs: the weather looks
//! (`config::load_str` + `weather::synth`), the light and colour grade (`grade::light`), the
//! four pictures blended for the time, the leaves (`sway`), the water mask (`motion`) and the
//! lightning. Only the window is different. Nothing leaves the visitor's computer.

// Browser only: on other targets the crate is empty, so `cargo check --workspace` works on Windows.
#![cfg(target_arch = "wasm32")]

use rwall_core::{config, flash, gpu, grade, motion, sky, sway, weather};
use std::path::Path;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

type Img = image::RgbaImage;

#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

fn err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

/// Sunrise and sunset without live weather (as the widget's preview buttons use them).
const RISE: f32 = 360.0;
const SET: f32 = 1080.0;

#[wasm_bindgen]
pub struct Preview {
    gpu: gpu::Gpu<HtmlCanvasElement>,
    config_text: String,
    settings: config::Settings,
    /// weather look: index into weather::SIMS (0 = none here, there is no live reading)
    sim: usize,
    wind: Option<f32>,
    wind_gusts: Option<bool>,
    /// the time asked for and the time shown (glides there like the desktop's time-lapse)
    target: f32,
    shown: f32,
    own_light: [f32; 4],
    horizon: [f32; 4],
    leaves: Option<sway::Sway>,
    /// effect time (s, scaled by the look's speed) and the last frame's clock
    time: f32,
    last: Option<f64>,
    backend: String,
    timings: String,
}

fn decode(bytes: &[u8], what: &str) -> Result<Option<image::DynamicImage>, JsError> {
    if bytes.is_empty() {
        return Ok(None);
    }
    image::load_from_memory(bytes).map(Some).map_err(|e| err(format!("{what}: {e}")))
}

fn now_ms() -> f64 {
    js_sys_now()
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn js_sys_now() -> f64;
}

#[wasm_bindgen]
impl Preview {
    /// Start a preview in `canvas`. Pictures are the files' bytes (PNG, JPEG or WebP); pass an
    /// empty array for a missing one, as RWall falls back to a neighbour. `config` is a
    /// wallpaper.toml (empty = RWall's default).
    pub async fn create(
        canvas: HtmlCanvasElement,
        night: Vec<u8>,
        dawn: Vec<u8>,
        day: Vec<u8>,
        dusk: Vec<u8>,
        mask: Vec<u8>,
        config: String,
    ) -> Result<Preview, JsError> {
        let t0 = now_ms();
        let (w, h) = (canvas.width().max(1), canvas.height().max(1));
        let instance = wgpu::util::new_instance_with_webgpu_detection(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL,
            ..Default::default()
        })
        .await;
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone())).map_err(err)?;
        let mut gpu = gpu::Gpu::from_surfaces(instance, vec![(canvas, surface, (w, h))]).await.map_err(err)?;
        let t_gpu = now_ms();

        // the pictures, sized as the desktop sizes them (1.25 × the screen, at most the GPU's limit)
        let max = gpu.max_texture().min((w.max(h) as f32 * 1.25) as u32).max(512);
        let raw = [decode(&night, "night")?, decode(&dawn, "dawn")?, decode(&day, "day")?, decode(&dusk, "dusk")?];
        let base = raw[2].as_ref().or(raw[0].as_ref()).or(raw.iter().flatten().next()).ok_or_else(|| err("no picture"))?;
        let first = base.resize(max, max, image::imageops::FilterType::Triangle);
        let (bw, bh) = (first.width(), first.height());
        let pics: [Option<Img>; 4] = std::array::from_fn(|i| {
            raw[i].as_ref().map(|p| p.resize_to_fill(bw, bh, image::imageops::FilterType::Triangle).to_rgba8())
        });
        let t_decode = now_ms();

        let config_text = if config.trim().is_empty() { config::TEMPLATE.to_string() } else { config };
        let settings = config::load_str(&config_text, Path::new("."), None).map_err(err)?;

        let mask_img = decode(&mask, "mask")?.map(|m| m.resize_to_fill(bw, bh, image::imageops::FilterType::Nearest).to_rgba8());
        let motion_map = mask_img.as_ref().map_or_else(|| Img::new(1, 1), motion::from_painted);
        let drawn = pics[2].as_ref().or(pics[0].as_ref()).or(pics.iter().flatten().next()).unwrap();
        let leaves = mask_img.as_ref().and_then(|m| sway::Sway::build(drawn, m, settings.effects.pixel_rows));
        let t_leaves = now_ms();

        let own_light = std::array::from_fn(|i| pics[i].as_ref().map_or(0.0, |p| grade::picture_light(p, i)));
        let found: [f32; 4] = std::array::from_fn(|i| pics[i].as_ref().map_or(0.0, |p| sky::horizon(&sky::mask(p))));
        let horizon = settings.images.horizon.map_or(found, |h| [h; 4]);
        gpu.set_images(std::array::from_fn(|i| pics[i].as_ref()), &motion_map);
        gpu.set_sway(leaves.as_ref().map(|s| s.map()));
        let t_end = now_ms();

        let backend = format!("{:?}", gpu_backend(&gpu));
        let timings = format!(
            "GPU {:.0} ms · pictures {:.0} ms ({bw}×{bh}) · leaves {:.0} ms{} · upload {:.0} ms",
            t_gpu - t0,
            t_decode - t_gpu,
            t_leaves - t_decode,
            leaves.as_ref().map_or(" (no mask)".to_string(), |s| format!(" ({})", s.summary())),
            t_end - t_leaves
        );
        let day_mid = (RISE + SET) / 2.0;
        Ok(Preview {
            gpu, config_text, settings, sim: 0, wind: None, wind_gusts: None, target: day_mid, shown: day_mid,
            own_light, horizon, leaves, time: 0.0, last: None, backend, timings,
        })
    }

    /// Minutes after midnight (0..1440). The picture glides there like the desktop's time-lapse.
    pub fn set_time(&mut self, minutes: f32) -> Result<(), JsError> {
        let was_day = self.day();
        self.target = minutes.rem_euclid(1440.0);
        // a clear look is a clear day or a clear night
        if self.sim > 0 && was_day != self.day() {
            self.reload()?;
        }
        Ok(())
    }

    /// A weather look by name: none, clear, cloudy, rain, storm, fog or snow (the widget's buttons).
    pub fn set_weather(&mut self, name: &str) -> Result<(), JsError> {
        self.sim = match name {
            "" | "none" => 0,
            n => weather::SIMS.iter().position(|s| *s == n).filter(|&i| i > 0).ok_or_else(|| err(format!("unknown weather {n}")))?,
        };
        self.reload()
    }

    /// Wind from -2 (gale to the left) to 2 (gale to the right); `NaN` = the look's own wind.
    pub fn set_wind(&mut self, wind: f32) {
        self.wind = (!wind.is_nan()).then_some(wind.clamp(-2.0, 2.0));
    }

    /// Effective wind currently driving the scene (-2..2): manual override or the active weather look's wind.
    pub fn wind(&self) -> f32 {
        self.wind.unwrap_or(self.settings.effects.wind)
    }

    /// Turn curling wind-gust ribbons on (`true`) or off (`false`).
    pub fn set_wind_gusts(&mut self, on: bool) {
        self.wind_gusts = Some(on);
    }

    /// Whether curling wind-gust ribbons are currently enabled.
    pub fn wind_gusts(&self) -> bool {
        self.wind_gusts.unwrap_or(self.settings.effects.wind_gusts)
    }

    /// Use another wallpaper.toml (its preset, effects, light and weather looks).
    pub fn set_config(&mut self, text: String) -> Result<(), JsError> {
        let old = std::mem::replace(&mut self.config_text, text);
        if let Err(e) = self.reload() {
            self.config_text = old;
            return Err(e);
        }
        Ok(())
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.gpu.resize(|_| true, w.max(1), h.max(1));
    }

    /// Draw one frame. `now_ms`: the requestAnimationFrame timestamp.
    pub fn frame(&mut self, now_ms: f64) {
        let dt = self.last.map_or(0.0, |l| ((now_ms - l) / 1000.0) as f32).clamp(0.0, 0.1);
        self.last = Some(now_ms);
        let wx = self.weather();
        let mut fx = self.settings.effects.clone();
        if let Some(w) = self.wind {
            fx.wind = w;
        }
        if let Some(g) = self.wind_gusts {
            fx.wind_gusts = g;
        }
        self.time += dt * fx.speed;
        let d = clock_diff(self.shown, self.target);
        self.shown = if d.abs() < 0.5 { self.target } else { (self.shown + d * (dt * 3.0).min(1.0)).rem_euclid(1440.0) };
        let im = &self.settings.images;
        let sky_in = self.horizon.map(|h| (h > 0.05) as u8 as f32);
        let (weights, grade) =
            grade::light(self.shown, RISE, SET, (im.dawn_minutes, im.dusk_minutes), &self.settings.light, wx.as_ref(), self.own_light, sky_in);
        if let Some(s) = self.leaves.as_mut() {
            if let Some(m) = s.step(self.time, dt * fx.speed, fx.wind, fx.trees * 2.0) {
                self.gpu.set_sway(Some(m));
            }
        }
        let (flash, _) = flash::lightning(self.time);
        let u = gpu::Uniforms::new(&fx, self.gpu.img_size, self.time, weights, &grade)
            .flash(flash)
            .fast_sampling(self.settings.performance.fast_sampling)
            .horizon(self.horizon);
        self.gpu.render(u, &[false]);
    }

    /// Which graphics API the browser gave us (BrowserWebGpu or Gl).
    pub fn backend(&self) -> String {
        self.backend.clone()
    }

    /// How long each start-up step took.
    pub fn timings(&self) -> String {
        self.timings.clone()
    }

    /// What is showing now: time, weather, wind and particles.
    pub fn status(&self) -> String {
        let fx = &self.settings.effects;
        format!(
            "{:02}:{:02} · weather {} · wind {:.2} · particles {} · preset {}",
            (self.shown / 60.0) as u32,
            (self.shown % 60.0) as u32,
            if self.sim == 0 { "none" } else { weather::SIMS[self.sim] },
            self.wind.unwrap_or(fx.wind),
            fx.particles,
            if self.sim == 0 { "from the config" } else { "weather look" },
        )
    }
}

impl Preview {
    fn day(&self) -> bool {
        self.target >= RISE && self.target < SET
    }

    fn weather(&self) -> Option<config::WeatherNow> {
        (self.sim > 0).then(|| weather::synth(self.sim, None, self.day()))
    }

    /// Re-read the config with the weather look on top (preset → [effects] → weather preset).
    fn reload(&mut self) -> Result<(), JsError> {
        let wx = self.weather();
        self.settings = config::load_str(&self.config_text, Path::new("."), wx.as_ref()).map_err(err)?;
        Ok(())
    }
}

/// Shortest way round the clock from `a` to `b`, in minutes (-720..720).
fn clock_diff(a: f32, b: f32) -> f32 {
    (b - a + 720.0).rem_euclid(1440.0) - 720.0
}

fn gpu_backend<W>(g: &gpu::Gpu<W>) -> wgpu::Backend {
    g.backend()
}
