//! Weather and time-of-day sounds: rain, wind, thunder after each lightning flash, birds at
//! dawn and by day, crickets, a gecko and an owl at night.
//!
//! The recordings (public domain / CC0, see sounds/SOURCES.md) are compiled into the exe as
//! Ogg Vorbis and decoded while they play, a packet at a time, so only a few KB of each is
//! ever decoded at once. They're mixed into the piano's audio output (synth.rs), which
//! stays open while sound is on. A file with the same name in a `sounds` folder next to
//! rwall.exe is played instead of the built-in one.
//!
//! The wallpaper sends a `Scene` about once a second; each layer glides to its new level
//! over a few seconds, so weather and dawn changes fade instead of cutting.
use crate::synth::{self, Synth};
use lewton::inside_ogg::OggStreamReader;
use std::io::Cursor;
use std::sync::Arc;

/// Bytes of an Ogg file: read straight from the exe (no copy), or a replacement file from disk.
#[derive(Clone)]
enum Data {
    BuiltIn(&'static [u8]),
    File(Arc<[u8]>),
}

impl AsRef<[u8]> for Data {
    fn as_ref(&self) -> &[u8] {
        match self {
            Data::BuiltIn(b) => b,
            Data::File(b) => b,
        }
    }
}

const SR: f32 = 48_000.0;

/// How loud each layer should be, 0..1, already scaled by the user's amounts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene {
    pub volume: f32,
    /// rain intensity: light rain below ~0.5, a downpour at 1
    pub rain: f32,
    pub wind: f32,
    /// birds in general, and how much of it is a dawn chorus
    pub birds: f32,
    pub chorus: f32,
    /// crickets, and a gecko or an owl now and then
    pub night: f32,
}

pub enum Msg {
    Scene(Scene),
    /// lightning just flashed: thunder after `delay` seconds
    Thunder { delay: f32, power: f32 },
}

/// Keeps the audio output open and tells it what to play. Dropping it fades the sounds out.
pub struct Ambience {
    out: Synth,
}

impl Ambience {
    pub fn start() -> Result<Self, String> {
        Ok(Self { out: Synth::shared()? })
    }

    pub fn send(&self, m: Msg) {
        self.out.send(synth::Msg::Ambience(m));
    }
}

impl Drop for Ambience {
    fn drop(&mut self) {
        // fade out; the output closes once nothing else (the piano) uses it
        self.send(Msg::Scene(Scene::default()));
    }
}

// ---------------- the recordings ----------------

macro_rules! embed {
    ($($name:literal),* $(,)?) => { &[$(($name, include_bytes!(concat!("../sounds/", $name, ".ogg")) as &[u8])),*] };
}

const BUILT_IN: &[(&str, &[u8])] = embed!(
    "rain-light", "rain-heavy", "wind", "birds-dawn", "birds-day", "night",
    "thunder-1", "thunder-2", "thunder-3", "thunder-4", "thunder-5", "gecko", "owl",
);

/// The recording called `name`: `sounds/<name>.ogg` next to the exe if there is one, else built in.
fn sound(name: &str, overrides: Option<&std::path::Path>) -> Data {
    if let Some(dir) = overrides {
        if let Ok(b) = std::fs::read(dir.join(format!("{name}.ogg"))) {
            if OggStreamReader::new(Cursor::new(&b[..])).is_ok() {
                crate::log(&format!("sound: using {name}.ogg from {}", dir.display()));
                return Data::File(b.into());
            }
            crate::log(&format!("sound: {name}.ogg in {} isn't Ogg Vorbis; using the built-in one", dir.display()));
        }
    }
    Data::BuiltIn(BUILT_IN.iter().find(|(n, _)| *n == name).map_or(&[][..], |(_, b)| *b))
}

/// One recording being decoded as it plays, resampled to 48 kHz if it isn't already.
struct Stream {
    data: Data,
    rdr: OggStreamReader<Cursor<Data>>,
    channels: usize,
    /// source frames per output frame
    step: f32,
    buf: Vec<i16>,
    pos: usize,
    frac: f32,
    a: [f32; 2],
    b: [f32; 2],
    looping: bool,
    done: bool,
}

