//! Where the picture has water that ripples and trees that sway: a mask the user makes once
//! per scene (`[images] mask`), by hand or with an AI image generator (AI_PROMPT). Pure red =
//! water, pure green = tree crowns, pure blue = bushes, black = still. Without a mask nothing
//! moves: guessing from colours moved lawns and houses.
//!
//! Leaves are cut into clumps and posed on the CPU (sway.rs). The shader gets this small soft
//! copy for the water: red = still water, blue = waterfall, green = how far down its fall a
//! spot is (0 at the lip .. 1 at the base), alpha = water blurred, i.e. how far from the shore
//! (0.5 at the shore, 1 in open water).
//!
//! Lapping lines: magenta strokes painted on the water say where the light dashes go (the
//! water under them still ripples). Off the falls, green carries them: 0 = off a line,
//! 1..=LINE_MAX = on a painted line, its width in work pixels times LINE_SCALE. The paint
//! sets the perspective: a thick stroke near the viewer draws thick, long dashes, a thin one
//! far away thin, short ones. A mask with no magenta at all keeps the old way, dashes a
//! little off every shore: green = 255 there.
use image::{Rgba, RgbaImage};

/// Work width: plenty for soft edges, small on the GPU.
const W: u32 = 640;

/// Green, off the falls, on a painted lapping line: its width in work pixels times
/// LINE_SCALE, at most this; 255 = no lines painted, dashes along every shore. Keep in step
/// with shader.wgsl.
pub const LINE_MAX: u8 = 153;
/// Green steps per work pixel of line width (so up to ~9.5 work pixels).
pub const LINE_SCALE: f32 = 16.0;

/// `img` is the mask already cropped like the pictures. Pure red = water, cyan = waterfalls;
/// white, yellow and grey stay still, so an outline or a stray highlight does nothing.
pub fn from_painted(img: &RgbaImage) -> RgbaImage {
    let h = ((W as u64 * img.height() as u64) / img.width().max(1) as u64).max(1) as u32;
    let small = image::imageops::resize(img, W, h, image::imageops::FilterType::Triangle);
    let mut out = RgbaImage::new(W, h);
    for (o, p) in out.pixels_mut().zip(small.pixels()) {
        let [r, g, b] = [p[0] as i32, p[1] as i32, p[2] as i32];
        // a pixel counts by how much its colour stands out from the other channels; magenta
        // (a lapping line) is water too
        let water = ((r - g.max(b)).max(0) + (r.min(b) - g).max(0)).clamp(0, 255) as u8;
        let fall = (g.min(b) - r).clamp(0, 255) as u8;
        *o = Rgba([water, 0, fall, 255]);
    }
    // lapping lines: how wide the stroke is at each magenta pixel (its shortest run across:
    // along the row, the column or a diagonal), the widest under each work pixel, so a thin
    // stroke survives the shrink. Not blurred: the shader reads it pixel for pixel.
    let (iw, ih) = (img.width().max(1), img.height().max(1));
    let on = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        p[0].min(p[2]) as i32 - p[1] as i32 > 128
    };
    let widths = stroke_widths(iw, ih, on);
    let mut line = image::GrayImage::new(W, h);
    let k = W as f32 / iw as f32; // work pixels per mask pixel
    for y in 0..ih {
        for x in 0..iw {
            let wpx = widths[(y * iw + x) as usize];
            if wpx > 0.0 {
                let v = (wpx * k * LINE_SCALE).round().clamp(1.0, LINE_MAX as f32) as u8;
                let (lx, ly) = ((x as u64 * W as u64 / iw as u64) as u32, (y as u64 * h as u64 / ih as u64) as u32);
                let l = line.get_pixel_mut(lx.min(W - 1), ly.min(h - 1));
                l[0] = l[0].max(v);
            }
        }
    }
    let lines = line.pixels().any(|l| l[0] > 0);
    let mut out = image::imageops::blur(&out, 0.8);
    for (o, l) in out.pixels_mut().zip(line.pixels()) {
        o[1] = if lines { l[0] } else { 255 };
    }
    // water depth: 0.5 at the shore rising to 1 a few art pixels in (alpha) -> lapping lines a
    // fixed distance off the shore, bigger row wobble in deep water
    let water = image::GrayImage::from_fn(W, h, |x, y| image::Luma([out.get_pixel(x, y)[0]]));
    let deep = image::imageops::blur(&water, W as f32 / 110.0);
    for (o, d) in out.pixels_mut().zip(deep.pixels()) {
        o[3] = d[0];
    }
    // waterfalls: down each column, how far along its fall a spot is. A fall that runs off the
    // bottom of the picture goes on beyond it, so its base (the splash) isn't in view.
    for x in 0..W {
        let mut y = 0;
        while y < h {
            if out.get_pixel(x, y)[2] <= 128 {
                y += 1;
                continue;
            }
            let top = y;
            while y < h && out.get_pixel(x, y)[2] > 128 {
                y += 1;
            }
            let len = (y - top) as f32 * if y == h { 2.0 } else { 1.0 };
            for yy in top..y {
                out.get_pixel_mut(x, yy)[1] = ((yy - top) as f32 / (len - 1.0).max(1.0) * 255.0).min(255.0) as u8;
            }
        }
    }
    out
}

