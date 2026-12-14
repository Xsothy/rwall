use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct Effects {
    pub speed: f32,
    pub zoom: f32,
    pub pan: f32,
    pub heat: f32,
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub glow: f32,
    pub sweep: f32,
    pub vignette: f32,
    pub chroma: f32,
    pub grain: f32,
    pub particles: String,
    pub amount: u32,
    pub size: f32,
    pub fall_speed: f32,
    pub wind: f32,
    pub color: String,
    pub lightning: f32,
    /// ripples and sparkles on the ponds and lakes found in the picture, 0..1
    pub water: f32,
    /// trees and plants swaying in the wind, 0..1
    pub trees: f32,
    /// the picture's pixel-art grid: how many art pixels tall it is (motion snaps to it)
    pub pixel_rows: f32,
    /// curling breeze ribbons sweeping across the scene when wind is strong
    pub wind_gusts: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            speed: 1.0, zoom: 0.25, pan: 0.3, heat: 0.0,
            hue: 0.0, saturation: 1.0, brightness: 1.0, glow: 0.2, sweep: 0.15, vignette: 0.35,
            chroma: 0.0, grain: 0.03, particles: "fireflies".into(), amount: 120, size: 1.0,
            fall_speed: 1.0, wind: 0.2, color: "#ffe9a8".into(), lightning: 0.0,
            water: 0.5, trees: 0.5, pixel_rows: 270.0, wind_gusts: true,
        }
    }
}

impl Effects {
    pub fn particle_kind(&self) -> u32 {
        match self.particles.to_ascii_lowercase().as_str() {
            "snow" => 1, "rain" => 2, "fireflies" => 3, "bokeh" => 4,
            "dust" => 5, "stars" => 6, "petals" => 7, _ => 0,
        }
    }
    pub fn rgb(&self) -> [f32; 3] {
        let h = self.color.trim_start_matches('#');
        let v = u32::from_str_radix(h, 16).unwrap_or(0xffffff);
        [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
    }
}

pub struct Settings {
    pub image: Option<PathBuf>,
    pub fps: u32,
    pub render_scale: f32,
    /// `renderer`: "gpu" (the graphics chip) or "cpu" (Windows' software renderer, WARP)
    pub renderer: String,
    /// `cpu_fps`: the frame rate is kept at or below this while drawing on the processor
    pub cpu_fps: u32,
    pub pause_on_fullscreen: bool,
    pub effects: Effects,
    pub weather: WeatherCfg,
    pub images: ImagesCfg,
    pub widget: WidgetCfg,
    pub light: LightCfg,
    pub piano: PianoCfg,
    pub notes: NotesCfg,
    pub performance: PerformanceCfg,
    pub sound: SoundCfg,
    /// `[widgets.<id>]`: widget packages (widgets/<id>), in id order
    pub plugins: Vec<PluginCfg>,
    /// `[weather] simulate`: "live" or one of weather::SIMS, to try a weather look.
    pub simulate: String,
}

/// `[images]`: one picture per part of the day, blended along the real sun timeline.
/// Missing ones fall back to a neighbour (dawn/dusk -> day -> night -> `image`).
#[derive(Clone, Debug, PartialEq)]
pub struct ImagesCfg {
    pub night: Option<PathBuf>,
    /// where the sky ends, share of the height from the top (the water's perspective starts there);
    /// None = found in each picture
    pub horizon: Option<f32>,
    pub dawn: Option<PathBuf>,
    pub day: Option<PathBuf>,
    pub dusk: Option<PathBuf>,
    /// painted water (red) / trees (green) mask; None = found in the pictures (motion.rs)
    pub mask: Option<PathBuf>,
    /// "auto" (live time) or a fixed moment: dawn | day | dusk | night | "HH:MM".
    pub mode: String,
    /// Fast-forward the day for a demo: 0 = off, 360 = a day in 4 minutes, 1440 = a day in 1 minute.
    pub timelapse: f32,
    /// How long the dawn / dusk pictures stay fully visible, centred on sunrise / sunset (minutes).
    pub dawn_minutes: f32,
    pub dusk_minutes: f32,
}

/// `[light]`: colour of the light by time of day and weather.
#[derive(Clone, Debug)]
pub struct LightCfg {
    pub amount: f32,
    pub weather_amount: f32,
    /// `[light.<moment>]` tables overriding the built-in moments.
    pub overrides: toml::Table,
    /// `[tone.<condition>]`: Shadows / Highlights per weather
    pub tone: toml::Table,
}

/// Where the weather panel can sit (`[widget] corner`).
pub const CORNERS: [&str; 4] = ["top-left", "top-right", "bottom-left", "bottom-right"];

/// `[widget]`: weather panel drawn on the wallpaper.
#[derive(Clone, Debug)]
pub struct WidgetCfg {
    pub enabled: bool,
    /// corner of the screen: "top-right" (default), "top-left", "bottom-left", "bottom-right"
    pub corner: String,
    pub margin: f32,
    pub scale: f32,
    pub monitor: usize,
    pub collapsed: bool,
}

/// `[notes]`: movable, resizable sticky notes with text and todo lists on the desktop.
#[derive(Clone, Debug, PartialEq)]
pub struct NotesCfg {
    pub enabled: bool,
    pub scale: f32,
}

impl Default for NotesCfg {
    fn default() -> Self {
        Self { enabled: false, scale: 1.0 }
    }
}

/// `[widgets.<id>]`: one widget package from the widgets folder (see widgets/README.md).
#[derive(Clone, Debug, PartialEq)]
pub struct PluginCfg {
    pub id: String,
    pub enabled: bool,
    /// top-left corner in screen pixels; None = the default place
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub scale: f32,
    /// the whole `[widgets.<id>]` table: the widget reads its own settings from it
    pub options: toml::Table,
}

/// `[performance]`: optional savings, all off unless switched on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerformanceCfg {
    /// stop drawing a screen while windows cover all of its desktop (maximized apps)
    pub pause_when_covered: bool,
    /// read the picture once per pixel when the colour fringe is off (it's then the same)
    pub fast_sampling: bool,
    /// 20 fps for slow looks (fireflies, dust, drift), the full rate only for rain and snow
    pub smart_fps: bool,
}

