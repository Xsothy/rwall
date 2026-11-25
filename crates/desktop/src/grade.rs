//! "Light" over the course of a day: which pictures to show (dawn/day/dusk/night)
//! and how to colour them (blue hour, golden hour, clouds, rain...).
//! Times are minutes after local midnight; everything is anchored to the real
//! sunrise/sunset so it shifts with the seasons.
use crate::config::{LightCfg, WeatherNow};

/// Colour adjustment applied over the picture. NEUTRAL leaves it untouched.
#[derive(Clone, Copy, Debug)]
pub struct Grade {
    pub mul: [f32; 3],
    pub exposure: f32,
    pub contrast: f32,
    pub sat: f32,
    pub haze: f32,
    /// Shadows / Highlights: shadows, highlights (-1..1), tonal width, local (0..1)
    pub tone: [f32; 4],
    /// cloud shadows drifting over the land: share of the picture in shade (0..1), darkness
    pub cloud_shadow: [f32; 2],
}

impl Grade {
    pub const NEUTRAL: Grade = Grade { mul: [1.0; 3], exposure: 1.0, contrast: 1.0, sat: 1.0, haze: 0.0, tone: [0.0, 0.0, 0.5, 0.6], cloud_shadow: [0.5, 0.0] };

    /// `tint` shifts hue without changing brightness; `strength` 0..1.
    fn new(tint: [f32; 3], strength: f32, exposure: f32, contrast: f32, sat: f32) -> Grade {
        let lum = (0.299 * tint[0] + 0.587 * tint[1] + 0.114 * tint[2]).max(0.01);
        let mul = tint.map(|c| 1.0 + (c / lum - 1.0) * strength);
        Grade { mul, exposure, contrast, sat, ..Grade::NEUTRAL }
    }

    fn lerp(a: Grade, b: Grade, t: f32) -> Grade {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Grade {
            mul: [l(a.mul[0], b.mul[0]), l(a.mul[1], b.mul[1]), l(a.mul[2], b.mul[2])],
            exposure: l(a.exposure, b.exposure),
            contrast: l(a.contrast, b.contrast),
            sat: l(a.sat, b.sat),
            haze: l(a.haze, b.haze),
            tone: [l(a.tone[0], b.tone[0]), l(a.tone[1], b.tone[1]), l(a.tone[2], b.tone[2]), l(a.tone[3], b.tone[3])],
            cloud_shadow: [l(a.cloud_shadow[0], b.cloud_shadow[0]), l(a.cloud_shadow[1], b.cloud_shadow[1])],
        }
    }

    /// Fade toward neutral (`k` = 0) or exaggerate (`k` > 1).
    fn scaled(self, k: f32) -> Grade {
        Grade::lerp(Grade::NEUTRAL, self, k)
    }

    fn tint(&mut self, tint: [f32; 3], strength: f32) {
        let t = Grade::new(tint, strength, 1.0, 1.0, 1.0);
        for i in 0..3 {
            self.mul[i] *= t.mul[i];
        }
    }
}

#[derive(Clone, Copy)]
enum At {
    Rise(f32),
    Set(f32),
    Noon,
}

/// Built-in moments: name, anchor, tint, strength, exposure, contrast, saturation.
const MOMENTS: &[(&str, At, &str, f32, f32, f32, f32)] = &[
    ("night", At::Rise(-90.0), "#ffffff", 0.0, 1.0, 1.0, 1.0),
    ("blue_dawn", At::Rise(-35.0), "#5f7cd0", 0.55, 0.8, 0.95, 0.8),
    ("sunrise", At::Rise(5.0), "#ff9f80", 0.6, 0.95, 1.02, 1.1),
    ("morning", At::Rise(90.0), "#ffe8c8", 0.2, 1.0, 1.0, 1.05),
    ("midday", At::Noon, "#ffffff", 0.0, 1.0, 1.0, 1.0),
    ("golden", At::Set(-70.0), "#ff9a3c", 0.65, 1.0, 1.08, 1.25),
    ("sunset", At::Set(-5.0), "#ff5a2a", 0.75, 0.85, 1.08, 1.2),
    ("blue_dusk", At::Set(35.0), "#6a58b8", 0.6, 0.72, 0.95, 0.85),
    ("night", At::Set(90.0), "#ffffff", 0.0, 1.0, 1.0, 1.0),
];

