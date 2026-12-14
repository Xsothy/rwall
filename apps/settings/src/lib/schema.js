// Every setting, as data: where it lives in wallpaper.toml, its default, and its help text.
// Each page is a function of the current snapshot (some defaults come from the chosen preset)
// and of which tab is open on tabbed groups.
import { setCheck } from './update.svelte.js';

const PARTICLES = ['none', 'snow', 'rain', 'fireflies', 'bokeh', 'dust', 'stars', 'petals'];
const SCREENS = { opts: [0, 1, 2, 3], labels: ['Screen 1 (main)', 'Screen 2', 'Screen 3', 'Screen 4'] };
const NOTES = [];
for (let o = 1; o <= 7; o++) for (const n of ['C', 'D', 'E', 'F', 'G', 'A', 'B']) NOTES.push(n + o);
NOTES.push('C8');
export { NOTES };

const num = (t, k, d) => (typeof t?.[k] === 'number' ? t[k] : d);
const str = (t, k, d) => (typeof t?.[k] === 'string' ? t[k] : d);
export const nice = (s) => s.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());

/** Floats are sent as decimals (the engine reads them so); ints have `int: true`. */
const R = (path, label, min, max, step, def, more = {}) => ({ type: 'range', path, label, min, max, step, def, ...more });
const I = (path, label, min, max, def, more = {}) => ({ type: 'range', int: true, path, label, min, max, step: 1, def, ...more });

function effectsGroups(base) {
  const fx = (k, label, lo, hi, help, adv = true, step = 0.01) => R(['effects', k], label, lo, hi, step, num(base, k, 0), { help, adv });
  return [
    { title: 'Particles', items: [
      { type: 'select', path: ['effects', 'particles'], label: 'Kind', opts: PARTICLES, def: str(base, 'particles', 'none'), help: 'What floats over the picture.' },
      I(['effects', 'amount'], 'Amount', 0, 3000, num(base, 'amount', 120), { help: 'How many. The GPU handles thousands.' }),
      R(['effects', 'size'], 'Size', 0.2, 5, 0.05, num(base, 'size', 1), { unit: '×', adv: true }),
      R(['effects', 'fall_speed'], 'Fall speed', -2, 4, 0.05, num(base, 'fall_speed', 1), { unit: '×', adv: true, help: 'Below 0 they rise.' }),
      R(['effects', 'wind'], 'Wind', -2, 2, 0.05, num(base, 'wind', 0.2), { adv: true, help: 'Sideways drift. Live weather sets this from the real wind.' }),
      { type: 'switch', path: ['effects', 'wind_gusts'], label: 'Wind gusts', def: true, adv: true, help: 'Curling breeze ribbons sweeping across strong wind.' },
      { type: 'color', path: ['effects', 'color'], label: 'Colour', def: str(base, 'color', '#ffffff'), adv: true },
    ]},
    { title: 'Colour', items: [
      fx('saturation', 'Saturation', 0, 2, '0 is black and white, 1 is as painted.', false),
      fx('brightness', 'Brightness', 0.3, 1.7, '1 is as painted.', false),
      fx('hue', 'Hue cycling', 0, 1, 'Slowly cycles all colours.'),
    ]},
    { title: 'Light', items: [
      fx('glow', 'Glow', 0, 1, 'A soft bloom around bright areas.', false),
      fx('vignette', 'Vignette', 0, 1, 'Darker edges.', false),
      fx('sweep', 'Light sweep', 0, 1, 'A slow band of light that moves across the picture.'),
      fx('chroma', 'Colour fringe', 0, 1, 'Chromatic aberration at the edges.'),
      fx('grain', 'Film grain', 0, 1, 'A fine moving grain.'),
      fx('lightning', 'Lightning', 0, 1, 'Storm flashes.'),
    ]},
    { title: 'Motion', adv: true, items: [
      fx('speed', 'Speed', 0, 3, 'Speed of every animation.'),
      fx('zoom', 'Zoom pulse', 0, 1, 'A slow breathing zoom.'),
      fx('pan', 'Pan drift', 0, 1, 'A slow drift around the picture.'),
    ]},
    { title: 'Distortion', adv: true, items: [
      fx('heat', 'Heat haze', 0, 1, 'A shimmer near the bottom. Fades in strong wind.'),
      fx('water', 'Pond water', 0, 1, 'Ripples and sparkles on the ponds and lakes in the picture.'),
      fx('trees', 'Trees in the wind', 0, 1, 'Leaves sway, harder when the real wind blows.'),
      R(['effects', 'pixel_rows'], 'Art pixel rows', 90, 1080, 1, num(base, 'pixel_rows', 270), { adv: true, help: 'How many art pixels tall the picture is. Trees and water move by whole art pixels. Smaller number = bigger pixels.' }),
    ]},
  ];
}

