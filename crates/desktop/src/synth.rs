//! The audio output: the piano and the weather sounds (ambience.rs) on one thread, played
//! through waveOut (winmm). The thread runs while the piano panel is open or sound is on,
//! and closes when neither uses it.
//!
//! With a `piano-samples` folder (real recordings, see tools/fetch-piano-samples.mjs)
//! each note plays the nearest recording, re-pitched by at most 1.5 semitones.
//! Without it, notes are modelled after a struck string: slightly stretched overtones,
//! hammer-shaped harmonics, two detuned strings, a fast-then-slow decay, a hammer thump.
//! A small stereo room reverb goes on top.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use windows_sys::Win32::Media::Audio::*;

pub enum Msg {
    /// MIDI note (60 = C4) and loudness 0..1
    On(u8, f32),
    Off(u8),
    /// the piano recordings to play (empty = the modelled piano)
    Bank(Vec<Sample>),
    Ambience(crate::ambience::Msg),
}

const RATE: u32 = 48_000;
const SR: f32 = RATE as f32;
/// 6 buffers of 256 frames: ~32 ms from click to sound, with room for hiccups
const FRAMES: usize = 256;
const NBUF: usize = 6;
const MAX_VOICES: usize = 24;
/// highest overtone kept (Hz); above this a piano has little energy
const MAX_PARTIAL_HZ: f32 = 10_000.0;
const MAX_PARTIALS: usize = 18;

/// Handle to the audio thread. The piano and the weather sounds each hold one; when the
/// last is dropped, the sound fades out, the device closes and the thread ends.
#[derive(Clone)]
pub struct Synth {
    tx: Arc<Sender<Msg>>,
}

/// The running output, if any, so the piano and the weather sounds share it.
static SHARED: Mutex<Weak<Sender<Msg>>> = Mutex::new(Weak::new());

impl Synth {
    /// The audio output, opened if it isn't yet.
    pub fn shared() -> Result<Self, String> {
        let mut g = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(tx) = g.upgrade() {
            return Ok(Self { tx });
        }
        let (tx, rx) = channel();
        let (ready_tx, ready_rx) = channel();
        std::thread::Builder::new()
            .name("synth".into())
            .spawn(move || run(rx, ready_tx))
            .map_err(|e| format!("audio thread: {e}"))?;
        ready_rx.recv().map_err(|_| "audio thread stopped".to_string())??;
        let tx = Arc::new(tx);
        *g = Arc::downgrade(&tx);
        Ok(Self { tx })
    }

    /// The output for the piano; `samples` is a folder of `<note>.wav` recordings (or None).
    pub fn start(samples: Option<PathBuf>) -> Result<Self, String> {
        let bank = samples.as_deref().map(load_samples).unwrap_or_default();
        crate::log(&match (&samples, bank.len()) {
            (Some(d), 0) => format!("piano: no samples in {}, using the built-in sound", d.display()),
            (Some(d), n) => format!("piano: {n} recorded notes from {}", d.display()),
            (None, _) => "piano: no piano-samples folder, using the built-in sound".into(),
        });
        let s = Self::shared()?;
        s.send(Msg::Bank(bank));
        Ok(s)
    }

    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
    }
}