/// `[sound]`: weather and time-of-day sounds (off unless switched on). Each layer is 0..1.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundCfg {
    pub enabled: bool,
    pub volume: f32,
    pub rain: f32,
    pub thunder: f32,
    pub wind: f32,
    pub birds: f32,
    pub night: f32,
    /// quiet while a fullscreen app (game, video) is in front
    pub mute_fullscreen: bool,
}

impl Default for SoundCfg {
    fn default() -> Self {
        Self { enabled: false, volume: 0.5, rain: 1.0, thunder: 1.0, wind: 1.0, birds: 1.0, night: 1.0, mute_fullscreen: true }
    }
}

/// `[piano]`: clickable keyboard at the bottom of the screen.
#[derive(Clone, Debug)]
pub struct PianoCfg {
    /// show the "Piano" tab at all
    pub enabled: bool,
    /// start with the keyboard open
    pub open: bool,
    /// lowest and highest key (MIDI note numbers, 60 = C4)
    pub low: u8,
    pub high: u8,
    pub volume: f32,
    pub scale: f32,
    pub margin: f32,
    pub monitor: usize,
    /// sheet loaded at start
    pub sheet: Option<PathBuf>,
    /// folder of recorded notes (`<note>.wav`); None = built-in sound
    pub samples: Option<PathBuf>,
}

impl Default for PianoCfg {
    fn default() -> Self {
        Self { enabled: false, open: false, low: 48, high: 84, volume: 1.0, scale: 1.0, margin: 12.0, monitor: 0, sheet: None, samples: None }
    }
}

/// `[weather]` section. Location is either `city` (looked up once) or `latitude`/`longitude`.
#[derive(Clone, PartialEq, Debug)]
pub struct WeatherCfg {
    pub enabled: bool,
    pub city: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub minutes: u64,
    /// Below this rate (mm/h) rain/drizzle counts as cloudy — models over-report light drizzle.
    pub min_rain: f32,
    /// Airport for real observations: ICAO code, "off", or empty = nearest within `station_km`.
    pub station: String,
    pub station_km: f64,
    /// Reports older than this (minutes) are ignored in favour of the forecast.
    pub obs_minutes: u64,
}

impl Default for WeatherCfg {
    fn default() -> Self {
        Self { enabled: true, city: "Phnom Penh".into(), lat: None, lon: None, minutes: 30, min_rain: 1.0, station: String::new(), station_km: 10.0, obs_minutes: 90 }
    }
}

/// Latest observation from the weather thread.
#[derive(Clone, Debug)]
pub struct WeatherNow {
    pub cond: &'static str, // clear_day clear_night cloudy fog rain snow storm
    pub wind_kmh: f32,
    pub temp_c: f32,
    pub rain_mm_h: f32,
    /// Sunrise/sunset as local minutes after midnight, and the location's UTC offset.
    pub sunrise_min: f32,
    pub sunset_min: f32,
    pub utc_offset_s: i64,
    // extra detail for the widget
    pub code: i64,
    pub is_day: bool,
    pub feels_c: f32,
    pub humidity: f32,
    pub hourly: Vec<Hour>,
    pub cloud_cover: f32,
    /// where "now" comes from: "VDTI 16:30" (airport report), "forecast" or "simulated"
    pub source: String,
}

#[derive(Clone, Debug)]
pub struct Hour {
    pub label: String,
    pub code: i64,
    pub is_day: bool,
    pub temp_c: f32,
    pub rain_chance: f32,
}

/// Preset used for each condition unless overridden in `[weather]`.
const WEATHER_PRESETS: &[(&str, &str)] = &[
    ("clear_day", "sunny"), ("clear_night", "night"), ("cloudy", "cloudy"), ("fog", "fog"),
    ("rain", "rain"), ("snow", "snowfall"), ("storm", "storm"),
];

