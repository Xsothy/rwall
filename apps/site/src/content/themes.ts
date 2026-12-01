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
    version: '1.0.1',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('turquoise-lake-sanctuary'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-turquoise-lake-sanctuary-1.0.1.zip',
    sizeBytes: 16474191,
    sha256: '099bd2e2b0ed3a3bf00a0d60c638f4e34e6555e1891a63e7e5b3a593fa4faeed',
    sha256: '099bd2e2b0ed3a3bf00a0d60c638f4e34e6555e1891a63e7e5b3a593fa4faeed',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the water and trees move.',
  },
  {
    id: 'enchanted-forest',
    name: 'Enchanted forest',
    version: '1.1.1',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('enchanted-forest'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-enchanted-forest-1.1.1.zip',
    sizeBytes: 15469160,
    sha256: '44383e09f8f164c8fec1643ed4ba9cedcec98c33505be71101a1e0822226207d',
    sha256: '44383e09f8f164c8fec1643ed4ba9cedcec98c33505be71101a1e0822226207d',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the trees, bushes, stream and waterfall move.',
    pending: 'Owner still has to choose the plain pictures or the AI-enhanced (Picsart) versions.',
  },
  {
    id: 'cozy-medieval-countryside-village',
    name: 'Cozy medieval countryside village',
    version: '1.0.1',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('cozy-medieval-countryside-village'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1280,
    height: 720,
    file: 'rwall-theme-cozy-medieval-countryside-village-1.0.1.zip',
    sizeBytes: 3899558,
    sha256: '4acf97c6bde8d9c5247494496a6456e871da62969f143c3eb3ce4f13b4416bc6',
    sha256: '4acf97c6bde8d9c5247494496a6456e871da62969f143c3eb3ce4f13b4416bc6',
    blurb: 'Four JPEG pictures, one per time of day, with a mask so the trees, bushes, mill pond and water wheel move.',
  },
  {
    id: 'japanese-countryside-homestead',
    name: 'Japanese countryside homestead',
    version: '1.0.2',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('japanese-countryside-homestead'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-japanese-countryside-homestead-1.0.2.zip',
    sizeBytes: 17694163,
    sha256: '01f063bf338383cbe901484957a457ac974acce6602e9a824d9791222b29d2f7',
    sha256: '01f063bf338383cbe901484957a457ac974acce6602e9a824d9791222b29d2f7',
    blurb: 'Four PNG pictures, one per time of day, with a mask so the trees, bushes, koi pond, rice paddies and little waterfall move.',
  },
  {
    id: 'canal-market-district',
    name: 'Canal market district',
    version: '1.0.4',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('canal-market-district'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 1672,
    height: 941,
    file: 'rwall-theme-canal-market-district-1.0.4.zip',
    sizeBytes: 16959035,
    sha256: 'eb63fc456ddbc19295e125aa6865bd47019ad5cdcb307fbb39ad03f08975216e',
    sha256: 'eb63fc456ddbc19295e125aa6865bd47019ad5cdcb307fbb39ad03f08975216e',
    blurb: 'A neon city canal with market stalls, billboards and moored boats. Four PNG pictures, one per time of day, with a mask so the canal water and the bushes move.',
  },
  {
    id: 'bubble-lagoon-city',
    name: 'Bubble lagoon city',
    version: '1.0.2',
    author: 'RWall', // TODO(owner): author name
    hasMask: true,
    thumbs: thumbs('bubble-lagoon-city'),
    thumbWidth: 960,
    thumbHeight: 540,
    width: 2000,
    height: 1116,
    file: 'rwall-theme-bubble-lagoon-city-1.0.2.zip',
    sizeBytes: 20754982,
    sha256: '298d7463a3bc796304a732798cef5f5a5cf36cb0eeca40daf82b8dcccab64686',
    sha256: '298d7463a3bc796304a732798cef5f5a5cf36cb0eeca40daf82b8dcccab64686',
    blurb: 'A future city on a bright lagoon, with floating bubbles, islands and waterfalls. Four PNG pictures, one per time of day, with a mask so the lagoon, the waterfalls and the palms move.',
  },
]
