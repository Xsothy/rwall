//! Leaves in the wind, after SpriteCook's "How to make pixel art trees move in the wind".
//!
//! Once per scene (`Sway::build`): the mask's leaves are cut into crowns (one per tree or bush,
//! split where the leafy area narrows) and every crown into leaf clumps along the picture's own
//! shading: each bright spot is a clump centre and the darker lines between them are the borders
//! (a watershed on the blurred brightness). Clumps too small to read as leaves stay with the
//! trunk, and so do whole crowns too small to be a bush: tufts of grass, crops, flowers.
//!
//! Every frame (`Sway::step`): each crown leans on a spring when a gust reaches its foot, and
//! every clump takes a pose of the hand-animation loop, driven by the gusts passing over it,
//! plus its share of the lean. Clumps are cut-outs moving by half art pixels over the others.
//! What one uncovers shows what lay just behind it: the neighbouring leaves inside the crown,
//! the background at the outline (the article's darker inside read as black cracks in a
//! painted tree).
//!
//! The shader gets `map()`: per cell (K per art pixel) where to read the picture from (r, g =
//! offset in cells + 128).
use image::{GrayAlphaImage, LumaA, Rgba, RgbaImage};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::f32::consts::TAU;

/// Cells per art pixel: clump borders follow the drawing a little finer than the art grid.
const K: usize = 2;
/// The gust pattern repeats every 20 s.
const LOOP: f32 = 20.0;
/// [enters at s, speed px/s, centre y px, half height px (0 = whole map), length px, strength];
/// heights on the article's 180 px tall map, scaled to the picture.
const GUSTS: [[f32; 6]; 6] = [
    [18.6, 65.0, 0.0, 0.0, 44.0, 1.25], // the big one, whole map
    [19.8, 65.0, 0.0, 0.0, 26.0, 0.5],  // its tail
    [1.5, 60.0, 95.0, 45.0, 30.0, 0.6],
    [6.0, 55.0, 150.0, 60.0, 34.0, 0.75],
    [7.3, 55.0, 145.0, 65.0, 30.0, 0.9], // hits just behind the one before
    [8.5, 50.0, 50.0, 55.0, 30.0, 0.55], // a light puff
];

/// The article's presets: lean per unit of gust (px), spring period (s) and damping; clump
/// seeds at least `min_dist` px apart, clumps of at least `min_size` px.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Preset {
    push: f32,
    period: f32,
    damping: f32,
    min_dist: f32,
    min_size: f32,
}
const OAK: Preset = Preset { push: 2.2, period: 2.2, damping: 0.35, min_dist: 5.0, min_size: 25.0 };
const BUSH: Preset = Preset { push: 1.4, period: 1.0, damping: 0.35, min_dist: 3.0, min_size: 10.0 };
/// Green crowns smaller than this (art px²) stay still: grass tufts, crops, flowers.
const STILL_AREA: f32 = 80.0;
/// Blue (painted as a bush) only needs to be big enough for one clump.
const STILL_AREA_BLUE: f32 = 12.0;
/// Up to this (art px², ~16 x 16) a green crown is a bush, above it a tree.
const BUSH_AREA: f32 = 250.0;
/// The article's sizes are for a big tree: crowns this wide (radius, art px) and up sway that
/// far. Smaller ones sway less, and less than in proportion, since small plants are stiffer
/// for their size: (radius / this)^1.5, so a small tree half as wide moves about a third as
/// far and a bush a quarter as wide about an eighth, but at least this share of it.
const FULL_SWAY_RADIUS: f32 = 20.0;
const MIN_SWAY: f32 = 0.15;

struct Crown {
    /// art px: middle of the bottom edge, where the gust pushes the tree
    foot: [f32; 2],
    p: Preset,
    /// how far it sways compared with a big tree (MIN_SWAY .. 1)
    scale: f32,
    lean: f32,
    vel: f32,
}

struct Clump {
    crown: usize,
    /// art px
    centre: [f32; 2],
    /// 0.35 in the middle of the crown .. 1 at its edge
    w: f32,
    /// its cells: `Sway::cells[cells.0..cells.1]`
    cells: (usize, usize),
    /// current pose, in cells (half art pixels)
    off: [i32; 2],
}

pub struct Sway {
    gw: usize,
    gh: usize,
    art: [f32; 2],
    crowns: Vec<Crown>,
    /// drawing order: back to front
    clumps: Vec<Clump>,
    cells: Vec<u32>,
    /// which clump (index into `clumps`) every cell belongs to at rest, u32::MAX = none
    owner: Vec<u32>,
    /// anything the mask calls leaves (not background to fill gaps from)
    leafy: Vec<bool>,
    map: GrayAlphaImage,
    counts: [usize; 3],
}

