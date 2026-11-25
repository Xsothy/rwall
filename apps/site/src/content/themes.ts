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
    blurb: 'Four PNG pictures, one per time of day, with a mask so the trees, bushes, koi pond, rice paddies and little waterfall move.',
  },
]
