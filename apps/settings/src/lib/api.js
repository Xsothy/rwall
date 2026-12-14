// Calls into the Rust side. Opened in a plain browser (npm run dev, or a screenshot), it uses
// a small in-memory stand-in with example data instead, so the pages can be looked at.
import { invoke } from '@tauri-apps/api/core';
import { listen as tauriListen } from '@tauri-apps/api/event';

const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const call = inTauri ? invoke : (cmd, args = {}) => mock(cmd, args);
export const isPreview = !inTauri;

/** Events from the Rust side (update download progress). The preview fakes them. */
const mockListeners = {};
export const listen = inTauri ? tauriListen : async (name, fn) => {
  (mockListeners[name] ??= []).push(fn);
  return () => (mockListeners[name] = mockListeners[name].filter((f) => f !== fn));
};
const mockEmit = (name, payload) => (mockListeners[name] || []).forEach((f) => f({ payload }));

// ---------------- browser stand-in ----------------
const PRESETS = ['calm', 'sunny', 'night', 'cloudy', 'rain', 'storm', 'fog', 'snowfall', 'fireflies', 'dreamy'];
const FX = { speed: 1, zoom: 0.25, pan: 0.3, heat: 0, hue: 0, saturation: 1, brightness: 1, glow: 0.2, sweep: 0.15, vignette: 0.35, chroma: 0, grain: 0.03, particles: 'fireflies', amount: 120, size: 1, fall_speed: 1, wind: 0.2, color: '#ffe9a8', lightning: 0, water: 0.5, trees: 0.5, pixel_rows: 270 };
const LOOKS = [['clear_day', 'Clear day', 'sunny', 'clear'], ['clear_night', 'Clear night', 'night', 'clear'], ['cloudy', 'Cloudy', 'cloudy', 'cloudy'], ['rain', 'Rain', 'rain', 'rain'], ['storm', 'Storm', 'storm', 'storm'], ['fog', 'Fog', 'fog', 'fog'], ['snow', 'Snow', 'snowfall', 'snow']];
const LOOK_FX = { rain: { particles: 'rain', amount: 900, fall_speed: 2.2, color: '#cfe3ff', saturation: 0.85 }, storm: { particles: 'rain', amount: 1600, lightning: 0.6, saturation: 0.7 }, snowfall: { particles: 'snow', amount: 600 }, cloudy: { particles: 'none', saturation: 0.9 }, fog: { particles: 'dust', saturation: 0.7 }, night: { particles: 'fireflies' }, sunny: { particles: 'dust', amount: 60 } };
const MOMENTS = [['night', '#ffffff', 0, 1, 1, 1], ['blue_dawn', '#5f7cd0', 0.55, 0.8, 0.95, 0.8], ['sunrise', '#ff9f80', 0.6, 0.95, 1.02, 1.1], ['morning', '#ffe8c8', 0.2, 1, 1, 1.05], ['midday', '#ffffff', 0, 1, 1, 1], ['golden', '#ff9a3c', 0.65, 1, 1.08, 1.25], ['sunset', '#ff5a2a', 0.75, 0.85, 1.08, 1.2], ['blue_dusk', '#6a58b8', 0.6, 0.72, 0.95, 0.85]];
const TONES = [['cloudy', -15, -90, 95, 60, 30], ['rain', -25, -100, 100, 60, 25], ['storm', -35, -100, 100, 60, 30], ['fog', 0, -30, 60, 60, 50], ['snow', 10, 0, 50, 60, 50]];
const DEFAULT_IDEA = 'a cosy cottage in a forest clearing with two small ponds, a stone path and a little waterfall';

