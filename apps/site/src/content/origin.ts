import type { OriginChapter } from './types'

// The origin of RWall, in the owner's own words (told 2026-11-19), in order. Versions come
// from the changelogs (releases.ts). The friends who helped are not named.
const F = '/media/features'

export const origin: OriginChapter[] = [
  {
    id: 'origin-spark',
    title: 'A day-night cycle in a game video',
    body: [
      'While watching a game video with a day-night cycle, I had an idea: a wallpaper that switches between the times of day the same way, so you can see how cool the environment looks in each light.',
    ],
    sourceIds: ['origin'],
    featureSlug: 'day-cycle',
  },
  {
    id: 'origin-first-picture',
    title: 'A starter picture from ChatGPT',
    body: [
      'I picked that idea, had ChatGPT generate a picture, and used it as the starter wallpaper. RWall still blends one picture for each time of day: dawn, day, dusk and night.',
    ],
    featureSlug: 'day-cycle',
    media: { kind: 'image', src: `${F}/retro-day.webp`, alt: 'The Retro scene by day: a cottage, two ponds and a waterfall in a forest clearing, seen from above', caption: 'The Retro scene that comes with RWall', width: 1280, height: 720 },
  },
  {
    id: 'origin-weather',
    title: 'Then the weather',
    version: '0.1.1',
    body: [
      'Next came the weather. RWall reads the live weather and switches its look by itself: clear, cloudy, rain, storm, fog or snow.',
    ],
    featureSlug: 'live-weather',
    media: { kind: 'image', src: `${F}/rain-rings-closeup.webp`, alt: 'Close-up of a pond in the Retro scene in rain, with raindrop rings on the water', caption: 'Rain on a pond', width: 800, height: 450 },
  },
  {
    id: 'origin-settings',
    title: 'Settings: from a Rust window to a Tauri app',
    version: '0.4.0',
    body: [
      'Then it needed settings. The first settings window was made with a Rust GUI. Later I rebuilt it with Tauri, using OmniGet as the example project for how to structure a Tauri + Rust + Svelte app, and got a settings app with a much nicer look.',
    ],
    sourceIds: ['omniget'],
    featureSlug: 'settings-app',
    media: { kind: 'image', src: `${F}/settings-pictures.webp`, alt: 'The RWall settings app on its Pictures page (browser preview with example data)', caption: 'The Tauri settings app (browser preview with example data)', width: 1280, height: 800 },
  },
  {
    id: 'origin-shadows',
    title: 'Better bad weather',
    version: '0.1.1',
    body: [
      'Then fixes, like how bad weather darkens the picture: instead of turning the brightness down, it uses Shadows, Highlights and a midtone range. Stormy nights are no longer black, and lit windows keep glowing.',
    ],
    featureSlug: 'live-weather',
  },
  {
    id: 'origin-sound',
    title: 'Sound, from friends using it',
    version: '0.4.0',
    body: [
      'Friends who used RWall with me along the way shared how it felt, and that gave the idea for a soundtrack: rain, thunder after each lightning flash, wind, birds in the morning, and crickets at night.',
    ],
  },
  {
    id: 'origin-video',
    title: 'Video wallpapers felt lacking',
    version: '0.5.0',
    body: [
      'Then I added live video wallpapers: your own clips, looping, with the effects and weather on top. It turned out to be slow and it lacked something.',
    ],
    featureSlug: 'living-nature',
  },
  {
    id: 'origin-living-nature',
    title: 'A light animation on top of the picture',
    version: '0.7.0',
    body: [
      'So 0.7.0 makes a light animation right on top of the picture instead, with the help of SpriteCook: ponds ripple, waterfalls flow, and trees sway in the wind, leaf clump by leaf clump.',
    ],
    sourceIds: ['spritecook-trees'],
    featureSlug: 'living-nature',
    media: { kind: 'image', src: `${F}/trees-gale.webp`, alt: 'Close-up of the Retro trees swaying in strong wind', caption: 'Trees in the wind (0.7.0)', width: 960, height: 540 },
  },
]