impl Sway {
    /// `pic`: the scene's picture, `mask`: its mask at the same size (green = trees, blue =
    /// bushes), `rows`: art pixels in the picture's height. None when the mask has no leaves.
    pub fn build(pic: &RgbaImage, mask: &RgbaImage, rows: f32) -> Option<Sway> {
        let gh = ((rows.clamp(60.0, 2000.0) * K as f32).round() as usize).max(16);
        let gw = ((gh as f64 * pic.width() as f64 / pic.height().max(1) as f64).round() as usize).max(16);
        let n = gw * gh;
        let kk = (K * K) as f32;
        let tri = image::imageops::FilterType::Triangle;
        let m = image::imageops::resize(mask, gw as u32, gh as u32, image::imageops::FilterType::Nearest);
        // 1 = trees (green), 2 = bushes (blue); red water, black and outlines stay still
        let kind: Vec<u8> = m
            .pixels()
            .map(|p| match crate::motion::classify_pixel([p[0], p[1], p[2]]) {
                crate::motion::MaskKind::Tree => 1,
                crate::motion::MaskKind::Bush => 2,
                _ => 0,
            })
            .collect();
        let leafy: Vec<bool> = kind.iter().map(|&k| k > 0).collect();
        if !leafy.contains(&true) {
            return None;
        }
        // thin bits can't be clumps: trunk edges, outlines, stalks
        let leaf = open(&leafy, gw, gh, K);

        // crowns: one per tree or bush, split where the leafy area narrows (a watershed on the
        // distance from the edge, from centres at least ~8 art px apart and ~3 deep)
        let d = dist(&leaf, gw, gh);
        let zero = vec![0u32; n];
        let centres = peaks(&d, gw, gh, &|i| leaf[i] && d[i] >= 3.0 * K as f32, 8 * K, &zero);
        let mut crown = vec![0u32; n];
        let seed_kind: Vec<u8> = std::iter::once(0).chain(centres.iter().map(|&i| kind[i])).collect();
        let seeds: Vec<(usize, u32)> = centres.iter().enumerate().map(|(k, &i)| (i, k as u32 + 1)).collect();
        flood(&seeds, &d, gw, gh, &mut crown, &|i, l| leaf[i] && kind[i] == seed_kind[l as usize]);
        let mut nc = centres.len() as u32;
        // leafy patches no centre reached (small or thin): one crown each
        for i in 0..n {
            if leaf[i] && crown[i] == 0 {
                nc += 1;
                let k0 = kind[i];
                fill(i, nc, gw, gh, &mut crown, &|j| leaf[j] && kind[j] == k0);
            }
        }
        let nc = nc as usize;
        #[derive(Clone, Copy)]
        struct Acc {
            n: usize,
            blue: usize,
            x0: usize,
            x1: usize,
            y0: usize,
            y1: usize,
        }
        let mut acc = vec![Acc { n: 0, blue: 0, x0: usize::MAX, x1: 0, y0: usize::MAX, y1: 0 }; nc + 1];
        for i in 0..n {
            let a = &mut acc[crown[i] as usize];
            a.n += 1;
            a.blue += (kind[i] == 2) as usize;
            a.x0 = a.x0.min(i % gw);
            a.x1 = a.x1.max(i % gw);
            a.y0 = a.y0.min(i / gw);
            a.y1 = a.y1.max(i / gw);
        }
        let mut counts = [0usize; 3];
        let preset: Vec<Option<Preset>> = (0..=nc)
            .map(|l| {
                let a = acc[l];
                if l == 0 || a.n == 0 {
                    return None;
                }
                let area = a.n as f32 / kk;
                let blue = a.blue * 2 > a.n;
                let p = if area < if blue { STILL_AREA_BLUE } else { STILL_AREA } {
                    None
                } else if blue || area < BUSH_AREA {
                    Some(BUSH)
                } else {
                    Some(OAK)
                };
                counts[match p { Some(OAK) => 0, Some(_) => 1, None => 2 }] += 1;
                p
            })
            .collect();

        // leaf clumps: bright spots of the blurred brightness are their centres, at least
        // min_dist apart within a crown; a watershed grows them to the darker lines between
        let small = image::imageops::resize(pic, gw as u32, gh as u32, tri);
        let lum: Vec<f32> = small.pixels().map(|p| 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32).collect();
        // bright compared with the spot's surroundings: painted scenes are lit from one side, so
        // whole crowns brighten towards it and a leaf clump's own highlight is only a small bump
        let wide = gauss(&lum, gw, gh, 4.0 * K as f32);
        let lum: Vec<f32> = gauss(&lum, gw, gh, 1.6 * K as f32).iter().zip(&wide).map(|(f, w)| f - w).collect();
        let mut seeds: Vec<usize> = Vec::new();
        for p in [OAK, BUSH] {
            let ok = |i: usize| preset[crown[i] as usize] == Some(p);
            seeds.extend(peaks(&lum, gw, gh, &ok, (p.min_dist * K as f32).round() as usize, &crown));
        }
        // a flat crown still gets one clump: its brightest spot
        let mut best = vec![(f32::NEG_INFINITY, usize::MAX); nc + 1];
        for &i in &seeds {
            best[crown[i] as usize] = (f32::INFINITY, usize::MAX);
        }
        for i in 0..n {
            let l = crown[i] as usize;
            if preset[l].is_some() && lum[i] > best[l].0 {
                best[l] = (lum[i], i);
            }
        }
        seeds.extend(best.iter().filter(|b| b.1 != usize::MAX).map(|b| b.1));
        let seed_crown: Vec<u32> = std::iter::once(0).chain(seeds.iter().map(|&i| crown[i])).collect();
        let mut clump = vec![0u32; n];
        let sl: Vec<(usize, u32)> = seeds.iter().enumerate().map(|(k, &i)| (i, k as u32 + 1)).collect();
        flood(&sl, &lum, gw, gh, &mut clump, &|i, l| crown[i] == seed_crown[l as usize]);
        // the crown's ragged edge, too thin for the opening, goes with the clump beside it (up
        // to 2 px away); left behind it shows as crumbs when the clump moves
        let mut q: VecDeque<(usize, usize)> = (0..n).filter(|&i| clump[i] > 0).map(|i| (i, 0)).collect();
        while let Some((i, d)) = q.pop_front() {
            if d >= 2 * K {
                continue;
            }
            let (x, y) = (i % gw, i / gw);
            for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                if clump[j] == 0 && leafy[j] && crown[j] == 0 {
                    clump[j] = clump[i];
                    q.push_back((j, d + 1));
                }
            }
        }