pub fn freq(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

/// One sine overtone as a rotating phasor (no sin() per sample), with a fast and a
/// slow decaying part: the bright strike, then the long ring.
struct Partial {
    c: f32,
    s: f32,
    cw: f32,
    sw: f32,
    fast: f32,
    fast_mul: f32,
    slow: f32,
    slow_mul: f32,
}

impl Partial {
    fn new(f: f32, amp: f32, t_slow: f32) -> Self {
        let w = std::f32::consts::TAU * f / SR;
        let t_fast = t_slow / 7.0;
        Self {
            c: 0.0,
            s: 1.0,
            cw: w.cos(),
            sw: w.sin(),
            fast: amp * 0.62,
            fast_mul: (-1.0 / (SR * t_fast)).exp(),
            slow: amp * 0.38,
            slow_mul: (-1.0 / (SR * t_slow)).exp(),
        }
    }

    #[inline]
    fn next(&mut self) -> f32 {
        let (c, s) = (self.c * self.cw - self.s * self.sw, self.s * self.cw + self.c * self.sw);
        self.c = c;
        self.s = s;
        self.fast *= self.fast_mul;
        self.slow *= self.slow_mul;
        s * (self.fast + self.slow)
    }

    fn level(&self) -> f32 {
        self.fast + self.slow
    }

    /// keep the phasor on the unit circle (rounding drifts it slowly)
    fn renorm(&mut self) {
        let k = 1.5 - 0.5 * (self.c * self.c + self.s * self.s);
        self.c *= k;
        self.s *= k;
    }
}

struct Model {
    note: u8,
    partials: Vec<Partial>,
    /// hammer thump: low-passed noise burst
    noise: f32,
    noise_mul: f32,
    lp: f32,
    lp_k: f32,
    rng: u32,
    attack: f32,
    gain: f32,
    /// per-sample fade after the key is let go (1 = still held)
    rel: f32,
    rel_mul: f32,
    pan: (f32, f32),
}

impl Model {
    fn new(note: u8, vel: f32) -> Self {
        let f = freq(note);
        let rel_f = (note as f32 - 60.0) / 48.0; // -1 low .. +1 high
        // string stiffness: overtones go sharp, more in the treble
        let b = 0.00012 * 2f32.powf((note as f32 - 21.0) / 22.0);
        // how long the note rings: seconds for the bass, short for the treble
        let t = (5.0 * (130.0 / f).powf(0.62)).clamp(0.45, 9.0);
        // harder playing is brighter
        let bright = 0.18 + 0.12 * (1.0 - vel);
        let mut amps = Vec::new();
        for k in 1..=MAX_PARTIALS {
            let kf = k as f32;
            let fk = kf * f * (1.0 + b * kf * kf).sqrt();
            if fk > MAX_PARTIAL_HZ {
                break;
            }
            // hammer strikes ~1/8 along the string: that overtone is nearly missing
            let hammer = (std::f32::consts::PI * kf / 8.0).sin().abs().max(0.08);
            let a = hammer * (-(kf - 1.0) * bright).exp() / kf.powf(0.6);
            amps.push((fk, a, t / (1.0 + 0.45 * (kf - 1.0))));
        }
        let total: f32 = amps.iter().map(|a| a.1).sum::<f32>().max(1e-6);
        let mut partials = Vec::with_capacity(amps.len() + 3);
        for (i, &(fk, a, tk)) in amps.iter().enumerate() {
            let a = a / total * vel;
            if i < 3 {
                // two strings, a hair apart: the slow shimmer of a real piano
                let d = (1.0 + 0.00045 * (i + 1) as f32).sqrt();
                partials.push(Partial::new(fk / d, a * 0.5, tk));
                partials.push(Partial::new(fk * d, a * 0.5, tk * 0.9));
            } else {
                partials.push(Partial::new(fk, a, tk));
            }
        }
        let lp_k = 1.0 - (-std::f32::consts::TAU * (f * 6.0).min(6000.0) / SR).exp();
        let pan = 0.5 + 0.28 * rel_f.clamp(-1.0, 1.0);
        Self {
            note,
            partials,
            noise: 0.10 * vel * (0.6 + 0.4 * (1.0 - rel_f.abs())),
            noise_mul: (-1.0 / (SR * 0.010)).exp(),
            lp: 0.0,
            lp_k,
            rng: 0x9E37_79B9 ^ (note as u32 * 7919),
            attack: 0.0,
            gain: 1.0,
            rel: 1.0,
            // bass dampers are heavier and slower
            rel_mul: (-1.0 / (SR * (0.06 + 0.09 * (1.0 - rel_f).min(1.5) / 1.5))).exp(),
            pan: ((1.0 - pan).sqrt(), pan.sqrt()),
        }
    }

    fn release(&mut self) {
        self.rel = self.rel_mul;
    }

    #[inline]
    fn next(&mut self) -> f32 {
        let mut x = 0.0;
        for p in self.partials.iter_mut() {
            x += p.next();
        }
        // hammer noise
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let white = (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        self.lp += (white - self.lp) * self.lp_k;
        x += self.lp * self.noise;
        self.noise *= self.noise_mul;
        self.attack = (self.attack + 1.0 / (0.0015 * SR)).min(1.0);
        self.gain *= self.rel;
        x * self.attack * self.gain
    }

    fn done(&self) -> bool {
        self.partials.iter().map(Partial::level).sum::<f32>() * self.gain < 2e-5
    }
}

/// A recorded note: interleaved stereo at RATE.
pub struct Sample {
    note: u8,
    data: Vec<i16>,
}

/// Read every `<note>.wav` (16-bit PCM, stereo, 48 kHz) in `dir`, sorted by note.
fn load_samples(dir: &Path) -> Vec<Sample> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return out };
    for e in entries.flatten() {
        let p = e.path();
        if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wav")) {
            continue;
        }
        let Some(note) = p.file_stem().and_then(|s| s.to_str()).and_then(rwall_core::piano::parse_note) else { continue };
        match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| parse_wav(&b)) {
            Ok(data) => out.push(Sample { note, data }),
            Err(e) => crate::log(&format!("piano sample {}: {e}", p.display())),
        }
    }
    out.sort_by_key(|s| s.note);
    out
}

