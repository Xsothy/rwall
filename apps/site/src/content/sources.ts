import type { Credit, Source } from './types'

// Where RWall's ideas came from. Only sources the owner named; each URL was opened on
// 2026-11-18 except the two x.com posts, which can't be read without signing in (their
// URLs are kept exactly as the owner gave them, and nothing is said about their content).
// What each source led to follows the RWall README and the 0.7.0 changelog.

export const sources: Source[] = [
  {
    id: 'origin',
    title: 'The day-night cycle game video that started RWall',
    by: 'daniildesigns',
    url: 'https://x.com/daniildesigns/status/2117571497665663044',
    status: 'used',
    ledTo: 'RWall itself: a wallpaper you can switch between the times of day.',
  },
  {
    id: 'omniget',
    title: 'OmniGet',
    by: 'tonhowtf',
    url: 'https://github.com/tonhowtf/omniget',
    status: 'used',
    ledTo: 'The structure of the RWall settings app: OmniGet is an open-source desktop app built with Tauri, Rust and Svelte, used as the example project for the Tauri + Rust + Svelte settings app (0.4.0).',
    featureSlugs: ['settings-app'],
  },
  {
    id: 'spritecook-trees',
    title: 'How to make pixel art trees move in the wind',
    by: 'SpriteCook',
    url: 'https://www.spritecook.ai/blog/pixel-art-trees-wind-animation',
    status: 'used',
    ledTo:
      'Trees that sway in the wind (0.7.0): each crown is cut into leaf clumps that move as cut-outs, with gusts sweeping across the scene',
    featureSlugs: ['living-nature'],
    note: 'RWall poses the clumps every frame in half-art-pixel steps instead of the article\'s 10 times a second by whole art pixels, which looked choppy at wallpaper size.',
  },
  {
    id: 'daniil-rain-rings',
    title: 'Rain rings on the ponds',
    by: 'daniildesigns',
    url: 'https://x.com/daniildesigns/status/2122798311279108476',
    status: 'used',
    ledTo: 'Raindrops that make little rings on the ponds when it rains',
    featureSlugs: ['rain-rings'],
  },
  {
    id: 'slynyrd-water',
    title: 'Pixelblog - 10 - Water in Motion',
    by: 'Raymond Schlitter (Slynyrd)',
    url: 'https://slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion',
    status: 'used',
    ledTo:
      'Waterfalls (0.7.0) that fall as light bands with a darker shade behind them, with glints along the lip and foam at the base',
    featureSlugs: ['living-nature'],
  },
  {
    id: 'one-picture-four-times',
    title: 'Pixel art day and night cycle with a color lookup table',
    by: 'SpriteCook',
    url: 'https://www.spritecook.ai/blog/pixel-art-day-night-cycle-color-lookup-table',
    status: 'idea',
    ledTo: 'One Day picture tinted for all four times of day — not built yet',
    note: 'The owner shared this as https://t.co/AcwtoMzajK, which redirects here.',
  },
]

export const credits: Credit[] = [
  {
    id: 'salamander-piano',
    what: 'Salamander Grand Piano (a Yamaha C5)',
    by: 'Alexander Holm',
    license: 'CC BY 3.0',
    url: 'https://freepats.zenvoid.org/Piano/acoustic-grand-piano.html#SalamanderGrandPiano',
    usedFor: 'The piano widget\'s sound: real recordings, one every 3 semitones from A0 to C8',
  },
  {
    id: 'open-meteo',
    what: 'Open-Meteo weather API',
    by: 'Open-Meteo.com',
    license: 'CC BY 4.0 (weather data)',
    url: 'https://open-meteo.com/',
    usedFor:
      'City lookup, the 6-hour forecast, sunrise/sunset, feels-like and humidity, and the current weather when no airport report is close or recent enough',
  },
  {
    id: 'aviationweather-metar',
    what: 'METAR airport weather reports',
    by: 'Aviation Weather Center (NOAA / National Weather Service)',
    url: 'https://aviationweather.gov/',
    usedFor: 'What the weather is like now: real observations from the nearest airport, updated every 30–60 minutes',
  },
]

/** Licence deeds for the credits above, keyed by credit id (Credit has a single `url`). */
export const creditLicenseUrls: Record<string, string> = {
  'salamander-piano': 'https://creativecommons.org/licenses/by/3.0/',
  'open-meteo': 'https://creativecommons.org/licenses/by/4.0/',
}
