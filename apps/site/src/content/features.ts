import type { Feature, Media } from './types'

// One walkthrough per feature: how it works and how it was built.
// Facts come from the RWall README, widgets/README.md, the owner's changelogs and the engine
// source (grade.rs, motion.rs, sway.rs, shader.wgsl, weather.rs, widget.rs, piano.rs, synth.rs,
// widgetpack.rs, plugins.rs, nettime.rs, desktop.rs, settings-app). Media is listed in the
// capture manifest; clips are RWall's own `--record` renders with the slow zoom and drift off.
// Desktop widgets can't be recorded offline, so they are 'todo' slots for the owner.

const M = '/media/features/'

const PREVIEW_NOTE = 'Settings app, browser preview with example data.'

/** The fold label for a wallpaper.toml snippet: every how-to leads with rwall Settings. */
export const ADV_TOML = 'Advanced: edit wallpaper.toml directly'

function shot(name: string, alt: string, caption: string): Media {
  return { kind: 'image', src: `${M}${name}.webp`, alt, caption, width: 1280, height: 800 }
}

export const features: Feature[] = [
  // ---------------------------------------------------------------------------------------
  {
    slug: 'day-cycle',
    title: 'A picture for each part of the day',
    summary:
      'Four pictures of the same scene (night, dawn, day, dusk) blend along the real sunrise and sunset, with a colour grade for blue hour, golden hour and sunset on top.',
    interactive: 'day-cycle',
    cover: {
      kind: 'image',
      src: `${M}retro-dusk.webp`,
      alt: 'The Retro scene, a forest clearing with a cottage and two ponds, in its dusk picture.',
      caption: 'The Retro scene’s dusk picture, as RWall draws it without the time-of-day grade.',
      width: 1280,
      height: 720,
    },
    steps: [
      {
        title: 'Four pictures of one scene',
        body: [
          "A scene is up to four pictures: night, dawn, day and dusk. They should show the same scene with the same framing, because RWall crops and scales them all to the first one's size and lays them on top of each other.",
          'Missing ones fall back to a neighbour (dawn/dusk → day → night → `image`), so a scene still works with only one or two pictures.',
          'To set them, open **rwall Settings** → **Pictures** and click **Choose picture…** in the Day, Dawn, Dusk and Night cards. **Time shown** under Timing holds one part of the day instead of **Auto**; in Advanced, **Dawn hold** and **Dusk hold** set how long the dawn and dusk pictures stay fully visible, and **Fast-forward** runs a whole day in 4 min or 1 min.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[images]
night = '...\\cottage-night.png'
dawn  = '...\\cottage-dawn.png'
day   = '...\\cottage-day.png'
dusk  = '...\\cottage-dusk.png'
mode = "auto"          # auto = live time; or dawn | day | dusk | night | "17:30"
dawn_minutes = 60      # dawn picture fully visible this long, centred on sunrise
dusk_minutes = 60      # dusk picture fully visible this long, centred on sunset
timelapse = 0          # 360 / 1440 = fast-forward demo, 0 = off`,
        },
        media: [
          {
            kind: 'image',
            src: `${M}retro-dawn.webp`,
            alt: 'The Retro scene at dawn.',
            caption: 'Dawn',
            width: 1280,
            height: 720,
          },
          {
            kind: 'image',
            src: `${M}retro-day.webp`,
            alt: 'The Retro scene in daylight.',
            caption: 'Day',
            width: 1280,
            height: 720,
          },
          {
            kind: 'image',
            src: `${M}retro-dusk.webp`,
            alt: 'The Retro scene at dusk.',
            caption: 'Dusk',
            width: 1280,
            height: 720,
          },
          {
            kind: 'image',
            src: `${M}retro-night.webp`,
            alt: 'The Retro scene at night, with lit cottage windows and lanterns.',
            caption: 'Night. The lit windows are painted into the night picture itself.',
            width: 1280,
            height: 720,
          },
        ],
      },
      {
        title: 'Anchored to the real sun',
        body: [
          'Times are counted in minutes after local midnight, and everything is anchored to the real sunrise and sunset, so the day shifts with the seasons. Sunrise and sunset come from the same weather request as the forecast; without weather, 06:00 and 18:00 are used.',
          '`grade.rs` turns the time into four picture weights: night → dawn → day → dusk → night, with fades of about an hour. The dawn and dusk pictures are held at full strength for `dawn_minutes` / `dusk_minutes`, centred on sunrise and sunset.',
        ],
      },
      {
        title: 'Only the pictures that show are drawn',
        body: [
          'Each frame, one uniform buffer with the four weights goes to the shader. The shader only samples pictures that have weight: one for most of the day, two during a transition. The bloom for each picture is blurred once, when it loads, not every frame.',
        ],
      },
      {
        title: 'A colour grade on top',
        body: [
          'Over the pictures, a colour grade follows the time of day through named moments: `night`, `blue_dawn`, `sunrise`, `morning`, `midday`, `golden`, `sunset`, `blue_dusk`. Each has a tint, strength, exposure, contrast and saturation, and any of them can be overridden.',
          'When a picture loads, RWall measures how warm it already is (red against blue). An already-warm sunrise or sunset picture, as AI generators usually make, gets no tint, so it never turns over-orange. A cool or neutral one gets a gentle 25 % of the tint.',
          'To change it: **Settings → Light & colour** → **Time-of-day colour** (0 turns it off) and **Weather on the light**. In Advanced, **Light at** has a tab for each moment with **Tint**, **Tint strength**, **Exposure**, **Contrast** and **Saturation**.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[light]
amount = 1.0            # time-of-day colour, 0 = off
weather_amount = 1.0    # weather's effect on the light, 0 = off

[light.golden]          # override any moment:
tint = "#ff9a3c"        # night blue_dawn sunrise morning midday golden sunset blue_dusk
strength = 0.65
exposure = 1.0
contrast = 1.08
saturation = 1.25`,
        },
      },
      {
        title: 'Preview any time of day',
        body: [
          "In **Settings → Pictures**, **Time shown** holds dawn, day, dusk or night (**Auto** follows the real time). On the desktop, click or drag the weather widget's 24 h timeline to preview a time, and press **Auto** to go back to the real time. **Fast** runs the day ×360 (a day in 4 min) or ×1440 (a day in 1 min); Ctrl+Alt+T does the same from anywhere. Ctrl+Alt+D steps dawn → day → dusk → night → live.",
          'Night can carry its own effects too: below is the night picture with the `fireflies` preset.',
        ],
        media: [
          {
            kind: 'video',
            src: `${M}night-fireflies.mp4`,
            poster: `${M}night-fireflies.webp`,
            alt: 'The Retro scene at night with small glowing fireflies drifting over the clearing while the trees sway.',
            caption: 'Night picture with the fireflies preset (RWall recorder, no colour grade).',
            width: 1280,
            height: 720,
          },
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'living-nature',
    title: 'Living nature: ponds, waterfalls and trees',
    summary:
      'Paint a mask over your picture and its ponds ripple and sparkle, waterfalls flow and trees sway leaf clump by leaf clump in the real wind.',
    since: '0.7.0',
    cover: {
      kind: 'video',
      src: `${M}hero.mp4`,
      poster: `${M}hero.webp`,
      alt: 'The Retro scene in daylight: tree crowns and bushes sway in small clumps, the ponds ripple and glint, the waterfall flows.',
      caption: 'The Retro scene in gentle wind, rendered by RWall.',
      width: 1280,
      height: 720,
    },
    sourceIds: ['spritecook-trees', 'slynyrd-water'],
    steps: [
      {
        title: 'A mask says what moves',
        body: [
          'RWall does not guess what is water or a tree: guessing from colours moved lawns and houses. Instead each scene gets a mask, a picture with the same shape as the scene, painted in flat colours. Without a mask nothing moves.',
          'Only pure red, cyan, green and blue count. White, yellow and grey stay still, so an outline or a stray highlight does nothing. The mask can be painted over the Day picture in any paint program, or made with an AI image generator: **Settings → Pictures** → "Pond water & trees in the wind" has a ready mask prompt with **Copy prompt**; attach the Day picture to the generator and paste it.',
          'The colours: red = water, cyan = waterfalls, green = tree crowns, blue = bushes, black = still.',
        ],
        media: [
          {
            kind: 'image',
            src: `${M}mask.webp`,
            alt: 'The Retro scene’s mask: flat red, cyan, green and blue shapes on black.',
            caption: 'The Retro scene’s mask (retro-mask.png).',
            width: 1280,
            height: 720,
          },
          {
            kind: 'image',
            src: `${M}mask-overlay.webp`,
            alt: 'The mask at half opacity over the Retro day picture: red over the ponds, cyan over the waterfall, green over the tree crowns, blue over the bushes.',
            caption: 'The same mask at 50 % over the day picture.',
            width: 1280,
            height: 720,
          },
        ],
      },
      {
        title: 'One mask per scene',
        body: [
          'In **Settings → Pictures**, under "Pond water & trees in the wind", click **Choose mask…** and pick the mask. It belongs to the scene being shown; **Remove** takes it off again, and then nothing moves.',
          'How strongly they move is in **Settings → Effects** → Distortion (Advanced): **Pond water** and **Trees in the wind** (both 0.5 by default), and **Art pixel rows**, how many art pixels tall the picture is, so movement snaps to its pixel grid.',
          'The Retro scene comes with its mask, so it moves right away. Another scene with its own mask, Turquoise Lake Sanctuary, is below.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[images]          # or a [scenes."<name>"] table
mask = 'cottage-mask.png'

[effects]
water = 0.5
trees = 0.5
pixel_rows = 270`,
        },
        media: [
          {
            kind: 'video',
            src: `${M}turquoise-lake.mp4`,
            poster: `${M}turquoise-lake.webp`,
            alt: 'The Turquoise Lake Sanctuary scene: a temple on rock islands, a wooden bridge and lily pads; the lake ripples, the waterfall at the top left flows and the trees sway.',
            caption: 'Turquoise Lake Sanctuary with its own mask.',
            width: 1280,
            height: 720,
          },
        ],
      },
      {
        title: 'Trees: cut into leaf clumps',
        body: [
          "The leaves move the way SpriteCook's pixel-art article describes. When the scene loads, `sway.rs` cuts the mask's leaves into crowns (one per tree or bush), and every crown into leaf clumps along the picture's own shading: bright spots are clump centres and the darker lines between them are the borders (a watershed on the blurred brightness).",
          'Green patches too small to be a bush (grass tufts, crops, flowers) stay still on their own. `rwall.exe --clumps cut.png` saves a picture with every clump in its own colour, to check how a mask was cut.',
        ],
        media: [
          {
            kind: 'image',
            src: `${M}clumps.webp`,
            alt: 'Debug image: every leaf clump of the Retro scene in its own random bright colour on black.',
            caption:
              'How the Retro mask was cut: one colour per clump (pale = bush, grey = stays still). The recorder reported 36 trees, 122 bushes and 516 leaf clumps.',
            width: 960,
            height: 540,
          },
        ],
      },
      {
        title: 'Trees: gusts, springs and half-pixel steps',
        body: [
          'Every frame, gusts sweep across the scene, each tree leans on a spring when a gust reaches it, and every clump takes a pose of the hand-animation loop plus its share of the lean. Clumps in the middle of a crown move about a third as far as those at the edge, and in still air nothing moves.',
          'The article poses clumps 10 times a second by whole art pixels, which looked choppy at wallpaper size, so RWall poses them every frame in half-art-pixel steps. Where a clump moves off, the gap shows what lay just behind it (the leaves next to it, or the background at the outline), so the canopy never opens a dark crack.',
          'Big trees (about 40 art px across and more) sway the full amount. Smaller trees and bushes are stiffer for their size: a tree half as wide moves about a third as far, so a bush nods gently instead of being thrown about.',
          'The trees follow the real wind from the live weather (or **Wind** in **Settings → Effects** → Particles (Advanced) when weather is off; `wind` in `[effects]`). Strong wind brings bigger gusts and, in a gale, keeps the leaves going between gusts.',
        ],
        media: [
          {
            kind: 'video',
            src: `${M}trees-calm-vs-gale.mp4`,
            poster: `${M}trees-calm-vs-gale.webp`,
            alt: 'The same trees side by side: still on the left with no wind, swaying on the right in strong wind.',
            caption: 'Left: no wind, nothing moves. Right: a gale (`--wind 2`).',
            width: 1280,
            height: 360,
          },
          {
            kind: 'video',
            src: `${M}trees-gale.mp4`,
            poster: `${M}trees-gale.webp`,
            alt: 'Close-up of trees and bushes in strong wind: the leaf clumps shift and the crowns sway.',
            caption: 'Close-up in a gale, at the render’s own pixels.',
            width: 960,
            height: 540,
          },
        ],
      },
      {
        title: 'Ponds: wobble, glints and lapping',
        body: [
          "For water, `motion.rs` makes a small soft copy of the mask for the shader: which spots are still water, which are waterfall, and how far each spot is from the shore. The shader then works in whole art pixels.",
          'Rows of water wobble sideways (not at all by the shore, 1 px, then 2 px in open water). Short sunlight glints flash and split across each pond, an occasional drop ripple rings out, and light dashes lap a couple of pixels off the shore.',
        ],
      },
      {
        title: 'Waterfalls: after "Water in Motion"',
        body: [
          'Waterfalls follow Slynyrd\'s pixelblog "Water in Motion": the lip, the flow and the splash. Light bands with a darker shade behind them fall down the water in strands 3 art px wide, each at its own speed, sagging and darkening on the way down and breaking apart near the base.',
          'Glints slide along the lip and foam boils at the base in step with the bands. A fall that runs off the bottom of the picture shows no splash.',
        ],
        media: [
          {
            kind: 'video',
            src: `${M}waterfall.mp4`,
            poster: `${M}waterfall.webp`,
            alt: 'Close-up of the Retro scene’s waterfall under the wooden bridge, its water streaming down the cliff.',
            caption: 'The Retro waterfall, at the render’s own pixels.',
            width: 640,
            height: 360,
          },
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'rain-rings',
    title: 'Rain rings on the ponds',
    summary:
      'When it rains, raindrops ring out on the ponds in little pixel-art rings, more of them the harder it rains.',
    since: '0.7.0',
    cover: {
      kind: 'video',
      src: `${M}rain-rings-closeup.mp4`,
      poster: `${M}rain-rings-closeup.webp`,
      alt: 'Close-up of the lower pond by the wooden bridge in the rain: small pixel-art rings pop up and spread across the water.',
      caption: 'Raindrop rings on the Retro scene’s lower pond, at the render’s own pixels.',
      width: 800,
      height: 450,
    },
    sourceIds: ['daniil-rain-rings'],
    steps: [
      {
        title: 'Rain moved from the glass to the ponds',
        body: [
          'Rain used to show as a wavy "rain on glass" distortion over the whole picture; 0.5.0 added a slider to tone it down or turn it off. In 0.7.0 the distortion went away and rain shows as raindrop rings on the ponds instead.',
          'The rings only appear where the mask marks water, so a scene needs a mask (see Living nature).',
        ],
      },
      {
        title: 'Hand-drawn frames, not a simulation',
        body: [
          'Each ring is a short hand-drawn animation in art pixels, 0.1 s per frame: a splash pixel, two pixels either side, then flat rings 5 × 3, 7 × 3, 9 × 5 and 11 × 5. They are pale and see-through, and the last two break into dots as they fade. A ring lasts about half a second.',
        ],
      },
      {
        title: 'Where and how often',
        body: [
          'The pond is split into 16 × 8 px patches. Each patch gets a drop now and then, somewhere new each time, and a ring can spill into the patches next to it. How often follows how hard it rains: from a few in a drizzle to about one per 300 art px² of pond in steady rain, more in a storm.',
          "The rings are drawn on the surface, not shifted by the rows' wobble, since that would tear them apart. The sunny sparkle on the water mostly goes out in rain.",
        ],
        media: [
          {
            kind: 'video',
            src: `${M}rain.mp4`,
            poster: `${M}rain.webp`,
            alt: 'The whole Retro scene in the rain: faint slanted streaks over the scene and small pale rings all over both ponds while the trees sway.',
            caption: 'The rain preset over the whole scene (the streaks are faint at this size).',
            width: 1280,
            height: 720,
          },
        ],
      },
      {
        title: 'When it rains',
        body: [
          'To see them without waiting for rain, set **Settings → Wallpaper** → **Weather shown** to Rain or Storm (**Live (the real weather)** goes back), or click the ☂ Rain chip on the weather widget.',
          'Rings appear whenever rain particles fall: the `rain` or `storm` preset, live rain from the weather, or a rain look you try. Rain also brings wind: picking rain on the widget blows at 35 km/h and a storm at 50 km/h, so the trees move with it.',
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'live-weather',
    title: 'Live weather',
    summary:
      'RWall reads the nearest airport’s weather report and the Open-Meteo forecast, and the scene follows: clouds, rain, storm, fog or snow, with the real wind in the trees.',
    cover: {
      kind: 'video',
      src: `${M}rain.mp4`,
      poster: `${M}rain.webp`,
      alt: 'The Retro scene in the rain, with rings on the ponds and the trees swaying.',
      caption: 'The rain look, rendered by RWall.',
      width: 1280,
      height: 720,
    },
    steps: [
      {
        title: 'Real observations first',
        body: [
          'Set it up in **Settings → Weather**: **Live weather** on, and your **City**. **Check every** sets how often it asks. In Advanced, **Airport (ICAO code)** picks an airport (empty = the nearest, `off` = the forecast only), **Airport within** and **Report max age** say when to fall back to the forecast, and **Rain at least** sets how much rain counts as rain.',
          'What it is like now comes from the nearest airport\'s weather report (METAR, via aviationweather.gov): real observations, updated every 30–60 minutes. Open-Meteo\'s "current" values are a forecast model\'s guess, and in the tropics they can be badly wrong, so the airport report wins.',
          'Open-Meteo still supplies the 6-hour forecast, sunrise and sunset, feels-like and humidity, and the current weather when no airport is within `station_max_km` or the latest report is older than `observation_max_minutes`. Both are free, with no account or API key.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[weather]
enabled = true
city = "Phnom Penh"          # or latitude = / longitude =
check_minutes = 30
min_rain_mm_per_hour = 1.0   # lighter drizzle counts as cloudy (models over-report drizzle)
station = ""                 # "" = nearest airport, an ICAO code like "VDTI", or "off"
station_max_km = 40          # farther than this: use the forecast
observation_max_minutes = 90 # older reports: use the forecast
simulate = "live"            # live | clear | cloudy | rain | storm | fog | snow
                             # (Settings → Wallpaper → Weather shown)`,
        },
      },
      {
        title: 'Off the render thread',
        body: [
          '`weather.rs` polls on a background thread and sends results over a channel, so the wallpaper never waits on the network. It is one HTTPS request of about 1 KB per weather check, every 30 minutes.',
        ],
        media: [
          shot(
            'settings-weather',
            'The Weather page of the settings app: a current-weather card, the live weather switch, the city and the update interval.',
            PREVIEW_NOTE,
          ),
        ],
      },
      {
        title: 'From a report to a look',
        body: [
          'Each report maps to one of seven looks: clear day, clear night, cloudy, rain, storm, fog or snow. `TS` (thunderstorm) is storm; `RA` / `SHRA` / `DZ` are rain; `SN` is snow; fog needs `FG` and visibility under 1 km (mist is not fog); showers or a storm only nearby, and scattered or more clouds, count as cloudy.',
          'Each look is a preset. **Settings → Weather looks** edits its particles and effects: pick a weather tab and click **Show … on the desktop** to preview it there. Which preset each weather uses is **Look for each weather** in **Settings → Weather** (Advanced). Settings are layered: preset → `[effects]` → weather preset → real wind and rain strength.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[weather]   # the look for each condition (built-in defaults)
clear_day = "sunny"
clear_night = "night"
cloudy = "cloudy"
fog = "fog"
rain = "rain"
snow = "snowfall"
storm = "storm"`,
        },
        media: [
          shot(
            'settings-looks',
            'The Weather looks page: one look per weather, each with particles, amount, saturation and brightness.',
            PREVIEW_NOTE,
          ),
        ],
      },
      {
        title: 'Real wind and rain strength',
        body: [
          "The real wind speed sets the particles' wind (25 km/h = 1.0) and drives the trees. Rain drops and their speed scale with the rain rate, from about 1 mm/h (light) to 8+ mm/h (the full preset). A live thunderstorm blows at least 40 km/h, since a forecast gives the mean wind, not its gusts.",
        ],
      },
      {
        title: 'Bad weather darkens like Shadows/Highlights',
        body: [
          "Bad weather doesn't darken the picture evenly. Like Photoshop's Shadows/Highlights, it pulls down the bright, sunlit areas and leaves the shade alone, so it reads as overcast and stays clear instead of muddy. At night it does much less, and a lit window in a dark night scene keeps its glow.",
          'Pictures with little or no sky get moving cloud-shadow patches that drift with the wind; pictures with sky get an even dim instead, because a shadow in the sky looks wrong. RWall finds the open sky when a picture loads; if the line is off, drag it in **Settings → Pictures** → **Where the sky ends** (Advanced), or set the **Sky line** slider there. **Cloud shadows** (Auto, On, Off) is in **Settings → Light & colour**.',
          'The strength is in **Settings → Bad weather**: a tab for each weather with **Shadows** and **Highlights**, and in Advanced **Tonal width**, **Local** and **At night**.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[tone.storm]           # also cloudy, rain, fog, snow (built-in values shown)
shadows = -18          # -100..100  + lifts the dark areas, - deepens them
highlights = -95       # -100..100  - pulls the bright areas down, + boosts them
tone = 90              #    0..100  how far into the midtones they reach
local = 60             #    0..100  0 = judge each pixel alone, 100 = by its surroundings
night = 30             #    0..100  strength at night, in %`,
        },
        media: [
          shot(
            'settings-light',
            'The Light & colour page: time-of-day colour strength, weather on the light, and cloud shadows auto, on or off.',
            PREVIEW_NOTE,
          ),
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'weather-widget',
    title: 'The weather widget',
    summary:
      'A panel in a corner of the desktop with the weather now, the next 6 hours and the controls for previewing a time of day or a weather look.',
    cover: {
      kind: 'image',
      src: '/media/features/weather-widget-cover.webp',
      alt: 'The weather widget on the desktop: 29°, mostly clear in Phnom Penh, feels like 32°, humidity 65 %, wind 16 km/h, rain 0 %, the next 6 hours, sunrise 05:58, the time slider at 09:45 with Fast and Auto, the sound button, and the Live / clear / cloudy / rain / storm / fog / snow buttons.',
      caption: 'The weather widget, open on the desktop.',
      width: 960,
      height: 540,
    },
    steps: [
      {
        title: 'What it shows',
        body: [
          'The temperature, condition, feels like, humidity, wind, chance of rain, the next 6 hours, sunrise and sunset, and the time-of-day and weather controls. Next to the city it shows where the current weather came from: the airport and its report time (like `VDTI 16:30`) or `forecast`.',
          'Turn it on in **Settings → Weather widget** → **Show the widget**, and pick its **Corner**. **Start small** starts it as a pill. **Screen** picks which screen it is on. In Advanced: **Size** and **Margin**.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[widget]
enabled = true
corner = "top-right"     # top-right | top-left | bottom-right | bottom-left
margin = 32
scale = 1.0
monitor = 0
collapsed = false`,
        },
      },
      {
        title: 'Drawn only when it changes',
        body: [
          '`widget.rs` draws the panel on the CPU into a small image, only when its contents change; the GPU just pastes it on top as one quad every frame. It uses the Segoe UI fonts that come with Windows, so nothing is bundled, and the fonts (about 80 MB once parsed) are released after 10 s idle.',
          'The panel sits in the chosen corner of the work area, so the taskbar never covers it.',
        ],
      },
      {
        title: 'Controls on the panel',
        body: [
          'Click or drag the 24 h timeline to preview a time of day; **Auto** goes back to the real time; **Fast** runs the day ×360 or ×1440. The chips (Live, ☀ Clear, ☁ Cloudy, ☂ Rain, ⛈ Storm, ≡ Fog, ❄ Snow) try a weather look on the desktop. The **–** button or Ctrl+Alt+W shrinks it to a small pill with the icon and temperature.',
        ],
        media: [
          {
            kind: 'todo',
            alt: 'The weather widget collapsed into a small pill.',
            note: 'Screenshot: the weather widget collapsed into its pill (icon + temperature) in the top-right corner, cropped close.',
          },
        ],
      },
      {
        title: 'Clicks behind the icons',
        body: [
          'The wallpaper sits behind the desktop icons and never receives mouse messages. So RWall polls the mouse button and cursor at the frame rate, and acts only when the cursor is over the widget and `WindowFromPoint` shows the desktop there. Clicks on windows covering it are ignored; the hotkeys work anywhere.',
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'piano',
    title: 'A piano to learn by ear',
    summary:
      'A ♪ Piano tab at the bottom of the screen opens a keyboard that plays real piano recordings, plays sheets by itself, waits for you, or trains your ear.',
    cover: {
      kind: 'todo',
      alt: 'The piano keyboard open at the bottom centre of the desktop.',
      note: 'Screenshot: piano panel open at the bottom centre of a real desktop, a sheet loaded (sheets/03-twinkle.txt) and playing, with one key lit and the panel showing its note name and solfège (e.g. "E4 · Mi").',
    },
    steps: [
      {
        title: 'A keyboard on the desktop',
        body: [
          'Click the **♪ Piano** tab (or press Ctrl+Alt+P) to open a keyboard, C3–C6 by default. Click a key to hear it, or hold the button and slide across the keys. The key lights up and the panel shows the note name and its solfège (`E4 · Mi`); middle C has a blue dot.',
          'In **Settings → Piano**: **Show the piano tab**, **Start open**, **Volume**, and the **Lowest key** and **Highest key** on a keyboard strip. In Advanced, "Placement and files" has **Size**, **Margin**, **Screen**, **Sheet at start** and **Recorded notes**.',
          'Like the weather widget, the panel is drawn on the CPU only when something changes.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[piano]
enabled = true     # show the tab
open = false       # start with the keyboard open
low = "C3"         # lowest / highest key
high = "C6"
volume = 0.8
scale = 1.0
margin = 12
monitor = 0`,
        },
        media: [
          shot(
            'settings-piano',
            'The Piano page of the settings app: show the tab, start open, volume, and the lowest and highest key on a keyboard strip.',
            PREVIEW_NOTE,
          ),
        ],
      },
      {
        title: 'Sheets in plain text',
        body: [
          '**Open sheet…** loads a `.txt` sheet and **▶ Play** plays it while each key lights up. **1×** slows it to 0.75×, 0.5× or 0.25×, and **↻ Loop** starts it again after one beat of silence. **Names** hides the note names, so you can guess the note before you look.',
          'To load a sheet every time the wallpaper starts, pick it as **Sheet at start** in **Settings → Piano** (Advanced). A sheet is a plain text file that you write in any text editor; the `sheets` folder that comes with RWall has examples.',
        ],
        code: {
          lang: 'text',
          summary: 'Sheet file format',
          text: `title Twinkle Twinkle Little Star
tempo 100                     # beats per minute
C4 C4 G4 G4 | A4 A4 G4:2      # :2 = two beats (default 1; 0.5 or 1/2 also work)
C4+E4+G4:2  R  -:0.5          # + = notes together (chord), R or - = rest
F#3 Bb4 e                     # sharps (#), flats (b), octave 4 if left out`,
        },
      },
      {
        title: 'Wait mode and ear training',
        body: [
          'In Wait mode the song waits for you: the next key lights blue and the song moves on once you play it, chords included, and a wrong key flashes red.',
          'Ear training plays a mystery note and you click the key you think it was: right turns green, wrong turns red and plays the right note. There are five levels, from C D E up to two octaves, and the score shows right/total, streak and best.',
        ],
        media: [
          {
            kind: 'todo',
            alt: 'The piano in ear-training mode with its score.',
            note: 'Screenshot: piano panel in ear-training mode (Ear button on) right after an answer, one key green or red, with the score (right/total, streak, best) visible.',
          },
        ],
      },
      {
        title: 'Real recordings',
        body: [
          'The piano plays the Salamander Grand Piano, a Yamaha C5 recorded by Alexander Holm (CC-BY 3.0). There is one recording every 3 semitones from A0 to C8; each note plays the nearest one, re-pitched by at most 1.5 semitones. Letting go of a key damps the string, except in the top octave and a half, which has no dampers on a real piano either.',
          'Without the recordings, `synth.rs` falls back to a built-in piano model: stretched overtones, two detuned strings, a hammer thump and a small reverb.',
        ],
      },
      {
        title: 'Sound only while it is open',
        body: [
          'Audio runs on its own thread through waveOut. It runs only while the keyboard is open (or the weather sounds are on): the recordings take about 36 MB of RAM then, and closing the keyboard frees them and closes the audio device. While it is open, the mouse is checked every 8 ms so notes start right away.',
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'widgets',
    title: 'Widgets on your live wallpaper',
    summary:
      'A widget system for the live wallpaper: small add-ons that sit on top of it, as many as you like, imported from a .zip or a folder in Settings and run sandboxed. The Clock is the first one.',
    since: '0.6.0',
    cover: {
      kind: 'todo',
      alt: 'The clock widget on the desktop with two other time zones under it.',
      note: 'Screenshot: clock widget on a real desktop over the Retro scene, showing the big time, the date and two other time zones underneath (e.g. the defaults Europe/London and America/New_York, or a named one like "Tokyo office").',
    },
    steps: [
      {
        title: 'Widgets sit on your live wallpaper',
        body: [
          'A widget is a small program that draws itself on the desktop, on top of the live wallpaper. Add as many as you like.',
          'Open **rwall Settings** → **Widgets**: every widget has its own card there. **Show it** turns it on or off and **Size** makes it bigger or smaller. To move one, drag it on the desktop (if the widget lets you); **Place** shows where it is, and **Move back** returns it to the top left.',
        ],
        media: [
          shot(
            'settings-widgets',
            'The Widgets page of the settings app: import buttons and the clock options (show, size, place, other time zones, 24-hour time).',
            PREVIEW_NOTE,
          ),
        ],
      },
      {
        title: 'Add one',
        body: [
          'In **Settings → Widgets**, under "Add widgets", click **Import .zip…** or **Import folder…**. The zip may hold the widget files at its root or in one folder. RWall checks it (`widget.toml`, the module) and copies it into its widgets folder; then switch on **Show it** to put it on the desktop.',
          'Importing a widget that is already there updates it. **Remove widget** (click it twice) deletes it and its settings. **Open widgets folder** shows the folder in Explorer.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `# [widgets.<folder name>]
[widgets.clock]
enabled = true  # Show it
scale = 1.0     # Size, 0.5..3
# x, y: written when you drag it
# (leave out: top left)
x = 120
y = 80`,
        },
      },
      {
        title: 'Sandboxed',
        body: [
          'Widgets run sandboxed: no files, no network, no other programs. `plugins.rs` runs them in a WebAssembly interpreter (wasmi). A widget sees only the `rwall` imports: it can draw (rectangles, circles, lines, text), read the time and its own settings, and nothing else.',
          'Each call is limited in work and memory; a widget that loops forever or asks for more than 16 MB is switched off with a line in rwall.log. Its drawing calls are recorded and painted with the same canvas as the built-in widgets, and its own code decides whether it can be dragged.',
        ],
      },
      {
        title: 'A widget is a folder anyone can make',
        body: [
          'Each widget is a folder in RWall\'s `widgets` folder, named after the widget\'s id. It holds a `widget.toml` (name, version, the settings shown in Settings → Widgets) and `widget.wasm`, its code, plus its source if you like. Its settings show up on its card in Settings → Widgets by themselves.',
          'Any language that compiles to a plain `wasm32` WebAssembly module works. To share one, zip its folder. The [Widgets page](/widgets) has the full story: the widget list, importing, and making your own.',
        ],
        code: {
          lang: 'toml',
          summary: 'Advanced: widget.toml',
          text: `# name, description: in Settings
name = "Clock"
description = "Time and date."
version = "1.0.0"
author = "you"
api = 2
entry = "widget.wasm"

# shown on its card in
# Settings -> Widgets
[[settings]]
key = "h24"
label = "24-hour time"
# text | switch | select | zones
type = "switch"
default = true`,
        },
      },
      {
        title: 'The Clock is the first widget',
        body: [
          'The Clock comes with RWall. Its options are on its card in **Settings → Widgets**: **Other time zones** (as many as you like, with your own names: `Asia/Tokyo=Tokyo office`), **Main time zone**, **24-hour time** (or AM/PM) and **Seconds**.',
          'It is right even when the PC clock is wrong. `nettime.rs` asks NTP servers every 30 minutes how far the PC clock is off, falling back to the `Date` header of an HTTPS site when UDP is blocked. Every time a widget reads is corrected by that; Windows\' own clock is not changed.',
          'Offsets of other time zones come from timeapi.io (else worldtimeapi.org), are checked every hour and kept in `nettime-zones.txt` for offline starts. Widgets never touch the network themselves.',
        ],
      },
      {
        title: 'Every screen',
        body: [
          'The wallpaper runs on every screen: `desktop.rs` parents one borderless window per monitor to the desktop layer behind the icons. Drag a widget to any screen and it remembers where you put it.',
          'The weather panel and the piano each sit on one screen: pick it with **Screen** in **Settings → Weather widget**, and with **Screen** in **Settings → Piano** (Advanced, under "Placement and files").',
        ],
        media: [
          {
            kind: 'todo',
            alt: 'Two screens running RWall, with the clock on one and the weather panel on the other.',
            note: 'Photo or screenshot of a two-monitor setup: the wallpaper running on both screens, the clock widget dragged onto the second screen, the weather panel on the first.',
          },
        ],
      },
    ],
  },

  // ---------------------------------------------------------------------------------------
  {
    slug: 'settings-app',
    title: 'The settings app',
    summary:
      'A separate settings window with search, a Simple/Advanced switch, help under every setting and a ↺ to reset any value. Changes reach the running wallpaper within a second.',
    since: '0.4.0',
    cover: shot(
      'settings-wallpaper',
      'The Wallpaper page of the settings app: a status card with a preview of the scene, and quick settings for scene, weather and frame rate.',
      PREVIEW_NOTE,
    ),
    steps: [
      {
        title: 'It edits wallpaper.toml',
        body: [
          'Everything RWall does is set in one file, `wallpaper.toml`. The settings app edits that file with `toml_edit`, keeping its comments, and saves a moment after each change. The running wallpaper checks the file\'s modified time every second and reloads it, with no restart.',
          'It is a separate process (`rwall.exe --settings`, or the **rwall Settings** shortcut), so it adds nothing to the running wallpaper. `rwall.exe --settings pictures` opens it on a given page.',
        ],
      },
      {
        title: 'Built with Tauri and Svelte',
        body: [
          'The window is a Tauri app with a Svelte front end, built with Vite. Its Rust side compiles the engine\'s own modules (config, presets, scenes, prompts, sky detection), so the settings and the wallpaper read the file the same way.',
          'It replaced the first settings window, written in egui, which is still there as a backup: `rwall.exe --settings --egui`.',
        ],
      },
      {
        title: 'Simple or Advanced, with search',
        body: [
          'Search with Ctrl K. The Simple/Advanced switch hides the fine-tuning settings until you want them. Help text sits under every setting, and a ↺ button puts any value back to its default (or the preset\'s value).',
        ],
        media: [
          shot(
            'settings-wallpaper-adv',
            'The Wallpaper page in Advanced mode, with every setting shown.',
            PREVIEW_NOTE,
          ),
          shot(
            'settings-effects',
            'The Effects page: base preset, particles kind and amount, colour saturation and brightness.',
            PREVIEW_NOTE,
          ),
        ],
      },
      {
        title: 'Pictures and scenes',
        body: [
          'The Pictures page keeps several scenes (sets of 4 pictures): **+ New scene** adds one, a click on a scene card shows it on the desktop, and **Rename**, **Duplicate** and **Delete…** act on the one being shown.',
          'Under each picture there is a ready AI prompt with **Copy prompt**: make Day first, then give it to the generator as the reference for the other three, so the four line up and blend smoothly. In Advanced, **Where the sky ends** lets you drag the sky line on the Day picture to set where cloud shadows stop.',
        ],
        code: {
          lang: 'toml',
          summary: ADV_TOML,
          text: `[images]
scene = "Enchanted forest"      # the scene being shown

[scenes.Cottage]
day = 'C:\\path\\to\\cottage-day.png'
night = 'C:\\path\\to\\cottage-night.png'`,
        },
        media: [
          shot(
            'settings-pictures',
            'The Pictures page: scene cards with example scenes and the steps for making the four pictures with an AI image generator.',
            `${PREVIEW_NOTE} The scenes and thumbnails are placeholders.`,
          ),
        ],
      },
      {
        title: 'Performance switches',
        body: [
          '**Settings → Performance** holds the **Frame rate**, which is what drives GPU use, and the optional savings, all off by default: **Pause when windows cover the desktop**, **Smart frame rate** (20 fps for slow looks, full rate for rain, snow and lightning), and **Fast picture sampling** (Advanced). Rendering also stops while a fullscreen app is in front (**Pause behind fullscreen apps**, on by default).',
        ],
        media: [
          shot(
            'settings-perf',
            'The Performance page: frame rate with an estimated GPU-work bar, pause behind fullscreen apps, pause when windows cover the desktop, smart frame rate.',
            PREVIEW_NOTE,
          ),
        ],
      },
    ],
  },
]
