//! Weather panel. Drawn on the CPU into a small premultiplied RGBA image only
//! when its contents change; the GPU just pastes it on top every frame.
//! Uses the fonts that ship with Windows, so nothing is bundled.
use crate::config::WeatherNow;
use crate::grade::picture_weights;
use fontdue::{Font, FontSettings};
use image::RgbaImage;

pub struct Fonts {
    regular: Font,
    semibold: Font,
    symbol: Font,
}

impl Fonts {
    pub fn load() -> Result<Self, String> {
        let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
        let load = |name: &str| -> Result<Font, String> {
            let bytes = std::fs::read(format!("{dir}{name}")).map_err(|e| format!("font {name}: {e}"))?;
            Font::from_bytes(bytes, FontSettings::default()).map_err(|e| format!("font {name}: {e}"))
        };
        Ok(Self { regular: load("segoeui.ttf")?, semibold: load("seguisb.ttf")?, symbol: load("seguisym.ttf")? })
    }
}

pub struct Data<'a> {
    pub place: &'a str,
    pub now: Option<&'a WeatherNow>,
    pub weather_on: bool,
    /// time shown on the timeline (minutes after midnight), and whether it's the live time
    pub time: f32,
    pub live: bool,
    pub live_time: f32,
    pub sunrise: f32,
    pub sunset: f32,
    /// time-lapse speed (0 = off)
    pub lapse: f32,
    /// index into weather::SIMS (0 = live)
    pub sim: usize,
    pub collapsed: bool,
    /// `[sound] enabled`: the sound button shows On or Off
    pub sound: bool,
    /// dawn / dusk hold minutes (for colouring the timeline like the wallpaper)
    pub hold: (f32, f32),
    /// a newer RWall is out: a small dot that opens Settings on the Updates page
    pub update: bool,
}

pub enum HitKind {
    /// back to live time
    Live,
    /// 24 h bar: x within [x, x + w] maps to 00:00 .. 24:00
    Timeline,
    /// cycle the time-lapse speed
    Lapse,
    /// shrink to the small pill / open it again
    Collapse,
    Expand,
    /// force a weather look (index into weather::SIMS, 0 = live)
    Weather(usize),
    /// switch the weather and time-of-day sounds on or off
    Sound,
    /// the "update ready" dot: open Settings on the Updates page
    Update,
}

/// Clickable area in widget pixels.
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: HitKind,
}

fn hhmm(t: f32) -> String {
    let m = t.rem_euclid(1440.0).round() as i32 % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

#[derive(Clone, Copy)]
pub(crate) enum Face {
    Regular,
    Semibold,
}

pub(crate) type Rgba = [f32; 4];
pub(crate) const WHITE: Rgba = [1.0, 1.0, 1.0, 0.95];
pub(crate) const DIM: Rgba = [1.0, 1.0, 1.0, 0.62];
pub(crate) const WARM: Rgba = [1.0, 0.86, 0.5, 1.0];
pub(crate) const LINE: Rgba = [1.0, 1.0, 1.0, 0.12];
/// the "update ready" dot
const UPDATE_DOT: Rgba = [0.42, 0.78, 1.0, 1.0];

/// Drawing surface in "design units"; `s` converts them to device pixels.
pub(crate) struct Canvas<'f> {
    pub img: RgbaImage,
    fonts: &'f Fonts,
    s: f32,
}

impl<'f> Canvas<'f> {
    /// Empty canvas of `w` x `h` design units at device scale `s`.
    pub fn new(w: f32, h: f32, fonts: &'f Fonts, s: f32) -> Self {
        Self { img: RgbaImage::new((w * s).ceil() as u32, (h * s).ceil() as u32), fonts, s }
    }