const BUILTIN_PRESETS: &str = r##"
[calm]
zoom = 0.3
pan = 0.4
glow = 0.15
particles = "dust"
amount = 80
color = "#ffffff"

[snowfall]
particles = "snow"
amount = 350
size = 1.2
fall_speed = 0.6
wind = 0.3
color = "#ffffff"
saturation = 0.85
brightness = 1.05
vignette = 0.4

[rain]
particles = "rain"
amount = 450
fall_speed = 2.2
wind = -0.4
color = "#bcd4ff"
saturation = 1.0

[fireflies]
particles = "fireflies"
amount = 90
size = 1.4
color = "#ffe08a"
glow = 0.45
brightness = 0.85
vignette = 0.6

[bokeh]
particles = "bokeh"
amount = 40
size = 2.5
color = "#ffc0e0"
glow = 0.6
chroma = 0.2
saturation = 1.2

[underwater]
saturation = 1.1
particles = "dust"
amount = 150
color = "#aaeeff"
fall_speed = -0.3

[psychedelic]
hue = 0.6
chroma = 0.6
glow = 0.4
saturation = 1.6
particles = "stars"
amount = 200

[sakura]
particles = "petals"
amount = 70
size = 1.5
fall_speed = 0.5
wind = 0.8
color = "#ffb7d0"
glow = 0.25

[night]
particles = "stars"
amount = 300
size = 0.8
fall_speed = 0.0
wind = 0.0
color = "#ffffff"
brightness = 0.8
vignette = 0.5

[sunny]
particles = "dust"
amount = 70
color = "#fff3d0"
sweep = 0.35
glow = 0.3
saturation = 1.1
brightness = 1.05

[cloudy]
particles = "dust"
amount = 40
color = "#e0e6ee"
saturation = 1.0
sweep = 0.0
glow = 0.1

[fog]
particles = "dust"
amount = 90
size = 1.6
color = "#e8edf2"
fall_speed = 0.1
saturation = 0.95
glow = 0.2
sweep = 0.0

[storm]
particles = "rain"
amount = 700
fall_speed = 2.8
wind = -0.9
color = "#c0d0f0"
saturation = 0.95
vignette = 0.38
sweep = 0.0
lightning = 0.8
"##;

pub const TEMPLATE: &str = r##"# rwall config — saved changes apply instantly (no restart needed).

# Path to your wallpaper (jpg/png/webp/bmp). Relative paths are relative to this file.
# Use SINGLE quotes for Windows paths: 'C:\Users\me\Pictures\wall.png'
# (inside "double quotes" a backslash starts an escape code, e.g. \U breaks parsing)
image = ''

fps = 30                     # biggest GPU lever: 30 -> 20 cuts usage ~40%. 15-20 is smooth for slow effects
render_scale = 1.0           # <1 renders fewer pixels then upscales. Only helps on slow GPUs / 4K screens; fps matters more
renderer = "gpu"             # gpu = the graphics chip; cpu = draw on the processor (for weak or broken graphics chips)
cpu_fps = 10                 # while drawing on the processor (at half size), the frame rate stays at or below this
pause_on_fullscreen = true   # stop rendering while a game/video is fullscreen

# Optional base preset: calm, snowfall, rain, fireflies, bokeh, underwater,
# psychedelic, sakura, night — or one of your own under [presets.NAME].
preset = "fireflies"

# Anything here overrides the preset.
[effects]
# speed = 1.0          # global animation speed
# zoom = 0.25          # slow zoom pulse        0..1
# pan = 0.3            # slow drift             0..1
# heat = 0.0           # heat haze (bottom)     0..1
# water = 0.5          # ponds ripple, sparkle  0..1
# trees = 0.5          # trees sway in the wind 0..1
# pixel_rows = 270     # art pixels in the picture's height (motion moves whole art pixels)
# wind_gusts = true    # curling breeze ribbons sweeping across strong wind
# hue = 0.0            # hue cycling            0..1
# saturation = 1.0     #                        0..2
# brightness = 1.0     #                        0.3..1.7
# glow = 0.2           # bloom                  0..1
# sweep = 0.15         # moving light band      0..1
# vignette = 0.35      #                        0..1
# chroma = 0.0         # chromatic aberration   0..1
# grain = 0.03         # film grain             0..1
# particles = "fireflies"  # none snow rain fireflies bokeh dust stars petals
# amount = 120         # particle count (GPU handles thousands)
# size = 1.0
# fall_speed = 1.0     # negative = rise
# wind = 0.2           # -2..2
# color = "#ffe9a8"

# RWall looks for a new version once a day (a plain download of a public, signed file from
# rwall.lorsothy.app: nothing about you or your PC is sent) and tells you once per version.
[updates]
check = true                 # false = never look for updates

