//! Video wallpapers: decoded with Windows Media Foundation (built into Windows, no extra
//! runtime), one thread per clip, looping forever.
//!
//! Kept cheap on purpose: the GPU decodes (DXVA through a D3D11 device) and scales the clip
//! to the wallpaper's picture size, frames the wallpaper won't show (clip faster than its
//! fps) are skipped before any copying, and the bloom is rebuilt on this thread about once a
//! second. The effects themselves run in the wallpaper's shader on top of each frame.
//! Falls back to software decoding when the GPU can't take the clip.
//! Shared with the settings app (thumbnails, horizon) through `#[path]`.

use std::path::Path;
use std::sync::mpsc::{channel, sync_channel, Receiver};
use std::time::{Duration, Instant};

use windows::core::{Interface, GUID, HSTRING, PROPVARIANT};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

pub const EXTENSIONS: &[&str] = &["mp4", "m4v", "mov", "wmv", "avi", "mkv", "webm"];

pub fn is_video(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A picture or the first frame of a video.
pub fn open_any(p: &Path) -> Result<image::DynamicImage, String> {
    if is_video(p) {
        first_frame(p).map(image::DynamicImage::ImageRgba8)
    } else {
        image::open(p).map_err(|e| e.to_string())
    }
}

pub struct Frame {
    pub img: image::RgbaImage,
    /// a fresh bloom for this frame, about once a second
    pub glow: Option<image::RgbaImage>,
}

/// A playing clip. Dropping it stops the decoder thread.
pub struct Video {
    rx: Receiver<Frame>,
    notes: Receiver<String>,
}

impl Video {
    /// What the decoder wants the log to say (which decoder, why it changed).
    pub fn note(&self) -> Option<String> {
        self.notes.try_recv().ok()
    }

    /// The newest decoded frame, if any arrived since the last call (keeps the last bloom).
    pub fn latest(&self) -> Option<Frame> {
        let mut last: Option<Frame> = None;
        while let Ok(f) = self.rx.try_recv() {
            let glow = f.glow.or_else(|| last.take().and_then(|l| l.glow));
            last = Some(Frame { img: f.img, glow });
        }
        last
    }
}

/// Play `path` in a loop at exactly `size`, at most `fps` frames a second.
/// `bloom` builds the glow texture from a frame (run on the decoder thread).
pub fn play(path: &Path, size: (u32, u32), fps: u32, bloom: fn(&image::RgbaImage) -> image::RgbaImage) -> Video {
    let (tx, rx) = sync_channel::<Frame>(1);
    let (note, notes) = channel::<String>();
    let path = path.to_path_buf();
    let gap = Duration::from_secs_f64(1.0 / fps.max(1) as f64) * 9 / 10;
    std::thread::spawn(move || {
        let Some(_mf) = Mf::start() else { return };
        let mut last_sent: Option<Instant> = None;
        let mut last_glow = Instant::now();
        // where the current run of black frames started (clip time, 100 ns units)
        let mut black_since: Option<i64> = None;
        let mut reader: Option<Reader> = None;
        // the clip's last picture, kept to fade from when it starts over
        let mut tail: Option<image::RgbaImage> = None;
        loop {
            if reader.is_none() {
                match Reader::open(&path, Some(size), true) {
                    Ok(r) => {
                        let _ = note.send(format!("decoding with {}", if r.hw { "the graphics card" } else { "the processor" }));
                        reader = Some(r);
                    }
                    Err(e) => {
                        let _ = note.send(format!("can't be decoded: {e}"));
                        return;
                    }
                }
            }
            let r = reader.as_mut().unwrap();
            // a fresh pass: fade from where the last one ended into the clip's start
            let mut fade = tail.take();
            let mut start = Instant::now();
            let mut got_any = false;
            while let Some(ts) = r.read() {
                got_any = true;
                let at = Duration::from_nanos(ts.max(0) as u64 * 100);
                let now = Instant::now();
                if now > start + at + Duration::from_millis(500) {
                    start = now - at; // paused or too slow: catch up instead of racing
                } else if start + at > now {
                    std::thread::sleep(start + at - now);
                }
                // the wallpaper won't draw it: don't copy it
                if last_sent.is_some_and(|t| t.elapsed() < gap) {
                    continue;
                }
                let Some(mut img) = r.image(size) else { continue };
                // Many clips start or end on a black frame or two (a cut or a fade). Looped
                // as a wallpaper that flashes black, so short black runs are skipped and the
                // last picture stays up. Black that lasts is a dark scene and is shown.
                if is_black(&img) {
                    let since = *black_since.get_or_insert(ts);
                    if ts - since < BLACK_RUN {
                        continue;
                    }
                } else {
                    black_since = None;
                }
                if let Some(from) = &fade {
                    if ts < FADE {
                        let k = ts.max(0) as f32 / FADE as f32;
                        blend(&mut img, from, k * k * (3.0 - 2.0 * k)); // smoothstep: eases in and out
                    } else {
                        fade = None;
                    }
                }
                // near the end: keep a copy to fade from (unknown length: keep every frame)
                if r.duration == 0 || ts >= r.duration - FADE - 2_000_000 {
                    tail = Some(img.clone());
                }
                let glow = (last_glow.elapsed() >= Duration::from_secs(1)).then(|| {
                    last_glow = Instant::now();
                    bloom(&img)
                });
                last_sent = Some(Instant::now());
                // blocks while the wallpaper is paused; an error means the clip was dropped
                if tx.send(Frame { img, glow }).is_err() {
                    return;
                }
            }
            if !got_any {
                return; // nothing decodable: don't spin
            }
            // loop: jump back to the start with the same decoder, so there is no gap or flash
            black_since = None;
            if r.rewind().is_err() {
                reader = None;
            }
        }
    });
    Video { rx, notes }
}

/// Size of a `vw`×`vh` clip scaled to cover `tw`×`th` with its shape kept (rounded up to even).
fn cover(vw: u32, vh: u32, tw: u32, th: u32) -> (u32, u32) {
    let k = (tw as f64 / vw as f64).max(th as f64 / vh as f64);
    let even = |v: f64| ((v.ceil() as u32 + 1) & !1).max(2);
    (even(vw as f64 * k).max(tw), even(vh as f64 * k).max(th))
}

/// How long the end of the clip fades into its start when it loops (0.6 s, in 100 ns units).
const FADE: i64 = 6_000_000;

/// `img` = `from` faded into `img` by `k` (0 = all `from`, 1 = all `img`).
fn blend(img: &mut image::RgbaImage, from: &image::RgbaImage, k: f32) {
    if img.dimensions() != from.dimensions() {
        return;
    }
    let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
    for (d, s) in img.as_mut().iter_mut().zip(from.as_raw()) {
        *d = ((*d as u32 * k + *s as u32 * (256 - k)) >> 8) as u8;
    }
}

/// Black runs shorter than this (1 s, in 100 ns units) are skipped.
const BLACK_RUN: i64 = 10_000_000;

/// Every sampled pixel (nearly) black: a black frame, as at a cut or the end of a fade.
/// Not exactly 0: the graphics card's decoder gives video black as 16.
fn is_black(img: &image::RgbaImage) -> bool {
    img.as_raw().chunks_exact(4).step_by(499).all(|p| p[0] <= 24 && p[1] <= 24 && p[2] <= 24)
}

/// The first picture of a clip. Runs on a thread of its own: callers are pool threads and
/// the app's main thread, and COM (which Media Foundation needs) must not be left
/// initialised on them, or a file dialog opened later on the same thread can't start.
pub fn first_frame(path: &Path) -> Result<image::RgbaImage, String> {
    let p = path.to_path_buf();
    std::thread::spawn(move || {
        let _mf = Mf::start().ok_or("Media Foundation is not available")?;
        let mut r = Reader::open(&p, None, true).map_err(|e| format!("video {}: {e}", p.display()))?;
        // the first frame that isn't black (or the first frame, if the clip opens on a dark scene)
        let mut first = None;
        while let Some(ts) = r.read() {
            if let Some(img) = r.image((r.w, r.h)) {
                if !is_black(&img) {
                    return Ok(img);
                }
                let first = first.get_or_insert(img);
                if ts >= BLACK_RUN {
                    return Ok(first.clone()); // a dark opening scene: show it as it is
                }
            }
        }
        first.ok_or_else(|| format!("video {}: no frames", p.display()))
    })
    .join()
    .unwrap_or_else(|_| Err("video decoder crashed".into()))
}

/// COM + Media Foundation for the life of a thread, undone when it is dropped.
struct Mf {
    com: bool,
}

impl Mf {
    fn start() -> Option<Self> {
        unsafe {
            // fails with RPC_E_CHANGED_MODE on a thread that is already apartment-threaded: fine
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            match MFStartup(MF_VERSION, MFSTARTUP_FULL) {
                Ok(()) => Some(Self { com }),
                Err(_) => {
                    if com {
                        CoUninitialize();
                    }
                    None
                }
            }
        }
    }
}

impl Drop for Mf {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

/// A D3D11 device for the hardware decoder.
unsafe fn gpu_manager() -> windows::core::Result<IMFDXGIDeviceManager> {
    let mut dev = None;
    D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        HMODULE::default(),
        D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        None,
        D3D11_SDK_VERSION,
        Some(&mut dev),
        None,
        None,
    )?;
    let dev = dev.ok_or_else(windows::core::Error::empty)?;
    let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
    let (mut token, mut mgr) = (0u32, None);
    MFCreateDXGIDeviceManager(&mut token, &mut mgr)?;
    let mgr = mgr.ok_or_else(windows::core::Error::empty)?;
    mgr.ResetDevice(&dev, token)?;
    Ok(mgr)
}

struct Reader {
    r: IMFSourceReader,
    w: u32,
    h: u32,
    sample: Option<IMFSample>,
    /// decoding on the graphics card
    hw: bool,
    /// length of the clip in 100 ns units (0 = unknown)
    duration: i64,
}

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

impl Reader {
    /// `size`: have the decoder scale to it (rounded to even, as video sizes are).
    fn open(path: &Path, size: Option<(u32, u32)>, gpu: bool) -> windows::core::Result<Self> {
        unsafe {
            if gpu {
                if let Ok(r) = gpu_manager().and_then(|m| Self::open_with(path, size, Some(m))) {
                    return Ok(r);
                }
            }
            Self::open_with(path, size, None)
        }
    }

    /// Back to the start of the clip.
    fn rewind(&mut self) -> windows::core::Result<()> {
        unsafe { self.r.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(0i64)) }
    }

    unsafe fn open_with(path: &Path, size: Option<(u32, u32)>, mgr: Option<IMFDXGIDeviceManager>) -> windows::core::Result<Self> {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 3)?;
        let attrs = attrs.unwrap();
        // advanced processing converts and scales (on the GPU when it has a device)
        attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        if let Some(m) = &mgr {
            attrs.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, m)?;
            attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        }
        let r = MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), &attrs)?;
        r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        r.SetStreamSelection(VIDEO, true)?;
        let ty = MFCreateMediaType()?;
        ty.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        ty.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        if let Some((w, h)) = size {
            // The decoder keeps the clip's shape and pads with black bars (a phone video on a
            // wide screen was mostly bars). Scale to *cover* the size instead, keeping the
            // shape; image() then crops the middle, like pictures are fitted.
            let (w, h) = match r.GetNativeMediaType(VIDEO, 0).and_then(|t| t.GetUINT64(&MF_MT_FRAME_SIZE)) {
                Ok(fs) if (fs >> 32) > 0 && (fs as u32) > 0 => cover((fs >> 32) as u32, fs as u32, w, h),
                _ => (w, h),
            };
            ty.SetUINT64(&MF_MT_FRAME_SIZE, ((w.max(2) & !1) as u64) << 32 | (h.max(2) & !1) as u64)?;
        }
        r.SetCurrentMediaType(VIDEO, None, &ty)?;
        let cur = r.GetCurrentMediaType(VIDEO)?;
        let fs = cur.GetUINT64(&MF_MT_FRAME_SIZE)?;
        let duration = r
            .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
            .ok()
            .and_then(|v| u64::try_from(&v).ok())
            .map_or(0, |d| d as i64);
        Ok(Self { r, w: (fs >> 32) as u32, h: fs as u32, sample: None, hw: mgr.is_some(), duration })
    }

    /// Decode the next frame (kept, not copied yet): its time in 100 ns units. None at the end.
    fn read(&mut self) -> Option<i64> {
        unsafe {
            loop {
                let (mut flags, mut ts, mut sample) = (0u32, 0i64, None);
                self.r.ReadSample(VIDEO, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample)).ok()?;
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return None;
                }
                if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
                    if let Ok(fs) = self.r.GetCurrentMediaType(VIDEO).and_then(|t| t.GetUINT64(&MF_MT_FRAME_SIZE)) {
                        (self.w, self.h) = ((fs >> 32) as u32, fs as u32);
                    }
                }
                if sample.is_some() {
                    self.sample = sample;
                    return Some(ts);
                }
            }
        }
    }

    /// The last decoded frame as RGBA, placed into exactly `size` (the decoder already
    /// scaled it; this only absorbs the odd pixel from even rounding).
    fn image(&mut self, size: (u32, u32)) -> Option<image::RgbaImage> {
        let sample = self.sample.take()?;
        unsafe {
            let buf = sample.ConvertToContiguousBuffer().ok()?;
            let (mut ptr, mut pitch, mut len) = (std::ptr::null_mut::<u8>(), 0i32, 0u32);
            let b2d = buf.cast::<IMF2DBuffer>().ok();
            match &b2d {
                Some(b) => b.Lock2D(&mut ptr, &mut pitch).ok()?,
                None => {
                    buf.Lock(&mut ptr, None, Some(&mut len)).ok()?;
                    pitch = self.w as i32 * 4;
                }
            }
            let (w, h) = (self.w as usize, self.h as usize);
            let (ow, oh) = (size.0 as usize, size.1 as usize);
            let mut out = vec![0u8; ow * oh * 4];
            let (cw, ch) = (w.min(ow), h.min(oh));
            // a frame bigger than the picture (scaled to cover it): take the middle
            let (x0, y0) = ((w - cw) / 2, (h - ch) / 2);
            for (y, dst) in out.chunks_exact_mut(ow * 4).enumerate() {
                // negative pitch = stored bottom-up; rows past the clip repeat its last row
                let sy = y0 + y.min(ch.max(1) - 1);
                let src = ptr.offset(sy as isize * pitch as isize + x0 as isize * 4);
                let src = std::slice::from_raw_parts(src, cw * 4);
                for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                    d.copy_from_slice(&[s[2], s[1], s[0], 255]); // BGRX -> RGBA
                }
                if cw < ow {
                    let edge = [dst[cw * 4 - 4], dst[cw * 4 - 3], dst[cw * 4 - 2], 255];
                    for d in dst[cw * 4..].chunks_exact_mut(4) {
                        d.copy_from_slice(&edge);
                    }
                }
            }
            match &b2d {
                Some(b) => { let _ = b.Unlock2D(); }
                None => { let _ = buf.Unlock(); }
            }
            image::RgbaImage::from_raw(ow as u32, oh as u32, out)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore] // needs a clip: RWALL_TEST_VIDEO=path cargo test -- --ignored video
    fn video_decodes_and_loops() {
        let Ok(p) = std::env::var("RWALL_TEST_VIDEO") else { return };
        let p = std::path::Path::new(&p);
        let f = super::first_frame(p).unwrap();
        assert!(f.width() > 0 && f.pixels().any(|px| px[0] > 10));
        let v = super::play(p, (321, 181), 60, |i| i.clone());
        let t = std::time::Instant::now();
        let mut n = 0;
        while t.elapsed().as_secs_f32() < 3.0 {
            if let Some(f) = v.latest() {
                assert_eq!(f.img.dimensions(), (321, 181));
                n += 1;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(n > 60, "only {n} frames in 3 s"); // 2 s clip: must have looped
    }

    #[test]
    #[ignore] // RWALL_TEST_VIDEO=clip cargo test --release bench_ -- --ignored --nocapture
    #[cfg(not(rwall_settings))] // times gpu::bloom, which only the engine has
    fn bench_costs() {
        let Ok(p) = std::env::var("RWALL_TEST_VIDEO") else { return };
        let _mf = super::Mf::start().unwrap();
        let size = (1920, 1080);
        let hw = unsafe { super::gpu_manager().and_then(|m| super::Reader::open_with(std::path::Path::new(&p), Some(size), Some(m))) }.is_ok();
        let mut r = super::Reader::open(std::path::Path::new(&p), Some(size), true).unwrap();
        let (mut n, t) = (0, std::time::Instant::now());
        let (mut dec, mut cp) = (0.0, 0.0);
        let mut last = None;
        loop {
            let a = std::time::Instant::now();
            if r.read().is_none() { break; }
            let b = std::time::Instant::now();
            last = r.image(size);
            dec += (b - a).as_secs_f64();
            cp += b.elapsed().as_secs_f64();
            n += 1;
        }
        println!("gpu decoder: {hw}; decode {:.1} ms, copy+convert {:.1} ms", dec * 1000.0 / n as f64, cp * 1000.0 / n as f64);
        let per = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let img = last.unwrap();
        let t = std::time::Instant::now();
        let _ = crate::gpu::bloom(&img);
        println!("decode+scale+convert to {}x{}: {per:.1} ms/frame ({n} frames); bloom {:.1} ms (off the render thread, 1/s)", img.width(), img.height(), t.elapsed().as_secs_f64() * 1000.0);
    }
}

#[cfg(test)]
mod watch {
    /// RWALL_TEST_VIDEO=clip cargo test --release watch_ -- --ignored --nocapture
    #[test]
    #[ignore]
    fn watch_for_black_and_gaps() {
        let Ok(p) = std::env::var("RWALL_TEST_VIDEO") else { return };
        let secs: f32 = std::env::var("RWALL_TEST_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(45.0);
        let v = super::play(std::path::Path::new(&p), (1920, 1080), 30, |i| i.clone());
        let t = std::time::Instant::now();
        let mut last = t;
        let (mut n, mut dark, mut worst_gap) = (0, 0, 0u128);
        let (mut prev, mut worst_jump): (Option<image::RgbaImage>, (f64, f32)) = (None, (0.0, 0.0));
        let mut moving = 0;
        while t.elapsed().as_secs_f32() < secs {
            if let Some(f) = v.latest() {
                let sum: u64 = f.img.as_raw().iter().step_by(4 * 97).map(|b| *b as u64).sum();
                let mean = sum as f64 / (f.img.as_raw().len() / (4 * 97)) as f64;
                let gap = last.elapsed().as_millis();
                worst_gap = worst_gap.max(gap);
                if mean < 30.0 || gap > 150 {
                    println!("t={:.2}s mean={mean:.1} gap={gap}ms", t.elapsed().as_secs_f32());
                    if mean < 30.0 { dark += 1; }
                }
                if let Some(prev) = &prev {
                    let d: u64 = f.img.as_raw().iter().zip(prev.as_raw()).step_by(4 * 97).map(|(a, b)| a.abs_diff(*b) as u64).sum();
                    let d = d as f64 / (f.img.as_raw().len() / (4 * 97)) as f64;
                    if d > worst_jump.0 { worst_jump = (d, t.elapsed().as_secs_f32()); }
                    if d > 0.2 { moving += 1; }
                }
                prev = Some(f.img.clone());
                last = std::time::Instant::now();
                n += 1;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        println!("frames {n}, changed {moving}, dark {dark}, worst gap {worst_gap} ms, biggest change between frames {:.1}/255 at {:.1}s", worst_jump.0, worst_jump.1);
    }
}

#[cfg(test)]
mod switching {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

    /// RWALL_TEST_VIDEO=clip cargo test --release switching_ -- --ignored --nocapture
    #[test]
    #[ignore]
    fn switching_clips_leaves_threads_clean_and_never_hangs() {
        let Ok(p) = std::env::var("RWALL_TEST_VIDEO") else { return };
        let p = std::path::PathBuf::from(p);
        let t = std::time::Instant::now();
        for i in 0..12 {
            // what the settings app does for a thumbnail, then a file dialog on that thread
            let q = p.clone();
            std::thread::spawn(move || {
                super::first_frame(&q).unwrap();
                let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                assert!(hr.is_ok(), "thread left in the wrong COM mode: {hr:?}");
                unsafe { CoUninitialize() };
            })
            .join()
            .unwrap();
            // what the engine does when the picture changes: stop the old clip, start another
            let v = super::play(&p, (640, 360), 30, |i| i.clone());
            let w = std::time::Instant::now();
            while v.latest().is_none() && w.elapsed().as_secs() < 5 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert!(w.elapsed().as_secs() < 5, "no frame after switch {i}");
        }
        println!("12 switches in {:.1}s", t.elapsed().as_secs_f32());
    }
}

#[cfg(test)]
mod levels {
    /// RWALL_TEST_VIDEO=clip RWALL_TEST_AT=secs: per-channel min/mean/max of that frame at 640x360
    #[test]
    #[ignore]
    fn levels_at() {
        let Ok(p) = std::env::var("RWALL_TEST_VIDEO") else { return };
        let at: f64 = std::env::var("RWALL_TEST_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(5.0);
        let _mf = super::Mf::start().unwrap();
        for gpu in [true, false] {
            let mut r = super::Reader::open(std::path::Path::new(&p), Some((640, 360)), gpu).unwrap();
            while let Some(ts) = r.read() {
                if (ts as f64) / 1e7 + 0.001 >= at {
                    let img = r.image((640, 360)).unwrap();
                    let mut st = [(255u8, 0u64, 0u8); 3];
                    for px in img.pixels() {
                        for c in 0..3 { st[c].0 = st[c].0.min(px[c]); st[c].1 += px[c] as u64; st[c].2 = st[c].2.max(px[c]); }
                    }
                    let n = (640 * 360) as u64;
                    println!("hw={} t={:.2} RGB min/mean/max: {:?}", r.hw, ts as f64 / 1e7, st.map(|(a, b, c)| (a, b / n, c)));
                    // brightest pixel in each 64-px-wide column band: 0 = black bar
                    let bands: Vec<u8> = (0..10).map(|b| (b * 64..b * 64 + 64).flat_map(|x| (0..360).map(move |y| (x, y))).map(|(x, y)| img.get_pixel(x, y).0[..3].iter().copied().max().unwrap()).max().unwrap()).collect();
                    println!("   brightest per column band, left to right: {bands:?}");
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod ends {
    /// RWALL_TEST_DIR=folder: for each clip, its length as Media Foundation reports it and the last frames
    #[test]
    #[ignore]
    fn ends_of_clips() {
        let Ok(d) = std::env::var("RWALL_TEST_DIR") else { return };
        let _mf = super::Mf::start().unwrap();
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if !super::is_video(&p) { continue; }
            let mut r = super::Reader::open(&p, Some((320, 180)), true).unwrap();
            let (mut last, mut last_lit, mut n) = (0i64, 0i64, 0);
            while let Some(ts) = r.read() {
                n += 1;
                last = ts;
                if ts >= r.duration - 30_000_000 {
                    if let Some(img) = r.image((320, 180)) {
                        if !super::is_black(&img) { last_lit = ts; }
                    }
                }
            }
            let window = r.duration - super::FADE - 2_000_000;
            println!("{:45} frames {n:5} length {:7.3}s last frame {:7.3}s last picture {:7.3}s -> fade {}",
                p.file_name().unwrap().to_string_lossy(), r.duration as f64 / 1e7, last as f64 / 1e7, last_lit as f64 / 1e7,
                if last_lit >= window { "yes" } else { "NO" });
        }
    }
}

#[cfg(test)]
mod fit {
    #[test]
    fn cover_keeps_the_shape_and_fills() {
        assert_eq!(super::cover(1080, 1920, 1920, 1080), (1920, 3414)); // phone video on a wide screen
        assert_eq!(super::cover(1920, 1080, 1920, 1080), (1920, 1080));
        let (w, h) = super::cover(1920, 1072, 2400, 1350); // a little wider than the picture
        assert!(w >= 2400 && h >= 1350 && h <= 1352);
    }
}