    /// The face's font if it has the glyph, else Segoe UI Symbol (weather icons).
    fn font(&self, face: Face, ch: char) -> &'f Font {
        let fonts: &'f Fonts = self.fonts;
        let primary = match face {
            Face::Regular => &fonts.regular,
            Face::Semibold => &fonts.semibold,
        };
        if primary.lookup_glyph_index(ch) != 0 || fonts.symbol.lookup_glyph_index(ch) == 0 { primary } else { &fonts.symbol }
    }

    pub fn width(&self, face: Face, text: &str, px: f32) -> f32 {
        text.chars().map(|ch| self.font(face, ch).metrics(ch, px * self.s).advance_width).sum::<f32>() / self.s
    }

    /// Draw `text` with its baseline at `y`; returns the x where it ends.
    pub fn text(&mut self, face: Face, text: &str, x: f32, y: f32, px: f32, col: Rgba) -> f32 {
        let mut pen = x * self.s;
        let base = y * self.s;
        for ch in text.chars() {
            let (m, cov) = self.font(face, ch).rasterize(ch, px * self.s);
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (base - m.height as f32 - m.ymin as f32).round() as i32;
            for row in 0..m.height {
                for colx in 0..m.width {
                    let a = cov[row * m.width + colx] as f32 / 255.0;
                    if a > 0.0 {
                        self.blend(gx + colx as i32, gy + row as i32, a, col);
                    }
                }
            }
            pen += m.advance_width;
        }
        pen / self.s
    }

    pub fn text_right(&mut self, face: Face, text: &str, right: f32, y: f32, px: f32, col: Rgba) {
        let w = self.width(face, text, px);
        self.text(face, text, right - w, y, px, col);
    }

    pub fn text_center(&mut self, face: Face, text: &str, cx: f32, y: f32, px: f32, col: Rgba) {
        let w = self.width(face, text, px);
        self.text(face, text, cx - w / 2.0, y, px, col);
    }

    /// Anti-aliased rounded rectangle.
    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: Rgba) {
        let (x, y, w, h, r) = (x * self.s, y * self.s, w * self.s, h * self.s, r * self.s);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        for py in y.floor() as i32..(y + h).ceil() as i32 {
            for px in x.floor() as i32..(x + w).ceil() as i32 {
                // signed distance to the rounded box, sampled at the pixel centre
                let qx = (px as f32 + 0.5 - cx).abs() - (w / 2.0 - r);
                let qy = (py as f32 + 0.5 - cy).abs() - (h / 2.0 - r);
                let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
                let a = (0.5 - d).clamp(0.0, 1.0);
                if a > 0.0 {
                    self.blend(px, py, a, col);
                }
            }
        }
    }

    pub fn hline(&mut self, x: f32, y: f32, w: f32, col: Rgba) {
        self.rrect(x, y, w, 1.0 / self.s.max(1.0), 0.0, col);
    }

    /// Anti-aliased filled circle.
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, col: Rgba) {
        self.rrect(cx - r, cy - r, 2.0 * r, 2.0 * r, r, col);
    }

    /// Anti-aliased circle outline `width` thick, centred on radius `r`.
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, width: f32, col: Rgba) {
        let (cx, cy, r, hw) = (cx * self.s, cy * self.s, r * self.s, (width * self.s / 2.0).max(0.5));
        let o = r + hw + 1.0;
        for py in (cy - o).floor() as i32..(cy + o).ceil() as i32 {
            for px in (cx - o).floor() as i32..(cx + o).ceil() as i32 {
                let d = ((px as f32 + 0.5 - cx).hypot(py as f32 + 0.5 - cy) - r).abs() - hw;
                let a = (0.5 - d).clamp(0.0, 1.0);
                if a > 0.0 {
                    self.blend(px, py, a, col);
                }
            }
        }
    }

    /// Anti-aliased line `width` thick with round ends.
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, col: Rgba) {
        let s = self.s;
        let (ax, ay, bx, by, hw) = (x1 * s, y1 * s, x2 * s, y2 * s, (width * s / 2.0).max(0.5));
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let (x0, x1p) = (ax.min(bx) - hw - 1.0, ax.max(bx) + hw + 1.0);
        let (y0, y1p) = (ay.min(by) - hw - 1.0, ay.max(by) + hw + 1.0);
        for py in y0.floor() as i32..y1p.ceil() as i32 {
            for px in x0.floor() as i32..x1p.ceil() as i32 {
                let (qx, qy) = (px as f32 + 0.5 - ax, py as f32 + 0.5 - ay);
                let t = ((qx * dx + qy * dy) / len2).clamp(0.0, 1.0);
                let d = (qx - dx * t).hypot(qy - dy * t) - hw;
                let a = (0.5 - d).clamp(0.0, 1.0);
                if a > 0.0 {
                    self.blend(px, py, a, col);
                }
            }
        }
    }

    /// Draws `pic` (already `cover`ed to its device size) with its top left at (x, y) design
    /// units and corners rounded by `r`.
    pub fn picture(&mut self, pic: &RgbaImage, x: f32, y: f32, r: f32) {
        let (ox, oy) = ((x * self.s).round() as i32, (y * self.s).round() as i32);
        let (w, h, r) = (pic.width() as f32, pic.height() as f32, r * self.s);
        for (px, py, p) in pic.enumerate_pixels() {
            let qx = (px as f32 + 0.5 - w / 2.0).abs() - (w / 2.0 - r);
            let qy = (py as f32 + 0.5 - h / 2.0).abs() - (h / 2.0 - r);
            let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 && p[3] > 0 {
                let col = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0, p[3] as f32 / 255.0];
                self.blend(ox + px as i32, oy + py as i32, cov, col);
            }
        }
    }

    /// Premultiplied "over" blend of `col` at coverage `cov`.
    fn blend(&mut self, x: i32, y: i32, cov: f32, col: Rgba) {
        if x < 0 || y < 0 || x >= self.img.width() as i32 || y >= self.img.height() as i32 {
            return;
        }
        let a = col[3] * cov;
        let p = self.img.get_pixel_mut(x as u32, y as u32);
        for i in 0..3 {
            p[i] = (col[i] * a * 255.0 + p[i] as f32 * (1.0 - a)).round().min(255.0) as u8;
        }
        p[3] = (a * 255.0 + p[3] as f32 * (1.0 - a)).round().min(255.0) as u8;
    }
}