# Live weather from Open-Meteo (free, no key). Checks every `check_minutes`
# and swaps the preset to match: clear_day clear_night cloudy fog rain snow storm.
# Wind speed also drives the particles' wind. Your [effects] are applied
# underneath, so the weather preset wins for the keys it sets.
[weather]
enabled = true
city = "Phnom Penh"          # or set latitude/longitude instead
# latitude = 11.56
# longitude = 104.92
check_minutes = 30
min_rain_mm_per_hour = 1.0  # lighter drizzle shows as cloudy (forecast models over-report drizzle)
# The weather *now* comes from the nearest airport's report (real observations, free, every
# 30-60 min); Open-Meteo's forecast is used when none is close enough or its report is old.
station = ""                 # "" = nearest airport, or an ICAO code like "VDTI", or "off"
station_max_km = 10
observation_max_minutes = 90
simulate = "live"        # try a look: live | clear | rain | storm | snow (also on the widget)
# Pick your own preset per condition (built-in: sunny night rain snowfall storm):
# rain = "rain"
# clear_night = "fireflies"

# One picture per part of the day (same scene, same framing), blended along the
# real sun: night -> dawn -> day -> dusk -> night. Needs [weather] for sunrise/sunset
# (otherwise 06:00 / 18:00). Missing ones fall back: dawn/dusk -> day -> night -> image.
# Keep several scenes, each with its own 4 pictures, and pick one with `scene`
# (Settings -> Pictures does this for you):
#   [scenes.Cottage]
#   day = 'C:\Users\me\Pictures\cottage-day.png'
#   night = 'C:\Users\me\Pictures\cottage-night.png'
# Without [scenes], the pictures below are used.
[images]
scene = "Retro"           # the scene shown (see [scenes.Retro] below)
# night = 'C:\Users\me\Pictures\cottage-night.png'
# dawn = 'C:\Users\me\Pictures\cottage-dawn.png'
# day = 'C:\Users\me\Pictures\cottage-day.png'
# dusk = 'C:\Users\me\Pictures\cottage-dusk.png'
# mask = 'C:\Users\me\Pictures\cottage-mask.png'  # red = water, green = swaying trees, black = still
#                                                   # (without it they're found in the pictures)
mode = "auto"            # auto = live time; or dawn | day | dusk | night | "17:30"
                         # (the widget timeline / Ctrl+Alt+D preview other times until restart)
dawn_minutes = 60        # how long the dawn picture stays fully visible around sunrise
dusk_minutes = 60        # how long the dusk picture stays fully visible around sunset
timelapse = 0            # fast-forward demo: 360 = a day in 4 min, 1440 = a day in 1 min, 0 = off
                         # (the widget's speed button / Ctrl+Alt+T toggle it too)

# Colour of the light: blue hour, pink sunrise, golden hour, orange sunset, and
# clouds/rain/fog dulling it. 0 turns a part off, 1 = default strength.
[light]
amount = 1.0
weather_amount = 1.0
# Override any moment: night blue_dawn sunrise morning midday golden sunset blue_dusk
# [light.golden]
# tint = "#ff9a3c"
# strength = 0.65        # how much tint
# exposure = 1.0
# contrast = 1.08
# saturation = 1.25

# How dark bad weather gets: Shadows / Highlights, like Photoshop (built-in values shown).
# A pixel counts as shadow or highlight by its own brightness mixed with its surroundings',
# so lit windows at night keep their glow. Weather looks can be tried with the widget chips.
# [tone.storm]
# shadows = -8         # -100..100  + lifts the dark areas, - deepens them
# highlights = -50     # -100..100  - pulls the bright (sunlit) areas down, + boosts them
# tone = 80            #    0..100  how far into the midtones they reach
# local = 60           #    0..100  0 = judge each pixel alone, 100 = by its surroundings
# night = 25           #    0..100  strength at night, in % (the night picture is already dark)
# also [tone.rain] (-4 / -38), [tone.snow] (10 / 0)

# Weather panel in a corner of `monitor`. Click Auto/Day/Night on it (on the desktop) to switch.
[widget]
enabled = true
corner = "top-right"     # top-right | top-left | bottom-right | bottom-left
margin = 32
scale = 1.0
monitor = 0              # which screen (0 = first)
collapsed = false        # start as a small pill (click it, or the widget's - button / Ctrl+Alt+W)

# Piano, fixed at the bottom centre of `monitor`: click the "♪ Piano" tab (or Ctrl+Alt+P).
# Click keys to hear them; "Open sheet..." picks a .txt sheet that plays itself.
# It's an add-on: Settings -> Get more -> Widgets -> Piano downloads its notes and switches it on.
[piano]
enabled = false
open = false             # start with the keyboard open
low = "C3"               # lowest and highest key shown
high = "C6"
volume = 1.0             # 0..1
# samples = 'C:\\path\\to\\piano-samples'   # recorded notes (default: a piano-samples folder
#                          next to this file or above the exe; get them with tools/fetch-piano-samples.mjs)
scale = 1.0
margin = 12
monitor = 0
# sheet = 'C:\path\to\sheet.txt'   # loaded at start

