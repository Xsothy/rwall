// Prompt Wizard configuration & composer for RWall Settings.
// Keep aligned with apps/site/src/lib/scenePrompts.ts.

export const STYLE_OPTIONS = [
  { id: 'default', label: 'Default (Natural)', phrase: '' },
  { id: 'pixel', label: 'Pixel art', phrase: 'crisp detailed pixel art' },
  { id: 'stylized', label: 'Hand-painted', phrase: 'stylized hand-painted game art' },
  { id: 'realistic', label: 'Realistic', phrase: 'photorealistic natural detail' },
  { id: 'watercolour', label: 'Watercolour', phrase: 'detailed watercolour and ink illustration' },
  { id: 'anime', label: 'Anime', phrase: 'clean painted anime background art' },
  { id: 'custom', label: 'Custom…', phrase: '' },
];

export const PERSPECTIVE_OPTIONS = [
  {
    id: 'top-down-iso',
    label: 'Top-down isometric',
    phrase: 'seen from a high top-down isometric angle',
    note: 'Best for cloud shadows and auto-perspective water',
  },
  {
    id: 'one-point',
    label: '1-point perspective',
    phrase: 'seen in a crisp one-point perspective looking down the central path or waterway',
    note: 'Strong depth along streets, bridges, or canals',
  },
  {
    id: 'two-point',
    label: '2-point perspective',
    phrase: 'seen in a balanced two-point perspective',
    note: 'Classic angled corner view of buildings',
  },
  {
    id: 'eye-level',
    label: 'Wide eye-level',
    phrase: 'seen from a wide cinematic eye-level angle',
    note: 'Pair with Low or Open sky',
  },
];

export const SKY_OPTIONS = [
  {
    id: 'none',
    label: 'No sky (0%)',
    horizonPct: 0,
    phrase: 'the ground filling the whole picture, no sky and no horizon visible',
  },
  {
    id: 'low',
    label: 'Low sky (20%)',
    horizonPct: 20,
    phrase: 'a subtle horizon near the top with about 20% clear sky visible',
  },
  {
    id: 'open',
    label: 'Open sky (35%)',
    horizonPct: 35,
    phrase: 'a clear horizon with about 35% open sky visible at the top',
  },
];

export const INCLUDE_OPTIONS = [
  { id: 'trees', label: 'Leafy trees', phrase: 'spacious layout with clear gaps between individual tree crowns' },
  { id: 'pines', label: 'Pine trees', phrase: 'distinct evergreen pine trees' },
  { id: 'bushes', label: 'Bushes & flowers', phrase: 'distinct low bushes and flowering shrubs' },
  { id: 'water', label: 'Calm water', phrase: 'smooth unobstructed water surface' },
  { id: 'waterfall', label: 'Waterfall', phrase: 'clear cascading waterfall' },
  { id: 'rocks', label: 'Rocks & paths', phrase: 'crisp rocks and stone paths' },
  { id: 'lights', label: 'Lanterns & windows', phrase: 'clear windows and lanterns' },
  { id: 'text', label: 'Signs / text', phrase: 'readable painted signs or banners' },
];

export const EXCLUDE_OPTIONS = [
  { id: 'characters', label: 'No characters / animals', phrase: 'no characters, no animals' },
  { id: 'fog', label: 'No smoke / fog / mist', phrase: 'no smoke, no haze, no fog or mist' },
  { id: 'particles', label: 'No falling particles', phrase: 'no falling particles' },
  { id: 'blur', label: 'No blur / bokeh', phrase: 'no bokeh, no motion blur, no depth-of-field blur' },
  { id: 'watermark', label: 'No watermark', phrase: 'no watermark' },
];

export const THEME_PRESETS = [
  {
    id: 'retro',
    name: 'Retro',
    category: 'Retro & pixel art',
    scene: 'a retro lakeside mountain landscape with pine trees, a wooden pier, a cabin, and calm reflective water under open sky',
    style: 'pixel',
    perspective: 'eye-level',
    sky: 'open',
    include: ['pines', 'water', 'rocks', 'lights'],
    exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  },
  {
    id: 'turquoise-lake-sanctuary',
    name: 'Turquoise lake sanctuary',
    category: 'Nature & sanctuary',
    scene: 'a serene pagoda pavilion surrounded by a turquoise lotus pond, stone steps, bonsai trees, and lush foliage',
    style: 'stylized',
    perspective: 'top-down-iso',
    sky: 'none',
    include: ['trees', 'bushes', 'water', 'rocks', 'lights'],
    exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  },
  {
    id: 'enchanted-forest',
    name: 'Enchanted forest',
    category: 'Forest and nature',
    scene: 'an enchanted forest clearing with a gentle stream, small waterfall, mossy stones, lanterns, and lush green tree crowns',
    style: 'stylized',
    perspective: 'top-down-iso',
    sky: 'none',
    include: ['trees', 'bushes', 'water', 'waterfall', 'rocks', 'lights'],
    exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  },
  {
    id: 'canal-market-district',
    name: 'Canal market district',
    category: 'Cyberpunk and neon',
    scene: 'a neon city canal market district with market stalls, glowing billboards, moored boats, lanterns, and potted shrubs along stone walkways',
    style: 'stylized',
    perspective: 'top-down-iso',
    sky: 'none',
    include: ['bushes', 'water', 'rocks', 'lights', 'text'],
    exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  },
];

