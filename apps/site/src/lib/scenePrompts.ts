// Prompts for "Make a theme" on /themes and the Prompt Wizard. Day, Dawn, Dusk and Night use the
// same base wording as rwall Settings (crates/desktop/src/doc.rs: TIMES, VIEW and prompt_for),
// and MASK is the mask prompt from apps/settings/src/lib/Pictures.svelte.

export type PromptStyle =
  | 'default'
  | 'pixel'
  | 'stylized'
  | 'realistic'
  | 'watercolour'
  | 'anime'
  | 'custom'

export type PromptPerspective = 'top-down-iso' | 'one-point' | 'two-point' | 'eye-level'

export type PromptSky = 'none' | 'low' | 'open'

export type PromptInclude =
  | 'trees'
  | 'pines'
  | 'bushes'
  | 'water'
  | 'waterfall'
  | 'rocks'
  | 'lights'
  | 'text'

export type PromptExclude = 'characters' | 'fog' | 'particles' | 'blur' | 'watermark'

export type PromptConfig = {
  scene: string
  category?: string
  style: PromptStyle
  customStyle?: string
  perspective: PromptPerspective
  sky: PromptSky
  include: PromptInclude[]
  exclude: PromptExclude[]
  resolution: '3840x2160' | 'high-res'
}

export const STYLE_OPTIONS: { id: PromptStyle; label: string; phrase: string }[] = [
  { id: 'default', label: 'Default (Natural)', phrase: '' },
  { id: 'pixel', label: 'Pixel art', phrase: 'crisp detailed pixel art' },
  { id: 'stylized', label: 'Hand-painted', phrase: 'stylized hand-painted game art' },
  { id: 'realistic', label: 'Realistic', phrase: 'photorealistic natural detail' },
  { id: 'watercolour', label: 'Watercolour', phrase: 'detailed watercolour and ink illustration' },
  { id: 'anime', label: 'Anime', phrase: 'clean painted anime background art' },
  { id: 'custom', label: 'Custom…', phrase: '' },
]

export const PERSPECTIVE_OPTIONS: { id: PromptPerspective; label: string; phrase: string; note: string }[] = [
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
]

export const SKY_OPTIONS: { id: PromptSky; label: string; horizonPct: number; phrase: string }[] = [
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
]

export const INCLUDE_OPTIONS: { id: PromptInclude; label: string; phrase: string }[] = [
  { id: 'trees', label: 'Leafy trees', phrase: 'spacious layout with clear gaps between individual tree crowns' },
  { id: 'pines', label: 'Pine trees', phrase: 'distinct evergreen pine trees' },
  { id: 'bushes', label: 'Bushes & flowers', phrase: 'distinct low bushes and flowering shrubs' },
  { id: 'water', label: 'Calm water', phrase: 'smooth unobstructed water surface' },
  { id: 'waterfall', label: 'Waterfall', phrase: 'clear cascading waterfall' },
  { id: 'rocks', label: 'Rocks & paths', phrase: 'crisp rocks and stone paths' },
  { id: 'lights', label: 'Lanterns & windows', phrase: 'clear windows and lanterns' },
  { id: 'text', label: 'Signs / text', phrase: 'readable painted signs or banners' },
]

export const EXCLUDE_OPTIONS: { id: PromptExclude; label: string; phrase: string }[] = [
  { id: 'characters', label: 'No characters / animals', phrase: 'no characters, no animals' },
  { id: 'fog', label: 'No smoke / fog / mist', phrase: 'no smoke, no haze, no fog or mist' },
  { id: 'particles', label: 'No falling particles', phrase: 'no falling particles' },
  { id: 'blur', label: 'No blur / bokeh', phrase: 'no bokeh, no motion blur, no depth-of-field blur' },
  { id: 'watermark', label: 'No watermark', phrase: 'no watermark' },
]

export const DEFAULT_PROMPT_CONFIG: PromptConfig = {
  scene: 'a cosy cottage in a forest clearing with two small ponds, a stone path and a little waterfall',
  category: 'Forest and nature',
  style: 'default',
  perspective: 'top-down-iso',
  sky: 'none',
  include: ['trees', 'bushes', 'water', 'waterfall', 'rocks', 'lights'],
  exclude: ['characters', 'fog', 'particles', 'blur', 'watermark'],
  resolution: '3840x2160',
}

export function createPromptConfig(overrides?: Partial<PromptConfig>): PromptConfig {
  return {
    ...DEFAULT_PROMPT_CONFIG,
    ...overrides,
    include: overrides?.include ? [...overrides.include] : [...DEFAULT_PROMPT_CONFIG.include],
    exclude: overrides?.exclude ? [...overrides.exclude] : [...DEFAULT_PROMPT_CONFIG.exclude],
  }
}

const VIEW = 'seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible'

const TIMES = {
  day: 'at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, clean unobstructed water surface, well-separated tree crowns, and sharp architectural and foliage edges',
  dawn: 'at dawn: low, soft rose-gold and peach sunrise light from the side casting long gentle cool-violet shadows, subtle warm shimmer on the water surface, and soft pale-gold morning glow while keeping all architectural details and foliage crisp. Do not obscure structures with thick fog, and do not add characters or particles',
  dusk: 'at dusk: deep warm amber-orange sunset light transitioning into rich violet-purple shadows, long warm highlights across foliage, stone, roofs, and water, with any lanterns, crystals, or windows beginning to glow warm gold. Do not add characters, extra clouds, or particles',
  night: 'at night: deep, crisp indigo-blue moonlight with cool silver-blue highlights on foliage, roofs, and stone; make every window, doorway, lantern, or crystal glow warm golden-amber with soft pools of light on nearby stone and water while keeping shadows dark and clean. Do not add characters, mist clouds, fireflies, or falling particles',
} as const