/// Built-in moments for the settings window: name, tint, strength, exposure, contrast, saturation.
pub(crate) fn moment_defaults() -> Vec<(&'static str, &'static str, f32, f32, f32, f32)> {
    let mut out: Vec<(&'static str, &'static str, f32, f32, f32, f32)> = Vec::new();
    for &(name, _, tint, strength, exposure, contrast, sat) in MOMENTS {
        if !out.iter().any(|m| m.0 == name) {
            out.push((name, tint, strength, exposure, contrast, sat));
        }
    }
    out
}

fn hex(s: &str) -> [f32; 3] {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Find the two keys around `t` and how far between them we are.
fn between<T: Copy>(keys: &[(f32, T)], t: f32) -> (T, T, f32) {
    let (first, last) = (keys[0], keys[keys.len() - 1]);
    if t <= first.0 || t >= last.0 {
        return (last.1, last.1, 0.0);
    }
    let i = keys.windows(2).position(|w| t >= w[0].0 && t < w[1].0).unwrap_or(0);
    let (a, b) = (keys[i], keys[i + 1]);
    (a.1, b.1, smooth((t - a.0) / (b.0 - a.0).max(1e-3)))
}

/// Picture weights [night, dawn, day, dusk] at time `t`. The dawn/dusk pictures are held at
/// full strength for `hold` = (dawn, dusk) minutes centred on sunrise/sunset, with ~1 h fades.
pub fn picture_weights(t: f32, rise: f32, set: f32, hold: (f32, f32)) -> [f32; 4] {
    const NIGHT: usize = 0;
    const DAWN: usize = 1;
    const DAY: usize = 2;
    const DUSK: usize = 3;
    let (dh, kh) = (hold.0 / 2.0, hold.1 / 2.0);
    let keys = [
        (rise - dh - 50.0, NIGHT), (rise - dh, DAWN), (rise + dh, DAWN), (rise + dh + 60.0, DAY),
        (set - kh - 60.0, DAY), (set - kh, DUSK), (set + kh, DUSK), (set + kh + 50.0, NIGHT),
    ];
    let (a, b, f) = between(&keys, t);
    let mut w = [0.0; 4];
    w[a] += 1.0 - f;
    w[b] += f;
    w
}

/// Time-of-day colour at `t`, with `[light.<moment>]` overrides applied.
fn time_grade(t: f32, rise: f32, set: f32, cfg: &LightCfg) -> Grade {
    let keys: Vec<(f32, Grade)> = MOMENTS
        .iter()
        .map(|&(name, at, tint, strength, exposure, contrast, sat)| {
            let o = cfg.overrides.get(name).and_then(|v| v.as_table());
            let num = |k: &str, d: f32| o.and_then(|o| o.get(k)).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).map_or(d, |v| v as f32);
            let tint = o.and_then(|o| o.get("tint")).and_then(|v| v.as_str()).unwrap_or(tint);
            let time = match at {
                At::Rise(m) => rise + m,
                At::Set(m) => set + m,
                At::Noon => (rise + set) / 2.0,
            };
            let g = Grade::new(hex(tint), num("strength", strength), num("exposure", exposure), num("contrast", contrast), num("saturation", sat));
            (time, g)
        })
        .collect();
    let (a, b, f) = between(&keys, t);
    Grade::lerp(a, b, f)
}

/// Built-in Shadows / Highlights per weather (percent, like Photoshop):
/// condition, shadows, highlights, tonal width, local, strength at night.
/// Bad weather pulls the sunlit areas down instead of darkening everything, and does
/// much less at night, when the picture is already dark. These are for an even dim, used
/// when there are no cloud-shadow patches (pictures with sky); see PATCHY.
pub(crate) const TONES: &[(&str, f32, f32, f32, f32, f32)] = &[
    ("cloudy", -15.0, -90.0, 95.0, 60.0, 30.0),
    ("rain", -25.0, -100.0, 100.0, 60.0, 25.0),
    ("storm", -35.0, -100.0, 100.0, 60.0, 30.0),
    ("fog", 0.0, -30.0, 60.0, 60.0, 50.0),
    ("snow", 10.0, 0.0, 50.0, 60.0, 50.0),
];

/// Lighter overall dim where cloud-shadow patches do part of the darkening (pictures with
/// little or no sky): condition, shadows, highlights, tonal width.
const PATCHY: &[(&str, f32, f32, f32)] = &[
    ("cloudy", -5.0, -30.0, 80.0),
    ("rain", -12.0, -85.0, 85.0),
    ("storm", -18.0, -95.0, 90.0),
];