/// Samples of a 16-bit stereo 48 kHz PCM WAV file.
fn parse_wav(b: &[u8]) -> Result<Vec<i16>, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let u16_at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let mut i = 12;
    let mut fmt_ok = false;
    while i + 8 <= b.len() {
        let (id, len) = (&b[i..i + 4], u32_at(i + 4) as usize);
        let body = i + 8;
        let end = (body + len).min(b.len());
        if id == b"fmt " && len >= 16 {
            let (tag, ch, rate, bits) = (u16_at(body), u16_at(body + 2), u32_at(body + 4), u16_at(body + 14));
            if (tag != 1 && tag != 0xFFFE) || ch != 2 || rate != RATE || bits != 16 {
                return Err(format!("need 16-bit stereo {RATE} Hz PCM, got {bits}-bit {ch} ch {rate} Hz"));
            }
            fmt_ok = true;
        } else if id == b"data" {
            if !fmt_ok {
                return Err("data before fmt".into());
            }
            return Ok(b[body..end].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect());
        }
        i = body + len + (len & 1);
    }
    Err("no audio data".into())
}

/// A recorded note being played, re-pitched by `step`.
struct Played {
    note: u8,
    src: usize,
    pos: f64,
    step: f64,
    gain: f32,
    rel: f32,
    rel_mul: f32,
}

/// Loudness of a sample voice at full velocity (recordings peak around -8 dB).
const SAMPLE_GAIN: f32 = 1.5;

impl Played {
    fn new(bank: &[Sample], note: u8, vel: f32) -> Option<Self> {
        // nearest recording; on a tie, re-pitch down (sounds cleaner than up)
        let src = (0..bank.len()).min_by_key(|&i| ((bank[i].note as i32 - note as i32).abs() * 2, bank[i].note < note))?;
        let step = 2f64.powf((note as f64 - bank[src].note as f64) / 12.0);
        let rel_f = (note as f32 - 60.0) / 48.0;
        Some(Self {
            note,
            src,
            pos: 0.0,
            step,
            // soft playing is quieter (a curve, like a real key)
            gain: SAMPLE_GAIN * vel * vel.sqrt(),
            rel: 1.0,
            rel_mul: (-1.0 / (SR * (0.07 + 0.10 * (1.0 - rel_f).clamp(0.0, 1.5) / 1.5))).exp(),
        })
    }

    fn release(&mut self) {
        // the top ~1.5 octaves of a piano have no dampers: they ring on
        if self.note < 89 {
            self.rel = self.rel_mul;
        }
    }

    #[inline]
    fn next(&mut self, bank: &[Sample]) -> (f32, f32) {
        let d = &bank[self.src].data;
        let i = self.pos as usize;
        if (i + 1) * 2 + 1 >= d.len() {
            self.gain = 0.0;
            return (0.0, 0.0);
        }
        let f = (self.pos - i as f64) as f32;
        let at = |k: usize| d[k] as f32 / 32768.0;
        let l = at(i * 2) + (at(i * 2 + 2) - at(i * 2)) * f;
        let r = at(i * 2 + 1) + (at(i * 2 + 3) - at(i * 2 + 1)) * f;
        self.pos += self.step;
        self.gain *= self.rel;
        (l * self.gain, r * self.gain)
    }
}