        let mut index = vec![usize::MAX; nc + 1];
        let mut crowns = Vec::new();
        // half the crown's width and height (art px)
        let mut size = Vec::new();
        for l in 1..=nc {
            if let Some(p) = preset[l] {
                index[l] = crowns.len();
                let a = acc[l];
                let foot = [((a.x0 + a.x1) as f32 * 0.5 + 0.5) / K as f32, (a.y1 + 1) as f32 / K as f32];
                let radius = (a.n as f32 / kk / std::f32::consts::PI).sqrt();
                let scale = (radius / FULL_SWAY_RADIUS).powf(1.5).clamp(MIN_SWAY, 1.0);
                crowns.push(Crown { foot, p, scale, lean: 0.0, vel: 0.0 });
                size.push([(a.x1 - a.x0 + 1) as f32 / (2 * K) as f32, (a.y1 - a.y0 + 1) as f32 / (2 * K) as f32]);
            }
        }
        let mut of: Vec<Vec<u32>> = vec![Vec::new(); seeds.len() + 1];
        for i in 0..n {
            if clump[i] > 0 {
                of[clump[i] as usize].push(i as u32);
            }
        }
        let mut clumps = Vec::new();
        let mut cells = Vec::new();
        for (l, list) in of.iter().enumerate().skip(1) {
            let c = seed_crown[l] as usize;
            // too small to read as leaves: stays with the trunk
            if (list.len() as f32) < crowns[index[c]].p.min_size * kk {
                continue;
            }
            let (sx, sy) = list.iter().fold((0.0, 0.0), |(x, y), &i| (x + (i as usize % gw) as f32, y + (i as usize / gw) as f32));
            let k = list.len() as f32;
            let centre = [(sx / k + 0.5) / K as f32, (sy / k + 0.5) / K as f32];
            clumps.push(Clump { crown: index[c], centre, w: 1.0, cells: (cells.len(), cells.len() + list.len()), off: [0, 0] });
            cells.extend_from_slice(list);
        }
        // weight: a clump in the middle of its crown moves about a third as far as one at the
        // edge (centre relative to the box around the crown's clumps, lerp 0.35 .. 1). A crown
        // of only a few clumps has them all on that box: there it's measured against the crown
        // itself, so a two-clump bush isn't all edge
        let mut bb = vec![[f32::MAX, f32::MAX, f32::MIN, f32::MIN]; crowns.len()];
        for c in &clumps {
            let b = &mut bb[c.crown];
            *b = [b[0].min(c.centre[0]), b[1].min(c.centre[1]), b[2].max(c.centre[0]), b[3].max(c.centre[1])];
        }
        for c in &mut clumps {
            let (b, s) = (bb[c.crown], size[c.crown]);
            let half = [((b[2] - b[0]) * 0.5).max(0.6 * s[0]).max(1.0), ((b[3] - b[1]) * 0.5).max(0.6 * s[1]).max(1.0)];
            let rel = [(c.centre[0] - (b[0] + b[2]) * 0.5) / half[0], (c.centre[1] - (b[1] + b[3]) * 0.5) / half[1]];
            c.w = 0.35 + 0.65 * rel[0].hypot(rel[1]).min(1.0);
        }
        // back to front: trees standing lower in the picture are nearer
        clumps.sort_by(|a, b| crowns[a.crown].foot[1].total_cmp(&crowns[b.crown].foot[1]).then(a.centre[1].total_cmp(&b.centre[1])));