/// For each pixel where `on` holds, the width of the stroke there in pixels: the shortest of
/// its runs along the row, the column and both diagonals (a diagonal step counts sqrt 2).
/// 0 off the stroke.
fn stroke_widths(w: u32, h: u32, on: impl Fn(u32, u32) -> bool) -> Vec<f32> {
    let (w, h) = (w as i64, h as i64);
    let n = (w * h) as usize;
    let mask: Vec<bool> = (0..n as i64).map(|i| on((i % w) as u32, (i / w) as u32)).collect();
    let mut best = vec![f32::MAX; n];
    for (dx, dy, step) in [(1i64, 0i64, 1.0f32), (0, 1, 1.0), (1, 1, std::f32::consts::SQRT_2), (1, -1, std::f32::consts::SQRT_2)] {
        let mut done = vec![false; n];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if !mask[i] || done[i] {
                    continue;
                }
                // walk back to the start of this run, then forward to its end
                let (mut sx, mut sy) = (x, y);
                while sx - dx >= 0 && sx - dx < w && sy - dy >= 0 && sy - dy < h && mask[((sy - dy) * w + sx - dx) as usize] {
                    sx -= dx;
                    sy -= dy;
                }
                let mut run = Vec::new();
                let (mut cx, mut cy) = (sx, sy);
                while cx >= 0 && cx < w && cy >= 0 && cy < h && mask[(cy * w + cx) as usize] {
                    run.push((cy * w + cx) as usize);
                    cx += dx;
                    cy += dy;
                }
                let len = run.len() as f32 * step;
                for j in run {
                    done[j] = true;
                    best[j] = best[j].min(len);
                }
            }
        }
    }
    best.into_iter().zip(mask).map(|(b, m)| if m { b } else { 0.0 }).collect()
}

