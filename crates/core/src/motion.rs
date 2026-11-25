//! Where the picture has water that ripples and trees that sway: a mask the user makes once
//! per scene (`[images] mask`), by hand or with an AI image generator (AI_PROMPT). Pure red =
//! water, pure green = tree crowns, pure blue = bushes, black = still. Without a mask nothing
//! moves: guessing from colours moved lawns and houses.
//!
//! Leaves are cut into clumps and posed on the CPU (sway.rs). The shader gets this small soft
//! copy for the water: red = still water, blue = waterfall, green = how far down its fall a
//! spot is (0 at the lip .. 1 at the base), alpha = water blurred, i.e. how far from the shore
//! (0.5 at the shore, 1 in open water).
use image::{Rgba, RgbaImage};

/// Work width: plenty for soft edges, small on the GPU.
const W: u32 = 640;

/// `img` is the mask already cropped like the pictures. Pure red = water, cyan = waterfalls;
/// white, yellow and grey stay still, so an outline or a stray highlight does nothing.
pub fn from_painted(img: &RgbaImage) -> RgbaImage {
    let h = ((W as u64 * img.height() as u64) / img.width().max(1) as u64).max(1) as u32;
    let small = image::imageops::resize(img, W, h, image::imageops::FilterType::Triangle);
    let mut out = RgbaImage::new(W, h);
    for (o, p) in out.pixels_mut().zip(small.pixels()) {
        let [r, g, b] = [p[0] as i32, p[1] as i32, p[2] as i32];
        // a pixel counts by how much its colour stands out from the other channels
        let water = (r - g.max(b)).clamp(0, 255) as u8;
        let fall = (g.min(b) - r).clamp(0, 255) as u8;
        *o = Rgba([water, 0, fall, 255]);
    }
    let mut out = image::imageops::blur(&out, 0.8);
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