        let mut owner = vec![u32::MAX; n];
        for (k, c) in clumps.iter().enumerate() {
            for &i in &cells[c.cells.0..c.cells.1] {
                owner[i as usize] = k as u32;
            }
        }
        Some(Sway {
            gw,
            gh,
            art: [gw as f32 / K as f32, gh as f32 / K as f32],
            crowns,
            clumps,
            cells,
            owner,
            leafy,
            map: GrayAlphaImage::from_pixel(gw as u32, gh as u32, LumaA([128, 128])),
            counts,
        })
    }

    /// Where every cell reads the picture from, for the shader.
    pub fn map(&self) -> &GrayAlphaImage {
        &self.map
    }

    /// For the log: what the mask was cut into.
    pub fn summary(&self) -> String {
        let [t, b, s] = self.counts;
        format!("{t} trees, {b} bushes, {} leaf clumps; {s} small leafy patches stay still", self.clumps.len())
    }

    /// Advance to time `t` (s; `dt` since the last call). `wind`: the effects' wind (1 = the
    /// article's breeze, ~25 km/h; the sign is the direction), `size`: 1 = the article's
    /// sizes. Returns the new map when a clump moved.
    ///
    /// Unlike the article (10 poses a second, whole art pixels) every frame is posed and clumps
    /// step by half art pixels (a cell): its sprites are tiny, but an art pixel of a painted
    /// wallpaper is ~4 screen pixels, and jumps that big held for 0.4 s looked choppy.
    pub fn step(&mut self, t: f32, dt: f32, wind: f32, size: f32) -> Option<&GrayAlphaImage> {
        let wf = wind.abs().min(2.5);
        // past the article's wind it grows more slowly, so a gale stays readable
        let gs = if wf < 1.0 { wf } else { 1.0 + 0.5 * (wf - 1.0) };
        // in a gale even the air between gusts keeps the leaves going
        let floor = 0.5 * smoothstep(1.2, 2.2, wf);
        let dir = if wind < 0.0 { -1.0 } else { 1.0 };
        let ys = self.art[1] / 180.0;
        // every frame: each tree's lean follows the gust at its foot on a spring
        let dt = dt.clamp(0.0, 0.25);
        let steps = (dt * 120.0).ceil().max(1.0);
        let h = dt / steps;
        for c in &mut self.crowns {
            let target = c.p.push * gs * field(t, along(c.foot, dir, self.art[0]), c.foot[1], 1.0, ys);
            let w0 = TAU / c.p.period;
            for _ in 0..steps as usize {
                c.vel += (w0 * w0 * (target - c.lean) - 2.0 * c.p.damping * w0 * c.vel) * h;
                c.lean += c.vel * h;
            }
        }
        let mut changed = false;
        for c in &mut self.clumps {
            let al = along(c.centre, dir, self.art[0]);
            let g = gs * field(t, al, c.centre[1], 1.0, ys);
            let b = (1.6 * gs * field(t, al, c.centre[1], 2.2, ys) + floor).min(1.0);
            let a = TAU * (t / 1.54 - al / 69.0);
            let cr = &self.crowns[c.crown];
            let [dx, dy] = pose_of(c.w, b, g, a, cr.lean * c.w, size * cr.scale);
            // in cells (half art pixels)
            let off = [(dir * dx * K as f32).round() as i32, (dy * K as f32).round() as i32].map(|v| v.clamp(-100, 100));
            changed |= off != c.off;
            c.off = off;
        }
        if !changed {
            return None;
        }
        self.draw();
        Some(&self.map)
    }

    fn draw(&mut self) {
        let (w, h) = (self.gw as i32, self.gh as i32);
        let buf: &mut [u8] = &mut self.map;
        buf.fill(128);
        // what a lifted clump uncovers: what lay just behind it, dragged along (the leaves next to
        // it, or at the outline the background), so the gap shows the painting, never a dark
        // crack. The background only when nothing but this clump lies between: through the
        // rest of the crown the spot keeps the painting as drawn
        let (leafy, owner) = (&self.leafy, &self.owner);
        for (k, c) in self.clumps.iter().enumerate().filter(|(_, c)| c.off != [0, 0]) {
            let (ox, oy) = (c.off[0], c.off[1]);
            let n = ox.abs().max(oy.abs());
            for &i in &self.cells[c.cells.0..c.cells.1] {
                let i = i as usize;
                let (x, y) = ((i % self.gw) as i32, (i / self.gw) as i32);
                let (sx, sy) = (x - ox, y - oy);
                if sx < 0 || sy < 0 || sx >= w || sy >= h {
                    continue;
                }
                let clear = leafy[(sy * w + sx) as usize]
                    || (1..n).all(|s| {
                        let q = ((y - (oy * s) / n) * w + x - (ox * s) / n) as usize;
                        !leafy[q] || owner[q] == k as u32
                    });
                if clear {
                    buf[i * 2] = (128 + ox) as u8;
                    buf[i * 2 + 1] = (128 + oy) as u8;
                }
            }
        }
        // then every clump at its pose, back to front
        for c in &self.clumps {
            let (ox, oy) = (c.off[0], c.off[1]);
            for &i in &self.cells[c.cells.0..c.cells.1] {
                let i = i as usize;
                let (tx, ty) = ((i % self.gw) as i32 + ox, (i / self.gw) as i32 + oy);
                if tx >= 0 && ty >= 0 && tx < w && ty < h {
                    let j = (ty * w + tx) as usize * 2;
                    buf[j] = (128 + ox) as u8;
                    buf[j + 1] = (128 + oy) as u8;
                }
            }
        }
    }

    /// A picture of the cut, for checking a mask: every clump its own colour (trees strong,
    /// bushes pale), leafy patches that stay still grey, the rest black.
    pub fn debug_image(&self) -> RgbaImage {
        let mut img = RgbaImage::from_pixel(self.gw as u32, self.gh as u32, Rgba([0, 0, 0, 255]));
        for (i, _) in self.leafy.iter().enumerate().filter(|(_, l)| **l) {
            img.put_pixel((i % self.gw) as u32, (i / self.gw) as u32, Rgba([70, 70, 70, 255]));
        }
        for (n, c) in self.clumps.iter().enumerate() {
            let hue = hash(n as f32 * 1.618) * 6.0;
            let rgb = [hue, hue + 4.0, hue + 2.0].map(|v| (((v % 6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0));
            let bush = self.crowns[c.crown].p == BUSH;
            for &i in &self.cells[c.cells.0..c.cells.1] {
                let i = i as usize;
                let px = rgb.map(|v| ((if bush { 0.55 + 0.45 * v } else { 0.15 + 0.85 * v }) * 255.0) as u8);
                img.put_pixel((i % self.gw) as u32, (i / self.gw) as u32, Rgba([px[0], px[1], px[2], 255]));
            }
        }
        img
    }
}

/// The article's pose for a clump of weight `w` at loop phase `a`, under breeze `b` and gust
/// `g`, riding its tree's lean (`ride` px): rest, up, up-right, right, back (art px, unrounded).
fn pose_of(w: f32, b: f32, g: f32, a: f32, ride: f32, size: f32) -> [f32; 2] {
    let dx = ride + w * (0.9 * b + 1.3 * g) * (0.5 - 0.5 * a.cos());
    let dy = -w * (0.75 * b + 0.5 * g) * a.sin().max(0.0);
    [dx * size, dy * size]
}

/// Distance along the wind (art px), from the side it blows from.
fn along(p: [f32; 2], dir: f32, width: f32) -> f32 {
    (if dir < 0.0 { width - p[0] } else { p[0] }) + 0.25 * p[1]
}

/// The gusts at a spot, `s` = spread (1 = the gust itself, 2.2 = the breeze around it).
fn field(t: f32, along: f32, y: f32, s: f32, ys: f32) -> f32 {
    let mut f = 0.0;
    for [enter, speed, cy, hh, len, strength] in GUSTS {
        let path = speed * LOOP;
        // blows in from beyond the upwind edge, then wraps round the 20 s loop
        let pos = speed * (t - enter).rem_euclid(LOOP) - 2.0 * len;
        let d = (along - pos + path * 0.5).rem_euclid(path) - path * 0.5;
        let mut v = strength * (-(d / (len * s)).powi(2)).exp();
        if hh > 0.0 {
            v *= (-((y - cy * ys) / (hh * ys * if s > 1.0 { 1.6 } else { 1.0 })).powi(2)).exp();
        }
        f += v;
    }
    f
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43758.547).fract().abs()
}