/// Prompt for an AI image generator, with the scene's Day picture attached.
pub const AI_PROMPT: &str = "Make a segmentation mask of the attached picture for an animated \
wallpaper. Output exactly the same size, framing and composition as the attached picture, so the \
mask lines up with it pixel for pixel. Use only five flat colours, no other colours at all:\n\
- Pure red #FF0000: every area of open water that should ripple: ponds, lakes, rivers, the sea, \
puddles. Leave lily pads, rocks, reeds, boats and bridges in the water black.\n\
- Pure cyan #00FFFF: waterfalls and falling water, from the lip where it pours over down to the \
splash at the bottom.\n\
- Pure green #00FF00: the leafy crowns of trees that should sway in the wind, each whole \
crown right up to its outer edge. Leaves only: not trunks, not branches.\n\
- Pure blue #0000FF: bushes, shrubs and hedges that should sway gently.\n\
- Pure black #000000: everything else: sky, clouds, ground, grass, lawns, weeds, flowers, crops \
and garden beds, paths, stairs, buildings, roofs, fences, rocks, tree trunks, people, animals, \
mountains.\n\
Flat solid shapes with clean edges. No shading, no gradients, no outlines, no texture, no text, \
no glow, no anti-aliasing halos. Do not redraw or change the scene; only colour its areas.";

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};
    /// Pure red = water, cyan = waterfall; leaves (sway.rs), white, yellow, grey and black
    /// are neither.
    #[test]
    fn painted_colours() {
        let cols = [[255, 0, 0], [0, 255, 255], [0, 255, 0], [0, 0, 255], [255, 255, 255], [255, 255, 0], [128, 128, 128], [0, 0, 0]];
        let img = RgbaImage::from_fn(800, 100, |x, _| {
            let [r, g, b] = cols[(x / 100) as usize];
            Rgba([r, g, b, 255])
        });
        let m = super::from_painted(&img);
        let at = |i: u32| *m.get_pixel(i * m.width() / 8 + m.width() / 16, m.height() / 2);
        assert!(at(0)[0] > 240 && at(0)[2] < 10, "red = water");
        assert!(at(1)[2] > 240 && at(1)[0] < 10, "cyan = waterfall");
        for i in 2..8 {
            assert!(at(i)[0] < 10 && at(i)[2] < 10, "colour {i} is neither");
        }
        assert_eq!(at(0)[1], 255, "no magenta painted: dashes along every shore");
    }

    /// Magenta is water with a lapping line on it; once a mask has one, the rest of the water
    /// has none.
    #[test]
    fn lapping_lines() {
        let img = RgbaImage::from_fn(640, 200, |_, y| if (95..105).contains(&y) { Rgba([255, 0, 255, 255]) } else { Rgba([255, 0, 0, 255]) });
        let m = super::from_painted(&img);
        let at = |y: u32| *m.get_pixel(320, y * m.height() / 200);
        assert!(at(100)[0] > 240, "magenta is water");
        // 10 mask px wide = 10 work px (the mask is 640 wide)
        assert!((155..=165).contains(&(at(100)[1] as u32)) || at(100)[1] == super::LINE_MAX, "on the line: {}", at(100)[1]);
        assert!(at(20)[1] == 0 && at(180)[1] == 0, "off the line: {} {}", at(20)[1], at(180)[1]);
        assert!(at(20)[0] > 240, "red is still water");
    }

    /// The paint sets the perspective: a thin stroke reads thinner than a thick one.
    #[test]
    fn line_width_from_paint() {
        let img = RgbaImage::from_fn(640, 200, |_, y| {
            if (40..42).contains(&y) || (140..146).contains(&y) { Rgba([255, 0, 255, 255]) } else { Rgba([255, 0, 0, 255]) }
        });
        let m = super::from_painted(&img);
        let g = |y: u32| m.get_pixel(320, y * m.height() / 200)[1];
        assert_eq!(g(41), 32, "2 px stroke");
        assert_eq!(g(143), 96, "6 px stroke");
    }

    /// Down a waterfall the position runs 0 at the lip to 1 at the base; one cut by the
    /// bottom of the picture only gets half way (its base is out of view).
    #[test]
    fn waterfall_position() {
        let img = RgbaImage::from_fn(640, 400, |x, y| {
            if (100..200).contains(&x) && (100..300).contains(&y) || (400..500).contains(&x) && y >= 200 {
                Rgba([0, 255, 255, 255])
            } else {
                Rgba([0, 0, 0, 255])
            }
        });
        let m = super::from_painted(&img);
        let v = |x: u32, y: u32| m.get_pixel(x * m.width() / 640, y * m.height() / 400)[1] as i32;
        assert!(v(150, 104) < 20 && v(150, 296) > 235 && (110..145).contains(&v(150, 200)), "{} {} {}", v(150, 104), v(150, 200), v(150, 296));
        assert!(v(450, 398) < 140 && v(450, 398) > 110, "cut off: {}", v(450, 398));
    }
}
