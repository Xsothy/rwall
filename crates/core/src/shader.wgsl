// Must match `Uniforms` in gpu.rs (60 x f32).
struct U {
  res: vec2f, img: vec2f,
  t: f32, zoom: f32, pan: f32, _p1: f32,
  _p2: f32, _p3: f32, heat: f32, hue: f32,
  sat: f32, bright: f32, glow: f32, sweep: f32,
  vignette: f32, chroma: f32, grain: f32, ptype: f32,
  pcount: f32, psize: f32, pspeed: f32, wind: f32,
  pr: f32, pg: f32, pb: f32, lightning: f32,
  w: vec4f,                 // picture weights: night, dawn, day, dusk
  g_mul: vec3f, g_exposure: f32,
  g_contrast: f32, g_sat: f32, g_haze: f32, _p0: f32,
  tone: vec4f,              // shadows, highlights (-1..1), tonal width, local (0..1)
  cloud: vec4f,             // cloud shadows: coverage (0..1), darkness, drift x, drift y
  opt: vec4f,               // x: fast sampling, y: wind_gusts toggle (1 = show curling breeze ribbons)
  horizon: vec4f,           // where the sky ends in the night/dawn/day/dusk picture (0 = no sky)
  nature: vec4f,            // pond water (0..1), trees (0..1; posed on the CPU, sway.rs), wind, art pixel rows
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var img: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@group(0) @binding(3) var glow_tex: texture_2d<f32>;
// the other parts of the day (binding 1/3 = night); blended by u.w
@group(0) @binding(6) var img_day: texture_2d<f32>;
@group(0) @binding(7) var glow_day: texture_2d<f32>;
@group(0) @binding(11) var img_dawn: texture_2d<f32>;
@group(0) @binding(12) var glow_dawn: texture_2d<f32>;
@group(0) @binding(13) var img_dusk: texture_2d<f32>;
@group(0) @binding(14) var glow_dusk: texture_2d<f32>;
// where the picture has still water (r) and waterfalls (b, with how far down the fall in g;
// a = how far from the shore); motion.rs
@group(0) @binding(15) var motion_tex: texture_2d<f32>;
// this pose of the leaves: per cell, where to read the picture from (rg - 128, in cells);
// sway.rs. 1x1 = no leaves
@group(0) @binding(16) var sway_tex: texture_2d<f32>;

// ---------------- image pass ----------------
struct VO { @builtin(position) pos: vec4f, @location(0) uv: vec2f };

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VO {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0; // one oversized triangle
  var o: VO;
  o.pos = vec4f(p, 0.0, 1.0);
  o.uv = vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  return o;
}

// Only pictures with weight are sampled: one most of the day, two during a transition.
fn tex(uv: vec2f) -> vec3f {
  let q = clamp(uv, vec2f(0.001), vec2f(0.999));
  var c = vec3f(0.0);
  if (u.w.x > 0.001) { c += u.w.x * textureSampleLevel(img, smp, q, 0.0).rgb; }
  if (u.w.y > 0.001) { c += u.w.y * textureSampleLevel(img_dawn, smp, q, 0.0).rgb; }
  if (u.w.z > 0.001) { c += u.w.z * textureSampleLevel(img_day, smp, q, 0.0).rgb; }
  if (u.w.w > 0.001) { c += u.w.w * textureSampleLevel(img_dusk, smp, q, 0.0).rgb; }
  return c;
}
fn glow_at(uv: vec2f) -> vec3f {
  var c = vec3f(0.0);
  if (u.w.x > 0.001) { c += u.w.x * textureSampleLevel(glow_tex, smp, uv, 0.0).rgb; }
  if (u.w.y > 0.001) { c += u.w.y * textureSampleLevel(glow_dawn, smp, uv, 0.0).rgb; }
  if (u.w.z > 0.001) { c += u.w.z * textureSampleLevel(glow_day, smp, uv, 0.0).rgb; }
  if (u.w.w > 0.001) { c += u.w.w * textureSampleLevel(glow_dusk, smp, uv, 0.0).rgb; }
  return c;
}
// brightness of the surroundings: blurred once per picture, kept in the glow's alpha
fn local_luma(uv: vec2f) -> f32 {
  var l = 0.0;
  if (u.w.x > 0.001) { l += u.w.x * textureSampleLevel(glow_tex, smp, uv, 0.0).a; }
  if (u.w.y > 0.001) { l += u.w.y * textureSampleLevel(glow_dawn, smp, uv, 0.0).a; }
  if (u.w.z > 0.001) { l += u.w.z * textureSampleLevel(glow_day, smp, uv, 0.0).a; }
  if (u.w.w > 0.001) { l += u.w.w * textureSampleLevel(glow_dusk, smp, uv, 0.0).a; }
  return l;
}
// Shadows / Highlights, like Photoshop's: a pixel counts as shadow or highlight by its own
// brightness mixed with its surroundings', so a lit window in a dark scene is not a
// "highlight" and keeps its glow.
fn shadows_highlights(c: vec3f, uv: vec2f) -> vec3f {
  let L = mix(dot(c, vec3f(0.299, 0.587, 0.114)), local_luma(uv), u.tone.w);
  let width = 0.2 + 0.7 * u.tone.z;
  let ws = clamp(1.0 - L / width, 0.0, 1.0);
  let wh = clamp((L - (1.0 - width)) / width, 0.0, 1.0);
  var o = max(c, vec3f(0.0));
  let s = u.tone.x * ws;
  if (s > 0.0) { o = pow(o, vec3f(1.0 / (1.0 + 1.5 * s))); } // lift: brightens darks, black stays black
  else { o *= 1.0 + s; }                                      // deepen
  let h = u.tone.y * wh;
  o *= 1.0 + select(0.75 * h, 0.4 * h, h > 0.0);              // pull down / boost
  return o;
}
fn hash(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(12.9898, 78.233))) * 43758.5453); }
// smooth value noise, and a few octaves of it: soft cloud shapes
fn vnoise(p: vec2f) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let s = f * f * (3.0 - 2.0 * f);
  let a = hash(i);
  let b = hash(i + vec2f(1.0, 0.0));
  let c = hash(i + vec2f(0.0, 1.0));
  let d = hash(i + vec2f(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}
fn clouds(p: vec2f) -> f32 {
  return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.03 + 7.1) + 0.15 * vnoise(p * 4.07 + 3.3);
}
// Shadows of clouds drifting over the land: `coverage` of the picture is in shade (soft
// edges), the rest stays in full sun. Tied to the picture, so they move with it.
fn cloud_shade(uv: vec2f) -> f32 {
  let q = uv * vec2f(u.img.x / u.img.y, 1.0) * 2.4 + u.cloud.zw * u.t;
  let n = clouds(q);
  let edge = 1.0 - u.cloud.x;  // fbm sits roughly in 0.2..0.8; spread it to 0..1 first
  return smoothstep(edge - 0.1, edge + 0.1, (n - 0.2) / 0.6);
}
fn hue_rot(c: vec3f, a: f32) -> vec3f {
  let k = vec3f(0.57735);
  let ca = cos(a);
  return c * ca + cross(k, c) * sin(a) + k * dot(k, c) * (1.0 - ca);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4f {
  let uv = i.uv;
  let t = u.t;
  // cover-fit the image to this monitor
  let ra = u.res.x / u.res.y;
  let ia = u.img.x / u.img.y;
  let s = select(vec2f(ra / ia, 1.0), vec2f(1.0, ia / ra), ra > ia);
  var p = (uv - 0.5) * s;
  // motion (overscan so edges never show)
  let over = 1.0 + 0.12 * u.zoom + 0.08 * u.pan;
  p /= over + 0.06 * u.zoom * sin(t * 0.25);
  p += u.pan * 0.035 * vec2f(sin(t * 0.11), cos(t * 0.087));
  // heat haze: strong wind breaks the shimmer up
  p.x += u.heat * 0.006 * sin(p.y * 90.0 + t * 6.0) * smoothstep(0.0, 0.5, uv.y) * (1.0 - smoothstep(0.3, 1.5, abs(u.nature.z)));
  p += 0.5;
  let p_scene = p;
  // nature: SpriteCook's pixel-art formulas (pixel-art-trees-wind-animation and
  // pixel-art-pond-water-reflections-ripples), on the scene's mask. Everything moves by
  // WHOLE art pixels (u.nature.w = art pixels in the picture's height), never smeared.
  var glint = 0.0;
  var fall = 0.0;   // waterfall: lighter (> 0) or darker (< 0) by a shade
  // leaves: clumps cut out of the crowns along the drawing move by half art pixels; the CPU
  // poses them every frame (sway.rs) and says where each cell reads the picture from
  var swayed = false;
  let sd = textureDimensions(sway_tex);
  if (sd.x > 1u) {
    let s = textureLoad(sway_tex, vec2i(clamp(p, vec2f(0.0), vec2f(0.99999)) * vec2f(sd)), 0);
    let d = round(s.rg * 255.0) - 128.0;   // in cells
    swayed = any(d != vec2f(0.0));
    // by whole picture pixels, so the leaves stay crisp
    p -= round(d * u.img / vec2f(sd)) / u.img;
  }
  if (u.nature.x > 0.001 && !swayed) {
    let mm = textureSampleLevel(motion_tex, smp, p, 0.0);
    let rows = u.nature.w;
    let art = vec2f(1.0 / (rows * ia), 1.0 / rows);   // one art pixel in picture uv
    let A = p / art;                                   // position in art pixels
    if (mm.r > 0.5 && u.nature.x > 0.001) {
      let deep = clamp((mm.a - 0.5) * 2.0, 0.0, 1.0);   // 0 at the shore .. 1 open water
      let shore_px = deep * 7.0;                          // ~art pixels from the shore
      let hz = dot(u.w, u.horizon);
      let depth_t = select(clamp(p.y, 0.0, 1.0), clamp((p.y - hz) / max(1.0 - hz, 0.25), 0.0, 1.0), hz > 0.05);
      let persp = mix(select(0.80, 0.58, hz > 0.05), select(1.18, 1.35, hz > 0.05), depth_t);
      let ws = 2.0 * u.nature.x;                          // water = 0.5 is the article's size
      let cell_t = t * min(ws, 1.5);
      // --- row wobble: whole pixels, 0 by the shore, scaled gently by perspective ---
      let row = floor(A.y);
      let wmax = select(select(0.0, 1.0, shore_px > 3.0), 2.0, shore_px > 6.0);
      let wob = round(wmax * persp * min(ws, 1.0) * sin(6.2832 * cell_t / 2.5 + row * 0.7 + hash(vec2f(row, 3.0)) * 6.2832));
      let d = vec2f(wob, 0.0) * art;
      if (textureSampleLevel(motion_tex, smp, p - d, 0.0).r > 0.5) { p -= d; }
      let P = floor(p / art);   // this pixel, in whole art pixels
      // how hard it rains (the rain particles' amount: drizzle ~70, the rain preset 450, a
      // storm 700), 0 = dry
      let rainfall = select(0.0, clamp(u.pcount / 500.0, 0.12, 1.0), u.ptype == 2.0);
      // --- glints: ~20 per pond; each lives 0.6 s: a 1 px dash, 3, 5, splits, the two ends.
      // Sunlight sparkle: rain all but puts it out ---
      let gc = floor(P / vec2f(16.0, 6.0));
      let gr = hash(gc + 31.0);
      if (gr < 0.45 * (1.0 - 0.8 * rainfall) && shore_px > 2.5) {
        let life = fract(cell_t / 5.0 + gr * 17.3) * (5.0 / 0.6);   // 0..1 = alive
        if (life < 1.0) {
          let c0 = floor(gc * vec2f(16.0, 6.0) + vec2f(3.0 + hash(gc + 1.0) * 10.0, 1.0 + hash(gc + 2.0) * 4.0));
          let e = P - c0;
          let ex = abs(e.x) / persp;
          let stage = floor(life * 5.0);
          var on = false;
          if (e.y == 0.0) {
            if (stage == 0.0) { on = ex < 0.75; }
            else if (stage == 1.0) { on = ex <= 1.1; }
            else if (stage == 2.0) { on = ex <= 2.1; }
            else if (stage == 3.0) { on = ex <= 2.1 && ex >= 0.8; }
            else { on = abs(ex - 2.0) < 0.6; }
          }
          if (on) { glint = 1.0; }
        }
      }
      // --- drop ripples: auto-perspective ring bumps (smaller far away, bigger up close) ---
      let rc = floor(P / vec2f(30.0, 14.0));
      let rr = hash(rc + 71.0);
      if (rr < 0.5 && shore_px > 4.0) {
        let life = fract(cell_t / 7.0 + rr * 23.1) * 7.0;   // seconds; ring for the first 1 s
        if (life < 1.0) {
          let f = floor(life * 5.0);
          var rxs = array<f32, 5>(1.0, 2.0, 4.0, 6.0, 8.0);
          var rys = array<f32, 5>(0.0, 1.0, 2.0, 3.0, 4.0);
          let rx = rxs[u32(f)] * persp;
          let ry = rys[u32(f)] * persp;
          let c0 = floor(rc * vec2f(30.0, 14.0) + vec2f(8.0 + hash(rc + 4.0) * 14.0, 5.0 + hash(rc + 6.0) * 4.0));
          let e = P - c0;
          var ring = false;
          if (ry < 0.5) { ring = abs(e.y) < 0.6 && abs(abs(e.x) - rx) < 0.6; }
          else {
            let v = sqrt((e.x / rx) * (e.x / rx) + (e.y / ry) * (e.y / ry));
            ring = abs(v - 1.0) * rx < 0.65 * persp && (f < 3.0 || abs(e.y) >= ry * 0.6);
          }
          if (ring) { glint = max(glint, select(0.45, 0.8, f < 3.0)); }
        }
      }
      // --- rain: every drop that hits the pond rings out (like daniildesigns' rainy pond),
      // scaled smoothly by perspective so foreground splashes look bigger than distant ones ---
      if (rainfall > 0.0 && shore_px > 1.5) {
        let cs = vec2f(16.0, 8.0);
        let S = floor(A);
        let home = floor(S / cs);
        var lit = array<f32, 6>(0.85, 0.7, 0.6, 0.5, 0.4, 0.3);
        for (var j = -1; j <= 1; j++) {
          for (var i = -1; i <= 1; i++) {
            let cell = home + vec2f(f32(i), f32(j));
            let k = t / 1.2 + hash(cell + 13.0);   // 1.2 s turns, each patch at its own phase
            let n = floor(k);
            if (hash(cell + n * 7.31) > rainfall) { continue; }   // no drop this turn
            let life = fract(k) * 1.2;
            if (life >= 0.6) { continue; }
            let f = u32(floor(life / 0.1));
            let c0 = floor(cell * cs + vec2f(hash(cell + n * 3.7 + 1.0), hash(cell + n * 5.1 + 2.0)) * cs);
            let a = floor(abs(S - c0) / persp + 0.25);
            let odd = (u32(abs(S.x - c0.x) + abs(S.y - c0.y)) & 1u) == 1u;
            var on = false;
            switch f {
              case 0u: { on = a.x == 0.0 && a.y == 0.0; }
              case 1u: { on = a.y == 0.0 && a.x == 1.0; }
              case 2u: { on = (a.y == 1.0 && a.x <= 1.0) || (a.y == 0.0 && a.x == 2.0); }
              case 3u: { on = (a.y == 1.0 && a.x <= 2.0) || (a.y == 0.0 && a.x == 3.0); }
              case 4u: { on = !odd && ((a.y == 2.0 && a.x <= 2.0) || (a.y == 1.0 && a.x == 3.0) || (a.y == 0.0 && a.x == 4.0)); }
              default: { on = odd && ((a.y == 2.0 && a.x <= 3.0) || (a.y == 1.0 && a.x == 4.0) || (a.y == 0.0 && a.x == 5.0)); }
            }
            if (on) { glint = max(glint, lit[f]); }
          }
        }
      }
      // --- lapping: auto-perspective dashes off ground-level shores (skipped near Tree crowns),
      // or explicit painted magenta lines when provided ---
      let lap_glint = 0.6 * (1.0 - 0.45 * rainfall);
      if (mm.b < 0.1 && mm.g > 0.8) {
        let lap_at = (2.0 + step(0.5, fract(cell_t / 2.5))) * clamp(persp, 0.65, 1.3);
        let dash_len = 7.0 * persp;
        if (abs(shore_px - lap_at) < 0.5 * clamp(persp, 0.75, 1.35) && fract((P.x + 0.5 * P.y) / dash_len - cell_t / 2.5) < 0.5) {
          glint = max(glint, lap_glint);
        }
      } else if (mm.g < 0.7) {
        // painted lines: this art pixel's own work pixel (no blending), green = the stroke's
        // width (motion.rs LINE_SCALE). The paint carries the perspective: as wide as painted,
        // and the dashes as long as about three widths
        let md = vec2f(textureDimensions(motion_tex));
        let lm = textureLoad(motion_tex, vec2i(clamp((P + 0.5) * art, vec2f(0.0), vec2f(0.99999)) * md), 0);
        if (lm.b < 0.1 && lm.g > 0.001) {
          let width = lm.g * 255.0 / 16.0 * rows * ia / md.x;   // in art pixels
          let dash = clamp(width * 3.0, 2.0, 9.0);
          if (fract((P.x + 0.5 * P.y) / dash - cell_t / 2.5) < 0.5) { glint = max(glint, lap_glint); }
        }
      }
      glint *= min(ws, 1.0);
    }
    // waterfalls (Slynyrd's pixelblog "Water in Motion": lip, flow, splash): light bands
    // with a darker shade behind them fall down the water, sagging and darkening as they go
    // and breaking apart near the base; glints run along the lip and foam boils at the base
    // in step with the bands. All in whole art pixels.
    if (mm.b > 0.5) {
      let ws = 2.0 * u.nature.x;
      let P = floor(p / art);
      let v = mm.g;                              // 0 at the lip .. 1 at the base
      let spd = 20.0 * min(ws, 1.5);             // art px per second
      // strands 3 art px wide, each falling at its own speed and timing
      let sx = floor(P.x / 3.0);
      let sp = spd * (0.8 + 0.4 * hash(vec2f(sx, 21.0)));
      let mid = select(0.0, 1.0, P.x - sx * 3.0 == 1.0);
      let sag = floor(v * (2.0 * mid + 1.5 * hash(vec2f(sx, 9.0))));
      let ph = (P.y - sag) / 6.0 - t * sp / 6.0 + hash(vec2f(sx, 5.0));
      let band = floor(ph);
      let keep = hash(vec2f(sx, band)) > smoothstep(0.55, 1.0, v) && hash(vec2f(sx + 0.5, band)) > 0.25;
      let f = fract(ph);
      if (keep && f < 1.0 / 6.0) { fall = -mix(0.15, 0.4, v); }
      else if (keep && f < 2.0 / 6.0) { fall = mix(0.7, 0.3, v); }
      if (v < 0.12) {
        // the lip: brighter, glints sliding along it (a 6-frame loop)
        let s = fract((P.x - floor(t * 10.0)) / 6.0 + hash(vec2f(P.y, 4.0)));
        if (s < 0.17) { fall = 0.9; }
      }
      if (v > 0.85) {
        // the splash: foam, a new pattern as each band arrives
        let beat = floor(t * spd / 5.0);
        if (hash(P + vec2f(beat * 7.0, beat * 3.0)) > 0.75 - 1.5 * (v - 0.85)) { fall = 1.0; }
      }
      fall *= min(ws, 1.0);
    }
  }
  // chromatic aberration
  let ca = u.chroma * 0.006 * (uv - 0.5);
  var c: vec3f;
  if (u.opt.x > 0.5 && u.chroma <= 0.0) {
    c = tex(p); // without the fringe the three reads are the same
  } else {
    c = vec3f(tex(p + ca).r, tex(p).g, tex(p - ca).b);
  }
  // glints, rings and lapping lines are a light water tone (a palette step, not a glow);
  // by night they stay dim with the scene
  if (glint > 0.0) {
    let lift = clamp(dot(c, vec3f(0.299, 0.587, 0.114)) * 1.8, 0.15, 1.0);
    c = mix(c, c * 1.35 + vec3f(0.33, 0.36, 0.36) * lift, glint);
  }
  if (fall > 0.0) { c = mix(c, c * 1.12 + vec3f(0.07, 0.08, 0.09), fall); }
  else if (fall < 0.0) { c = mix(c, c * 0.8, -fall); }
  if (u.tone.x != 0.0 || u.tone.y != 0.0) { c = shadows_highlights(c, p); }
  if (u.cloud.y > 0.001) {
    // cloud shadows fall on the land, never on the sky above the horizon
    let hz = dot(u.w, u.horizon);
    let ground = select(1.0, smoothstep(hz - 0.04, hz + 0.04, p.y), hz > 0.001);
    c *= 1.0 - u.cloud.y * cloud_shade(p) * ground;
  }
  // bloom: bright areas are pre-blurred once on image load, so this is a single sample
  c += u.glow * 0.9 * glow_at(p) * (1.0 + 0.3 * sin(t * 0.7));
  // color
  c = hue_rot(c, u.hue * t * 0.5);
  let l = dot(c, vec3f(0.299, 0.587, 0.114));
  c = mix(vec3f(l), c, u.sat) * u.bright;
  // light of the moment: tint/exposure, contrast, saturation, haze (time of day + weather)
  c = max(c * u.g_mul * u.g_exposure, vec3f(0.0));
  c = (c - 0.45) * u.g_contrast + 0.45;
  c = mix(vec3f(dot(c, vec3f(0.299, 0.587, 0.114))), c, u.g_sat);
  c = mix(c, vec3f(0.78, 0.8, 0.82), u.g_haze);
  // light sweep
  let sw = fract(t * 0.05);
  let band = exp(-pow((uv.x + uv.y * 0.5 - sw * 2.4 + 0.4) * 6.0, 2.0));
  c += u.sweep * 0.35 * band;
  // lightning: rare double flashes, bright at the top of the sky
  // (timed on the CPU, ambience::lightning, so the thunder follows the flash you see)
  if (u.lightning > 0.0) {
    c += u.lightning * vec3f(0.75, 0.8, 1.0) * (1.2 - uv.y);
  }
  // vignette + grain
  c *= 1.0 - u.vignette * smoothstep(0.3, 0.9, length(uv - 0.5) * 1.3);
  c += u.grain * 0.12 * (hash(uv * u.res + fract(t) * 100.0) - 0.5);
  return vec4f(c, 1.0);
}

// ---------------- upscale (render_scale < 1) ----------------
@group(0) @binding(4) var low_tex: texture_2d<f32>;
@group(0) @binding(5) var low_smp: sampler;

@fragment fn fs_blit(i: VO) -> @location(0) vec4f {
  return textureSampleLevel(low_tex, low_smp, i.uv, 0.0);
}

// ---------------- widget overlay ----------------
struct WU { rect: vec4f, screen: vec4f };   // rect = x, y, w, h in pixels
@group(0) @binding(8) var<uniform> wu: WU;
@group(0) @binding(9) var w_tex: texture_2d<f32>;
@group(0) @binding(10) var w_smp: sampler;

@vertex fn vs_widget(@builtin(vertex_index) vi: u32) -> VO {
  var c = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1), vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
  let q = c[vi];
  let px = wu.rect.xy + q * wu.rect.zw;
  var o: VO;
  o.pos = vec4f(px.x / wu.screen.x * 2.0 - 1.0, 1.0 - px.y / wu.screen.y * 2.0, 0.0, 1.0);
  o.uv = q;
  return o;
}

