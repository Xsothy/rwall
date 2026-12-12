import type { Media } from './types'

// Site-wide facts. Performance numbers are from RWall's README ("Performance").
export const site = {
  name: 'RWall',
  expanded: 'Rust Wallpaper',
  tagline: 'A lightweight wallpaper idea built on top of a plain wallpaper, with Rust for performance.',
  pitch:
    'RWall brings a still picture to life cheaply: it animates the picture itself, barely uses your computer, and pauses behind fullscreen apps and when windows cover the desktop.',
  platform: 'Windows 10 / 11',
  hero: {
    kind: 'video',
    src: '/media/features/hero.mp4',
    poster: '/media/features/hero.webp',
    alt: 'The Retro scene by day in gentle wind: its ponds ripple and its trees sway, rendered by RWall',
    width: 1280,
    height: 720,
  } as Media,
  // TODO(owner): your name or handle for the footer and theme packs, if you want one shown.
  author: 'RWall',
  performance: {
    measuredOn: 'a laptop with an AMD Ryzen 5 4600H and its built-in Radeon graphics, one 1920×1080 screen at 20 fps, plugged in (measured 2026-12-09)',
    rows: [
      { label: 'Graphics chip (GPU)', value: '~4–5 %' },
      { label: 'Processor (CPU)', value: '< 0.5 %' },
      { label: 'Memory (RAM)', value: '~100–160 MB', note: 'most of it is the graphics driver' },
      { label: 'Program size', value: '~6.5 MB' },
    ],
    // Plain words for non-technical readers (the owner's explanation, 2026-11-19).
    why: [
      'It starts from a picture. Many live wallpapers keep redrawing a whole 3D scene. RWall uses a picture you already like and builds the animation on top of it, so there is far less to draw.',
      'It moves the picture itself. It does not play a video or add effects to every frame of one. It gently moves the pixels of the picture you are looking at: the water ripples and the leaves sway right in the picture.',
      'It is built in Rust, a programming language made for speed, so the whole program stays small (about 6.5 MB) and quick.',
      'It barely touches your computer. On a laptop with built-in graphics it uses about 4–5 % of the graphics chip and under 0.5 % of the processor, so it runs fine on low-end PCs.',
      'It steps aside. When a game or a video is fullscreen, or your windows cover the whole desktop, it stops drawing until the wallpaper can be seen again.',
    ],
    // The home page's four numbers. CPU stays at the README's figure until it is measured again.
    stats: [
      { value: '2.3 ms', label: 'of graphics-chip time per frame', note: 'about 4.6 % of the GPU at 20 fps' },
      { value: '100–160 MB', label: 'of memory (RAM)', note: 'most of it is the graphics driver' },
      { value: '6.5 MB', label: 'program size', note: 'the whole app, built in Rust' },
      { value: '< 0.5 %', label: 'of the processor (CPU)', note: 'on the same laptop' },
    ],
    // The home page's short version of "why".
    short: [
      { lead: 'It starts from a picture.', text: 'No 3D scene to redraw: the animation is built on top of a picture you already like.' },
      { lead: 'It moves the picture itself.', text: 'No video: it gently moves the pixels you are looking at.' },
      { lead: 'It steps aside.', text: 'Behind a fullscreen game or video, or when windows cover the desktop, it stops drawing: 0 % of the graphics chip.' },
    ],
    fpsNote: 'Want it even lighter? Lower the frame rate in the settings: 30 fps uses about 6.9 % of the graphics chip, 20 fps about 4.6 %, 15 fps about 3.4 %. Two screens take about twice that: on the same laptop (AMD Ryzen 5 4600H with Radeon graphics, a GTX 1650 Ti driving the second screen) two 1080p screens at 15 fps measured about 7.5 %. Turn on Pause when windows cover the desktop and it drops to 0 % whenever your windows hide the wallpaper. On battery the graphics chip slows down, so the same work shows a higher percentage.',
  },
} as const
