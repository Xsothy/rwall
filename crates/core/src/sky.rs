//! Where the sky is in a picture, so cloud shadows fall on the land but never on the sky.
//! Sky is the smooth (low-texture) area joined to the top edge: blue day skies, sunrise and
//! sunset gradients and night skies all are; trees, rocks and ground are textured. A picture
//! seen from above has no sky touching the top, so it gets none.
use image::RgbaImage;

/// Work size for the search: plenty for a soft mask, fast at load.
const W: u32 = 320;

/// Sky amount (0..1) for each pixel of `img`, at `img`'s size.
pub fn mask(img: &RgbaImage) -> image::GrayImage {
    let h = ((W as u64 * img.height() as u64) / img.width().max(1) as u64).max(1) as u32;
    let small = image::imageops::resize(img, W, h, image::imageops::FilterType::Triangle);
    let (w, h) = (W as usize, h as usize);
    let luma: Vec<f32> = small.pixels().map(|p| (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0).collect();
    // local texture: brightness spread over a small neighbourhood
    let blur = |v: &[f32], r: i32| -> Vec<f32> {
        let mut out = vec![0.0; w * h];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let (mut s, mut n) = (0.0, 0.0);
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (xx, yy) = (x + dx, y + dy);
                        if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                            s += v[yy as usize * w + xx as usize];
                            n += 1.0;
                        }
                    }
                }
                out[y as usize * w + x as usize] = s / n;
            }
        }
        out
    };
    let mean = blur(&luma, 2);
    let sq: Vec<f32> = luma.iter().map(|l| l * l).collect();
    let mean_sq = blur(&sq, 2);
    let texture: Vec<f32> = (0..w * h).map(|i| (mean_sq[i] - mean[i] * mean[i]).max(0.0).sqrt()).collect();
    let foliage = |i: usize| {
        let p = small.get_pixel((i % w) as u32, (i / w) as u32);
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        g > r * 1.08 && g > b * 1.08 && g > 60.0 // clearly green: leaves, not sky
    };
    // strict on purpose: lit tree trunks and water reflections are smooth too, so this finds
    // the open sky reliably and the horizon is estimated from it (see `horizon`)
    let smooth: Vec<bool> = (0..w * h).map(|i| !foliage(i) && texture[i] < 0.045).collect();

    // flood from the top edge through smooth pixels
    let mut sky = vec![false; w * h];
    let mut stack: Vec<usize> = (0..w).filter(|&x| smooth[x]).collect();
    for &i in &stack {
        sky[i] = true;
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % w, i / w);
        let mut go = |j: usize| {
            if smooth[j] && !sky[j] {
                sky[j] = true;
                stack.push(j);
            }
        };
        if x > 0 { go(i - 1); }
        if x + 1 < w { go(i + 1); }
        if y > 0 { go(i - w); }
        if y + 1 < h { go(i + w); }
    }
    // a real sky spans a good part of the top edge (a path or a bright leaf there doesn't)
    let top = (0..w).filter(|&x| sky[x]).count();
    if top < w / 6 || sky.iter().filter(|s| **s).count() < w * h / 50 {
        return image::GrayImage::new(img.width(), img.height());
    }
    // fill small gaps (stars, small clouds, the sun), then soften the horizon
    let filled = blur(&sky.iter().map(|s| *s as u8 as f32).collect::<Vec<_>>(), 3);
    let solid: Vec<f32> = filled.iter().map(|v| (*v > 0.35) as u8 as f32).collect();
    let soft = blur(&solid, 2);
    let small_mask = image::GrayImage::from_fn(w as u32, h as u32, |x, y| image::Luma([(soft[y as usize * w + x as usize] * 255.0) as u8]));
    image::imageops::resize(&small_mask, img.width(), img.height(), image::imageops::FilterType::Triangle)
}

/// Where the sky ends, as a share of the picture's height from the top (0 = no sky). Taken
/// from the open sky found by `mask`, a little below most of it, so the lower sky, the
/// horizon glow and distant clouds above that line get no cloud shadows either.
pub fn horizon(m: &image::GrayImage) -> f32 {
    let (w, h) = (m.width(), m.height());
    let mut lows: Vec<f32> = (0..w)
        .filter_map(|x| (0..h).rev().find(|&y| m.get_pixel(x, y)[0] > 128).map(|y| y as f32 / h as f32))
        .collect();
    if lows.len() < (w / 6) as usize {
        return 0.0;
    }
    lows.sort_by(f32::total_cmp);
    let low = lows[lows.len() * 85 / 100];
    (low + 0.08).min(0.75)
}

/// Share of the picture that is sky (0..1).
#[cfg(test)]
pub fn amount(m: &image::GrayImage) -> f32 {
    m.pixels().map(|p| p[0] as f32 / 255.0).sum::<f32>() / (m.width() * m.height()).max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_on_top_ground_below() {
        // a smooth blue gradient above a noisy green "forest"
        let img = RgbaImage::from_fn(400, 240, |x, y| {
            if y < 100 {
                image::Rgba([90, 140, (200 + y / 4) as u8, 255])
            } else {
                let n = ((x * 7919 + y * 104729) % 97) as u8;
                image::Rgba([30 + n / 3, 90 + n, 40 + n / 4, 255])
            }
        });
        let m = mask(&img);
        assert!(m.get_pixel(200, 30)[0] > 230, "sky found");
        assert!(m.get_pixel(200, 200)[0] < 20, "forest isn't sky");
        // seen from above: all texture, no sky
        let top_down = RgbaImage::from_fn(400, 240, |x, y| {
            let n = ((x * 7919 + y * 104729) % 97) as u8;
            image::Rgba([30 + n / 3, 90 + n, 40 + n / 4, 255])
        });
        assert_eq!(amount(&mask(&top_down)), 0.0);
        assert_eq!(horizon(&mask(&top_down)), 0.0);
        // sky over the top 100 of 240 rows: the horizon is a little below it
        let hz = horizon(&m);
        assert!(hz > 100.0 / 240.0 && hz < 0.55, "{hz}");
    }
}
