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

/// What a single painted mask pixel asks the scene to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskKind {
    Still,
    Water,
    Waterfall,
    Tree,
    Bush,
    LappingLine,
}

/// Classify a painted mask pixel cleanly using channel dominance so anti-aliased outlines,
/// white, yellow, and grey stay `Still`.
pub fn classify_pixel([r, g, b]: [u8; 3]) -> MaskKind {
    let (r, g, b) = (r as i32, g as i32, b as i32);
    if r.min(b) - g > 128 {
        MaskKind::LappingLine
    } else if r - g.max(b) > 100 {
        MaskKind::Water
    } else if g.min(b) - r > 100 {
        MaskKind::Waterfall
    } else if g - r.max(b) > 100 {
        MaskKind::Tree
    } else if b - r.max(g) > 100 {
        MaskKind::Bush
    } else {
        MaskKind::Still
    }
}

/// Summary of potential defects found by `check_mask` against a scene's Day picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaskReport {
    pub size_mismatch: Option<((u32, u32), (u32, u32))>,
    pub specks: usize,
    pub wide_lines: usize,
    pub water_on_dry: usize,
    pub foliage_on_stone: usize,
    pub odd_colour_px: usize,
    /// Per work-grid pixel (`w` × `h`) flag bitmask: 1=speck, 2=wide line, 4=water on dry, 8=foliage on stone.
    flags: Vec<u8>,
    w: u32,
    h: u32,
}

impl MaskReport {
    pub fn issue_count(&self) -> usize {
        usize::from(self.size_mismatch.is_some())
            + self.specks
            + self.wide_lines
            + self.water_on_dry
            + self.foliage_on_stone
    }

    pub fn summary(&self) -> String {
        if self.issue_count() == 0 && self.odd_colour_px == 0 {
            return "mask ok: no defects found".into();
        }
        let mut parts = Vec::new();
        if let Some(((pw, ph), (mw, mh))) = self.size_mismatch {
            parts.push(format!("size mismatch (picture {pw}x{ph}, mask {mw}x{mh})"));
        }
        if self.water_on_dry > 0 {
            parts.push(format!("{} water region(s) over warm/dark non-water", self.water_on_dry));
        }
        if self.foliage_on_stone > 0 {
            parts.push(format!("{} foliage region(s) over flat grey/stone", self.foliage_on_stone));
        }
        if self.wide_lines > 0 {
            parts.push(format!("{} wide magenta stroke region(s) (>3.5 work px)", self.wide_lines));
        }
        if self.specks > 0 {
            parts.push(format!("{} tiny speck(s) (<4 work px)", self.specks));
        }
        if self.odd_colour_px > 0 {
            parts.push(format!("{} blended/off-palette px", self.odd_colour_px));
        }
        format!("mask check: {}", parts.join("; "))
    }

    /// Render a visual audit overlay over `pic` highlighting flagged regions in bright red/yellow.
    pub fn overlay(&self, pic: &RgbaImage, mask: &RgbaImage) -> RgbaImage {
        let (pw, ph) = pic.dimensions();
        let m_full = if mask.dimensions() == (pw, ph) {
            std::borrow::Cow::Borrowed(mask)
        } else {
            std::borrow::Cow::Owned(image::imageops::resize(mask, pw, ph, image::imageops::FilterType::Nearest))
        };
        let mut out = pic.clone();
        for y in 0..ph {
            let fy = ((y as u64 * self.h as u64) / ph.max(1) as u64).min(self.h.saturating_sub(1) as u64) as usize;
            for x in 0..pw {
                let fx = ((x as u64 * self.w as u64) / pw.max(1) as u64).min(self.w.saturating_sub(1) as u64) as usize;
                let flag = self.flags.get(fy * self.w as usize + fx).copied().unwrap_or(0);
                let p = out.get_pixel_mut(x, y);
                let mp = m_full.get_pixel(x, y);
                if flag != 0 {
                    // Bright highlight: yellow for wide lines/specks, hot red-pink for bad regions
                    let hi = if flag & 12 != 0 { [255.0, 40.0, 90.0] } else { [255.0, 220.0, 30.0] };
                    for c in 0..3 {
                        p[c] = (p[c] as f32 * 0.35 + hi[c] * 0.65).round() as u8;
                    }
                } else {
                    for c in 0..3 {
                        p[c] = (p[c] as f32 * 0.65 + mp[c] as f32 * 0.22).round() as u8;
                    }
                }
                p[3] = 255;
            }
        }
        out
    }
}