const M = {
  running: true, startup: true,
  doc: {
    fps: 30,
    images: { scene: 'Forest cottage', mode: 'auto' },
    scenes: {
      'Forest cottage': { day: 'sample:1:day', dawn: 'sample:1:dawn', dusk: 'sample:1:dusk', night: 'sample:1:night' },
      'Snowy village': { day: 'sample:2:day', night: 'sample:2:night', idea: 'a snowy mountain village with wooden houses and a frozen lake' },
    },
    weather: { city: 'Phnom Penh' },
    widget: { enabled: true },
  },
};
const G = { cancel: false };
const U = {
  current: '0.8.0', skipped: null, skipPatches: false, later: false, cancel: false, last_check: Date.now() / 1000 - 3 * 3600, last_attempt: Date.now() / 1000 - 3 * 3600,
  latest: { version: '0.9.0', date: '2026-12-20', title: 'Themes and a calmer widget', release_url: 'https://rwall.lorsothy.app/releases/0.9.0', message: null,
    notes: ['Pick a theme from the site and add it in one click', 'The weather widget can fold away to a small dot', 'Rain sounds follow the real rain'],
    tips: ['Open **Themes** in Settings and press **Add** on one you like.', 'Click the widget’s top bar to fold it.'] },
};
function updStatus() {
  const check = M.doc.updates?.check !== false;
  const newer = U.latest.version !== U.current;
  const patchOnly = U.latest.version.split('.').slice(0, 2).join('.') === U.current.split('.').slice(0, 2).join('.');
  return { current: U.current, check, placeholder: false, latest: U.latest, newer, offer: check && newer && !U.later && U.skipped !== U.latest.version && !(U.skipPatches && patchOnly), urgent: false,
    skipped: U.skipped, skip_patches: U.skipPatches, patch_only: patchOnly, last_check: U.last_check, last_attempt: U.last_attempt, last_error: null, last_error_detail: null, busy: false,
    download_page: 'https://rwall.lorsothy.app/releases', now: Date.now() / 1000 };
}
const getP = (o, p) => p.reduce((a, k) => (a == null ? undefined : a[k]), o);
const setP = (o, p, v) => { let a = o; for (const k of p.slice(0, -1)) a = a[k] ??= {}; a[p.at(-1)] = v; };
const delP = (o, p) => { const a = getP(o, p.slice(0, -1)); if (a) delete a[p.at(-1)]; };

function snap() {
  const d = M.doc;
  const base = { ...FX, ...(d.preset ? LOOK_FX[d.preset] || {} : {}) };
  return {
    path: 'C:\\Users\\you\\AppData\\Local\\Programs\\rwall\\wallpaper.toml (browser preview)',
    doc: structuredClone(d), base_fx: base, presets: PRESETS,
    looks: LOOKS.map(([key, label, builtin, sim]) => {
      const preset = getP(d, ['weather', key]) ?? builtin;
      return { key, label, builtin, sim, preset, eff: { ...base, ...(d.effects || {}), ...(LOOK_FX[preset] || {}), ...(getP(d, ['presets', preset]) || {}) } };
    }),
    moments: MOMENTS.map(([name, tint, strength, exposure, contrast, saturation]) => ({ name, tint, strength, exposure, contrast, saturation })),
    tones: TONES.map(([cond, shadows, highlights, tone, local, night]) => ({ cond, shadows, highlights, tone, local, night })),
    scenes: Object.keys(d.scenes || {}), active_scene: d.images?.scene in (d.scenes || {}) ? d.images.scene : null,
    default_idea: DEFAULT_IDEA, can_undo: false,
    plugins: [{ id: 'clock', name: 'Clock', description: 'Internet-synced time and date, plus as many time zones as you like. Drag it anywhere.', version: '2.0.0', author: 'rwall',
      settings: [{ key: 'zones', label: 'Other time zones', type: 'zones', default: 'Europe/London, America/New_York' }, { key: 'home', label: 'Main time zone', type: 'text', default: '' }, { key: 'h24', label: '24-hour time', type: 'switch', default: true }, { key: 'seconds', label: 'Seconds', type: 'switch', default: true }] }],
  };
}

const PALETTE = { day: ['#7fae5a', '#5f8f44', '#c9b27a', '#4f87a6'], dawn: ['#c9906e', '#9b7464', '#e0b48a', '#8a7aa0'], dusk: ['#a8606a', '#7a4a62', '#c98a5a', '#5a4a7a'], night: ['#2a3560', '#1e2848', '#3a4270', '#ffcf7a'] };
function sampleImage(path, w) {
  const [, seed, t] = path.split(':');
  const c = document.createElement('canvas'); c.width = w; c.height = Math.round(w * 9 / 16);
  const g = c.getContext('2d'); const P = PALETTE[t] || PALETTE.day;
  let s = +seed * 9301; const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
  g.fillStyle = P[0]; g.fillRect(0, 0, c.width, c.height);
  const cell = w / 12;
  for (let y = 0; y < c.height; y += cell) for (let x = 0; x < c.width; x += cell) { g.fillStyle = P[Math.floor(r() * 3)]; g.globalAlpha = 0.6; g.fillRect(x, y, cell - 2, cell - 2); }
  g.globalAlpha = 1; g.strokeStyle = P[3]; g.lineWidth = w / 30; g.beginPath(); g.moveTo(0, c.height * 0.6);
  for (let x = 0; x <= c.width; x += w / 8) g.lineTo(x, c.height * 0.55 + Math.sin(x / w * 6 + +seed) * c.height * 0.15); g.stroke();
  if (t === 'night') for (let i = 0; i < 14; i++) { g.fillStyle = '#ffd27a'; g.beginPath(); g.arc(r() * c.width, r() * c.height, w / 120, 0, 7); g.fill(); }
  return c.toDataURL('image/jpeg', 0.8);
}