/// Distance (cells) from each set cell to the nearest unset one (chamfer 3-4). The picture's
/// edge isn't an edge: a crown cut by the frame goes on beyond it.
fn dist(m: &[bool], w: usize, h: usize) -> Vec<f32> {
    const INF: u32 = u32::MAX / 2;
    let mut d: Vec<u32> = m.iter().map(|&b| if b { INF } else { 0 }).collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if d[i] == 0 {
                continue;
            }
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 3);
            }
            if y > 0 {
                v = v.min(d[i - w] + 3);
                if x > 0 {
                    v = v.min(d[i - w - 1] + 4);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + 4);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if d[i] == 0 {
                continue;
            }
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + 3);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + 3);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + 4);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + 4);
                }
            }
            d[i] = v;
        }
    }
    d.iter().map(|&v| if v >= INF { (w + h) as f32 } else { v as f32 / 3.0 }).collect()
}

/// Opening with a (2r+1)² square: drops the bits thinner than that, keeps the rest as it was.
fn open(m: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let e = slide(&slide(m, w, h, r, true, true), w, h, r, true, false);
    slide(&slide(&e, w, h, r, false, true), w, h, r, false, false)
}

/// One direction of a square erosion (all set within r) or dilation (any set within r);
/// beyond the picture counts as set for erosion, so its edge doesn't eat into crowns.
fn slide(src: &[bool], w: usize, h: usize, r: usize, erode: bool, horiz: bool) -> Vec<bool> {
    let (lines, len) = if horiz { (h, w) } else { (w, h) };
    let at = |l: usize, k: usize| if horiz { l * w + k } else { k * w + l };
    let mut out = vec![false; src.len()];
    for l in 0..lines {
        let mut cnt = (0..=r.min(len - 1)).filter(|&k| src[at(l, k)]).count();
        for k in 0..len {
            let lo = k as isize - r as isize;
            let hi = k + r;
            let within = hi.min(len - 1) as isize - lo.max(0) + 1;
            out[at(l, k)] = if erode { cnt as isize == within } else { cnt > 0 };
            if lo >= 0 && src[at(l, lo as usize)] {
                cnt -= 1;
            }
            if hi + 1 < len && src[at(l, hi + 1)] {
                cnt += 1;
            }
        }
    }
    out
}

