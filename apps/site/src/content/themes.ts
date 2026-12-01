import type { Slot, Theme } from './types'

// Numbers come from release/themes/summary.json, written by `npm run themes`
// (scripts/build-themes.mjs). Re-run it and update these when a pack changes.
// Packs follow docs/theme-pack-format.md.
// The "Mask" view on a card shows public/themes/<id>/mask.webp (960×540). build-themes.mjs
// doesn't make it yet: add one by hand for a new theme that has a mask.

const thumbs = (id: string): Record<Slot, string> => ({
  dawn: `/themes/${id}/dawn.webp`,
  day: `/themes/${id}/day.webp`,
  dusk: `/themes/${id}/dusk.webp`,
  night: `/themes/${id}/night.webp`,
})

export const themes: Theme[] = [
  {
    id: 'retro',
    name: 'Retro',
    version: '1.0.0',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('retro'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 2560,
    height: 1440,
    file: 'rwall-theme-retro-1.0.0.zip',
    sizeBytes: 7799300,
    sha256: 'd47702fbf59697acb6e46b312ec10271ed4eaa0865cfe76f7d78cc52680d0350',
    blurb: 'The scene RWall comes with: its four default pictures (JPEG) and its mask, so the water and trees move.',
  },
  {
    id: 'turquoise-lake-sanctuary',
    name: 'Turquoise lake sanctuary',
    version: '1.0.0',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('turquoise-lake-sanctuary'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-turquoise-lake-sanctuary-1.0.0.zip',
    sizeBytes: 16423672,
    sha256: 'bb12df46be8ce994c261b997ce279ddee7de2cf85438bae427dfae59fb092b51',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the water and trees move.',
  },
  {
    id: 'enchanted-forest',
    name: 'Enchanted forest',
    version: '1.1.0',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('enchanted-forest'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-enchanted-forest-1.1.0.zip',
    sizeBytes: 15823235,
    sha256: 'cf6ff9a2c093a299bfa45021f5e61fe7e5c9c2384f97112218d6f6dc87dcd8e6',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the trees, bushes, stream and waterfall move.',
    pending: 'Owner still has to choose the plain pictures or the AI-enhanced (Picsart) versions.',
  },
  {
    id: 'cozy-medieval-countryside-village',
    name: 'Cozy medieval countryside village',
    version: '1.0.0',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('cozy-medieval-countryside-village'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1280,
    height: 720,
    file: 'rwall-theme-cozy-medieval-countryside-village-1.0.0.zip',
    sizeBytes: 2301405,
    sha256: '8ca5cfa2f857dceab88a3a85ff0d3e13f849c1b4d7e0a7dcebed8deb6f51aa27',
    blurb: 'Four JPEG pictures, one per time of day, with a mask so the trees, bushes, mill pond and water wheel move.',
  },
  {
    id: 'japanese-countryside-homestead',
    name: 'Japanese countryside homestead',
    version: '1.0.1',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('japanese-countryside-homestead'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-japanese-countryside-homestead-1.0.1.zip',
    sizeBytes: 17598006,
    sha256: '78dac6412708cb18b192c02ca376e1e50e11e60d02c16a95799120d24e5e8a35',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the trees, bushes, koi pond, rice paddies and little waterfall move.',
  },
  {
    id: 'canal-market-district',
    name: 'Canal market district',
    version: '1.0.3',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('canal-market-district'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-canal-market-district-1.0.3.zip',
    sizeBytes: 16954880,
    sha256: '8fe1723880955ec8041faea8c05a601b32adbdfb635b4f67432a859126527c8a',
    blurb: 'A neon city canal with market stalls, billboards and moored boats. Four PNG pictures, one per time of day, with a mask so the canal water and the bushes move.',
  },
  {
    id: 'bubble-lagoon-city',
    name: 'Bubble lagoon city',
    version: '1.0.1',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('bubble-lagoon-city'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 2000,
    height: 1116,
    file: 'rwall-theme-bubble-lagoon-city-1.0.1.zip',
    sizeBytes: 20746418,
    sha256: '427fe617b8b80e5070702d2b3fc0dfbf555fdb9f38d845df5acc2b512761b262',
    blurb: 'A future city on a bright lagoon, with floating bubbles, islands and waterfalls. Four PNG pictures, one per time of day, with a mask so the lagoon, the waterfalls and the palms move.',
  },
]