const STYLE = 'wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no text, no watermark'

function styleSuffixFor(cfg: PromptConfig): string {
  const parts = [
    'wide 16:9 desktop wallpaper',
    cfg.resolution === '3840x2160' ? '3840x2160' : 'high resolution',
    'highly detailed',
  ]
  if (!cfg.include.includes('text')) parts.push('no text')
  if (cfg.exclude.includes('watermark')) parts.push('no watermark')
  return parts.join(', ')
}

export function buildDayPrompt(cfg: PromptConfig): string {
  const scene = cfg.scene.trim() || DEFAULT_PROMPT_CONFIG.scene
  const styleOpt = STYLE_OPTIONS.find((s) => s.id === cfg.style)
  const stylePhrase =
    cfg.style === 'custom' ? cfg.customStyle?.trim() ?? '' : styleOpt?.phrase ?? ''
  const perspPhrase =
    PERSPECTIVE_OPTIONS.find((p) => p.id === cfg.perspective)?.phrase ?? PERSPECTIVE_OPTIONS[0].phrase
  const skyPhrase = SKY_OPTIONS.find((s) => s.id === cfg.sky)?.phrase ?? SKY_OPTIONS[0].phrase
  const focusPhrase =
    cfg.style === 'pixel'
      ? 'crisp pixel edges and clean colour palette'
      : 'uniform edge-to-edge sharp focus'

  const includes = INCLUDE_OPTIONS.filter((o) => cfg.include.includes(o.id)).map((o) => o.phrase)
  const excludes = EXCLUDE_OPTIONS.filter((o) => cfg.exclude.includes(o.id)).map((o) => {
    if (o.id === 'blur' && cfg.style === 'pixel') return 'no anti-aliasing blur'
    return o.phrase
  })

  const head = [scene, stylePhrase, perspPhrase, skyPhrase, focusPhrase].filter(Boolean).join(', ')
  const midday = [
    'at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows',
    ...includes,
    'sharp architectural and foliage edges',
  ].join(', ')
  const neg = excludes.length ? `${excludes[0][0].toUpperCase()}${excludes[0].slice(1)}${excludes.length > 1 ? `, ${excludes.slice(1).join(', ')}` : ''}. ` : ''
  return `${head}, ${midday}. ${neg}${styleSuffixFor(cfg)}.`
}

export function buildTimePrompt(cfg: PromptConfig, time: 'dawn' | 'dusk' | 'night'): string {
  const scene = cfg.scene.trim() || DEFAULT_PROMPT_CONFIG.scene
  const skyHint =
    cfg.sky === 'none'
      ? ''
      : time === 'dawn'
        ? ' Tint the upper sky with soft rose-gold sunrise hues.'
        : time === 'dusk'
          ? ' Tint the upper sky with warm amber-violet sunset hues.'
          : ' Turn the upper sky into a deep indigo starry night sky.'
  return `Pixel-locked time-of-day relighting of the exact reference image — ${scene} — ${TIMES[time]}.${skyHint} Keep the exact camera angle, framing, and every tree, leaf, rock, ripple, roof, and building in the exact same pixel position — change ONLY the lighting and colours. ${styleSuffixFor(cfg)}.`
}

export function buildMaskPrompt(_cfg?: PromptConfig): string {
  return MASK_PROMPT
}

export function buildAllPrompts(cfg: PromptConfig): [string, string][] {
  return [
    ['Day', buildDayPrompt(cfg)],
    ['Dawn', buildTimePrompt(cfg, 'dawn')],
    ['Dusk', buildTimePrompt(cfg, 'dusk')],
    ['Night', buildTimePrompt(cfg, 'night')],
    ['Mask', buildMaskPrompt(cfg)],
  ]
}

/** Day: a brand-new scene from scratch, framed and composed for clean animation and relighting. */
export function dayPrompt(scene: string): string {
  return `${scene}, ${VIEW}, ${TIMES.day}. No characters, no animals, no smoke, no fog or mist, no falling particles, no motion blur, no depth-of-field blur. ${STYLE}.`
}

/** Dawn, Dusk or Night: the same scene as the attached Day picture, with only the light changed. */
export function timePrompt(scene: string, time: 'dawn' | 'dusk' | 'night'): string {
  return `Pixel-locked time-of-day relighting of the exact reference image — ${scene} — ${TIMES[time]}. Keep the exact camera angle, framing, and every tree, leaf, rock, ripple, roof, and building in the exact same pixel position — change ONLY the lighting and colours. ${STYLE}.`
}

export const MASK_PROMPT = `Trace the exact silhouettes of the attached artwork into a solid flat-colour animation mask at the exact same size, framing and composition, so the mask lines up pixel for pixel. Do not redraw or shift objects. Paint ONLY with 5 pure flat unshaded colours:
- Pure red #FF0000: open horizontal water surfaces only (ponds, lakes, rivers, canals, the sea, puddles). Leave boats, bridges, stepping stones, lily pads, reeds, dark doorways, windows, building interiors and shadows #000000.
- Pure cyan #00FFFF: waterfalls and cascading whitewater only, from the lip to the splash.
- Pure green #00FF00: leafy tree crowns (dense foliage clusters only, leaving trunks and branches #000000; keep separate trees separated).
- Pure blue #0000FF: low bushes, shrubs, hedges and flowering foliage only (keep adjacent stone walls, railings, fences, lanterns, banners, roofs and buildings #000000).
- Pure black #000000: everything else: sky, clouds, ground, paths, stairs, grass, lawns, crops, rocks, buildings, roofs, windows, doorways, stonework, tree trunks and people.
Flat solid shapes with hard crisp edges. No shading, no gradients, no outlines, no magenta lines, no texture, no glow, no text, no anti-aliasing halos.`