/// How much cloud-shadow patches are used (0..1): `[light] cloud_shadow_mode` "on" / "off",
/// or "auto": on for pictures without sky, off where sky shows (a shadow in the sky looks
/// wrong). `sky` per night/dawn/day/dusk picture (1 = it has sky), `w` the picture weights.
pub(crate) fn patches(cfg: &LightCfg, w: [f32; 4], sky: [f32; 4]) -> f32 {
    match cfg.cloud_shadow_mode.as_str() {
        "on" => 1.0,
        "off" => 0.0,
        _ => (1.0 - (0..4).map(|i| w[i] * sky[i]).sum::<f32>()).clamp(0.0, 1.0),
    }
}

/// Cloud shadows for `cover` (0..1) of the sky: a few passing patches under a few clouds,
/// most of the land under broken cloud, and under full overcast they merge into the even
/// dim that Shadows / Highlights gives. Sunlight only: none at night, none in fog.
pub(crate) fn cloud_shadows(cover: f32, cond: &str, day: f32, amount: f32) -> [f32; 2] {
    if cond == "fog" || amount <= 0.0 {
        return [0.5, 0.0];
    }
    let c = cover.clamp(0.0, 1.0);
    let shade = (0.05 + 0.9 * c).min(0.95);
    // distinct shadows: grow from ~10 % cover, strongest around 50-80 %, fade towards overcast
    let distinct = smooth((c - 0.08) / 0.3) * (1.0 - 0.65 * smooth((c - 0.8) / 0.2));
    [shade, 0.32 * distinct * day.clamp(0.0, 1.0) * amount]
}

/// `[tone.<condition>]` over the built-in values, scaled by `k` and by how much of the
/// night picture is showing (`night_w`). `patch` = how much cloud-shadow patches are used.
fn tone_for(cfg: &LightCfg, cond: &str, k: f32, night_w: f32, patch: f32) -> Option<[f32; 4]> {
    let mut base = TONES.iter().find(|t| t.0 == cond).copied().unwrap_or((cond, 0.0, 0.0, 50.0, 60.0, 30.0));
    if let Some(p) = PATCHY.iter().find(|t| t.0 == cond) {
        let l = |a: f32, b: f32| a + (b - a) * patch;
        (base.1, base.2, base.3) = (l(base.1, p.1), l(base.2, p.2), l(base.3, p.3));
    }
    let o = cfg.tone.get(cond).and_then(|v| v.as_table());
    if o.is_none() && !TONES.iter().any(|t| t.0 == cond) {
        return None;
    }
    let num = |key: &str, d: f32| o.and_then(|o| o.get(key)).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).map_or(d, |v| v as f32);
    let night = num("night", base.5).clamp(0.0, 100.0) / 100.0;
    let k = k * (1.0 - night_w + night_w * night);
    Some([
        num("shadows", base.1).clamp(-100.0, 100.0) / 100.0 * k,
        num("highlights", base.2).clamp(-100.0, 100.0) / 100.0 * k,
        num("tone", base.3).clamp(0.0, 100.0) / 100.0,
        num("local", base.4).clamp(0.0, 100.0) / 100.0,
    ])
}

/// Clouds dull and cool the light (and weaken a golden hour), fog hazes it. How dark bad
/// weather gets comes from Shadows / Highlights (`tone_for`), not from exposure.
fn weather_grade(g: &mut Grade, w: &WeatherNow, cfg: &LightCfg, night_w: f32, patch: f32) {
    let amount = cfg.weather_amount;
    // the grey of bad weather is halved at night, so warm windows and lanterns keep their colour
    let day = 1.0 - 0.5 * night_w;
    let cloud = (w.cloud_cover / 100.0).clamp(0.0, 1.0) * amount;
    *g = Grade { mul: Grade::lerp(Grade::NEUTRAL, *g, 1.0 - 0.35 * cloud).mul, ..*g };
    g.sat *= 1.0 - 0.05 * cloud;
    g.tint([0.85, 0.9, 1.0], 0.15 * cloud);
    let cond = w.cond;
    let k = match cond {
        "cloudy" => cloud,
        "rain" => (0.5 + 0.5 * (w.rain_mm_h / 8.0).clamp(0.0, 1.0)) * amount,
        _ => amount,
    };
    g.cloud_shadow = cloud_shadows(w.cloud_cover / 100.0, cond, 1.0 - night_w, cfg.cloud_shadows * amount * patch);
    if let Some(t) = tone_for(cfg, cond, k, night_w, patch) {
        g.tone = t;
    }
    match w.cond {
        "rain" => {
            let r = (w.rain_mm_h / 8.0).clamp(0.25, 1.0) * amount;
            g.sat *= 1.0 - 0.08 * r * day;
            g.tint([0.75, 0.85, 1.0], 0.25 * r * day);
        }
        "storm" => {
            g.sat *= 1.0 - 0.12 * amount * day;
            g.tint([0.7, 0.78, 0.95], 0.35 * amount * day);
        }
        "fog" => {
            g.haze += 0.16 * amount;
            g.contrast *= 1.0 - 0.12 * amount;
            g.sat *= 1.0 - 0.1 * amount;
        }
        _ => {}
    }
}