@fragment fn fs_widget(i: VO) -> @location(0) vec4f {
  return textureSampleLevel(w_tex, w_smp, i.uv, 0.0); // premultiplied
}

// ---------------- particles ----------------
// Fully stateless: every particle's position is a function of (id, time),
// so the CPU never touches particles. One instanced draw per frame.
struct PO {
  @builtin(position) pos: vec4f,
  @location(0) q: vec2f,
  @location(1) a: f32,
  @location(2) @interpolate(flat) kind: u32,
};

fn h1(n: f32) -> f32 { return fract(sin(n) * 43758.5453); }
fn wrap(v: f32, len: f32) -> f32 { return v - len * floor(v / len); }

@vertex fn vs_part(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> PO {
  var corners = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1), vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
  let c = corners[vi];
  let id = f32(ii);
  let s1 = h1(id * 12.9898 + 1.0);
  let s2 = h1(id * 78.233 + 2.0);
  let s3 = h1(id * 37.719 + 3.0);
  let ph = h1(id * 4.581 + 4.0) * 6.2832;
  let z = 0.3 + 0.7 * s3;
  let t = u.t;
  let m = 60.0;
  let W = u.res.x + 2.0 * m;
  let H = u.res.y + 2.0 * m;
  let sc = u.res.y / 1080.0;   // sizes are authored for 1080p
  let sp = u.pspeed;
  let wind = u.wind;

  var p = vec2f(0.0);
  var size = vec2f(1.0);
  var a = 1.0;
  var rot = 0.0;
  var kind = 0u;   // 0 disc, 1 streak, 2 glow (additive), 3 bokeh (additive)
  switch u32(u.ptype) {
    case 1u: { // snow
      p = vec2f(s1 * W + t * wind * 40.0 * z * sc + sin(t + ph) * 15.0 * z * sc, s2 * H + t * (20.0 + 40.0 * z) * sp * sc);
      size = vec2f((1.5 * u.psize * z + 0.5) * sc);
      a = 0.4 + 0.6 * z;
    }
    case 2u: { // rain
      let v = vec2f(wind * 200.0, (500.0 + 500.0 * z) * sp) * sc;
      p = vec2f(s1 * W, s2 * H) + v * t;
      size = vec2f((0.6 + z * u.psize * 0.6) * sc, (10.0 + 18.0 * z * u.psize) * sc * 0.5);
      rot = atan2(-v.x, v.y);
      a = 0.15 + 0.4 * z;
      kind = 1u;
    }
    case 3u: { // fireflies
      p = vec2f(s1 * W + (sin(t * 0.3 + ph) * 80.0 + wind * 20.0 * t) * z * sc, s2 * H + cos(t * 0.23 + ph * 1.3) * 60.0 * z * sc);
      size = vec2f(12.0 * u.psize * z * sc);
      a = max(0.0, sin(t * 1.5 + ph)) * clamp(1.0 - u.w.z, 0.0, 1.0);
      kind = 2u;
    }
    case 4u: { // bokeh
      p = vec2f(s1 * W + wind * 10.0 * t * sc + sin(t * 0.1 + ph) * 60.0 * sc, s2 * H - t * sp * 6.0 * z * sc);
      size = vec2f((15.0 + 35.0 * z) * u.psize * sc);
      a = 0.08 + 0.12 * (0.5 + 0.5 * sin(t * 0.5 + ph));
      kind = 3u;
    }
    case 5u: { // dust
      p = vec2f(s1 * W + (sin(t * 0.3 + ph) * 80.0 + wind * 20.0 * t) * z * sc, s2 * H + (cos(t * 0.23 + ph) * 60.0 * z + t * sp * 5.0) * sc);
      size = vec2f(1.4 * u.psize * z * sc);
      a = 0.25 + 0.3 * z;
    }
    case 6u: { // stars
      p = vec2f(s1 * W + wind * 5.0 * z * t * sc, s2 * H + sp * 3.0 * z * t * sc);
      let tw = 0.5 + 0.5 * sin(t * (1.0 + 3.0 * z) + ph);
      size = vec2f((0.5 + 1.2 * z) * u.psize * sc * 1.6);
      a = 0.2 + 0.8 * tw;
      kind = 2u;
    }
    case 7u: { // petals
      p = vec2f(s1 * W + (wind * 50.0 * t + sin(t * 0.8 + ph) * 25.0) * z * sc, s2 * H + t * (25.0 + 35.0 * z) * sp * sc);
      let r = 5.0 * u.psize * (0.5 + z) * sc;
      size = vec2f(r, r * 0.55 * (0.55 + 0.45 * sin(t * 2.0 + ph)));
      rot = ph + t * (s1 - 0.5) * 3.0;
      a = 0.55 + 0.4 * z;
    }
    default: {}
  }
  p = vec2f(wrap(p.x, W), wrap(p.y, H)) - m;
  size = max(size, vec2f(0.8));
  let cs = vec2f(cos(rot), sin(rot));
  let local = c * size;
  let world = p + vec2f(local.x * cs.x - local.y * cs.y, local.x * cs.y + local.y * cs.x);

  var o: PO;
  o.pos = vec4f(world.x / u.res.x * 2.0 - 1.0, 1.0 - world.y / u.res.y * 2.0, 0.0, 1.0);
  o.q = c;
  o.a = a;
  o.kind = kind;
  return o;
}