/// `src` scaled to fill `w` x `h` pixels, keeping its shape: the overflow is cut off evenly
/// on both sides (like CSS `object-fit: cover`).
pub(crate) fn cover(src: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (sw, sh) = (src.width().max(1) as f32, src.height().max(1) as f32);
    let k = (w as f32 / sw).max(h as f32 / sh);
    let (cw, ch) = ((w as f32 / k).round().clamp(1.0, sw) as u32, (h as f32 / k).round().clamp(1.0, sh) as u32);
    let (cx, cy) = ((src.width() - cw) / 2, (src.height() - ch) / 2);
    let crop = image::imageops::crop_imm(src, cx, cy, cw, ch).to_image();
    image::imageops::resize(&crop, w, h, image::imageops::FilterType::CatmullRom)
}

fn icon(code: i64, day: bool) -> char {
    match code {
        0 | 1 => if day { '\u{2600}' } else { '\u{263E}' }, // ☀ ☾
        2 => if day { '\u{26C5}' } else { '\u{2601}' },     // ⛅ ☁
        3 => '\u{2601}',                                     // ☁
        45 | 48 => '\u{2261}',                               // ≡ fog
        51..=67 | 80..=82 => '\u{2602}',                     // ☂
        71..=77 | 85 | 86 => '\u{2744}',                     // ❄
        95..=99 => '\u{26C8}',                               // ⛈
        _ => '\u{2601}',
    }
}

fn describe(code: i64) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing drizzle",
        61 => "Light rain",
        63 => "Rain",
        65 => "Heavy rain",
        66 | 67 => "Freezing rain",
        71..=77 => "Snow",
        80 | 81 => "Showers",
        82 => "Heavy showers",
        85 | 86 => "Snow showers",
        95 => "Thunderstorm",
        96..=99 => "Storm, hail",
        _ => "",
    }
}

/// Top-left of a `size` panel in `corner` (config::CORNERS) of the work area `(left, top,
/// right, bottom)`, `gap` pixels in from its edges. A collapsed pill stays in the same corner.
pub fn place(corner: &str, area: (i32, i32, i32, i32), size: (f32, f32), gap: f32) -> (f32, f32) {
    let (l, t, r, b) = (area.0 as f32, area.1 as f32, area.2 as f32, area.3 as f32);
    let x = if corner.ends_with("right") { r - gap - size.0 } else { l + gap };
    let y = if corner.starts_with("bottom") { b - gap - size.1 } else { t + gap };
    (x.max(l), y.max(t))
}