impl Stream {
    fn open(data: &Data, looping: bool) -> Option<Self> {
        let rdr = OggStreamReader::new(Cursor::new(data.clone())).ok()?;
        let channels = rdr.ident_hdr.audio_channels.clamp(1, 2) as usize;
        let step = rdr.ident_hdr.audio_sample_rate as f32 / SR;
        let mut s = Self { data: data.clone(), rdr, channels, step, buf: Vec::new(), pos: 0, frac: 0.0, a: [0.0; 2], b: [0.0; 2], looping, done: false };
        s.a = s.pull()?;
        s.b = s.pull().unwrap_or(s.a);
        Some(s)
    }

    /// The next source frame (mono files are copied to both sides).
    fn pull(&mut self) -> Option<[f32; 2]> {
        while self.pos >= self.buf.len() {
            match self.rdr.read_dec_packet_itl() {
                Ok(Some(p)) => {
                    self.buf = p;
                    self.pos = 0;
                }
                // the end: start over (the loops are made to join seamlessly)
                Ok(None) if self.looping => {
                    self.rdr = OggStreamReader::new(Cursor::new(self.data.clone())).ok()?;
                }
                _ => return None,
            }
        }
        let l = self.buf[self.pos] as f32 / 32768.0;
        let r = if self.channels == 2 { self.buf[self.pos + 1] as f32 / 32768.0 } else { l };
        self.pos += self.channels;
        Some([l, r])
    }

    /// The next output frame, or silence once a one-shot has ended.
    #[inline]
    fn next(&mut self) -> [f32; 2] {
        if self.done {
            return [0.0; 2];
        }
        let t = self.frac;
        let out = [self.a[0] + (self.b[0] - self.a[0]) * t, self.a[1] + (self.b[1] - self.a[1]) * t];
        self.frac += self.step;
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            self.a = self.b;
            match self.pull() {
                Some(f) => self.b = f,
                None => {
                    self.done = true;
                    break;
                }
            }
        }
        out
    }
}

/// Glides toward a target with a time constant in seconds.
#[derive(Default)]
struct Smooth {
    v: f32,
}

impl Smooth {
    #[inline]
    fn run(&mut self, target: f32, secs: f32) -> f32 {
        self.v += (target - self.v) * (1.0 / (secs * SR));
        self.v
    }
}

/// A looping bed (rain, wind, birds, crickets). Decoded only while it can be heard.
struct Layer {
    data: Data,
    stream: Option<Stream>,
    gain: Smooth,
    /// seconds to fade in or out
    glide: f32,
}

impl Layer {
    fn new(data: Data, glide: f32) -> Self {
        Self { data, stream: None, gain: Smooth::default(), glide }
    }

    #[inline]
    fn next(&mut self, target: f32) -> [f32; 2] {
        let g = self.gain.run(target, self.glide);
        if g < 1e-4 && target <= 0.0 {
            self.stream = None; // silent: stop decoding
            return [0.0; 2];
        }
        if self.stream.is_none() {
            self.stream = Stream::open(&self.data, true);
        }
        match self.stream.as_mut() {
            Some(s) => {
                let f = s.next();
                [f[0] * g, f[1] * g]
            }
            None => [0.0; 2],
        }
    }
}

/// A sound played once: thunder, the gecko, the owl.
struct Shot {
    wait: u32,
    stream: Option<Stream>,
    data: Data,
    gain: f32,
    /// mono calls are placed left or right; stereo ones keep their own image
    pan: (f32, f32),
}

struct Rng(u32);

