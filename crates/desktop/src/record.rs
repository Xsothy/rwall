//! `rwall.exe --record out.mp4 [--time day|dawn|dusk|night|HH:MM] [--weather live|clear|cloudy|rain|storm|fog|snow]
//! [--wind 2.5] [--seconds 10] [--fps 30] [--size 1920x1080] [--particles none] [--clumps cut.png]`:
//! renders the scene from wallpaper.toml into an MP4 without touching the desktop.
//!
//! It runs the wallpaper's own frame: the same weather look (`config::load` with the weather),
//! the same light and colour grade (`grade::light`), the four pictures blended for the time,
//! lightning flashes and the leaves, so the video shows exactly what the desktop would.
//! `--time` and `--weather` take what the weather widget's preview buttons take (06:00 sunrise,
//! 18:00 sunset, as with no live weather); without `--weather` no weather look is applied.
//! Encoded with Windows' own H.264 encoder (Media Foundation).
use crate::{config, gpu, grade, motion, sky, sway, weather};
use std::path::{Path, PathBuf};
use windows::core::HSTRING;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

pub fn run(cfg_path: &Path, args: &[String]) -> Result<PathBuf, String> {
    let out = PathBuf::from(arg(args, "--record").filter(|a| !a.starts_with("--")).unwrap_or("rwall-record.mp4"));
    let num = |n: &str, d: f32| arg(args, n).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    let seconds = num("--seconds", 10.0).clamp(1.0, 600.0);
    let fps = num("--fps", 30.0).clamp(10.0, 60.0) as u32;
    let (w, h) = arg(args, "--size").and_then(|s| s.split_once('x'))
        .and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))
        .unwrap_or((1920, 1080));
    let (w, h) = (w.clamp(64, 3840) & !1, h.clamp(64, 2160) & !1);

    // the time shown, as the widget's time buttons / `mode` pick it (main.rs fixed_time)
    let (rise, set) = (360.0_f32, 1080.0_f32);
    let moment = arg(args, "--time").unwrap_or("day");
    let shown = match moment {
        "dawn" => rise,
        "day" => (rise + set) / 2.0,
        "dusk" => set,
        "night" => (set + 180.0).rem_euclid(1440.0),
        m => m
            .split_once(':')
            .and_then(|(h, mi)| Some(h.trim().parse::<f32>().ok()? * 60.0 + mi.trim().parse::<f32>().ok()?))
            .ok_or_else(|| format!("--time {m}: use day, dawn, dusk, night or HH:MM"))?,
    };

    // the weather look, as the widget's weather buttons pick it (weather::SIMS / synth)
    let wx = match arg(args, "--weather") {
        None => None,
        Some(name) => {
            let sim = weather::SIMS.iter().position(|s| *s == name)
                .ok_or_else(|| format!("--weather {name}: use one of {}", weather::SIMS.join(", ")))?;
            // "live" has no reading here: it shows like a plain cloudy day, as synth does
            Some(weather::synth(sim, None, shown >= rise && shown < set))
        }
    };

    let settings = config::load(cfg_path, wx.as_ref())?;
    let mut fx = settings.effects.clone();
    fx.wind = num("--wind", fx.wind);
    fx.trees = num("--trees", fx.trees);
    fx.water = num("--water", fx.water);
    if let Some(g) = arg(args, "--gusts") {
        fx.wind_gusts = !matches!(g, "off" | "false" | "0");
    }
    if let Some(p) = arg(args, "--particles") {
        fx.particles = p.into();
    }

    // all four pictures, as the wallpaper loads them, so any time blends like on the desktop
    let im = &settings.images;
    let paths = [im.night.clone().or_else(|| settings.image.clone()), im.dawn.clone(), im.day.clone(), im.dusk.clone()];
    if paths.iter().all(Option::is_none) {
        return Err("no picture in wallpaper.toml".into());
    }
    let side = w.max(h) * 5 / 4;
    let mut pics: [Option<image::RgbaImage>; 4] = [None, None, None, None];
    for (i, p) in paths.iter().enumerate() {
        if let Some(p) = p {
            let img = crate::video::open_any(p).map_err(|e| format!("{}: {e}", p.display()))?;
            pics[i] = Some(img.resize(side, side, image::imageops::FilterType::Triangle).to_rgba8());
        }
    }
    let img = pics[2].as_ref().or(pics[0].as_ref()).or(pics.iter().flatten().next()).cloned().ok_or("no picture in wallpaper.toml")?;
    let mask_img = match &im.mask {
        Some(p) => {
            let m = crate::video::open_any(p).map_err(|e| format!("{}: {e}", p.display()))?;
            Some(m.resize_to_fill(img.width(), img.height(), image::imageops::FilterType::Nearest).to_rgba8())
        }
        None => None, // no mask: water and trees stay still
    };
    let mask = mask_img.as_ref().map_or_else(|| image::RgbaImage::new(1, 1), motion::from_painted);
    let mut leaves = mask_img.as_ref().and_then(|m| sway::Sway::build(&img, m, fx.pixel_rows));
    if let Some(s) = &leaves {
        eprintln!("leaves: {}", s.summary());
    }
    // --check-mask [overlay.png]: audit the mask against the Day picture and stop
    if args.iter().any(|a| a == "--check-mask") {
        let m = mask_img.as_ref().ok_or("no [images] mask in wallpaper.toml")?;
        let rep = motion::check_mask(&img, m);
        eprintln!("{}", rep.summary());
        if let Some(p) = arg(args, "--check-mask").filter(|a| !a.starts_with("--")) {
            rep.overlay(&img, m).save(p).map_err(|e| format!("{p}: {e}"))?;
            return Ok(PathBuf::from(p));
        }
        return Ok(im.mask.clone().unwrap_or_default());
    }
    // --clumps cut.png: save how the mask's leaves were cut (one colour per clump) and stop
    if let Some(p) = arg(args, "--clumps") {
        let s = leaves.as_ref().ok_or("the mask has no leaves (green or blue)")?;
        s.debug_image().save(p).map_err(|e| format!("{p}: {e}"))?;
        return Ok(PathBuf::from(p));
    }
    // what the wallpaper measures once per picture (main.rs sync_images)
    let own_light: [f32; 4] = std::array::from_fn(|i| pics[i].as_ref().map_or(0.0, |p| grade::picture_light(p, i)));
    let found: [f32; 4] = std::array::from_fn(|i| pics[i].as_ref().map_or(0.0, |p| sky::horizon(&sky::mask(p))));
    let horizon = im.horizon.map_or(found, |h| [h; 4]);
    // the light for the time and weather: picture weights and colour grade (main.rs, every frame)
    let (weights, grade) = grade::light(shown, rise, set, (im.dawn_minutes, im.dusk_minutes), &settings.light, wx.as_ref(), own_light);
    eprintln!(
        "time {:02}:{:02}, weather {}, wind {:.2}, particles {}",
        (shown / 60.0) as u32, (shown % 60.0) as u32,
        wx.as_ref().map_or("none", |w| w.cond), fx.wind, fx.particles
    );

    let open = |cpu| pollster::block_on(gpu::Gpu::<()>::from_surfaces(crate::dx12_instance(), Vec::new(), cpu));
    let cpu = settings.renderer == "cpu";
    let mut gpu = open(cpu).or_else(|e| {
        if cpu {
            return Err(e);
        }
        eprintln!("graphics chip: {e}; recording on the processor instead");
        open(true)
    })?;
    eprintln!("drawing on {}", gpu.adapter_name());
    let imgs: [Option<&image::RgbaImage>; 4] = std::array::from_fn(|i| pics[i].as_ref());
    gpu.set_images(imgs, &mask);
    gpu.set_sway(leaves.as_ref().map(|s| s.map()));

    let mut enc = Encoder::new(&out, w, h, fps)?;
    let frames = (seconds * fps as f32) as u32;
    for i in 0..frames {
        let t = i as f32 / fps as f32 * fx.speed;
        if let Some(s) = leaves.as_mut() {
            if let Some(m) = s.step(t, fx.speed / fps as f32, fx.wind, fx.trees * 2.0) {
                gpu.set_sway(Some(m));
            }
        }
        let (flash, _) = rwall_core::flash::lightning(i as f32 / fps as f32);
        let u = gpu::Uniforms::new(&fx, gpu.img_size, t, weights, &grade)
            .flash(flash)
            .fast_sampling(settings.performance.fast_sampling)
            .horizon(horizon);
        let frame = gpu.render_offscreen(u, w, h);
        enc.write(&frame, i)?;
        if i % fps == 0 {
            eprint!("\rrecording {}/{} s", i / fps, seconds as u32);
        }
    }
    enc.finish()?;
    eprintln!("\rsaved {}            ", out.display());
    Ok(out)
}