enum Voice {
    Model(Model),
    Played(Played),
}

impl Voice {
    fn note(&self) -> u8 {
        match self {
            Voice::Model(v) => v.note,
            Voice::Played(v) => v.note,
        }
    }

    fn release(&mut self) {
        match self {
            Voice::Model(v) => v.release(),
            Voice::Played(v) => v.release(),
        }
    }

    fn done(&self) -> bool {
        match self {
            Voice::Model(v) => v.done(),
            Voice::Played(v) => v.gain < 1e-4,
        }
    }
}

/// Small Schroeder/Freeverb-style room: 4 damped combs + 2 allpasses per side.
struct Reverb {
    combs: [[Comb; 4]; 2],
    alls: [[Allpass; 2]; 2],
}

/// Output limiter: when a chord would go over the top it turns the volume down for a
/// moment and eases back, instead of bending the wave (which sounds buzzy).
struct Limiter {
    g: f32,
}

const CEILING: f32 = 0.89;

impl Limiter {
    #[inline]
    fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        let want = if peak * self.g > CEILING { CEILING / peak } else { 1.0 };
        // instant down, ~0.3 s back up
        self.g = want.min(self.g + (1.0 - self.g) * (1.0 / (0.3 * SR)));
        (l * self.g, r * self.g)
    }
}

struct Comb {
    buf: Vec<f32>,
    i: usize,
    store: f32,
}

struct Allpass {
    buf: Vec<f32>,
    i: usize,
}