impl Rng {
    fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// All the sounds, mixed. Lives on the audio thread.
pub(crate) struct Mixer {
    want: Scene,
    volume: Smooth,
    rain_light: Layer,
    rain_heavy: Layer,
    wind: Layer,
    dawn: Layer,
    day: Layer,
    night: Layer,
    thunder: Vec<Data>,
    last_thunder: usize,
    gecko: Data,
    owl: Data,
    shots: Vec<Shot>,
    rng: Rng,
}

impl Mixer {
    pub(crate) fn new(seed: u32) -> Self {
        let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("sounds"))).filter(|d| d.is_dir());
        let d = dir.as_deref();
        Self {
            want: Scene::default(),
            volume: Smooth::default(),
            rain_light: Layer::new(sound("rain-light", d), 4.0),
            rain_heavy: Layer::new(sound("rain-heavy", d), 4.0),
            wind: Layer::new(sound("wind", d), 5.0),
            dawn: Layer::new(sound("birds-dawn", d), 8.0),
            day: Layer::new(sound("birds-day", d), 8.0),
            night: Layer::new(sound("night", d), 8.0),
            thunder: (1..=5).map(|i| sound(&format!("thunder-{i}"), d)).collect(),
            last_thunder: 0,
            gecko: sound("gecko", d),
            owl: sound("owl", d),
            shots: Vec::new(),
            rng: Rng(seed.max(1)),
        }
    }

    pub(crate) fn apply(&mut self, m: Msg) {
        match m {
            Msg::Scene(s) => self.want = s,
            Msg::Thunder { delay, power } => {
                if self.shots.len() >= 4 || power <= 0.0 {
                    return;
                }
                // never the same roll twice in a row
                let n = self.thunder.len();
                let mut i = (self.rng.f() * n as f32) as usize % n;
                if i == self.last_thunder {
                    i = (i + 1) % n;
                }
                self.last_thunder = i;
                self.shots.push(Shot { wait: (delay.max(0.0) * SR) as u32, stream: None, data: self.thunder[i].clone(), gain: 0.8 * power.min(1.0), pan: (1.0, 1.0) });
            }
        }
    }

    /// Still making sound (or about to)?
    pub(crate) fn audible(&self) -> bool {
        self.volume.v > 1e-4 || self.want.volume > 0.0
    }

    pub(crate) fn fade_out(&mut self) {
        self.want.volume = 0.0;
    }

    fn call(&mut self, data: Data, gain: f32) {
        let p = self.rng.f() * 2.0 - 1.0;
        let a = (p * 0.8 + 1.0) * std::f32::consts::FRAC_PI_4;
        self.shots.push(Shot { wait: 0, stream: None, data, gain, pan: (a.cos() * 1.4, a.sin() * 1.4) });
    }

    /// The next stereo frame.
    #[inline]
    pub(crate) fn next(&mut self) -> (f32, f32) {
        let w = self.want;
        let vol = self.volume.run(w.volume.clamp(0.0, 1.0), 1.5);
        if vol < 1e-5 && w.volume <= 0.0 {
            // silent: let everything stop decoding
            for l in [&mut self.rain_light, &mut self.rain_heavy, &mut self.wind, &mut self.dawn, &mut self.day, &mut self.night] {
                l.stream = None;
                l.gain.v = 0.0;
            }
            self.shots.clear();
            return (0.0, 0.0);
        }
        // light rain gives way to a downpour as it rains harder
        let i = w.rain.clamp(0.0, 1.0);
        let light = (i * 2.5).min(1.0) * (1.0 - 0.6 * smoothstep(0.5, 1.0, i));
        let heavy = smoothstep(0.3, 1.0, i);
        let layers = [
            self.rain_light.next(light),
            self.rain_heavy.next(heavy),
            self.wind.next(w.wind.clamp(0.0, 1.0) * 0.7),
            self.dawn.next(w.chorus.clamp(0.0, 1.0)),
            self.day.next((w.birds - w.chorus * 0.8).clamp(0.0, 1.0)),
            self.night.next(w.night.clamp(0.0, 1.0)),
        ];
        let (mut l, mut r) = layers.iter().fold((0.0, 0.0), |(l, r), f| (l + f[0], r + f[1]));

        // at night, now and then: a gecko (every ~4 min) or an owl (every ~3 min)
        let night = w.night.clamp(0.0, 1.0);
        if night > 0.05 && self.shots.len() < 4 {
            let x = self.rng.f();
            if x < night / (240.0 * SR) {
                self.call(self.gecko.clone(), 0.45 * night);
            } else if x < night / (240.0 * SR) + night / (180.0 * SR) {
                self.call(self.owl.clone(), 0.4 * night);
            }
        }
        for s in self.shots.iter_mut() {
            if s.wait > 0 {
                s.wait -= 1;
                continue;
            }
            if s.stream.is_none() {
                s.stream = Stream::open(&s.data, false);
                if s.stream.is_none() {
                    s.wait = u32::MAX; // can't be decoded: dropped below
                    continue;
                }
            }
            if let Some(st) = s.stream.as_mut() {
                let f = st.next();
                if st.channels == 1 {
                    l += f[0] * s.gain * s.pan.0;
                    r += f[0] * s.gain * s.pan.1;
                } else {
                    l += f[0] * s.gain;
                    r += f[1] * s.gain;
                }
            }
        }
        // waiting, or still playing (a shot that couldn't be opened is marked with u32::MAX)
        self.shots.retain(|s| s.wait != u32::MAX && (s.wait > 0 || s.stream.as_ref().map_or(true, |st| !st.done)));
        (l * vol, r * vol)
    }
}