# Optional savings (all off by default; also in Settings -> Performance).
[performance]
pause_when_covered = false   # stop drawing while maximized windows cover the whole desktop
fast_sampling = false        # read the picture once per pixel when the colour fringe is off
smart_fps = false            # 20 fps for slow looks, the full rate only for rain and snow

# Sounds that follow the weather and the time of day: rain, wind, thunder after each
# lightning flash, birds in the morning and by day, crickets and owls at night.
[sound]
enabled = false          # switch on to hear them
volume = 0.5             # 0..1, all sounds together
rain = 1.0               # how loud each one is, 0..1 (0 = off)
thunder = 1.0
wind = 1.0
birds = 1.0
night = 1.0              # crickets, and a gecko or an owl now and then
mute_fullscreen = true   # quiet while a game or video is fullscreen

# Sticky notes on the desktop (movable, resizable, text + todo list; Ctrl+Alt+N creates a new note).
[notes]
enabled = false
scale = 1.0              # 0.5..3

# Widgets from the widgets folder (see widgets/README.md). Drag one to move it; its place
# is written here.
[widgets.clock]
enabled = false
scale = 1.0              # 0.5..3

# Your own presets:
# [presets.mine]
# particles = "snow"
# amount = 800
# hue = 0.2

# The scene that comes with rwall; its pictures are in the default-pictures folder next
# to this file. Add your own scenes in Settings -> Pictures.
[scenes.Retro]
day = 'default-pictures\retro-day.jpg'
dawn = 'default-pictures\retro-dawn.jpg'
dusk = 'default-pictures\retro-dusk.jpg'
night = 'default-pictures\retro-night.jpg'
mask = 'default-pictures\retro-mask.png'   # red = water, cyan = waterfalls, green = trees, blue = bushes
"##;

fn merge(dst: &mut toml::Table, src: &toml::Table) {
    for (k, v) in src {
        dst.insert(k.clone(), v.clone());
    }
}

/// The pictures table of the scene chosen by `[images] scene`, if there is one.
pub fn scene_pictures(root: &toml::Table) -> Option<&toml::Table> {
    let name = root.get("images")?.get("scene")?.as_str()?;
    root.get("scenes")?.get(name)?.as_table()
}

/// Names of the built-in presets, in the order they're defined.
pub fn builtin_preset_names() -> Vec<String> {
    BUILTIN_PRESETS.parse::<toml::Table>().map(|t| t.keys().cloned().collect()).unwrap_or_default()
}

/// A preset by name. `[presets.<name>]` in the file adds to (or changes) a built-in preset
/// of the same name, so tweaking one value of "rain" keeps the rest of the built-in look.
pub fn find_preset(root: &toml::Table, name: &str) -> Option<toml::Table> {
    let builtin = BUILTIN_PRESETS.parse::<toml::Table>().ok().and_then(|all| all.get(name).and_then(|v| v.as_table()).cloned());
    let user = root.get("presets").and_then(|p| p.get(name)).and_then(|v| v.as_table()).cloned();
    match (builtin, user) {
        (Some(mut b), Some(u)) => {
            merge(&mut b, &u);
            Some(b)
        }
        (b, u) => u.or(b),
    }
}

/// `weather` is the latest observation; when weather mode is on, its preset is layered on top.
pub fn load(path: &Path, weather: Option<&WeatherNow>) -> Result<Settings, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    load_str(&text, path.parent().unwrap_or(Path::new(".")), weather)
}