/// How much of its own sunrise / sunset light a dawn (slot 1) or dusk (slot 3) picture has:
/// 0.75 for a cool, neutral picture, up to 1.0 for one that's already warm (see `light`).
pub fn picture_light(img: &image::RgbaImage, slot: usize) -> f32 {
    let small = image::imageops::thumbnail(img, 64, 36);
    let n = (small.width() * small.height()).max(1) as f32;
    let warmth = small.pixels().map(|p| p[0] as f32 - p[2] as f32).sum::<f32>() / n / 255.0;
    // warmth (red minus blue) a painted sunrise / sunset usually has
    let target = if slot == 1 { 0.14 } else { 0.16 };
    0.75 + 0.25 * (warmth / target).clamp(0.0, 1.0)
}

/// Everything the renderer needs for time `t`. Per night/dawn/day/dusk picture:
/// `own_light` 0 = no picture there (a stand-in is shown), else how much of its own light it
/// carries (`picture_light`); `sky` 1 = it shows sky (no cloud-shadow patches in auto mode).
pub fn light(t: f32, rise: f32, set: f32, hold: (f32, f32), cfg: &LightCfg, weather: Option<&WeatherNow>, own_light: [f32; 4], sky: [f32; 4]) -> ([f32; 4], Grade) {
    let w = picture_weights(t, rise, set, hold);
    // A painted dawn/dusk picture already has its sunrise/sunset colours: tint it at most 25 %,
    // and not at all when it's already warm (AI pictures usually are), so it never doubles up.
    let own = w[1] * own_light[1] + w[3] * own_light[3];
    let mut g = time_grade(t, rise, set, cfg).scaled(cfg.amount * (1.0 - own));
    if let Some(weather) = weather {
        weather_grade(&mut g, weather, cfg, w[0], patches(cfg, w, sky));
    }
    (w, g)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(tone: &str) -> LightCfg {
        LightCfg { amount: 1.0, weather_amount: 1.0, cloud_shadows: 1.0, cloud_shadow_mode: "auto".into(), overrides: toml::Table::new(), tone: tone.parse().unwrap() }
    }

    #[test]
    fn auto_patches_only_without_sky() {
        let c = cfg("");
        let day = [0.0, 0.0, 1.0, 0.0];
        assert_eq!(patches(&c, day, [0.0; 4]), 1.0); // cottage: no sky -> patches
        assert_eq!(patches(&c, day, [0.0, 0.0, 1.0, 0.0]), 0.0); // forest day: sky -> even dim
        assert_eq!(patches(&c, [0.0, 0.0, 0.5, 0.5], [0.0, 0.0, 1.0, 0.0]), 0.5); // blending pictures
        let on = LightCfg { cloud_shadow_mode: "on".into(), ..cfg("") };
        let off = LightCfg { cloud_shadow_mode: "off".into(), ..cfg("") };
        assert_eq!((patches(&on, day, [1.0; 4]), patches(&off, day, [0.0; 4])), (1.0, 0.0));
        // with patches the overall dim is lighter, so it never doubles up
        let even = tone_for(&c, "cloudy", 1.0, 0.0, 0.0).unwrap();
        let patchy = tone_for(&c, "cloudy", 1.0, 0.0, 1.0).unwrap();
        assert!(even[1] < patchy[1] && (patchy[1] + 0.30).abs() < 1e-6, "{even:?} {patchy:?}");
        // in a picture with sky there are no cloud shadows at all
        let mut wn = crate::weather::synth(2, None, true);
        wn.cloud_cover = 50.0;
        let (_, g) = light(720.0, 360.0, 1080.0, (60.0, 60.0), &c, Some(&wn), [1.0; 4], [1.0; 4]);
        assert_eq!(g.cloud_shadow[1], 0.0);
        let (_, g) = light(720.0, 360.0, 1080.0, (60.0, 60.0), &c, Some(&wn), [1.0; 4], [0.0; 4]);
        assert!(g.cloud_shadow[1] > 0.2);
    }

    #[test]
    fn cloud_shadows_follow_the_cover() {
        let at = |c: f32| cloud_shadows(c, "cloudy", 1.0, 1.0);
        // clear sky: nothing; a few clouds: a little; scattered/broken: clear patches; overcast: softer
        assert!(at(0.0)[1] < 0.01);
        assert!(at(0.2)[1] > 0.05 && at(0.2)[1] < at(0.5)[1]);
        assert!(at(0.5)[1] > 0.25 && at(0.75)[1] > 0.25);
        assert!(at(1.0)[1] < at(0.75)[1] * 0.5);
        // more cover = more of the land in shade
        assert!(at(0.2)[0] < at(0.45)[0] && at(0.45)[0] < at(0.75)[0]);
        // none at night, none in fog, off when turned off
        assert_eq!(cloud_shadows(0.5, "cloudy", 0.0, 1.0)[1], 0.0);
        assert_eq!(cloud_shadows(0.5, "fog", 1.0, 1.0)[1], 0.0);
        assert_eq!(cloud_shadows(0.5, "cloudy", 1.0, 0.0)[1], 0.0);
    }

    #[test]
    fn storm_is_gentler_at_night_and_configurable() {
        let c = cfg("");
        let day = tone_for(&c, "storm", 1.0, 0.0, 0.0).unwrap();
        let night = tone_for(&c, "storm", 1.0, 1.0, 0.0).unwrap();
        assert!(day[1] < -0.5 && night[1] > day[1] * 0.4);
        // [tone.storm] overrides, night = 0 switches it off at night
        let c = cfg("[storm]\nhighlights = -80\nnight = 0\n");
        assert_eq!(tone_for(&c, "storm", 1.0, 0.0, 0.0).unwrap()[1], -0.8);
        assert_eq!(tone_for(&c, "storm", 1.0, 1.0, 0.0).unwrap()[1], 0.0);
        // clear weather: nothing
        assert!(tone_for(&cfg(""), "clear_day", 1.0, 0.0, 0.0).is_none());
    }

    #[test]
    fn dawn_and_dusk_are_held() {
        let (rise, set, hold) = (353.0, 1054.0, (60.0, 60.0)); // 05:53 / 17:34
        // fully dawn for the whole hour around sunrise, fully dusk around sunset
        for dt in [-29.0, 0.0, 29.0] {
            assert_eq!(picture_weights(rise + dt, rise, set, hold)[1], 1.0);
            assert_eq!(picture_weights(set + dt, rise, set, hold)[3], 1.0);
        }
        // plain night / day well outside the windows
        assert_eq!(picture_weights(rise - 90.0, rise, set, hold)[0], 1.0);
        assert_eq!(picture_weights(rise + 95.0, rise, set, hold)[2], 1.0);
        assert_eq!(picture_weights(set + 90.0, rise, set, hold)[0], 1.0);
        // weights always sum to 1
        for t in (0..1440).step_by(7) {
            let w = picture_weights(t as f32, rise, set, hold);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        }
    }
}