/// Audit a painted `mask` against the scene's Day `pic` for common mask defects:
/// dimension mismatches, wide magenta strokes, tiny specks, water over warm/dark interiors,
/// and foliage over flat grey stone/architecture.
pub fn check_mask(pic: &RgbaImage, mask: &RgbaImage) -> MaskReport {
    let mut rep = MaskReport::default();
    if pic.dimensions() != mask.dimensions() {
        rep.size_mismatch = Some((pic.dimensions(), mask.dimensions()));
    }
    let h = ((W as u64 * pic.height() as u64) / pic.width().max(1) as u64).max(1) as u32;
    rep.w = W;
    rep.h = h;
    let n = (W * h) as usize;
    rep.flags = vec![0u8; n];

    let p_small = image::imageops::resize(pic, W, h, image::imageops::FilterType::Triangle);
    let m_small = image::imageops::resize(mask, W, h, image::imageops::FilterType::Nearest);
    let kinds: Vec<MaskKind> = m_small.pixels().map(|p| classify_pixel([p[0], p[1], p[2]])).collect();

    for (p, &k) in m_small.pixels().zip(&kinds) {
        let hi = p[0].max(p[1]).max(p[2]) as i32;
        let lo = p[0].min(p[1]).min(p[2]) as i32;
        if k == MaskKind::Still && hi - lo > 60 {
            rep.odd_colour_px += 1;
        }
    }

    // Check wide magenta strokes from full-res stroke width scaled to work grid.
    let (iw, ih) = (mask.width().max(1), mask.height().max(1));
    let widths = stroke_widths(iw, ih, |x, y| classify_pixel([mask.get_pixel(x, y)[0], mask.get_pixel(x, y)[1], mask.get_pixel(x, y)[2]]) == MaskKind::LappingLine);
    let scale = W as f32 / iw as f32;
    let mut wide_grid = vec![false; n];
    for y in 0..ih {
        for x in 0..iw {
            let wpx = widths[(y * iw + x) as usize] * scale;
            if wpx > 3.5 {
                let lx = ((x as u64 * W as u64 / iw as u64) as usize).min(W as usize - 1);
                let ly = ((y as u64 * h as u64 / ih as u64) as usize).min(h as usize - 1);
                wide_grid[ly * W as usize + lx] = true;
            }
        }
    }
    for comp in components(W, h, |i| wide_grid[i]) {
        if comp.len() >= 3 {
            rep.wide_lines += 1;
            for i in comp {
                rep.flags[i] |= 2;
            }
        }
    }

    // Specks: tiny isolated non-Still islands (< 4 work pixels).
    for comp in components(W, h, |i| kinds[i] != MaskKind::Still) {
        if comp.len() < 4 {
            rep.specks += 1;
            for i in comp {
                rep.flags[i] |= 1;
            }
        }
    }

    // Water regions over warm dry surfaces or dark interior doorways.
    let p_raw = p_small.as_raw();
    for comp in components(W, h, |i| kinds[i] == MaskKind::Water) {
        if comp.len() < 8 {
            continue;
        }
        let bad = comp.iter().filter(|&&i| {
            let (r, g, b) = (p_raw[i * 4] as i32, p_raw[i * 4 + 1] as i32, p_raw[i * 4 + 2] as i32);
            let warm_dry = r > b + 28 && r > g + 8;
            let dark_door = r.max(g).max(b) < 38 && b <= r + 4;
            warm_dry || dark_door
        }).count();
        if bad * 10 >= comp.len() * 7 {
            rep.water_on_dry += 1;
            for i in comp {
                rep.flags[i] |= 4;
            }
        }
    }

    // Foliage regions over flat neutral grey/stone architecture.
    for comp in components(W, h, |i| matches!(kinds[i], MaskKind::Tree | MaskKind::Bush)) {
        if comp.len() < 10 {
            continue;
        }
        let stone = comp.iter().filter(|&&i| {
            let (r, g, b) = (p_raw[i * 4] as i32, p_raw[i * 4 + 1] as i32, p_raw[i * 4 + 2] as i32);
            r.max(g).max(b) - r.min(g).min(b) < 22 && g <= r.max(b) + 8
        }).count();
        if stone * 4 >= comp.len() * 3 {
            rep.foliage_on_stone += 1;
            for i in comp {
                rep.flags[i] |= 8;
            }
        }
    }

    rep
}