/// Largest value within r cells (a square), separable.
fn box_max(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut a = vec![f32::NEG_INFINITY; v.len()];
    for y in 0..h {
        for x in 0..w {
            a[y * w + x] = (x.saturating_sub(r)..=(x + r).min(w - 1)).map(|k| v[y * w + k]).fold(f32::NEG_INFINITY, f32::max);
        }
    }
    let mut b = vec![f32::NEG_INFINITY; v.len()];
    for y in 0..h {
        for x in 0..w {
            b[y * w + x] = (y.saturating_sub(r)..=(y + r).min(h - 1)).map(|k| a[k * w + x]).fold(f32::NEG_INFINITY, f32::max);
        }
    }
    b
}

/// Local maxima of `v` among the cells `ok` allows, at least r cells apart within one
/// `group`, highest first (like scikit-image's peak_local_max).
fn peaks(v: &[f32], w: usize, h: usize, ok: &dyn Fn(usize) -> bool, r: usize, group: &[u32]) -> Vec<usize> {
    let masked: Vec<f32> = (0..v.len()).map(|i| if ok(i) { v[i] } else { f32::NEG_INFINITY }).collect();
    let mx = box_max(&masked, w, h, r);
    let mut cand: Vec<usize> = (0..v.len()).filter(|&i| masked[i] > f32::NEG_INFINITY && masked[i] >= mx[i]).collect();
    cand.sort_by(|&a, &b| v[b].total_cmp(&v[a]).then(a.cmp(&b)));
    let mut blocked = vec![false; v.len()];
    let mut out = Vec::new();
    for i in cand {
        if blocked[i] {
            continue;
        }
        out.push(i);
        let (x, y) = (i % w, i / w);
        for yy in y.saturating_sub(r)..=(y + r).min(h - 1) {
            for xx in x.saturating_sub(r)..=(x + r).min(w - 1) {
                if group[yy * w + xx] == group[i] {
                    blocked[yy * w + xx] = true;
                }
            }
        }
    }
    out
}

/// Watershed: grow each seed's label over the cells `ok(cell, label)` allows, highest `v`
/// first, so neighbouring labels meet along the low lines between their seeds.
fn flood(seeds: &[(usize, u32)], v: &[f32], w: usize, h: usize, labels: &mut [u32], ok: &dyn Fn(usize, u32) -> bool) {
    let key = |x: f32| (x * 256.0) as i64;
    let mut heap = BinaryHeap::new();
    let mut n = 0u64;
    for &(i, l) in seeds {
        if labels[i] == 0 {
            labels[i] = l;
            heap.push((key(v[i]), Reverse(n), i));
            n += 1;
        }
    }
    while let Some((_, _, i)) = heap.pop() {
        let l = labels[i];
        let (x, y) = (i % w, i / w);
        let nb = [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)];
        for j in nb.into_iter().flatten() {
            if labels[j] == 0 && ok(j, l) {
                labels[j] = l;
                heap.push((key(v[j]), Reverse(n), j));
                n += 1;
            }
        }
    }
}

/// Label the 8-connected patch around `start` (cells `ok` allows that have no label yet).
fn fill(start: usize, l: u32, w: usize, h: usize, labels: &mut [u32], ok: &dyn Fn(usize) -> bool) {
    let mut q = VecDeque::from([start]);
    labels[start] = l;
    while let Some(i) = q.pop_front() {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            if labels[j] == 0 && ok(j) {
                labels[j] = l;
                q.push_back(j);
            }
        }
    }
}