/// Render the panel at device scale `s`. Returns the image and its click areas.
pub fn draw(fonts: &Fonts, d: &Data, s: f32) -> (RgbaImage, Vec<Hit>) {
    if d.collapsed {
        return draw_pill(fonts, d, s);
    }
    const W: f32 = 320.0;
    const PAD: f32 = 18.0;
    let h = if d.now.is_some() { 340.0 } else { 190.0 };
    let mut c = Canvas { img: RgbaImage::new((W * s).ceil() as u32, (h * s).ceil() as u32), fonts, s };
    c.rrect(0.0, 0.0, W, h, 16.0, [0.06, 0.07, 0.10, 0.58]);
    let mut hits = Vec::new();

    // collapse button, top-right corner
    let (cx0, cy0, cs) = (W - 26.0, 6.0, 20.0);
    c.rrect(cx0, cy0, cs, cs, cs / 2.0, [1.0, 1.0, 1.0, 0.10]);
    c.rrect(cx0 + 6.0, cy0 + cs / 2.0 - 0.75, cs - 12.0, 1.5, 0.75, DIM);
    hits.push(Hit { x: (cx0 - 4.0) * s, y: 0.0, w: (cs + 10.0) * s, h: (cy0 + cs + 4.0) * s, kind: HitKind::Collapse });
    // update dot, just left of the collapse button
    if d.update {
        let (ux, uy) = (cx0 - 13.0, cy0 + cs / 2.0);
        c.circle(ux, uy, 4.0, UPDATE_DOT);
        hits.push(Hit { x: (ux - 9.0) * s, y: 0.0, w: 18.0 * s, h: (cy0 + cs + 4.0) * s, kind: HitKind::Update });
    }

    match d.now {
        Some(n) => {
            c.text(Face::Regular, &icon(n.code, n.is_day).to_string(), PAD, 62.0, 42.0, WARM);
            c.text(Face::Semibold, &format!("{:.0}°", n.temp_c), 74.0, 61.0, 42.0, WHITE);
            c.text_right(Face::Semibold, describe(n.code), W - PAD, 38.0, 15.0, WHITE);
            let place = if n.source.is_empty() { d.place.to_string() } else { format!("{} \u{00B7} {}", d.place, n.source) };
            c.text_right(Face::Regular, &place, W - PAD, 58.0, 13.0, DIM);
            let rain = n.hourly.first().map_or(0.0, |h| h.rain_chance);
            c.text(Face::Regular, &format!("Feels {:.0}°    Humidity {:.0}%", n.feels_c, n.humidity), PAD, 92.0, 13.0, DIM);
            c.text(Face::Regular, &format!("Wind {:.0} km/h    Rain {:.0}%", n.wind_kmh, rain), PAD, 112.0, 13.0, DIM);
            c.hline(PAD, 126.0, W - 2.0 * PAD, LINE);
            let col = (W - 2.0 * PAD) / 6.0;
            for (i, hr) in n.hourly.iter().take(6).enumerate() {
                let cx = PAD + col * (i as f32 + 0.5);
                c.text_center(Face::Regular, &hr.label, cx, 146.0, 12.0, DIM);
                c.text_center(Face::Regular, &icon(hr.code, hr.is_day).to_string(), cx, 172.0, 19.0, WARM);
                c.text_center(Face::Semibold, &format!("{:.0}°", hr.temp_c), cx, 193.0, 13.0, WHITE);
                if hr.rain_chance >= 20.0 {
                    c.text_center(Face::Regular, &format!("{:.0}%", hr.rain_chance), cx, 208.0, 10.0, [0.6, 0.8, 1.0, 0.85]);
                }
            }
            c.hline(PAD, 218.0, W - 2.0 * PAD, LINE);
        }
        None => {
            let (title, sub) = if d.weather_on {
                ("Waiting for weather\u{2026}", "Asking Open-Meteo")
            } else {
                ("Weather is off", "Turn on Live weather in Settings \u{2192} Weather")
            };
            c.text(Face::Semibold, title, PAD, 40.0, 15.0, WHITE);
            c.text(Face::Regular, sub, PAD, 60.0, 12.0, DIM);
        }
    }

    let bottom = h - 40.0; // weather chips live below
    let row = bottom - 70.0;

    // ---- time of day: [Auto] + 24 h timeline you can click/drag to preview ----
    // right to left: [♪ On] [Auto] [Fast] 15:00, then sunrise / sunset on the left
    let (bh, gap) = (24.0, 6.0);
    let by = row;
    // sound button: switches the weather and time-of-day sounds on or off
    let (sw, sx) = (50.0, W - PAD - 50.0);
    c.rrect(sx, by, sw, bh, bh / 2.0, if d.sound { [1.0, 0.86, 0.5, 0.35] } else { [1.0, 1.0, 1.0, 0.08] });
    let label = if d.sound { "\u{266A} On" } else { "\u{266A} Off" };
    c.text_center(if d.sound { Face::Semibold } else { Face::Regular }, label, sx + sw / 2.0, by + 16.5, 12.0, if d.sound { WHITE } else { DIM });
    hits.push(Hit { x: sx * s, y: by * s, w: sw * s, h: bh * s, kind: HitKind::Sound });
    let bw = 48.0;
    let bx = sx - gap - bw;
    c.rrect(bx, by, bw, bh, bh / 2.0, if d.live { [1.0, 1.0, 1.0, 0.24] } else { [1.0, 1.0, 1.0, 0.08] });
    c.text_center(if d.live { Face::Semibold } else { Face::Regular }, "Auto", bx + bw / 2.0, by + 16.5, 12.0, if d.live { WHITE } else { DIM });
    hits.push(Hit { x: bx * s, y: by * s, w: bw * s, h: bh * s, kind: HitKind::Live });
    // speed button: off / x360 / x1440
    let on = d.lapse > 0.0;
    let (fw, fx) = (50.0, bx - gap - 50.0);
    c.rrect(fx, by, fw, bh, bh / 2.0, if on { [1.0, 0.86, 0.5, 0.35] } else { [1.0, 1.0, 1.0, 0.08] });
    let speed = if on { format!("\u{00D7}{:.0}", d.lapse) } else { "Fast".to_string() };
    c.text_center(if on { Face::Semibold } else { Face::Regular }, &speed, fx + fw / 2.0, by + 16.5, 12.0, if on { WHITE } else { DIM });
    hits.push(Hit { x: fx * s, y: by * s, w: fw * s, h: bh * s, kind: HitKind::Lapse });
    // the shown time: dim when live, warm when previewing or fast-forwarding
    let shown = hhmm(d.time);
    let time_right = fx - 8.0;
    c.text_right(Face::Semibold, &shown, time_right, by + 16.5, 12.0, if d.live { DIM } else { WARM });
    // sunrise and sunset, or only sunrise when both don't fit before the shown time
    let room = time_right - c.width(Face::Semibold, &shown, 12.0) - 8.0 - PAD;
    let both = format!("\u{2600} {}  \u{263E} {}", hhmm(d.sunrise), hhmm(d.sunset));
    let sun = if c.width(Face::Regular, &both, 12.0) <= room { both } else { format!("\u{2600} {}", hhmm(d.sunrise)) };
    c.text(Face::Regular, &sun, PAD, row + 17.0, 12.0, DIM);

    // bar coloured by the part of the day (same blend the wallpaper uses)
    let (tx, tw, ty, th) = (PAD, W - 2.0 * PAD, bottom - 32.0, 10.0);
    const SKY: [[f32; 3]; 4] = [[0.12, 0.15, 0.30], [0.90, 0.58, 0.58], [0.55, 0.76, 0.92], [0.96, 0.55, 0.30]];
    let steps = (tw * s) as i32;
    for i in 0..steps {
        let t = i as f32 / steps as f32 * 1440.0;
        let w = picture_weights(t, d.sunrise, d.sunset, d.hold);
        let mut col = [0.0, 0.0, 0.0, 0.9];
        for k in 0..4 {
            for ch in 0..3 {
                col[ch] += w[k] * SKY[k][ch];
            }
        }
        let x = tx + i as f32 / s;
        c.rrect(x, ty, 1.0 / s, th, 0.0, col);
    }
    for (hour, lbl) in [(0.0, "0"), (360.0, "6"), (720.0, "12"), (1080.0, "18"), (1440.0, "24")] {
        c.text_center(Face::Regular, lbl, tx + tw * hour / 1440.0, ty + th + 13.0, 9.0, [1.0, 1.0, 1.0, 0.45]);
    }
    if !d.live {
        // thin mark at the real time while previewing
        c.rrect(tx + tw * d.live_time / 1440.0 - 0.75, ty - 3.0, 1.5, th + 6.0, 0.0, [1.0, 1.0, 1.0, 0.6]);
    }
    let mx = tx + tw * d.time.rem_euclid(1440.0) / 1440.0;
    c.rrect(mx - 7.0, ty + th / 2.0 - 7.0, 14.0, 14.0, 7.0, [0.05, 0.06, 0.09, 0.9]);
    c.rrect(mx - 5.0, ty + th / 2.0 - 5.0, 10.0, 10.0, 5.0, WHITE);
    // generous vertical hit area so it's easy to grab
    hits.push(Hit { x: tx * s, y: (ty - 10.0) * s, w: tw * s, h: (th + 20.0) * s, kind: HitKind::Timeline });

    // ---- weather chips: Live + forced looks ----
    let (cy, ch, gap) = (h - 36.0, 24.0, 6.0);
    let mut x = PAD;
    let chips: [(&str, f32); 5] = [
        ("Live", 54.0), ("\u{2600}", 51.5), ("\u{2602}", 51.5), ("\u{26C8}", 51.5), ("\u{2744}", 51.5),
    ];
    for (i, (label, cw)) in chips.into_iter().enumerate() {
        let active = i == d.sim;
        let bg = if active { if i == 0 { [1.0, 1.0, 1.0, 0.24] } else { [0.55, 0.75, 1.0, 0.35] } } else { [1.0, 1.0, 1.0, 0.08] };
        c.rrect(x, cy, cw, ch, ch / 2.0, bg);
        let (px, col) = if i == 0 { (12.0, if active { WHITE } else { DIM }) } else { (15.0, if active { WHITE } else { WARM }) };
        c.text_center(if active { Face::Semibold } else { Face::Regular }, label, x + cw / 2.0, cy + 17.0, px, col);
        hits.push(Hit { x: x * s, y: cy * s, w: cw * s, h: ch * s, kind: HitKind::Weather(i) });
        x += cw + gap;
    }
    (c.img, hits)
}