fn components(w: u32, h: u32, pred: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let (w, h) = (w as usize, h as usize);
    let n = w * h;
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for start in 0..n {
        if seen[start] || !pred(start) {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut comp = Vec::new();
        while let Some(i) = stack.pop() {
            comp.push(i);
            let (x, y) = (i % w, i / w);
            for j in [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ].into_iter().flatten() {
                if !seen[j] && pred(j) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        out.push(comp);
    }
    out
}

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
    // When no magenta lines are painted, suppress auto-shoreline dashes next to elevated Tree crowns.
    let small_kinds: Vec<MaskKind> = small.pixels().map(|p| classify_pixel([p[0], p[1], p[2]])).collect();
    for y in 0..h {
        for x in 0..W {
            let idx = (y * W + x) as usize;
            let o = out.get_pixel_mut(x, y);
            if lines {
                o[1] = line.get_pixel(x, y)[0];
            } else {
                let mut near_tree = false;
                let y0 = y.saturating_sub(3);
                let y1 = (y + 3).min(h - 1);
                let x0 = x.saturating_sub(3);
                let x1 = (x + 3).min(W - 1);
                'scan: for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        if small_kinds[(yy * W + xx) as usize] == MaskKind::Tree {
                            near_tree = true;
                            break 'scan;
                        }
                    }
                }
                o[1] = if near_tree && idx < small_kinds.len() { 190 } else { 255 };
            }
        }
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
pub const AI_PROMPT: &str = "Trace the exact silhouettes of the attached artwork into a solid \
flat-colour animation mask at the exact same size, framing and composition, so the mask lines up \
pixel for pixel. Do not redraw or shift objects. Paint ONLY with 5 pure flat unshaded colours:\n\
- Pure red #FF0000: open horizontal water surfaces only (ponds, lakes, rivers, canals, the sea, \
puddles). Leave boats, bridges, stepping stones, lily pads, reeds, dark doorways, windows, \
building interiors and shadows #000000.\n\
- Pure cyan #00FFFF: waterfalls and cascading whitewater only, from the lip to the splash.\n\
- Pure green #00FF00: leafy tree crowns (dense foliage clusters only, leaving trunks and branches \
#000000; keep separate trees separated).\n\
- Pure blue #0000FF: low bushes, shrubs, hedges and flowering foliage only (keep adjacent stone \
walls, railings, fences, lanterns, banners, roofs and buildings #000000).\n\
- Pure black #000000: everything else: sky, clouds, ground, paths, stairs, grass, lawns, crops, \
rocks, buildings, roofs, windows, doorways, stonework, tree trunks and people.\n\
Flat solid shapes with hard crisp edges. No shading, no gradients, no outlines, no magenta lines, \
no texture, no glow, no text, no anti-aliasing halos.";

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

    #[test]
    fn classify_pixel_handles_palette_and_fringes() {
        assert_eq!(super::classify_pixel([255, 0, 0]), super::MaskKind::Water);
        assert_eq!(super::classify_pixel([0, 255, 255]), super::MaskKind::Waterfall);
        assert_eq!(super::classify_pixel([0, 255, 0]), super::MaskKind::Tree);
        assert_eq!(super::classify_pixel([0, 0, 255]), super::MaskKind::Bush);
        assert_eq!(super::classify_pixel([255, 0, 255]), super::MaskKind::LappingLine);
        assert_eq!(super::classify_pixel([128, 128, 128]), super::MaskKind::Still);
        assert_eq!(super::classify_pixel([0, 0, 0]), super::MaskKind::Still);
    }

    #[test]
    fn check_mask_flags_wide_lines_specks_and_bad_regions() {
        let pic = RgbaImage::from_fn(640, 360, |x, y| {
            if (50..80).contains(&x) && (50..80).contains(&y) {
                Rgba([140, 140, 145, 255]) // grey stone under blue bush
            } else if (150..180).contains(&x) && (150..180).contains(&y) {
                Rgba([25, 20, 20, 255]) // dark doorway under red water
            } else {
                Rgba([30, 120, 170, 255]) // blue-green water
            }
        });
        let mask = RgbaImage::from_fn(640, 360, |x, y| {
            if (50..80).contains(&x) && (50..80).contains(&y) {
                Rgba([0, 0, 255, 255]) // stone painted blue
            } else if (150..180).contains(&x) && (150..180).contains(&y) {
                Rgba([255, 0, 0, 255]) // doorway painted red
            } else if (200..260).contains(&x) && (200..208).contains(&y) {
                Rgba([255, 0, 255, 255]) // 8px wide magenta line
            } else if x == 400 && y == 100 {
                Rgba([255, 0, 0, 255]) // 1px stray speck
            } else {
                Rgba([0, 0, 0, 255])
            }
        });
        let rep = super::check_mask(&pic, &mask);
        assert_eq!(rep.foliage_on_stone, 1, "{}", rep.summary());
        assert_eq!(rep.water_on_dry, 1, "{}", rep.summary());
        assert_eq!(rep.wide_lines, 1, "{}", rep.summary());
        assert_eq!(rep.specks, 1, "{}", rep.summary());
    }

    #[test]
    fn check_mask_passes_clean_scene() {
        let pic = RgbaImage::from_fn(640, 360, |_, y| {
            if y < 180 { Rgba([40, 140, 50, 255]) } else { Rgba([20, 130, 170, 255]) }
        });
        let mask = RgbaImage::from_fn(640, 360, |_, y| {
            if y < 180 { Rgba([0, 255, 0, 255]) } else if (180..182).contains(&y) { Rgba([255, 0, 255, 255]) } else { Rgba([255, 0, 0, 255]) }
        });
        let rep = super::check_mask(&pic, &mask);
        assert_eq!(rep.issue_count(), 0, "{}", rep.summary());
    }
}