/// Gaussian blur (sigma in cells), edges clamped.
fn gauss(v: &[f32], w: usize, h: usize, s: f32) -> Vec<f32> {
    let r = (s * 3.0).ceil() as isize;
    let k: Vec<f32> = (-r..=r).map(|i| (-((i * i) as f32) / (2.0 * s * s)).exp()).collect();
    let sum: f32 = k.iter().sum();
    let pass = |src: &[f32], horiz: bool| -> Vec<f32> {
        let mut out = vec![0.0; src.len()];
        for y in 0..h as isize {
            for x in 0..w as isize {
                let mut acc = 0.0;
                for (n, kv) in k.iter().enumerate() {
                    let o = n as isize - r;
                    let (sx, sy) = if horiz { ((x + o).clamp(0, w as isize - 1), y) } else { (x, (y + o).clamp(0, h as isize - 1)) };
                    acc += kv * src[sy as usize * w + sx as usize];
                }
                out[y as usize * w + x as usize] = acc / sum;
            }
        }
        out
    };
    pass(&pass(v, true), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Picture of a crown drawn as bright leaf blobs with dark lines between them, and its
    /// mask; plus a small tuft and a mid-sized bush beside it.
    fn scene() -> (RgbaImage, RgbaImage) {
        let (w, h) = (480, 270); // 1 px = 1 art px at rows = 270
        let pic = RgbaImage::from_fn(w, h, |x, y| {
            // leaf blobs on an 8 px grid: bright middles, dark edges
            let (fx, fy) = ((x % 8) as f32 - 3.5, (y % 8) as f32 - 3.5);
            let v = (1.0 - (fx * fx + fy * fy).sqrt() / 5.0).max(0.0);
            let g = (40.0 + 180.0 * v) as u8;
            Rgba([g / 3, g, g / 4, 255])
        });
        let mask = RgbaImage::from_fn(w, h, |x, y| {
            let d = |cx: f32, cy: f32| ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d(150.0, 120.0) < 40.0 || d(330.0, 140.0) < 7.0 || d(420.0, 60.0) < 4.0 {
                Rgba([0, 255, 0, 255])
            } else {
                Rgba([0, 0, 0, 255])
            }
        });
        (pic, mask)
    }

    #[test]
    fn crowns_become_tree_bush_and_still() {
        let (pic, mask) = scene();
        let s = Sway::build(&pic, &mask, 270.0).expect("leaves");
        assert_eq!(s.counts, [1, 1, 1], "{}", s.summary());
        let tree: Vec<_> = s.clumps.iter().filter(|c| s.crowns[c.crown].p == OAK).collect();
        // a 80 px crown with blobs 8 px apart: many clumps, each at least min_size
        assert!(tree.len() >= 15, "{} tree clumps", tree.len());
        for c in &s.clumps {
            let min = s.crowns[c.crown].p.min_size * (K * K) as f32;
            assert!((c.cells.1 - c.cells.0) as f32 >= min);
            assert!((0.35..=1.0).contains(&c.w));
        }
        // middle clumps move less than edge clumps
        let wmin = tree.iter().map(|c| c.w).fold(1.0, f32::min);
        let wmax = tree.iter().map(|c| c.w).fold(0.0, f32::max);
        assert!(wmin < 0.6 && wmax > 0.9, "weights {wmin}..{wmax}");
    }

    #[test]
    fn blue_bush_beside_green_tree_stays_a_bush() {
        let (pic, _) = scene();
        let mask = RgbaImage::from_fn(480, 270, |x, y| {
            let d = |cx: f32, cy: f32| ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d(150.0, 120.0) < 40.0 {
                Rgba([0, 255, 0, 255])
            } else if d(196.0, 120.0) < 12.0 {
                Rgba([0, 0, 255, 255])
            } else {
                Rgba([0, 0, 0, 255])
            }
        });
        let s = Sway::build(&pic, &mask, 270.0).expect("leaves");
        assert_eq!(s.counts, [1, 1, 0], "{}", s.summary());
    }

    #[test]
    fn clumps_follow_the_drawn_blobs() {
        // each clump's centre sits near the middle of a drawn blob (bright spot), not on a line
        let (pic, mask) = scene();
        let s = Sway::build(&pic, &mask, 270.0).unwrap();
        let tree = s.clumps.iter().filter(|c| s.crowns[c.crown].p == OAK);
        let mut near = 0;
        let mut all = 0;
        for c in tree {
            all += 1;
            let (fx, fy) = ((c.centre[0] % 8.0) - 4.0, (c.centre[1] % 8.0) - 4.0);
            near += (fx.abs() < 2.5 && fy.abs() < 2.5) as usize;
        }
        assert!(near * 10 >= all * 6, "{near} of {all} clumps centred on blobs");
    }

    /// A ragged edge too thin to be a clump of its own moves with the clump beside it; a stalk
    /// further out stays still.
    #[test]
    fn ragged_edge_goes_with_its_clump() {
        let (pic, _) = scene();
        let mask = RgbaImage::from_fn(480, 270, |x, y| {
            let d = ((x as f32 - 150.0).powi(2) + (y as f32 - 120.0).powi(2)).sqrt();
            if d < 40.0 || (190..198).contains(&x) && (120..122).contains(&y) {
                Rgba([0, 255, 0, 255])
            } else {
                Rgba([0, 0, 0, 255])
            }
        });
        let s = Sway::build(&pic, &mask, 270.0).unwrap();
        let at = |x: f32, y: f32| s.owner[(y * K as f32) as usize * s.gw + (x * K as f32) as usize];
        assert_ne!(at(190.5, 120.5), u32::MAX, "next to the crown");
        assert_eq!(at(196.5, 120.5), u32::MAX, "out on the stalk");
    }

    #[test]
    fn still_air_still_leaves() {
        let (pic, mask) = scene();
        let mut s = Sway::build(&pic, &mask, 270.0).unwrap();
        for i in 0..400 {
            assert!(s.step(i as f32 * 0.05, 0.05, 0.0, 1.0).is_none(), "nothing moves without wind");
        }
        assert!(s.map().pixels().all(|p| p.0 == [128, 128]));
    }

    #[test]
    fn gusts_move_clumps() {
        let (pic, mask) = scene();
        let mut s = Sway::build(&pic, &mask, 270.0).unwrap();
        let mut moved = 0;
        let mut biggest = 0;
        for i in 0..(20 * 30) {
            let t = i as f32 / 30.0;
            if let Some(m) = s.step(t, 1.0 / 30.0, 1.0, 1.0) {
                for p in m.pixels() {
                    let (dx, dy) = (p[0] as i32 - 128, p[1] as i32 - 128);
                    biggest = biggest.max(dx.abs().max(dy.abs()));
                }
                moved += 1;
            }
        }
        assert!(moved > 20, "poses changed {moved} times");
        // the big gust: outer oak clumps ~ several px, like the article's ~6
        assert!((2 * K as i32..=9 * K as i32).contains(&biggest), "biggest offset {biggest} cells");
    }

    /// A bush a few px across sways a fraction of what a big tree does: the same push would
    /// throw it about by most of its own width.
    #[test]
    fn small_crowns_sway_less() {
        let (pic, mask) = scene();
        let mut s = Sway::build(&pic, &mask, 270.0).unwrap();
        let mut most = [0i32; 2]; // [tree, bush], in cells
        for i in 0..(20 * 30) {
            s.step(i as f32 / 30.0, 1.0 / 30.0, 1.0, 1.0);
            for c in &s.clumps {
                let k = (s.crowns[c.crown].p == BUSH) as usize;
                most[k] = most[k].max(c.off[0].abs().max(c.off[1].abs()));
            }
        }
        // the 7 px bush moves, but well under half as far as the 40 px tree
        assert!(most[1] >= 1 && most[1] * 3 <= most[0], "tree {} cells, bush {} cells", most[0], most[1]);
        // and never by more than about a third of its radius
        assert!(most[1] as f32 <= 7.0 * K as f32 * 0.35, "bush {} cells", most[1]);
    }

    /// Where clumps part, the gap shows the painting next to them, never a made-up shade; the
    /// background shows only at the crown's outline, never through the middle of the tree.
    #[test]
    fn gaps_show_the_painting_beside_them() {
        let (pic, mask) = scene();
        let mut s = Sway::build(&pic, &mask, 270.0).unwrap();
        let (w, h) = (s.gw as i32, s.gh as i32);
        let edge = dist(&s.leafy, s.gw, s.gh);
        let mut parted = 0;
        let mut deepest = 0.0f32;
        for i in 0..(20 * 30) {
            let t = i as f32 / 30.0;
            let Some(m) = s.step(t, 1.0 / 30.0, 2.0, 1.0) else { continue };
            let m = m.clone();
            let far = s.clumps.iter().map(|c| c.off[0].abs().max(c.off[1].abs())).max().unwrap_or(0) as f32;
            for (k, p) in m.pixels().enumerate() {
                let (sx, sy) = ((k % s.gw) as i32 - (p[0] as i32 - 128), (k / s.gw) as i32 - (p[1] as i32 - 128));
                assert!(sx >= 0 && sy >= 0 && sx < w && sy < h, "cell {k} reads off the picture");
                if s.leafy[k] && !s.leafy[(sy * w + sx) as usize] {
                    // within one move of the outline
                    assert!(edge[k] <= far * 1.5 + 1.0, "background {} cells into a crown at {t}s", edge[k]);
                    deepest = deepest.max(edge[k]);
                }
            }
            // cells a moving clump left that no clump covers now: they read the painting as is
            let mut covered = vec![false; s.gw * s.gh];
            for c in &s.clumps {
                for &j in &s.cells[c.cells.0..c.cells.1] {
                    let (tx, ty) = ((j as usize % s.gw) as i32 + c.off[0], (j as usize / s.gw) as i32 + c.off[1]);
                    if tx >= 0 && ty >= 0 && tx < w && ty < h {
                        covered[(ty * w + tx) as usize] = true;
                    }
                }
            }
            parted += (0..covered.len()).filter(|&k| edge[k] > 2.0 * K as f32 && s.owner[k] != u32::MAX && !covered[k]).count();
        }
        assert!(parted > 0, "the gust parts some clumps");
        // a big gust uncovers more than the outer 2 art px: the background shows there too
        assert!(deepest > 2.0 * K as f32, "background reached {deepest} cells in");
    }

    #[test]
    fn pose_loop_matches_the_article() {
        // breeze 1, no gust: w = 1 steps through (0,0) (0,-1) (1,-1) (1,0); w = 0.35 stays put
        let mut seen = Vec::new();
        for i in 0..154 {
            let a = TAU * i as f32 / 154.0;
            let p = pose_of(1.0, 1.0, 0.0, a, 0.0, 1.0).map(|v| v.round() as i32);
            if seen.last() != Some(&p) {
                seen.push(p);
            }
            assert_eq!(pose_of(0.35, 1.0, 0.0, a, 0.0, 1.0).map(|v| v.round() as i32), [0, 0]);
        }
        assert_eq!(seen, vec![[0, 0], [0, -1], [1, -1], [1, 0], [0, 0]]);
    }

    #[test]
    fn no_mask_leaves_nothing_to_do() {
        let pic = RgbaImage::from_pixel(100, 60, Rgba([90, 120, 60, 255]));
        let mask = RgbaImage::from_pixel(100, 60, Rgba([0, 0, 0, 255]));
        assert!(Sway::build(&pic, &mask, 270.0).is_none());
    }
}