#[cfg(test)]
mod picture_light_tests {
    use super::*;

    #[test]
    fn warm_dawn_and_dusk_pictures_get_no_extra_tint() {
        let fill = |r: u8, g: u8, b: u8| image::RgbaImage::from_pixel(64, 36, image::Rgba([r, g, b, 255]));
        // the enchanted-forest dusk (110, 83, 49): already warm, so no tint on top
        assert_eq!(picture_light(&fill(110, 83, 49), 3), 1.0);
        // a neutral / cool picture keeps today's gentle 25 % tint
        assert_eq!(picture_light(&fill(112, 110, 106), 1), 0.75 + 0.25 * (6.0 / 255.0 / 0.14));
        assert_eq!(picture_light(&fill(60, 80, 120), 1), 0.75);
        // at sunset, a warm painted dusk picture is shown as it is
        let cfg = crate::config::load_defaults().light;
        let (_, g) = light(1080.0, 360.0, 1080.0, (60.0, 60.0), &cfg, None, [1.0, 1.0, 1.0, 1.0], [0.0; 4]);
        assert!(g.mul.iter().all(|m| (m - 1.0).abs() < 1e-4) && (g.exposure - 1.0).abs() < 1e-4, "{g:?}");
        // a cool one still gets a gentle sunset tint (red up, blue down)
        let (_, g) = light(1080.0, 360.0, 1080.0, (60.0, 60.0), &cfg, None, [1.0, 0.75, 1.0, 0.75], [0.0; 4]);
        assert!(g.mul[0] > 1.05 && g.mul[2] < 0.95, "{g:?}");
    }
}