async function mock(cmd, a) {
  switch (cmd) {
    case 'snapshot': return snap();
    case 'import_widget': return null;
    case 'open_widgets_folder': return null;
    case 'remove_widget': delP(M.doc, ['widgets', a.id]); return snap();
    case 'start_page': return null;
    case 'status': {
      const h = new Date().getHours();
      return { running: M.running, startup: M.startup, reloaded: false, weather: { cond: 'rain', temp_c: 27, feels_c: 31, wind_kmh: 9, rain_mm_h: 1.8, humidity: 84, cloud_cover: 90, sunrise_min: 358, sunset_min: 1056, source: `VDTI ${String(h).padStart(2, '0')}:00`, error: null } };
    }
    case 'set_value': setP(M.doc, a.path, a.value); return snap();
    case 'unset_value': delP(M.doc, a.path); return snap();
    case 'scene': {
      const sc = M.doc.scenes ??= {};
      let done = a.name;
      if (a.action === 'new') { let i = Object.keys(sc).length + 1; while (`Scene ${i}` in sc) i++; done = `Scene ${i}`; sc[done] = {}; M.doc.images.scene = done; }
      if (a.action === 'show') M.doc.images.scene = a.name;
      if (a.action === 'duplicate') { done = `${a.name} copy`; sc[done] = structuredClone(sc[a.name]); M.doc.images.scene = done; }
      if (a.action === 'rename') { const to = a.to.trim(); if (!to) throw 'A scene needs a name'; if (to in sc && to !== a.name) throw `There's already a scene called “${to}”`; sc[to] = sc[a.name]; if (to !== a.name) delete sc[a.name]; M.doc.images.scene = to; done = to; }
      if (a.action === 'delete') { delete sc[a.name]; M.doc.images.scene = Object.keys(sc)[0]; }
      return { ...snap(), done };
    }
    case 'pick': return a.kind === 'picture' ? `sample:${3 + Math.floor(Math.random() * 5)}:day` : null;
    case 'thumb': return a.path.startsWith('sample:') ? sampleImage(a.path, a.width) : null;
    case 'horizon': return 0;
    case 'prompts': {
      const idea = a.idea.trim() || DEFAULT_IDEA;
      const T = ['at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, sparkling water', 'at sunrise: low warm sunlight from the side with a soft pink, peach and gold tint, long gentle shadows, a little morning mist over the ground and water', 'at sunset: deep golden-orange light fading into a purple dusk, long warm shadows, the first windows and lanterns starting to glow', 'at night: cool soft blue moonlight with gentle moon shadows, every window and lantern glowing warm yellow, soft reflections on the water'];
      const V = 'seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible';
      const S = 'wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no text, no watermark';
      return T.map((t, i) => i === 0 ? `${idea}, ${V}, ${t}. ${S}.` : `The exact same scene as the reference image — ${idea} — ${t}. Keep the same top-down camera angle, composition and every object in exactly the same place, still with no sky or horizon; change only the light and colours. ${S}.`);
    }
    case 'wallpaper': M.running = a.action !== 'stop'; return null;
    case 'set_startup': M.startup = a.on; return a.on;
    case 'settings_export': return { saved: 'rwall-settings.toml' };
    case 'settings_import': return { ...snap(), can_undo: true, imported: { missing: 1 } };
    case 'reset_all': M.doc = { images: {} }; return { ...snap(), can_undo: true };
    case 'undo_reset': return snap();
    // updates: an example where 0.9.0 is out
    case 'update_status': return updStatus();
    case 'update_check': if (!a.auto) await new Promise((r) => setTimeout(r, 900)); U.last_attempt = U.last_check = Date.now() / 1000; return updStatus();
    case 'update_later': U.later = true; return updStatus();
    case 'update_skip': U.skipped = U.latest.version; return updStatus();
    case 'update_skip_patches': U.skipPatches = a.on; return updStatus();
    case 'update_set_check': setP(M.doc, ['updates', 'check'], a.on); return updStatus();
    case 'update_now_requested': return false;
    case 'update_cancel': U.cancel = true; return null;
    case 'update_install': {
      U.cancel = false;
      const total = 35_000_000;
      for (let done = 0; done <= total; done += 1_750_000) {
        if (U.cancel) throw 'The update was cancelled.';
        mockEmit('update-progress', { done, total });
        await new Promise((r) => setTimeout(r, 120));
      }
      throw 'The browser preview can’t install updates.';
    }
    // get more: an example list
    case 'add_requested': return null;
    case 'catalog_load': {
      await new Promise((r) => setTimeout(r, 600));
      const card = (kind, id, name, author, size, blurb, state, n) => ({ kind, id, name, author, version: '1.0.0', blurb, size, thumb: sampleImage(`sample:${n}:day`, 320), state, installed: state === 'add' ? null : '1.0.0', min_version: null });
      return {
        current: '0.9.0',
        themes: [card('theme', 'retro', 'Retro', 'Sothy', 31_400_000, 'Pixel-art cottage with a pond and trees that sway.', 'add', 3), card('theme', 'snowy-village', 'Snowy village', 'Sothy', 24_800_000, 'A quiet mountain village.', 'added', 4), card('theme', 'harbour', 'Harbour', 'Mia', 40_200_000, 'Boats and lanterns at the water.', 'update', 5), { ...card('theme', 'future', 'Future city', 'Mia', 12_000_000, 'Needs the next RWall.', 'newer', 6), min_version: '9.0.0' }],
        widgets: [card('widget', 'clock', 'Clock', 'rwall', 8_120, 'Time and date with other time zones.', 'added', 7), card('widget', 'notes', 'Notes', 'rwall', 10_684, 'Movable, resizable sticky notes with text and todo lists.', 'add', 9), card('widget', 'piano', 'Piano', 'rwall', 57_337, 'Playable desktop keyboard with sheet auto-play and ear training.', 'add', 8)],
      };
    }
    case 'pack_install': {
      G.cancel = false;
      const total = a.kind === 'theme' ? 31_400_000 : 95_000;
      for (let done = 0; done <= total; done += total / 10) {
        if (G.cancel) throw 'Cancelled. Nothing was added.';
        mockEmit('pack-progress', { done: Math.round(done), total });
        await new Promise((r) => setTimeout(r, 120));
      }
      const name = a.id === 'retro' ? 'Retro' : a.id;
      if (a.kind === 'theme' && M.doc.scenes?.[name]) return { ...snap(), pack: { state: 'clash', kind: 'theme', id: a.id, name } };
      if (a.kind === 'theme') (M.doc.scenes ??= {})[name] = { day: 'sample:9:day' };
      return { ...snap(), pack: { state: 'done', kind: a.kind, id: a.id, name, replaced: false, warnings: [] } };
    }
    case 'pack_theme_choice': return { ...snap(), pack: { state: a.choice === 'cancel' ? 'cancelled' : 'done', kind: 'theme', id: 'retro', name: a.choice === 'keep' ? 'Retro (2)' : 'Retro', replaced: a.choice === 'replace', warnings: [] } };
    case 'pack_cancel': G.cancel = true; return null;
    case 'theme_export': return { saved: true, file: `rwall-theme-${(a.name || 'my-wallpaper').toLowerCase().replace(/[^a-z0-9]+/g, '-')}-1.0.0.zip`, id: 'x', warnings: [] };
    case 'theme_import': {
      const name = 'Retro';
      if (M.doc.scenes?.[name]) return { ...snap(), pack: { state: 'clash', kind: 'theme', id: 'retro', name } };
      (M.doc.scenes ??= {})[name] = { day: 'sample:9:day' };
      return { ...snap(), pack: { state: 'done', kind: 'theme', id: 'retro', name, replaced: false, warnings: [] } };
    }
    case 'open_link': window.open(a.url, '_blank', 'noopener'); return null;
  }
  throw `Not in the preview: ${cmd}`;
}