@fragment fn fs_part(i: PO) -> @location(0) vec4f {
  let d = length(i.q);
  var s = 0.0;
  switch i.kind {
    case 1u: { s = (1.0 - abs(i.q.x)) * (0.5 + 0.5 * i.q.y); }
    case 2u: { s = exp(-d * d * 6.0) + smoothstep(0.25, 0.0, d) * 0.5; }
    case 3u: { s = smoothstep(1.0, 0.85, d) * (0.7 + 0.3 * d); }
    default: { s = smoothstep(1.0, 0.6, d); }
  }
  let a = clamp(s * i.a, 0.0, 1.0);
  // premultiplied output; alpha 0 = additive blend for glowing kinds
  return vec4f(vec3f(u.pr, u.pg, u.pb) * a, select(a, 0.0, i.kind >= 2u));
}

// ---------------- wind gust ribbons (stateless instanced quads) ----------------
struct GO {
  @builtin(position) pos: vec4f,
  @location(0) local: vec2f,
  @location(1) p0: vec4f, // (span, bow, s_amp, thick)
  @location(2) p1: vec4f, // (trim_start, trim_end, alpha_scale, has_curl_flag)
  @location(3) p2: vec4f, // (r0, total_ang, center.x, center.y)
  @location(4) p3: vec4f, // (e0.x, e0.y, tan_v.x, tan_v.y)
};