/// Collapsed widget: a small pill with the icon and temperature. Click to open.
fn draw_pill(fonts: &Fonts, d: &Data, s: f32) -> (RgbaImage, Vec<Hit>) {
    let (w, h) = (96.0, 40.0);
    let mut c = Canvas { img: RgbaImage::new((w * s).ceil() as u32, (h * s).ceil() as u32), fonts, s };
    c.rrect(0.0, 0.0, w, h, h / 2.0, [0.06, 0.07, 0.10, 0.58]);
    match d.now {
        Some(n) => {
            c.text(Face::Regular, &icon(n.code, n.is_day).to_string(), 14.0, 28.0, 20.0, WARM);
            c.text(Face::Semibold, &format!("{:.0}°", n.temp_c), 44.0, 27.0, 17.0, WHITE);
        }
        None => {
            c.text_center(Face::Regular, "\u{2601}", w / 2.0, 28.0, 20.0, WARM);
        }
    }
    let mut hits = Vec::new();
    // update dot in the top-right; its hit area comes first so it wins over Expand
    if d.update {
        let (ux, uy) = (w - 13.0, 11.0);
        c.circle(ux, uy, 3.5, UPDATE_DOT);
        hits.push(Hit { x: (ux - 10.0) * s, y: 0.0, w: (w - ux + 10.0) * s, h: (uy + 10.0) * s, kind: HitKind::Update });
    }
    hits.push(Hit { x: 0.0, y: 0.0, w: w * s, h: h * s, kind: HitKind::Expand });
    (c.img, hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data<'a>(now: Option<&'a WeatherNow>, sound: bool) -> Data<'a> {
        Data {
            place: "Phnom Penh", now, weather_on: true, time: 900.0, live: true, live_time: 900.0, sunrise: 358.0,
            sunset: 1056.0, lapse: 0.0, sim: 0, collapsed: false, sound, hold: (60.0, 60.0), update: false,
        }
    }

    /// The update dot sits left of the collapse button without overlapping it, inside the
    /// panel at any scale; in the pill it is found before Expand. No dot: no hit area.
    #[test]
    fn the_update_dot_opens_without_covering_other_buttons() {
        let Ok(fonts) = Fonts::load() else { return }; // no Windows fonts here
        let now = crate::weather::synth(3, None, true);
        for s in [1.0, 1.5, 2.0] {
            let (_, hits) = draw(&fonts, &data(Some(&now), true), s);
            assert!(!hits.iter().any(|h| matches!(h.kind, HitKind::Update)));
            let mut d = data(Some(&now), true);
            d.update = true;
            let (img, hits) = draw(&fonts, &d, s);
            let dot = hits.iter().find(|h| matches!(h.kind, HitKind::Update)).expect("dot");
            let col = hits.iter().find(|h| matches!(h.kind, HitKind::Collapse)).unwrap();
            assert!(dot.x + dot.w <= col.x, "left of collapse");
            assert!(dot.x >= 0.0 && dot.y + dot.h <= img.height() as f32);
            d.collapsed = true;
            let (_, hits) = draw(&fonts, &d, s);
            assert!(matches!(hits[0].kind, HitKind::Update));
            assert!(matches!(hits.last().unwrap().kind, HitKind::Expand));
        }
    }

    #[test]
    fn the_sound_button_sits_right_of_auto_without_overlapping() {
        let Ok(fonts) = Fonts::load() else { return }; // no Windows fonts here
        let now = crate::weather::synth(3, None, true);
        for sound in [true, false] {
            let (img, hits) = draw(&fonts, &data(Some(&now), sound), 1.0);
            let find = |k: fn(&HitKind) -> bool| hits.iter().find(|h| k(&h.kind)).expect("button");
            let snd = find(|k| matches!(k, HitKind::Sound));
            let auto = find(|k| matches!(k, HitKind::Live));
            let fast = find(|k| matches!(k, HitKind::Lapse));
            assert_eq!(snd.y, auto.y, "same row as Auto");
            assert!(fast.x + fast.w <= auto.x && auto.x + auto.w <= snd.x, "Fast, Auto, sound in order without overlap");
            assert!(snd.x + snd.w <= img.width() as f32 - 17.0, "inside the panel's padding");
        }
    }

    /// Each corner puts the panel inside the work area (the screen minus the taskbar), `gap`
    /// in from both edges.
    #[test]
    fn the_panel_goes_to_its_corner() {
        let area = (0, 0, 1920, 1040); // taskbar at the bottom
        let size = (320.0, 340.0);
        assert_eq!(place("top-left", area, size, 32.0), (32.0, 32.0));
        assert_eq!(place("top-right", area, size, 32.0), (1920.0 - 32.0 - 320.0, 32.0));
        assert_eq!(place("bottom-left", area, size, 32.0), (32.0, 1040.0 - 32.0 - 340.0));
        assert_eq!(place("bottom-right", area, size, 32.0), (1568.0, 668.0));
        // a second screen to the left of the first, taskbar on top
        assert_eq!(place("top-right", (-1536, 40, 0, 864), (96.0, 40.0), 10.0), (-106.0, 50.0));
    }

    /// Writes the widget with sound on and off to target/widget-sound-*.png, to look at.
    #[test]
    #[ignore]
    fn render_sound_button() {
        let fonts = Fonts::load().unwrap();
        let now = crate::weather::synth(3, None, true);
        for (sound, name) in [(true, "on"), (false, "off")] {
            let (img, _) = draw(&fonts, &data(Some(&now), sound), 2.0);
            img.save(format!("{}/target/widget-sound-{name}.png", env!("CARGO_MANIFEST_DIR"))).unwrap();
        }
    }
}