/// `load` for a config held in memory; relative picture paths are resolved against `dir`.
pub fn load_str(text: &str, dir: &Path, weather: Option<&WeatherNow>) -> Result<Settings, String> {
    let root: toml::Table = text.parse().map_err(|e| format!("parse config: {e}"))?;

    let mut fx = toml::Table::new();
    if let Some(name) = root.get("preset").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        match find_preset(&root, name) {
            Some(t) => merge(&mut fx, &t),
            None => return Err(format!("unknown preset '{name}'")),
        }
    }
    if let Some(t) = root.get("effects").and_then(|v| v.as_table()) {
        merge(&mut fx, t);
    }

    let w = root.get("weather").and_then(|v| v.as_table());
    let num = |k: &str| w.and_then(|w| w.get(k)).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
    let weather_cfg = WeatherCfg {
        enabled: w.and_then(|w| w.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(true),
        city: w.and_then(|w| w.get("city")).and_then(|v| v.as_str()).unwrap_or("Phnom Penh").to_string(),
        lat: num("latitude"),
        lon: num("longitude"),
        minutes: num("check_minutes").unwrap_or(30.0).max(5.0) as u64,
        min_rain: num("min_rain_mm_per_hour").unwrap_or(1.0) as f32,
        station: w.and_then(|w| w.get("station")).and_then(|v| v.as_str()).unwrap_or("").trim().to_string(),
        station_km: num("station_max_km").unwrap_or(10.0).clamp(1.0, 300.0),
        obs_minutes: num("observation_max_minutes").unwrap_or(90.0).clamp(10.0, 360.0) as u64,
    };
    if let Some(now) = weather {
        let name = w
            .and_then(|w| w.get(now.cond))
            .and_then(|v| v.as_str())
            .or_else(|| WEATHER_PRESETS.iter().find(|(c, _)| *c == now.cond).map(|(_, p)| *p))
            .unwrap_or("calm");
        match find_preset(&root, name) {
            Some(t) => merge(&mut fx, &t),
            None => return Err(format!("unknown weather preset '{name}'")),
        }
        // real wind: ~25 km/h maps to wind 1.0 (keeps the preset's direction). A forecast gives
        // the mean wind, not a thunderstorm's gusts: a storm blows at least 40 km/h
        let dir = fx.get("wind").and_then(|v| v.as_float()).map_or(1.0, |v| if v < 0.0 { -1.0 } else { 1.0 });
        let kmh = if now.cond == "storm" { now.wind_kmh.max(40.0) } else { now.wind_kmh };
        fx.insert("wind".into(), toml::Value::Float(dir * (kmh as f64 / 25.0).min(2.0)));
        // rain strength follows the measured rate: ~1 mm/h = light, 8+ mm/h = the full preset
        if now.cond == "rain" {
            let k = (now.rain_mm_h as f64 / 8.0).clamp(0.15, 1.0);
            let f = |fx: &toml::Table, key: &str, d: f64| fx.get(key).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).unwrap_or(d);
            let amount = (f(&fx, "amount", 120.0) * k).max(40.0);
            let speed = f(&fx, "fall_speed", 1.0) * (0.6 + 0.4 * k);
            fx.insert("amount".into(), toml::Value::Integer(amount as i64));
            fx.insert("fall_speed".into(), toml::Value::Float(speed));
        }
    }

    let effects: Effects = toml::Value::Table(fx).try_into().map_err(|e| format!("effects: {e}"))?;

    let path_of = |t: Option<&toml::Value>| t.and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(|s| dir.join(s));
    let image = path_of(root.get("image"));
    let float = |v: &toml::Value| v.as_float().or(v.as_integer().map(|i| i as f64));
    let im = root.get("images").and_then(|v| v.as_table());
    // the pictures come from the chosen scene ([scenes.<name>], picked by [images] scene),
    // or straight from [images] in configs without scenes
    let pics = scene_pictures(&root).or(im);
    let images = ImagesCfg {
        night: path_of(pics.and_then(|t| t.get("night"))),
        horizon: pics.and_then(|t| t.get("horizon")).and_then(float).map(|v| (v as f32 / 100.0).clamp(0.0, 0.9)),
        dawn: path_of(pics.and_then(|t| t.get("dawn"))),
        day: path_of(pics.and_then(|t| t.get("day"))),
        dusk: path_of(pics.and_then(|t| t.get("dusk"))),
        mask: path_of(pics.and_then(|t| t.get("mask"))),
        mode: im.and_then(|t| t.get("mode")).and_then(|v| v.as_str()).unwrap_or("auto").trim().to_ascii_lowercase(),
        timelapse: im.and_then(|t| t.get("timelapse")).and_then(float).unwrap_or(0.0).clamp(0.0, 20000.0) as f32,
        dawn_minutes: im.and_then(|t| t.get("dawn_minutes")).and_then(float).unwrap_or(60.0).clamp(0.0, 240.0) as f32,
        dusk_minutes: im.and_then(|t| t.get("dusk_minutes")).and_then(float).unwrap_or(60.0).clamp(0.0, 240.0) as f32,
    };
    let lt = root.get("light").and_then(|v| v.as_table());
    let light = LightCfg {
        amount: lt.and_then(|t| t.get("amount")).and_then(float).unwrap_or(1.0).clamp(0.0, 2.0) as f32,
        weather_amount: lt.and_then(|t| t.get("weather_amount")).and_then(float).unwrap_or(1.0).clamp(0.0, 2.0) as f32,
        overrides: lt.map(|t| t.iter().filter(|(_, v)| v.is_table()).map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default(),
        tone: root.get("tone").and_then(|v| v.as_table()).cloned().unwrap_or_default(),
    };
    let wg = root.get("widget").and_then(|v| v.as_table());
    let wnum = |k: &str, d: f64| wg.and_then(|t| t.get(k)).and_then(float).unwrap_or(d);
    let widget = WidgetCfg {
        enabled: wg.and_then(|t| t.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(false),
        corner: wg
            .and_then(|t| t.get("corner"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_ascii_lowercase().replace([' ', '_'], "-"))
            .filter(|s| CORNERS.contains(&s.as_str()))
            .unwrap_or_else(|| "top-right".into()),
        margin: wnum("margin", 32.0) as f32,
        scale: wnum("scale", 1.0).clamp(0.5, 3.0) as f32,
        monitor: wnum("monitor", 0.0).max(0.0) as usize,
        collapsed: wg.and_then(|t| t.get("collapsed")).and_then(|v| v.as_bool()).unwrap_or(false),
    };
    let pg = root.get("piano").and_then(|v| v.as_table());
    let pnum = |k: &str, d: f64| pg.and_then(|t| t.get(k)).and_then(float).unwrap_or(d);
    let pnote = |k: &str, d: u8| pg.and_then(|t| t.get(k)).and_then(|v| v.as_str()).and_then(crate::piano::parse_note).unwrap_or(d);
    let pd = PianoCfg::default();
    let piano = PianoCfg {
        enabled: pg.and_then(|t| t.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(pd.enabled),
        open: pg.and_then(|t| t.get("open")).and_then(|v| v.as_bool()).unwrap_or(pd.open),
        low: pnote("low", pd.low),
        high: pnote("high", pd.high),
        volume: pnum("volume", 1.0).clamp(0.0, 1.0) as f32,
        scale: pnum("scale", 1.0).clamp(0.5, 3.0) as f32,
        margin: pnum("margin", 12.0) as f32,
        monitor: pnum("monitor", 0.0).max(0.0) as usize,
        sheet: path_of(pg.and_then(|t| t.get("sheet"))),
        samples: path_of(pg.and_then(|t| t.get("samples"))).or_else(|| find_samples(dir)),
    };
    let ng = root.get("notes").and_then(|v| v.as_table());
    let nd = NotesCfg::default();
    let notes = NotesCfg {
        enabled: ng.and_then(|t| t.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(nd.enabled),
        scale: ng.and_then(|t| t.get("scale")).and_then(float).unwrap_or(nd.scale as f64).clamp(0.5, 3.0) as f32,
    };
    let pf = root.get("performance").and_then(|v| v.as_table());
    let flag = |k: &str| pf.and_then(|t| t.get(k)).and_then(|v| v.as_bool()).unwrap_or(false);
    let performance = PerformanceCfg {
        pause_when_covered: flag("pause_when_covered"),
        fast_sampling: flag("fast_sampling"),
        smart_fps: flag("smart_fps"),
    };
    let sg = root.get("sound").and_then(|v| v.as_table());
    let snum = |k: &str, d: f32| sg.and_then(|t| t.get(k)).and_then(float).map_or(d, |v| v as f32).clamp(0.0, 1.0);
    let sbool = |k: &str, d: bool| sg.and_then(|t| t.get(k)).and_then(|v| v.as_bool()).unwrap_or(d);
    let sd = SoundCfg::default();
    let sound = SoundCfg {
        enabled: sbool("enabled", sd.enabled),
        volume: snum("volume", sd.volume),
        rain: snum("rain", sd.rain),
        thunder: snum("thunder", sd.thunder),
        wind: snum("wind", sd.wind),
        birds: snum("birds", sd.birds),
        night: snum("night", sd.night),
        mute_fullscreen: sbool("mute_fullscreen", sd.mute_fullscreen),
    };
    let plugins = root
        .get("widgets")
        .and_then(|v| v.as_table())
        .map(|t| {
            t.iter()
                .filter_map(|(id, v)| v.as_table().map(|v| (id, v)))
                .map(|(id, v)| PluginCfg {
                    id: id.clone(),
                    enabled: v.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false),
                    x: v.get("x").and_then(float).map(|v| v as f32),
                    y: v.get("y").and_then(float).map(|v| v as f32),
                    scale: v.get("scale").and_then(float).unwrap_or(1.0).clamp(0.5, 3.0) as f32,
                    options: v.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    let simulate = w.and_then(|w| w.get("simulate")).and_then(|v| v.as_str()).unwrap_or("live").trim().to_ascii_lowercase();
    Ok(Settings {
        image,
        fps: root.get("fps").and_then(|v| v.as_integer()).unwrap_or(30).clamp(1, 240) as u32,
        render_scale: root.get("render_scale").and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).unwrap_or(1.0) as f32,
        renderer: renderer(root.get("renderer").and_then(|v| v.as_str())),
        cpu_fps: root.get("cpu_fps").and_then(|v| v.as_integer()).unwrap_or(10).clamp(1, 240) as u32,
        pause_on_fullscreen: root.get("pause_on_fullscreen").and_then(|v| v.as_bool()).unwrap_or(true),
        effects,
        weather: weather_cfg,
        images,
        widget,
        light,
        piano,
        notes,
        performance,
        sound,
        plugins,
        simulate,
    })
}

/// `renderer`: "cpu" draws on the processor; anything else (or nothing) on the graphics chip.
fn renderer(v: Option<&str>) -> String {
    match v.map(|s| s.trim().to_ascii_lowercase()) {
        Some(s) if s == "cpu" => s,
        _ => "gpu".into(),
    }
}

/// `[updates] check` (default on). Read straight from the file, so it works even while the rest
/// of the config has an error. A missing or unreadable file counts as on.
pub fn updates_enabled(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|root| root.get("updates")?.get("check")?.as_bool())
        .unwrap_or(true)
}

/// `piano-samples` next to the config, or in a folder above the exe (the repo layout keeps it
/// in crates/desktop, the exe in target/).
fn find_samples(cfg_dir: &Path) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    std::iter::once(cfg_dir)
        .chain(exe.iter().flat_map(|e| e.ancestors().skip(1).take(5)))
        .flat_map(|d| [d.join("piano-samples"), d.join("crates").join("desktop").join("piano-samples")])
        .find(|d| d.is_dir())
}

pub fn load_defaults() -> Settings {
    Settings { image: None, fps: 30, render_scale: 1.0, renderer: "gpu".into(), cpu_fps: 10, pause_on_fullscreen: true, effects: Effects::default(), weather: WeatherCfg::default(),
        images: ImagesCfg { night: None, horizon: None, dawn: None, day: None, dusk: None, mask: None, mode: "auto".into(), timelapse: 0.0, dawn_minutes: 60.0, dusk_minutes: 60.0 },
        light: LightCfg { amount: 1.0, weather_amount: 1.0, overrides: toml::Table::new(), tone: toml::Table::new() },
        widget: WidgetCfg { enabled: false, corner: "top-right".into(), margin: 32.0, scale: 1.0, monitor: 0, collapsed: false },
        piano: PianoCfg::default(),
        notes: NotesCfg::default(),
        performance: PerformanceCfg::default(),
        sound: SoundCfg::default(),
        plugins: Vec::new(),
        simulate: "live".into(),
    }
}

#[cfg(test)]
mod weather_look_tests {
    fn fx(cfg: &str, sim: usize) -> super::Effects {
        let dir = std::env::temp_dir().join(format!("rwall-look-{sim}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("wallpaper.toml");
        std::fs::write(&p, cfg).unwrap();
        let w = crate::weather::synth(sim, None, true);
        super::load(&p, Some(&w)).unwrap().effects
    }

    #[test]
    fn rain_look_sweep_turns_off() {
        let rain = crate::weather::SIMS.iter().position(|s| *s == "rain").unwrap();
        let storm = crate::weather::SIMS.iter().position(|s| *s == "storm").unwrap();
        let cfg = "preset = \"fireflies\"
[presets.rain]
sweep = 0.0
[presets.storm]
sweep = 0.0
";
        for sim in [rain, storm] {
            let e = fx(cfg, sim);
            assert_eq!((e.heat, e.sweep), (0.0, 0.0), "{}", crate::weather::SIMS[sim]);
        }
    }

    /// No built-in weather look bends the whole picture any more: rain shows as raindrop
    /// rings on the ponds, not as a wavy screen.
    #[test]
    fn weather_looks_dont_distort() {
        for sim in 1..crate::weather::SIMS.len() {
            let dir = std::env::temp_dir().join(format!("rwall-plain-look-{sim}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let p = dir.join("wallpaper.toml");
            std::fs::write(&p, "preset = \"fireflies\"\n").unwrap();
            let e = super::load(&p, Some(&crate::weather::synth(sim, None, true))).unwrap().effects;
            assert_eq!(e.heat, 0.0, "{}", crate::weather::SIMS[sim]);
        }
        // picked on the widget, rain blows hard and a storm harder still
        let wind = |name: &str| {
            let sim = crate::weather::SIMS.iter().position(|s| *s == name).unwrap();
            let p = std::env::temp_dir().join(format!("rwall-plain-look-{sim}-{}", std::process::id())).join("wallpaper.toml");
            super::load(&p, Some(&crate::weather::synth(sim, None, true))).unwrap().effects.wind.abs()
        };
        assert!(wind("rain") >= 1.3 && wind("storm") > wind("rain") && wind("clear") < 0.5, "rain {} storm {}", wind("rain"), wind("storm"));
    }
}

#[cfg(test)]
mod renderer_tests {
    fn load(name: &str, cfg: &str) -> super::Settings {
        let dir = std::env::temp_dir().join(format!("rwall-renderer-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("wallpaper.toml");
        std::fs::write(&p, cfg).unwrap();
        super::load(&p, None).unwrap()
    }

    #[test]
    fn old_files_draw_on_the_graphics_chip() {
        let s = load("old", "fps = 20\n");
        assert_eq!((s.renderer.as_str(), s.cpu_fps), ("gpu", 10));
        assert_eq!(super::load_defaults().renderer, "gpu");
    }

    #[test]
    fn renderer_is_read_loosely() {
        assert_eq!(load("cpu", "renderer = \" CPU \"\ncpu_fps = 10\n").renderer, "cpu");
        assert_eq!(load("cpu-fps", "renderer = \"cpu\"\ncpu_fps = 10\n").cpu_fps, 10);
        assert_eq!(load("junk", "renderer = \"warp\"\n").renderer, "gpu");
        assert_eq!(load("number", "renderer = 1\n").renderer, "gpu");
    }
}