impl Comb {
    fn new(n: usize) -> Self {
        Self { buf: vec![0.0; n], i: 0, store: 0.0 }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.store = y * 0.7 + self.store * 0.3; // damping: highs die first
        self.buf[self.i] = x + self.store * 0.80;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

impl Allpass {
    fn new(n: usize) -> Self {
        Self { buf: vec![0.0; n], i: 0 }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        self.buf[self.i] = x + b * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        b - x
    }
}

impl Reverb {
    fn new() -> Self {
        // Freeverb tunings (44.1 kHz), scaled to 48 kHz; the right side is offset for width
        let sc = |n: usize, side: usize| ((n + side * 23) as f32 * SR / 44_100.0) as usize;
        let side = |s: usize| ([1116, 1277, 1422, 1557].map(|n| Comb::new(sc(n, s))), [556, 341].map(|n| Allpass::new(sc(n, s))));
        let (l, r) = (side(0), side(1));
        Self { combs: [l.0, r.0], alls: [l.1, r.1] }
    }

    #[inline]
    fn run(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0; 2];
        for (ch, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            for c in self.combs[ch].iter_mut() {
                y += c.run(x);
            }
            for a in self.alls[ch].iter_mut() {
                y = a.run(y);
            }
            *o = y;
        }
        (out[0], out[1])
    }
}

/// share of reverb in the mix (the recordings already carry some room sound)
const WET_MODEL: f32 = 0.11;
const WET_SAMPLES: f32 = 0.06;
const OUT_GAIN_MODEL: f32 = 0.75;
const OUT_GAIN_SAMPLES: f32 = 1.0;

fn apply(voices: &mut Vec<Voice>, bank: &[Sample], m: Msg) {
    match m {
        Msg::On(n, vel) => {
            // a re-struck key cuts its previous sound short, like a real damper
            voices.iter_mut().filter(|v| v.note() == n).for_each(Voice::release);
            if voices.len() >= MAX_VOICES {
                voices.remove(0);
            }
            let vel = vel.clamp(0.0, 1.0);
            voices.push(match Played::new(bank, n, vel) {
                Some(p) => Voice::Played(p),
                None => Voice::Model(Model::new(n, vel)),
            });
        }
        Msg::Off(n) => voices.iter_mut().filter(|v| v.note() == n).for_each(Voice::release),
        Msg::Bank(_) | Msg::Ambience(_) => {} // handled by the thread
    }
}

/// Reverb + limiter on the summed output.
struct Bus {
    rev: Reverb,
    lim: Limiter,
}

impl Bus {
    fn new() -> Self {
        Self { rev: Reverb::new(), lim: Limiter { g: 1.0 } }
    }
}

/// Fill interleaved stereo `out` (L, R, L, R...): the piano with its room, plus the weather sounds.
fn render(voices: &mut Vec<Voice>, bank: &[Sample], bus: &mut Bus, amb: &mut crate::ambience::Mixer, out: &mut [i16]) {
    let (wet, gain) = if bank.is_empty() { (WET_MODEL, OUT_GAIN_MODEL) } else { (WET_SAMPLES, OUT_GAIN_SAMPLES) };
    for fr in out.chunks_exact_mut(2) {
        let (mut l, mut r) = (0.0, 0.0);
        for v in voices.iter_mut() {
            match v {
                Voice::Model(m) => {
                    let x = m.next();
                    l += x * m.pan.0;
                    r += x * m.pan.1;
                }
                Voice::Played(p) => {
                    let (a, b) = p.next(bank);
                    l += a;
                    r += b;
                }
            }
        }
        let (wl, wr) = bus.rev.run((l + r) * 0.125);
        let (al, ar) = amb.next();
        let (l, r) = bus.lim.run((l + wl * wet * 4.0) * gain + al, (r + wr * wet * 4.0) * gain + ar);
        fr[0] = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
        fr[1] = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
    }
    for v in voices.iter_mut() {
        if let Voice::Model(m) = v {
            m.partials.iter_mut().for_each(Partial::renorm);
        }
    }
    voices.retain(|v| !v.done());
}

fn run(rx: Receiver<Msg>, ready: Sender<Result<(), String>>) {
    let mut bank: Vec<Sample> = Vec::new();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos());
    let mut amb = crate::ambience::Mixer::new(seed);
    unsafe {
        // audio must never wait behind the wallpaper's drawing
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let fmt = WAVEFORMATEX {
            wFormatTag: 1, // PCM
            nChannels: 2,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut h: HWAVEOUT = std::mem::zeroed();
        let r = waveOutOpen(&mut h, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL);
        if r != 0 {
            let _ = ready.send(Err(format!("no audio output (waveOutOpen error {r})")));
            return;
        }
        let _ = ready.send(Ok(()));

        let hsize = std::mem::size_of::<WAVEHDR>() as u32;
        let mut bufs = vec![[0i16; FRAMES * 2]; NBUF];
        let mut hdrs: Vec<WAVEHDR> = (0..NBUF).map(|_| std::mem::zeroed()).collect();
        for (hdr, buf) in hdrs.iter_mut().zip(bufs.iter_mut()) {
            hdr.lpData = buf.as_mut_ptr().cast();
            hdr.dwBufferLength = (FRAMES * 4) as u32;
            waveOutPrepareHeader(h, hdr, hsize);
        }
        let mut queued = [false; NBUF];
        let mut voices = Vec::new();
        let mut bus = Bus::new();
        let mut dropouts = 0u32;
        // nobody holds the output any more: let the weather sounds fade, then close
        let mut closing = false;
        'outer: loop {
            while !closing {
                match rx.try_recv() {
                    Ok(Msg::Bank(b)) => {
                        voices.clear(); // they point into the old recordings
                        bank = b;
                    }
                    Ok(Msg::Ambience(m)) => amb.apply(m),
                    Ok(m) => apply(&mut voices, &bank, m),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if !amb.audible() {
                            break 'outer;
                        }
                        amb.fade_out();
                        closing = true;
                    }
                }
            }
            if closing && !amb.audible() {
                break;
            }
            let mut wrote = false;
            let mut done = 0;
            for i in 0..NBUF {
                // the driver sets WHDR_DONE behind our back (WAVEHDR is packed, hence unaligned)
                std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
                let flags = std::ptr::read_unaligned(std::ptr::addr_of!(hdrs[i].dwFlags));
                if queued[i] && flags & WHDR_DONE != 0 {
                    done += 1;
                }
                if !queued[i] || flags & WHDR_DONE != 0 {
                    render(&mut voices, &bank, &mut bus, &mut amb, &mut bufs[i]);
                    hdrs[i].dwFlags = flags & !WHDR_DONE;
                    waveOutWrite(h, &mut hdrs[i], hsize);
                    queued[i] = true;
                    wrote = true;
                }
            }
            // every buffer finished before we refilled one: the speakers heard a gap
            if done == NBUF {
                dropouts += 1;
                if dropouts == 1 {
                    crate::log("piano: audio dropout (the sound had a gap)");
                }
            }
            if !wrote {
                // ~32 ms are queued: while no key sounds, there's no hurry
                std::thread::sleep(Duration::from_millis(if voices.is_empty() { 4 } else { 1 }));
            }
        }
        if dropouts > 0 {
            crate::log(&format!("piano: {dropouts} audio dropouts while open"));
        }
        waveOutReset(h);
        for hdr in hdrs.iter_mut() {
            waveOutUnprepareHeader(h, hdr, hsize);
        }
        waveOutClose(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bank() -> Vec<Sample> {
        // found upwards, so it works from the engine and from the settings app (which borrows this file)
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().flat_map(|a| [a.join("piano-samples"), a.join("crates/desktop/piano-samples")]).find(|p| p.is_dir());
        load_samples(&dir.expect("the piano-samples folder"))
    }

    /// Render `secs` of audio offline after the given notes are struck.
    fn offline(bank: &[Sample], notes: &[u8], secs: f32) -> Vec<i16> {
        let mut voices = Vec::new();
        let mut bus = Bus::new();
        let mut amb = crate::ambience::Mixer::new(1);
        for &n in notes {
            apply(&mut voices, bank, Msg::On(n, 0.8));
        }
        let mut all = Vec::new();
        let mut buf = [0i16; FRAMES * 2];
        for _ in 0..(secs * SR / FRAMES as f32) as usize {
            render(&mut voices, bank, &mut bus, &mut amb, &mut buf);
            all.extend_from_slice(&buf);
        }
        all
    }

    fn peak(s: &[i16]) -> u16 {
        s.iter().map(|x| x.unsigned_abs()).max().unwrap()
    }

    #[test]
    fn model_is_loud_enough_and_never_clips() {
        for notes in [&[21u8][..], &[60], &[108], &[48, 52, 55, 60, 64, 67, 72]] {
            let p = peak(&offline(&[], notes, 1.0));
            assert!(p > 3000, "{notes:?} too quiet: {p}");
            assert!(p < 31_000, "{notes:?} clips: {p}");
        }
    }

    #[test]
    fn samples_load_and_play_loud() {
        let bank = bank();
        assert_eq!(bank.len(), 30, "run tools/fetch-piano-samples.mjs");
        assert_eq!((bank[0].note, bank[29].note), (21, 108));
        // (the top of a real piano is quieter, so it gets a lower bar)
        let cases = [(&[60u8][..], 12_000), (&[61], 12_000), (&[62], 12_000), (&[36], 12_000), (&[96], 7_000), (&[48, 52, 55, 60, 64, 67, 72], 12_000)];
        for (notes, min) in cases {
            let p = peak(&offline(&bank, notes, 1.0));
            assert!(p > min, "{notes:?} too quiet: {p}");
            assert!(p < 32_000, "{notes:?} clips: {p}");
        }
    }

    /// A loud chord is turned down smoothly, not squashed: almost no samples at the ceiling.
    #[test]
    fn loud_chords_are_limited_cleanly() {
        let bank = bank();
        let s = offline(&bank, &[36, 48, 52, 55, 60, 64, 67, 72, 76, 79], 2.0);
        let top = s.iter().filter(|x| x.unsigned_abs() as f32 > CEILING * 32767.0 + 2.0).count();
        assert_eq!(top, 0);
    }

    #[test]
    fn notes_fade_out_and_free_their_voice() {
        for bank in [Vec::new(), bank()] {
            let mut voices = Vec::new();
            let mut bus = Bus::new();
            let mut amb = crate::ambience::Mixer::new(1);
            apply(&mut voices, &bank, Msg::On(72, 0.8));
            apply(&mut voices, &bank, Msg::Off(72));
            let mut buf = [0i16; FRAMES * 2];
            for _ in 0..(1.5 * SR / FRAMES as f32) as usize {
                render(&mut voices, &bank, &mut bus, &mut amb, &mut buf);
            }
            assert!(voices.is_empty());
        }
    }
}