/// Lightning on the wallpaper: one chance every 7 s, about half strike, each a double flash.
/// Returns the flash brightness (0..~1.3) at time `t` and which strike it belongs to, so the
/// thunder can follow the very flash you see.
pub fn lightning(t: f32) -> (f32, Option<i64>) {
    let cycle = (t / 7.0).floor();
    let lt = t - cycle * 7.0;
    let c = cycle as i64;
    // splitmix64: a fixed coin toss per 7 s slot
    let mut z = (c as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    if z & 1 == 0 {
        return (0.0, None);
    }
    let second = if lt >= 0.18 { 0.6 * (-(lt - 0.18) * 12.0).exp() } else { 0.0 };
    ((-lt * 9.0).exp() + second, Some(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mixer(scene: Scene) -> Mixer {
        let mut m = Mixer::new(1234);
        m.apply(Msg::Scene(scene));
        // jump the master glide so the test hears the full level at once
        m.volume.v = scene.volume;
        m
    }

    fn render(m: &mut Mixer, secs: f32) -> Vec<f32> {
        (0..(secs * SR) as usize).flat_map(|_| {
            let (l, r) = m.next();
            [l, r]
        }).collect()
    }

    fn rms(s: &[f32]) -> f32 {
        (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt()
    }

    #[test]
    fn every_built_in_sound_decodes_at_48_khz() {
        let mut total = 0;
        for (name, bytes) in BUILT_IN {
            total += bytes.len();
            let data = Data::BuiltIn(bytes);
            let mut s = Stream::open(&data, false).unwrap_or_else(|| panic!("{name} doesn't open"));
            assert_eq!(s.step, 1.0, "{name} isn't 48 kHz");
            let mut frames = 0usize;
            while !s.done {
                s.next();
                frames += 1;
            }
            let secs = frames as f32 / SR;
            assert!(secs > 4.0, "{name} is only {secs} s");
        }
        assert!(total < 10 * 1024 * 1024, "the sounds add {total} bytes to the exe");
    }

    #[test]
    fn loops_join_without_a_click() {
        for name in ["rain-light", "night", "wind"] {
            let data = sound(name, None);
            // one pass, to know where the seam is
            let mut once = Stream::open(&data, false).unwrap();
            let mut len = 0usize;
            let mut prev = [0.0f32; 2];
            let mut biggest = 0.0f32;
            while !once.done {
                let f = once.next();
                biggest = biggest.max((f[0] - prev[0]).abs());
                prev = f;
                len += 1;
            }
            let mut looped = Stream::open(&data, true).unwrap();
            let frames: Vec<[f32; 2]> = (0..len + 4800).map(|_| looped.next()).collect();
            // around the seam the signal steps no more than it does anywhere else
            let seam = (len - 50..len + 50).map(|i| (frames[i][0] - frames[i - 1][0]).abs()).fold(0.0, f32::max);
            assert!(seam <= biggest * 1.5 + 1e-3, "{name}: a {seam} step at the seam (largest elsewhere {biggest})");
            assert!(rms(&frames[len..len + 4800].iter().map(|f| f[0]).collect::<Vec<_>>()) > 1e-4, "{name} goes quiet after the seam");
        }
    }

    #[test]
    fn layers_play_and_nothing_overloads() {
        let cases = [
            ("light rain", Scene { volume: 1.0, rain: 0.3, ..Default::default() }),
            ("downpour", Scene { volume: 1.0, rain: 1.0, wind: 0.6, ..Default::default() }),
            ("dawn", Scene { volume: 1.0, birds: 1.0, chorus: 1.0, ..Default::default() }),
            ("day", Scene { volume: 1.0, birds: 0.6, ..Default::default() }),
            ("night", Scene { volume: 1.0, night: 1.0, ..Default::default() }),
        ];
        for (name, s) in cases {
            let mut m = mixer(s);
            let out = render(&mut m, 12.0);
            // after the layers have faded in
            let level = rms(&out[(8.0 * SR) as usize * 2..]);
            assert!(level > 0.003, "{name} is too quiet ({level})");
            assert!(out.iter().all(|x| x.is_finite() && x.abs() < 1.5), "{name} overloads");
        }
    }

    #[test]
    fn thunder_follows_its_delay() {
        let mut m = mixer(Scene { volume: 1.0, ..Default::default() });
        m.apply(Msg::Thunder { delay: 1.0, power: 1.0 });
        let out = render(&mut m, 8.0);
        let before = rms(&out[..(0.9 * SR) as usize * 2]);
        let during = rms(&out[(1.0 * SR) as usize * 2..]);
        assert!(before < 1e-6, "sound before the thunder: {before}");
        assert!(during > 0.01, "the thunder is too quiet: {during}");
    }

    /// `cargo test --release demo_clips -- --ignored` writes a 30 s WAV per scene to target/sound-demos.
    #[test]
    #[ignore]
    fn demo_clips() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("sound-demos");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let v = 0.5;
        let clips = [
            ("dawn", Scene { volume: v, birds: 1.0, chorus: 1.0, ..Default::default() }, false),
            ("day", Scene { volume: v, birds: 0.5, wind: 0.2, ..Default::default() }, false),
            ("light-rain", Scene { volume: v, rain: 0.35, ..Default::default() }, false),
            ("storm", Scene { volume: v, rain: 1.0, wind: 0.5, ..Default::default() }, true),
            ("night", Scene { volume: v, night: 1.0, ..Default::default() }, false),
        ];
        for (name, s, thunder) in clips {
            let mut m = mixer(s);
            for l in [&mut m.rain_light, &mut m.rain_heavy, &mut m.wind, &mut m.dawn, &mut m.day, &mut m.night] {
                l.glide = 0.05; // start at full level
            }
            if thunder {
                for at in [2.0, 13.0, 22.0] {
                    m.apply(Msg::Thunder { delay: at, power: 1.0 });
                }
            }
            if name == "night" {
                m.call(m.gecko.clone(), 0.45);
            }
            let out = render(&mut m, 30.0);
            let data = (out.len() * 2) as u32;
            let mut b = Vec::with_capacity(44 + data as usize);
            for chunk in [&b"RIFF"[..], &(36 + data).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &2u16.to_le_bytes(),
                &48_000u32.to_le_bytes(), &192_000u32.to_le_bytes(), &4u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &data.to_le_bytes()] {
                b.extend_from_slice(chunk);
            }
            for x in out {
                b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
            std::fs::write(dir.join(format!("{name}.wav")), b).unwrap();
        }
    }

    #[test]
    fn silent_when_off_and_stops_decoding() {
        let mut m = mixer(Scene { volume: 0.0, rain: 1.0, wind: 1.0, birds: 1.0, chorus: 1.0, night: 1.0 });
        let out = render(&mut m, 1.0);
        assert!(out.iter().all(|x| *x == 0.0));
        assert!(m.rain_heavy.stream.is_none() && m.night.stream.is_none());
    }

    #[test]
    fn lightning_strikes_about_half_the_slots_with_a_double_flash() {
        let strikes = (0..400).filter(|k| lightning(*k as f32 * 7.0 + 0.01).1.is_some()).count();
        assert!((150..250).contains(&strikes), "{strikes} of 400");
        let k = (0..400).find(|k| lightning(*k as f32 * 7.0).1.is_some()).unwrap() as f32 * 7.0;
        let (first, _) = lightning(k + 0.01);
        let (gap, _) = lightning(k + 0.17);
        let (second, _) = lightning(k + 0.19);
        assert!(first > 0.8 && second > gap, "{first} {gap} {second}");
    }
}