fn gust_offscreen() -> GO {
  var o: GO;
  o.pos = vec4f(2.0, 2.0, 0.0, 1.0);
  o.local = vec2f(0.0);
  o.p0 = vec4f(0.0);
  o.p1 = vec4f(0.0);
  o.p2 = vec4f(0.0);
  o.p3 = vec4f(0.0);
  return o;
}

@vertex fn vs_gust(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> GO {
  let wf = abs(u.nature.z);
  if (u.opt.y < 0.5 || wf <= 0.35) { return gust_offscreen(); }

  let k = ii / 4u;
  let slot_off = (ii >> 1u) & 1u;
  let sub = ii & 1u;

  var enters = array<f32, 6>(18.6, 19.8, 1.5, 6.0, 7.3, 8.5);
  var speeds = array<f32, 6>(65.0, 65.0, 60.0, 55.0, 55.0, 50.0);
  var cys = array<f32, 6>(0.0, 0.0, 95.0, 150.0, 145.0, 50.0);
  var half_hs = array<f32, 6>(0.0, 0.0, 45.0, 60.0, 65.0, 55.0);
  var lens = array<f32, 6>(44.0, 26.0, 30.0, 34.0, 30.0, 30.0);
  var strengths = array<f32, 6>(1.25, 0.50, 0.60, 0.75, 0.90, 0.55);

  if (k >= 6u || (sub == 1u && (wf < 0.90 || strengths[k] < 0.65))) { return gust_offscreen(); }

  let t = u.t;
  let ia = u.img.x / u.img.y;
  let dir = select(-1.0, 1.0, u.nature.z >= 0.0);
  let inv_rows = 1.0 / max(u.nature.w, 60.0);
  let mid_along = 0.5 * ia + 0.125;
  let step_x = 0.56;
  let thick = 0.0017;

  let spd_uv = speeds[k] * inv_rows;
  let len_uv = lens[k] * inv_rows;
  let path_uv = spd_uv * 20.0;
  let raw_pos = spd_uv * (t - enters[k]) - 2.0 * len_uv;
  let u_wrap = (raw_pos - mid_along) / path_uv + 0.5;
  let cyc = floor(u_wrap);
  let pos_uv = mid_along + (fract(u_wrap) - 0.5) * path_uv;

  if (pos_uv < -0.55 || pos_uv > ia + 0.95) { return gust_offscreen(); }

  let slot_id = floor(pos_uv / step_x) - f32(slot_off);
  let seed_a = f32(k) * 19.3 + f32(sub) * 7.7;
  let seed_b = cyc * 13.1 + slot_id * 5.9 + f32(sub) * 3.1;
  let h0 = hash(vec2f(seed_a + 1.1, seed_b + 2.3));
  let h1 = hash(vec2f(seed_a + 5.7, seed_b + 7.9));
  let h2 = hash(vec2f(seed_a + 11.3, seed_b + 13.7));
  let h3 = hash(vec2f(seed_a + 17.9, seed_b + 19.1));
  let h4 = hash(vec2f(seed_a + 23.3, seed_b + 29.7));

  var chance = smoothstep(0.35, 1.45, wf) * clamp(0.45 + 0.45 * strengths[k], 0.45, 1.0);
  if (sub == 1u) {
    chance *= smoothstep(0.90, 1.55, wf) * 0.78;
  }
  if (h0 > chance) { return gust_offscreen(); }

  let anchor_along = (slot_id + 0.5 + (h1 - 0.5) * 0.46) * step_x;
  let life = 0.78 + 0.34 * h2;
  let delay = select(0.0, 0.16 + 0.14 * h3, sub == 1u);
  let dt_gust = (pos_uv - anchor_along) / max(spd_uv, 0.01) - delay;
  let p_life = (dt_gust + 0.32) / life;
  if (p_life <= 0.0 || p_life >= 1.0) { return gust_offscreen(); }

  let trim_end = smoothstep(0.0, 0.56, p_life);
  let trim_start = smoothstep(0.28, 1.0, p_life);
  let life_env = smoothstep(0.0, 0.12, p_life) * (1.0 - smoothstep(0.84, 1.0, p_life));
  if (life_env <= 0.001 || trim_end <= trim_start + 0.002) { return gust_offscreen(); }

  var y0 = 0.16 + 0.60 * h2;
  if (half_hs[k] > 0.0) {
    let cy_uv = cys[k] / 180.0;
    let hh_uv = half_hs[k] / 180.0;
    y0 = clamp(cy_uv + (h2 - 0.5) * 1.7 * hh_uv, 0.14, 0.82);
  }
  if (sub == 1u) {
    let sign_off = select(-1.0, 1.0, (slot_off & 1u) == 0u);
    y0 = clamp(y0 + sign_off * (0.14 + 0.10 * h4), 0.14, 0.82);
  }

  let span = 0.22 + 0.16 * h3;
  let origin = vec2f(anchor_along - 0.25 * y0 - 0.45 * span, y0);
  let tilt = 0.14 + (h4 - 0.5) * 0.24;
  let bow = (0.028 + 0.036 * h1) * select(-1.0, 1.0, h2 > 0.5);
  let s_amp = (h3 - 0.5) * 0.022;
  let has_curl = h4 > 0.38;
  let curl_dir = select(-1.0, 1.0, h1 > 0.45);
  let r0 = 0.020 + 0.016 * h2;
  let total_ang = 3.2 + 3.4 * h3;

  let slope_end = (-bow * 3.14159265 + s_amp * 6.2831853) / span;
  let tan_v = normalize(vec2f(1.0, slope_end));
  let e0 = -curl_dir * vec2f(tan_v.y, -tan_v.x);
  let center = vec2f(span, 0.0) - r0 * e0;

  let pad = thick * 3.0;
  let lx_min = min(0.0, select(0.0, center.x - r0, has_curl)) - pad;
  let lx_max = max(span, select(span, center.x + r0, has_curl)) + pad;
  let arc_y = abs(bow) + abs(s_amp);
  let ly_min = min(-arc_y, select(-arc_y, center.y - r0, has_curl)) - pad;
  let ly_max = max(arc_y, select(arc_y, center.y + r0, has_curl)) + pad;

  var corners = array<vec2f, 6>(vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(0.0, 1.0), vec2f(0.0, 1.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0));
  let c = corners[vi];
  let local = vec2f(mix(lx_min, lx_max, c.x), mix(ly_min, ly_max, c.y));

  let cs = cos(tilt);
  let sn = sin(tilt);
  let pt = origin + vec2f(local.x * cs - local.y * sn, local.x * sn + local.y * cs);
  let px = select(pt.x / ia, (ia - pt.x) / ia, dir < 0.0);
  let p_scene = vec2f(px, pt.y);

  let pan_off = u.pan * 0.035 * vec2f(sin(t * 0.11), cos(t * 0.087));
  let over = 1.0 + 0.12 * u.zoom + 0.08 * u.pan;
  let zscale = over + 0.06 * u.zoom * sin(t * 0.25);
  let ra = u.res.x / u.res.y;
  let s = select(vec2f(ra / ia, 1.0), vec2f(1.0, ia / ra), ra > ia);
  let uv = ((p_scene - 0.5 - pan_off) * zscale) / s + 0.5;

  let vis = smoothstep(0.35, 1.25, wf);
  let alpha_scale = life_env * vis * (0.42 + 0.14 * min(wf, 2.0)) * (1.0 - 0.30 * u.w.x);

  var o: GO;
  o.pos = vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
  o.local = local;
  o.p0 = vec4f(span, bow, s_amp, thick);
  o.p1 = vec4f(trim_start, trim_end, alpha_scale, select(0.0, 1.0, has_curl));
  o.p2 = vec4f(r0, total_ang, center.x, center.y);
  o.p3 = vec4f(e0.x, e0.y, tan_v.x, tan_v.y);
  return o;
}

fn gust_weight(s: f32, trim_start: f32, win: f32, dist: f32, thick: f32) -> f32 {
  let w = clamp((s - trim_start) / win, 0.0, 1.0);
  let taper = smoothstep(0.0, 0.24, w) * (1.0 - smoothstep(0.84, 1.0, w));
  let grad = (0.28 + 0.72 * smoothstep(0.0, 0.72, w)) * (1.0 - smoothstep(0.88, 1.0, w));
  let a_w = max(thick * (0.30 + 0.70 * taper), 0.0001);
  return (1.0 - smoothstep(0.0, a_w, dist)) * grad;
}

@fragment fn fs_gust(i: GO) -> @location(0) vec4f {
  let span = i.p0.x;
  let bow = i.p0.y;
  let s_amp = i.p0.z;
  let thick = i.p0.w;
  let trim_start = i.p1.x;
  let trim_end = i.p1.y;
  let alpha_scale = i.p1.z;
  let has_curl = i.p1.w > 0.5;
  let win = max(trim_end - trim_start, 0.001);
  let s_join = select(1.0, 0.66, has_curl);

  var a_arc = 0.0;
  let lx = i.local.x;
  let ly = i.local.y;
  if (lx >= 0.0 && lx <= span) {
    let u_arc = lx / span;
    let s_arc = u_arc * s_join;
    if (s_arc >= trim_start && s_arc <= trim_end) {
      let ly_c = bow * sin(u_arc * 3.14159265) + s_amp * sin(u_arc * 6.2831853);
      let slope = (bow * 3.14159265 * cos(u_arc * 3.14159265) + s_amp * 6.2831853 * cos(u_arc * 6.2831853)) / span;
      let d_arc = abs(ly - ly_c) / sqrt(1.0 + slope * slope);
      a_arc = gust_weight(s_arc, trim_start, win, d_arc, thick);
    }
  }

  var a_sp = 0.0;
  if (has_curl) {
    let r0 = i.p2.x;
    let total_ang = i.p2.y;
    let rel = i.local - i.p2.zw;
    if (abs(rel.x) <= r0 + 0.01 && abs(rel.y) <= r0 + 0.01) {
      let u_loc = dot(rel, i.p3.xy);
      let v_loc = dot(rel, i.p3.zw);
      let base_ang = atan2(v_loc, u_loc);
      let a0 = select(base_ang + 6.2831853, base_ang, base_ang >= 0.0);
      let rel_len = length(rel);
      for (var turn = 0u; turn < 2u; turn++) {
        let ang = a0 + f32(turn) * 6.2831853;
        if (ang <= total_ang) {
          let s_sp = s_join + (1.0 - s_join) * (ang / total_ang);
          if (s_sp >= trim_start && s_sp <= trim_end) {
            let r_sp = r0 * exp(-0.18 * ang);
            let d_sp = abs(rel_len - r_sp);
            a_sp = max(a_sp, gust_weight(s_sp, trim_start, win, d_sp, thick));
          }
        }
      }
    }
  }

  let a = clamp(max(a_arc, a_sp) * alpha_scale, 0.0, 1.0);
  if (a <= 0.001) { discard; }
  let base_col = mix(vec3f(0.86, 0.93, 1.0), vec3f(0.96, 0.98, 1.0), u.w.z + u.w.w);
  let wcol = clamp(base_col * u.g_mul * u.g_exposure, vec3f(0.0), vec3f(1.0));
  return vec4f(wcol * a, a);
}