/** A `[[settings]]` entry from a widget's widget.toml, as a row. */
function widgetSetting(id, s) {
  const path = ['widgets', id, s.key];
  const base = { path, label: s.label || nice(s.key), help: s.help || '' };
  switch (s.type) {
    case 'switch': return { ...base, type: 'switch', def: s.default === true };
    case 'select': return { ...base, type: 'select', opts: s.options || [], def: s.default ?? (s.options || [])[0] ?? '' };
    case 'zones': return { ...base, type: 'zones', def: Array.isArray(s.default) ? s.default.join(', ') : s.default ?? '' };
    default: return { ...base, type: 'text', def: s.default == null ? '' : String(s.default) };
  }
}

export function pages(snap, ui) {
  const presets = snap.presets;
  const looks = snap.looks;
  const look = looks.find((l) => l.key === ui.look) || looks[3];
  const lp = (k) => ['presets', look.preset, k];
  const eff = look.eff;
  const moment = snap.moments.find((m) => m.name === ui.moment) || snap.moments[0];
  const tone = snap.tones.find((t) => t.cond === ui.tone) || snap.tones[0];

  return [
    { id: 'wallpaper', name: 'Home', icon: 'home',
      intro: 'Start or stop the wallpaper, see what is on screen, and change the things you change most.',
      groups: [
        { custom: 'hero' },
        { custom: 'homelinks' },
        { title: 'Quick settings', items: [
          { type: 'scene', label: 'Scene', help: 'Which set of pictures is on the desktop. Make and edit scenes in Pictures.', id: 'quick-scene' },
          { type: 'select', path: ['weather', 'simulate'], label: 'Weather shown', opts: ['live', 'clear', 'rain', 'storm', 'snow'], labels: ['Live (the real weather)', 'Clear', 'Rain', 'Storm', 'Snow'], def: 'live', help: 'Try a weather look on the desktop. Live follows the real weather.' },
          I(['fps'], 'Frame rate', 5, 60, 30, { unit: 'fps', help: 'Lower saves GPU and battery. More savings in About → Performance.', id: 'quick-fps' }),
        ]},
        { title: 'Startup', items: [{ type: 'startup', label: 'Start with Windows', help: 'The wallpaper starts by itself when you sign in.', id: 'startup' }] },
        { custom: 'reset' },
      ]},

    { id: 'pictures', name: 'Pictures', icon: 'pictures',
      intro: 'One picture for each part of the day: the same scene with the same framing. They blend along the real sun.',
      groups: [
        { custom: 'pictures' },
        { title: 'Timing', items: [
          { type: 'seg', path: ['images', 'mode'], label: 'Time shown', opts: ['auto', 'dawn', 'day', 'dusk', 'night'], labels: ['Auto', 'Dawn', 'Day', 'Dusk', 'Night'], def: 'auto', help: 'Auto follows the real time. Pick one to hold that part of the day.' },
          I(['images', 'dawn_minutes'], 'Dawn hold', 0, 240, 60, { unit: 'min', adv: true, help: 'How long the dawn picture stays fully visible, centred on sunrise.' }),
          I(['images', 'dusk_minutes'], 'Dusk hold', 0, 240, 60, { unit: 'min', adv: true, help: 'How long the dusk picture stays fully visible, centred on sunset.' }),
          { type: 'seg', int: true, path: ['images', 'timelapse'], label: 'Fast-forward', opts: [0, 360, 1440], labels: ['Off', 'Day in 4 min', 'Day in 1 min'], def: 0, adv: true, help: 'A demo that runs a whole day quickly, to check the blends.' },
        ]},
      ]},

    { id: 'getmore', name: 'Get more', icon: 'getmore',
      intro: 'Themes and widgets made for RWall. RWall always asks before it adds anything.',
      groups: [{ custom: 'getmore' }] },

    { id: 'effects', name: 'Effects', icon: 'effects',
      intro: 'The base look: start from a preset, then adjust. With live weather on, each weather’s own look goes on top of this.',
      groups: [
        { title: 'Base look', items: [
          { type: 'select', path: ['preset'], label: 'Preset', opts: ['', ...presets], labels: ['None (the defaults)', ...presets.map(nice)], def: '', help: 'The look on a normal day. The settings below start from it.' },
        ]},
        ...effectsGroups(snap.base_fx),
      ]},

    { id: 'light', name: 'Light & colour', icon: 'light',
      intro: 'A colour grade that follows the time of day: blue hour, sunrise, golden hour, sunset. Clouds and rain change it too.',
      groups: [
        { title: 'Overall', items: [
          R(['light', 'amount'], 'Time-of-day colour', 0, 2, 0.05, 1, { unit: '×', help: '0 turns it off. 1 is the normal strength.' }),
          R(['light', 'weather_amount'], 'Weather on the light', 0, 2, 0.05, 1, { unit: '×', help: 'How much clouds, rain and fog change the light.' }),
        ]},
        { tabs: 'moment', title: 'Light at', adv: true, tabsList: snap.moments.map((m) => ({ id: m.name, name: nice(m.name), swatch: m.tint })), current: moment.name,
          items: [
            { type: 'color', path: ['light', moment.name, 'tint'], label: 'Tint', def: moment.tint, help: 'The colour of the light at this moment.' },
            R(['light', moment.name, 'strength'], 'Tint strength', 0, 1, 0.01, moment.strength),
            R(['light', moment.name, 'exposure'], 'Exposure', 0.3, 1.7, 0.01, moment.exposure, { unit: '×' }),
            R(['light', moment.name, 'contrast'], 'Contrast', 0.5, 1.5, 0.01, moment.contrast, { unit: '×' }),
            R(['light', moment.name, 'saturation'], 'Saturation', 0, 2, 0.01, moment.saturation, { unit: '×' }),
          ]},
      ]},

    { id: 'weather', name: 'Weather', icon: 'weather',
      intro: 'rwall follows the real weather. It reads the nearest airport’s report first and uses the Open-Meteo forecast when there is none. Free, no account.',
      groups: [
        { custom: 'live' },
        { title: 'Where', items: [
          { type: 'switch', path: ['weather', 'enabled'], label: 'Live weather', def: true, help: 'Turn off to keep the base look all the time.' },
          { type: 'text', path: ['weather', 'city'], label: 'City', def: 'Phnom Penh', help: 'Looked up once. Any city name Open-Meteo knows.' },
          { type: 'text', path: ['weather', 'station'], label: 'Airport (ICAO code)', def: '', ph: 'Nearest airport', adv: true, help: 'Empty picks the nearest airport. A code like VDTI picks one; “off” uses the forecast only.' },
          I(['weather', 'station_max_km'], 'Airport within', 5, 200, 40, { unit: 'km', adv: true, help: 'If the airport is farther away, the forecast is used instead.' }),
        ]},
        { title: 'Updates', items: [
          I(['weather', 'check_minutes'], 'Check every', 5, 180, 30, { unit: 'min', help: 'How often to fetch the weather.' }),
          I(['weather', 'observation_max_minutes'], 'Report max age', 10, 360, 90, { unit: 'min', adv: true, help: 'Older airport reports are ignored in favour of the forecast.' }),
          R(['weather', 'min_rain_mm_per_hour'], 'Rain at least', 0, 5, 0.1, 1, { unit: 'mm/h', adv: true, help: 'Lighter rain shows as cloudy.' }),
        ]},
        { title: 'Look for each weather', adv: true, items: looks.map((l) => ({
          type: 'select', path: ['weather', l.key], label: l.label, opts: presets, labels: presets.map(nice), def: l.builtin, help: 'The look used in this weather. Edit the looks in Weather looks.',
        }))},
      ]},

    { id: 'looks', name: 'Weather looks', icon: 'looks',
      intro: 'What each kind of weather looks like: particles and effects, on top of the Effects page.',
      groups: [
        { tabs: 'look', custom: 'lookPreview', title: 'Look for', tabsList: looks.map((l) => ({ id: l.key, name: l.label, icon: l.key.startsWith('clear') ? 'clear' : l.key })), current: look.key,
          items: [
            { type: 'select', path: ['weather', look.key], label: 'Look', opts: presets, labels: presets.map(nice), def: look.builtin, help: 'Changes below are saved into this look, so every weather using it changes too.' },
            { type: 'select', path: lp('particles'), label: 'Particles', opts: PARTICLES, def: str(eff, 'particles', 'none') },
            I(lp('amount'), 'Amount', 0, 3000, num(eff, 'amount', 120), { help: 'For rain this also follows how hard it really rains.' }),
            R(lp('saturation'), 'Saturation', 0, 2, 0.01, num(eff, 'saturation', 1), { unit: '×', help: '1 keeps the colours as painted.' }),
            R(lp('brightness'), 'Brightness', 0.3, 1.7, 0.01, num(eff, 'brightness', 1), { unit: '×', help: 'For a darker sky that keeps its colour, use Bad weather instead.' }),
            R(lp('size'), 'Particle size', 0.2, 5, 0.05, num(eff, 'size', 1), { unit: '×', adv: true }),
            R(lp('fall_speed'), 'Fall speed', -2, 4, 0.05, num(eff, 'fall_speed', 1), { unit: '×', adv: true, help: 'Below 0 they rise. Sideways drift follows the real wind.' }),
            { type: 'color', path: lp('color'), label: 'Particle colour', def: str(eff, 'color', '#ffffff'), adv: true },
            R(lp('glow'), 'Glow', 0, 1, 0.01, num(eff, 'glow', 0.2), { adv: true }),
            R(lp('sweep'), 'Light sweep', 0, 1, 0.01, num(eff, 'sweep', 0.15), { adv: true }),
            R(lp('vignette'), 'Vignette', 0, 1, 0.01, num(eff, 'vignette', 0.35), { adv: true, help: 'Darker edges.' }),
            R(lp('heat'), 'Heat haze', 0, 1, 0.01, num(eff, 'heat', 0), { adv: true, help: 'A shimmer near the bottom.' }),
            R(lp('lightning'), 'Lightning', 0, 1, 0.01, num(eff, 'lightning', 0), { adv: true, help: 'Storm flashes.' }),
          ]},
      ]},

    { id: 'bad', name: 'Bad weather', icon: 'bad',
      intro: 'Shadows and Highlights for grey days, like in a photo editor. Overcast pulls the bright areas down and leaves the shade alone, so lit windows still glow.',
      groups: [
        { tabs: 'tone', title: 'Tone for', tabsList: snap.tones.map((t) => ({ id: t.cond, name: nice(t.cond), icon: t.cond })), current: tone.cond,
          items: [
            I(['tone', tone.cond, 'shadows'], 'Shadows', -100, 100, tone.shadows, { help: 'Above 0 lifts the dark areas, below 0 deepens them.' }),
            I(['tone', tone.cond, 'highlights'], 'Highlights', -100, 100, tone.highlights, { help: 'Below 0 pulls the bright areas down, like an overcast sky.' }),
            I(['tone', tone.cond, 'tone'], 'Tonal width', 0, 100, tone.tone, { unit: '%', adv: true, help: 'How far into the midtones they reach.' }),
            I(['tone', tone.cond, 'local'], 'Local', 0, 100, tone.local, { unit: '%', adv: true, help: '0 judges each pixel alone. 100 judges it by its surroundings, which keeps lit windows glowing.' }),
            I(['tone', tone.cond, 'night'], 'At night', 0, 100, tone.night, { unit: '%', adv: true, help: 'Strength at night. The night picture is already dark.' }),
          ]},
      ]},

    { id: 'sound', name: 'Sound', icon: 'sound',
      intro: 'Real recordings that follow the weather and the time of day: rain, wind, thunder after each lightning flash, birds at dawn and by day, crickets, a gecko and an owl at night. Try them with Weather shown on the Wallpaper page.',
      groups: [
        { title: 'Sound', items: [
          { type: 'switch', path: ['sound', 'enabled'], label: 'Play sounds', def: false, help: 'Off until you switch it on. Nothing plays while it’s off.' },
          R(['sound', 'volume'], 'Volume', 0, 1, 0.01, 0.5, { unit: '×', help: 'All the sounds together. Windows’ own volume works too.' }),
          { type: 'switch', path: ['sound', 'mute_fullscreen'], label: 'Quiet during fullscreen apps', def: true, help: 'No sound while a game or video is fullscreen.' },
        ]},
        { title: 'Each sound', items: [
          R(['sound', 'rain'], 'Rain', 0, 1, 0.01, 1, { unit: '×', help: 'Louder as it rains harder.' }),
          R(['sound', 'thunder'], 'Thunder', 0, 1, 0.01, 1, { unit: '×', help: 'Rolls a moment after each lightning flash, like real thunder.' }),
          R(['sound', 'birds'], 'Birds', 0, 1, 0.01, 1, { unit: '×', help: 'A chorus around sunrise, a few songs during the day. Quieter in rain.' }),
          R(['sound', 'night'], 'Night', 0, 1, 0.01, 1, { unit: '×', help: 'Crickets, and a gecko or an owl now and then. Not when it’s cold or snowing.' }),
          R(['sound', 'wind'], 'Wind', 0, 1, 0.01, 1, { unit: '×', adv: true, help: 'Follows the real wind; you hear it from about 10 km/h.' }),
        ]},
      ]},

    { id: 'widget', name: 'Weather widget', icon: 'widget',
      intro: 'A panel on the desktop with the weather, the day timeline and the weather chips. Click it to try other looks.',
      groups: [
        { title: 'Widget', items: [
          { type: 'switch', path: ['widget', 'enabled'], label: 'Show the widget', def: false },
          { type: 'select', path: ['widget', 'corner'], label: 'Corner', opts: ['top-left', 'top-right', 'bottom-left', 'bottom-right'], labels: ['Top left', 'Top right', 'Bottom left', 'Bottom right'], def: 'top-right', help: 'Which corner of the screen it sits in.' },
          { type: 'switch', path: ['widget', 'collapsed'], label: 'Start small', def: false, help: 'Starts as a small pill. Click it to open.' },
          R(['widget', 'scale'], 'Size', 0.5, 3, 0.05, 1, { unit: '×', adv: true }),
          I(['widget', 'margin'], 'Margin', 0, 200, 32, { unit: 'px', adv: true, help: 'Distance from the screen edge.' }),
          { type: 'select', int: true, path: ['widget', 'monitor'], label: 'Screen', ...SCREENS, def: 0 },
        ]},
      ]},

    { id: 'notes', name: 'Notes', icon: 'notes',
      intro: 'Movable, resizable sticky notes on the desktop with normal text and todo lists. Press Ctrl+Alt+N or click + on any note to create a new one.',
      groups: [
        { title: 'Notes', items: [
          { type: 'switch', path: ['notes', 'enabled'], label: 'Show notes on desktop', def: false, help: 'Show your sticky notes on the desktop. You can drag them around, resize from the bottom-right corner, and check off todos directly.' },
          R(['notes', 'scale'], 'Size', 0.5, 3, 0.05, 1, { unit: '×', adv: true, help: 'Overall scale for all notes on top of the screen’s DPI.' }),
        ]},
        { custom: 'notes' },
      ]},

    { id: 'piano', name: 'Piano', icon: 'piano',
      intro: 'The keyboard at the bottom of the screen (Ctrl+Alt+P), with real recorded notes. It’s an add-on: get it from Get more → Widgets.',
      groups: [
        { title: 'Piano', items: [
          { type: 'switch', path: ['piano', 'enabled'], label: 'Show the piano tab', def: false, help: 'New to the piano? Add it from Get more → Widgets: that downloads its recorded notes (36 MB) and switches it on.' },
          { type: 'switch', path: ['piano', 'open'], label: 'Start open', def: false },
          R(['piano', 'volume'], 'Volume', 0, 1, 0.01, 1, { unit: '×' }),
        ]},
        { title: 'Keys', custom: 'keys', items: [
          { type: 'select', path: ['piano', 'low'], label: 'Lowest key', opts: NOTES, def: 'C3' },
          { type: 'select', path: ['piano', 'high'], label: 'Highest key', opts: NOTES, def: 'C6' },
        ]},
        { title: 'Placement and files', adv: true, items: [
          R(['piano', 'scale'], 'Size', 0.5, 3, 0.05, 1, { unit: '×' }),
          I(['piano', 'margin'], 'Margin', 0, 200, 12, { unit: 'px', help: 'Distance from the bottom of the screen.' }),
          { type: 'select', int: true, path: ['piano', 'monitor'], label: 'Screen', ...SCREENS, def: 0 },
          { type: 'file', kind: 'sheet', path: ['piano', 'sheet'], label: 'Sheet at start', def: '', ph: 'None', help: 'A .txt sheet loaded when the wallpaper starts.' },
          { type: 'file', kind: 'folder', path: ['piano', 'samples'], label: 'Recorded notes', def: '', ph: 'The piano-samples folder next to rwall', help: 'A folder of <note>.wav recordings.' },
        ]},
      ]},

    { id: 'widgets', name: 'Your widgets', icon: 'widgets',
      intro: 'Small programs on the desktop, from the widgets folder next to rwall. Drag one to move it (if it lets you). Making your own: see README.md in the widgets folder.',
      groups: [
        { title: 'Add widgets', custom: 'widgetImport', items: [],
          note: 'Import a widget folder (with its widget.toml) or a .zip of one. Importing one that is already there updates it.' },
        { title: 'Notes', custom: 'notesCard',
          note: 'Movable, resizable sticky notes with normal text and todo lists · built-in',
          items: [
            { type: 'switch', path: ['notes', 'enabled'], label: 'Show it', def: false },
            R(['notes', 'scale'], 'Size', 0.5, 3, 0.05, 1, { unit: '×' }),
          ] },
        ...(snap.plugins || []).filter((p) => !p.error).map((p) => ({
          title: p.name,
          custom: 'widgetRemove', widgetId: p.id,
          note: [p.description, [p.version && `version ${p.version}`, p.author && `by ${p.author}`].filter(Boolean).join(', ')].filter(Boolean).join(' · '),
          items: [
            { type: 'switch', path: ['widgets', p.id, 'enabled'], label: 'Show it', def: false },
            R(['widgets', p.id, 'scale'], 'Size', 0.5, 3, 0.05, 1, { unit: '×' }),
            { type: 'place', id: `widgets.${p.id}.place`, paths: [['widgets', p.id, 'x'], ['widgets', p.id, 'y']], label: 'Place', help: 'Drag the widget on the desktop to move it.' },
            ...(p.settings || []).map((s) => widgetSetting(p.id, s)),
          ],
        })),
        ...((snap.plugins || []).some((p) => p.error)
          ? [{ title: 'Can’t be loaded', note: (snap.plugins || []).filter((p) => p.error).map((p) => p.error).join(' · '), items: [] }]
          : []),
      ],
    },

    { id: 'perf', name: 'Performance', icon: 'perf',
      intro: 'How hard the wallpaper works. The frame rate matters most; the switches below save more. Settings costs nothing while this window is closed.',
      groups: [
        { title: 'Drawing', custom: 'meter', items: [
          I(['fps'], 'Frame rate', 5, 60, 30, { unit: 'fps', help: 'The biggest saving: going from 30 to 20 cuts GPU use by about 40 %. 15–20 is smooth for slow effects.' }),
          R(['render_scale'], 'Render scale', 0.25, 1, 0.05, 1, { unit: '×', adv: true, help: 'Below 1 draws fewer pixels and stretches them. Only helps on 4K screens or weak GPUs.' }),
        ]},
        { title: 'Drawing with', items: [
          { type: 'seg', path: ['renderer'], label: 'Draw with', opts: ['gpu', 'cpu'], labels: ['Graphics chip', 'Processor'], def: 'gpu', help: 'Use the processor when the graphics chip is weak, its driver is broken, or the wallpaper stays black. It draws at half size there and at most 10 fps; a lower Render scale lightens it further. RWall restarts to switch, and uses the processor by itself if the graphics chip won’t start.' },
          I(['cpu_fps'], 'Frame rate on the processor', 5, 30, 10, { unit: 'fps', adv: true, help: 'While drawing on the processor, the frame rate stays at or below this, and the scene is drawn at half size. 10 keeps it light; every 5 fps more costs about half as much again.' }),
        ]},
        { title: 'Savings', items: [
          { type: 'switch', path: ['pause_on_fullscreen'], label: 'Pause behind fullscreen apps', def: true, help: 'Stops drawing while a game or video is fullscreen.' },
          { type: 'switch', path: ['performance', 'pause_when_covered'], label: 'Pause when windows cover the desktop', def: false, help: 'Stops drawing a screen while a maximized window hides its whole desktop. GPU use drops to 0 % there.' },
          { type: 'switch', path: ['performance', 'smart_fps'], label: 'Smart frame rate', def: false, help: 'Slow looks (fireflies, dust) run at 20 fps, which looks the same; rain, snow and lightning keep your full frame rate.' },
          { type: 'switch', path: ['performance', 'fast_sampling'], label: 'Fast picture sampling', def: false, adv: true, help: 'Reads the picture once per pixel instead of three times when Colour fringe is off. Looks the same, saves about 6 %.' },
        ]},
      ]},

    { id: 'updates', name: 'Updates', icon: 'updates',
      intro: 'RWall tells you when a new version is out. Updating keeps your settings and pictures.',
      groups: [
        { custom: 'updates' },
        { title: 'Checking', items: [
          { type: 'switch', path: ['updates', 'check'], label: 'Check for updates', def: true, put: setCheck,
            help: 'Once a day RWall downloads a small public file from rwall.lorsothy.app to see the newest version. Nothing about you or your PC is sent.' },
        ]},
      ]},

    { id: 'whatsnew', name: 'What’s new', icon: 'whatsnew',
      intro: 'What changed in the version you have, and a few things to try.',
      groups: [{ custom: 'whatsnew' }] },
  ];
}

// The menu: 7 items. A page with brothers shows them as tabs at the top (Look → Effects, Light & colour, Weather looks).
// Page ids stay the same, so links like `--settings weather` and app.page = 'getmore' keep working.
export const MENU = [
  { id: 'home', name: 'Home', icon: 'home', pages: ['wallpaper'] },
  { id: 'pictures', name: 'Pictures', icon: 'pictures', pages: ['pictures'] },
  { id: 'look', name: 'Look', icon: 'effects', pages: ['effects', 'light', 'looks'] },
  { id: 'weather', name: 'Weather', icon: 'weather', pages: ['weather', 'bad', 'sound'] },
  { id: 'widgets', name: 'Widgets', icon: 'widgets', pages: ['widgets', 'widget', 'notes', 'piano'] },
  { id: 'getmore', name: 'Get more', icon: 'getmore', pages: ['getmore'] },
  { id: 'about', name: 'About', icon: 'about', pages: ['updates', 'whatsnew', 'perf'] },
];
export const itemId = (it) => it.id || it.path.join('.');