struct Encoder {
    writer: IMFSinkWriter,
    stream: u32,
    w: u32,
    h: u32,
    frame_ns: i64,
}

impl Encoder {
    fn new(path: &Path, w: u32, h: u32, fps: u32) -> Result<Self, String> {
        let e = |e: windows::core::Error| format!("video encoder: {e}");
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_FULL).map_err(e)?;
            let _ = std::fs::remove_file(path);
            let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, None).map_err(e)?;
            let size = (w as u64) << 32 | h as u64;
            let rate = (fps as u64) << 32 | 1;
            let outt = MFCreateMediaType().map_err(e)?;
            outt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(e)?;
            outt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).map_err(e)?;
            outt.SetUINT32(&MF_MT_AVG_BITRATE, (w * h * fps / 3).max(4_000_000)).map_err(e)?; // high quality: fine leaf detail
            outt.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(e)?;
            outt.SetUINT64(&MF_MT_FRAME_SIZE, size).map_err(e)?;
            outt.SetUINT64(&MF_MT_FRAME_RATE, rate).map_err(e)?;
            outt.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1).map_err(e)?;
            let stream = writer.AddStream(&outt).map_err(e)?;
            let int = MFCreateMediaType().map_err(e)?;
            int.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(e)?;
            int.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).map_err(e)?;
            int.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(e)?;
            int.SetUINT32(&MF_MT_DEFAULT_STRIDE, 4 * w).map_err(e)?; // top-down rows
            int.SetUINT64(&MF_MT_FRAME_SIZE, size).map_err(e)?;
            int.SetUINT64(&MF_MT_FRAME_RATE, rate).map_err(e)?;
            int.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1).map_err(e)?;
            writer.SetInputMediaType(stream, &int, None).map_err(e)?;
            writer.BeginWriting().map_err(e)?;
            Ok(Self { writer, stream, w, h, frame_ns: 10_000_000 / fps as i64 })
        }
    }

    fn write(&mut self, img: &image::RgbaImage, i: u32) -> Result<(), String> {
        let e = |e: windows::core::Error| format!("video encoder: {e}");
        let len = 4 * self.w * self.h;
        unsafe {
            let buf = MFCreateMemoryBuffer(len).map_err(e)?;
            let mut p = std::ptr::null_mut();
            buf.Lock(&mut p, None, None).map_err(e)?;
            let dst = std::slice::from_raw_parts_mut(p, len as usize);
            for (d, s) in dst.chunks_exact_mut(4).zip(img.as_raw().chunks_exact(4)) {
                d.copy_from_slice(&[s[2], s[1], s[0], 255]); // RGBA -> BGRA
            }
            buf.Unlock().map_err(e)?;
            buf.SetCurrentLength(len).map_err(e)?;
            let sample = MFCreateSample().map_err(e)?;
            sample.AddBuffer(&buf).map_err(e)?;
            sample.SetSampleTime(i as i64 * self.frame_ns).map_err(e)?;
            sample.SetSampleDuration(self.frame_ns).map_err(e)?;
            self.writer.WriteSample(self.stream, &sample).map_err(e)?;
        }
        Ok(())
    }

    fn finish(self) -> Result<(), String> {
        unsafe { self.writer.Finalize().map_err(|e| format!("video encoder: {e}")) }
    }
}