export const DEFAULT_CONFIG = {
  scene: 'a cosy cottage in a forest clearing with two small ponds, a stone path and a little waterfall',
  category: 'Forest and nature',
  style: 'default',
  customStyle: '',
  perspective: 'top-down-iso',
  sky: 'none',
  include: ['trees', 'bushes', 'water', 'waterfall', 'rocks', 'lights'],
  exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  resolution: '3840x2160',
};

export function createConfig(overrides = {}) {
  return {
    ...DEFAULT_CONFIG,
    ...overrides,
    include: overrides.include ? [...overrides.include] : [...DEFAULT_CONFIG.include],
    exclude: overrides.exclude ? [...overrides.exclude] : [...DEFAULT_CONFIG.exclude],
  };
}

const TIMES = {
  dawn: 'at dawn: low, soft rose-gold and peach sunrise light from the side casting long gentle cool-violet shadows, subtle warm shimmer on the water surface, and soft pale-gold morning glow while keeping all architectural details and foliage crisp. Do not obscure structures with thick fog, and do not add characters or particles',
  dusk: 'at dusk: deep warm amber-orange sunset light transitioning into rich violet-purple shadows, long warm highlights across foliage, stone, roofs, and water, with any lanterns, crystals, or windows beginning to glow warm gold. Do not add characters, extra clouds, or particles',
  night: 'at night: deep, crisp indigo-blue moonlight with cool silver-blue highlights on foliage, roofs, and stone; make every window, doorway, lantern, or crystal glow warm golden-amber with soft pools of light on nearby stone and water while keeping shadows dark and clean. Do not add characters, mist clouds, fireflies, or falling particles',
};

function styleSuffixFor(cfg) {
  const parts = [
    'wide 16:9 desktop wallpaper',
    cfg.resolution === '3840x2160' ? '3840x2160' : 'high resolution',
    'highly detailed',
  ];
  if (!cfg.include.includes('text')) parts.push('no text');
  if (cfg.exclude.includes('watermark')) parts.push('no watermark');
  return parts.join(', ');
}

export function buildDayPrompt(cfg) {
  const scene = (cfg.scene || '').trim() || DEFAULT_CONFIG.scene;
  const styleOpt = STYLE_OPTIONS.find((s) => s.id === cfg.style);
  const stylePhrase = cfg.style === 'custom' ? (cfg.customStyle || '').trim() : (styleOpt?.phrase || '');
  const perspPhrase = (PERSPECTIVE_OPTIONS.find((p) => p.id === cfg.perspective) || PERSPECTIVE_OPTIONS[0]).phrase;
  const skyPhrase = (SKY_OPTIONS.find((s) => s.id === cfg.sky) || SKY_OPTIONS[0]).phrase;
  const focusPhrase = cfg.style === 'pixel' ? 'crisp pixel edges and clean colour palette' : 'uniform edge-to-edge sharp focus';

  const includes = INCLUDE_OPTIONS.filter((o) => cfg.include.includes(o.id)).map((o) => o.phrase);
  const excludes = EXCLUDE_OPTIONS.filter((o) => cfg.exclude.includes(o.id)).map((o) =>
    o.id === 'blur' && cfg.style === 'pixel' ? 'no anti-aliasing blur' : o.phrase,
  );

  const head = [scene, stylePhrase, perspPhrase, skyPhrase, focusPhrase].filter(Boolean).join(', ');
  const midday = [
    'at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows',
    ...includes,
    'sharp architectural and foliage edges',
  ].join(', ');
  const neg = excludes.length
    ? `${excludes[0][0].toUpperCase()}${excludes[0].slice(1)}${excludes.length > 1 ? `, ${excludes.slice(1).join(', ')}` : ''}. `
    : '';
  return `${head}, ${midday}. ${neg}${styleSuffixFor(cfg)}.`;
}

export function buildTimePrompt(cfg, time) {
  const scene = (cfg.scene || '').trim() || DEFAULT_CONFIG.scene;
  const skyHint =
    cfg.sky === 'none'
      ? ''
      : time === 'dawn'
        ? ' Tint the upper sky with soft rose-gold sunrise hues.'
        : time === 'dusk'
          ? ' Tint the upper sky with warm amber-violet sunset hues.'
          : ' Turn the upper sky into a deep indigo starry night sky.';
  return `Pixel-locked time-of-day relighting of the exact reference image — ${scene} — ${TIMES[time]}.${skyHint} Keep the exact camera angle, framing, and every tree, leaf, rock, ripple, roof, and building in the exact same pixel position — change ONLY the lighting and colours. ${styleSuffixFor(cfg)}.`;
}

export function buildFourPrompts(cfg) {
  return [
    buildDayPrompt(cfg),
    buildTimePrompt(cfg, 'dawn'),
    buildTimePrompt(cfg, 'dusk'),
    buildTimePrompt(cfg, 'night'),
  ];
}
