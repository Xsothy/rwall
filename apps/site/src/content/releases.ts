import type { Release } from './types'

// Every RWall release, newest first. The changelog text is the owner's own words from their
// release posts, kept as written. The only edits: the app name is spelled "RWall" in prose
// (file names and commands such as `rwall.exe --settings --egui` stay as they are), list
// markers are removed, and lines that wrapped in the post are joined back into one item.
// Installer file names are the keys into downloads.ts.
// `kickstart` is the "Try what's new" part of each version's quick start on
// /releases/<version>: a few steps written only from that version's own changelog above.
// Each step leads with where it is in rwall Settings ("Settings → Widgets", **Import .zip…**):
// page and control names as the settings app shows them (engine/settings-app/src: schema.js,
// Pictures.svelte, Group.svelte), and the README's "Settings window" table for 0.1.1–0.2.0.

export const releases: Release[] = [
  {
    version: '0.10.3',
    date: '2026-12-12',
    title: '🖥️ RWall 0.10.3 — Draw on the processor when the graphics chip can’t',
    file: 'rwall-setup-0.10.3.exe',
    sizeBytes: 19825710,
    sha256: '1b8f4c2f406e54e0527bf702762d0c6260c4312e5ec376f041decf53580b9f19',
    patch: { file: 'rwall-update-0.10.3.exe', sizeBytes: 12024766, sha256: 'fb13e062c8cd85493e3aa5b8bc2c5e78981c0c095b8e6f1524e40f7da7c086b8', from: '0.9.4' },
    kickstart: [
      'Wallpaper black, or the graphics chip too weak? Open **Settings → Performance** and set **Draw with** to **Processor**.',
      'On the processor, RWall keeps the frame rate at 15 fps. Change it with **Frame rate on the processor** in **Settings → Performance**.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          'RWall can draw on the processor instead of the graphics chip: **Draw with → Processor** in **Settings → Performance**. For weak graphics chips, broken drivers, or a wallpaper that stays black.',
          'If the graphics chip won’t start, RWall now draws on the processor by itself instead of showing nothing.',
          'While drawing on the processor, the frame rate stays at 15 fps or lower, so the computer stays responsive.',
        ],
      },
    ],
  },
  {
    version: '0.10.2',
    date: '2026-12-10',
    title: '⚡ RWall 0.10.2 — Much lighter on your graphics chip',
    file: 'rwall-setup-0.10.2.exe',
    sizeBytes: 19821053,
    sha256: '94ed95fea56a003267e4154522a1fce1851f4f586c754ccdb16a98dde695fe20',
    patch: { file: 'rwall-update-0.10.2.exe', sizeBytes: 12019629, sha256: 'ca84a4efc9352291ba3afaefe4f70c2a9361cc3e06b332d2c51b2bbfa9110833', from: '0.9.4' },
    kickstart: [
      'Open **Settings → Performance** and switch on **Pause when windows cover the desktop**: RWall stops drawing while your windows hide the wallpaper.',
      'Want it lighter still? Set the **Frame rate** in **Settings → Performance** to 15 fps.',
    ],
    sections: [
      {
        heading: '⚡ Faster',
        items: [
          'RWall uses about 40 % less of the graphics chip than 0.10.1: on a laptop with two screens at 15 fps it went from about 12 % to about 7.5 %.',
          'Two screens of the same size now draw the scene once and show it on both.',
          'Rain on the ponds costs less: each water pixel checks fewer raindrops, and it looks exactly the same.',
          '**Pause when windows cover the desktop** works again: 0 % of the graphics chip while maximized windows hide the wallpaper.',
        ],
      },
      {
        heading: '🧹 Removed',
        items: [
          'Cloud shadows are gone. They cost graphics-chip time on every frame for a small effect. Clouds still dim and cool the light as before.',
        ],
      },
    ],
  },
  {
    version: '0.10.1',
    date: '2026-12-05',
    title: '🖼️ RWall 0.10.1 — Widgets with pictures, and quieter small updates',
    file: 'rwall-setup-0.10.1.exe',
    sizeBytes: 19822890,
    sha256: '9f599699242d9e1ef130019bf853f575c38b5d2f2b856edceda749a1f07bd7df',
    // the update-only installer, for RWall 0.9.4 and newer (filled by prepare)
    patch: { file: 'rwall-update-0.10.1.exe', sizeBytes: 12021945, sha256: '2858ff93144fdd5492035a115c79293a9a1d2699be7eedae66b690bb3ce0781e', from: '0.9.4' },
    kickstart: [
      'Update the **Savings** widget in **Settings → Widgets** to see your tree as the app shows it.',
      'Don’t want to hear about every small fix? Press **Skip small updates** when RWall offers one, or turn off **Tell me about small updates** on the **Updates** page.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          'Widgets can show a picture from their feed: the Savings widget now shows the same tree as the app',
          'A widget can open its page in your browser: the Savings widget has a View tree button',
          'Skip small updates: RWall can stay quiet about 0.0.x fixes, and you can turn them back on in Settings → Updates',
        ],
      },
    ],
  },
  {
    version: '0.10.0',
    date: '2026-12-03',
    title: '🍃 RWall 0.10.0 — Curling wind gusts, cleaner masks, and wake recovery',
    file: 'rwall-setup-0.10.0.exe',
    sizeBytes: 19793308,
    sha256: '3100459b9cdfd88cca2a71ff2cfd799ed0e46a4c7c3d5fe497363a259bc7633f',
    // the update-only installer, for RWall 0.9.4 and newer (filled by prepare)
    patch: { file: 'rwall-update-0.10.0.exe', sizeBytes: 11991910, sha256: '0a4d96109f5707fbf00364947a87c4fcbcedc78ee3dddb67d1ec5fccdd513eda', from: '0.9.4' },
    installNote:
      'Already on 0.9.4? RWall offers the smaller update installer automatically when you click **Update now**. Or run `rwall-setup-0.10.0.exe` over your current RWall. It keeps all your settings, pictures, piano and widgets.',
    kickstart: [
      'Open Settings → **Effects** → **Particles** and try **Wind** alongside the new **Wind gusts** switch.',
      'In the web live preview (`/themes`), drag **Wind** up or down and click **Gusts** next to **Auto** to compare gusts on and off.',
      'Want the sharpened theme masks? Update them from Settings → **Get more** → **Themes**.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          '🍃 Curling wind gusts: brief path-anchored breeze arcs and curls sweep across scenes in sync with swaying trees, with a Wind gusts toggle in Settings and live web previews',
          '🔄 Auto-recovery after sleep and display changes: the desktop wallpaper recovers automatically when Windows wakes up or monitors change',
          '🎨 Lossless theme masks and cleaner shorelines: sharper pond waves, cleaned window and temple masks, and half the memory for foliage sway maps',
          '✨ Fireflies now rest during bright daylight and return smoothly at dusk, night, and dawn',
        ],
      },
      {
        heading: '🔧 Fixes & polish',
        items: [
          '💧 Softer shoreline wave glints in rain and exact nearest-neighbor masks in `--record` video exports',
          '🌐 Live preview controls stay aligned on a single row with the new Gusts button beside Wind',
        ],
      },
    ],
  },
  {
    version: '0.9.4',
    date: '2026-12-02',
    title: '📦 RWall 0.9.4 — A smaller download, add only what you want',
    file: 'rwall-setup-0.9.4.exe',
    sizeBytes: 19729707,
    sha256: 'fefc1adb62bf47b58f73a3f8dd20463f122002753749afa11fa0ca10cc0e42d3',
    // the update-only installer, for RWall 0.9.4 and newer (filled by prepare)
    patch: { file: 'rwall-update-0.9.4.exe', sizeBytes: 11928731, sha256: '567cc32bd79d3601eb113ac12f670b179f61ddaffe2e3f45e33a3e1756ec548d', from: '0.9.4' },
    // Written by Claude for the owner (from the 0.9.4 work); change the words as you like.
    installNote:
      'Already on 0.8.0 or newer? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.9.4.exe` over your current RWall. It keeps all your settings, pictures, piano and widgets.',
    kickstart: [
      'Want the piano? Open Settings → **Get more** → **Widgets** and click **Add** on **Piano**. It downloads its recorded notes and puts the piano at the bottom of your desktop.',
      'The **Clock** is there too: add it, then switch on **Show it** in Widgets → **Your widgets**.',
      'Already had the piano or the clock? Nothing changes: they stay as they were.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          '📦 A much smaller installer: the piano’s recorded notes are no longer inside it',
          '🎹 The piano is an add-on: add it from Get more → Widgets, only if you want it',
          '⚡ From now on, updates download only the programs (about 12 MB) instead of the whole installer',
          '🕒 The clock widget is added from Get more too, instead of coming with the installer',
        ],
      },
      {
        heading: '💡 Good to know',
        items: [
          '🎹 Already have the piano or the clock? Updating keeps them',
          '🌤 The weather panel stays built in',
        ],
      },
    ],
  },
  {
    version: '0.9.3',
    date: '2026-12-01',
    title: '💾 RWall 0.9.3 — Back up your settings',
    file: 'rwall-setup-0.9.3.exe',
    sizeBytes: 35444791,
    sha256: '39b315ad9e926cf3d7b080e848570390057e0f73bc0b5fce45e9354573291ece',
    // Written by Claude for the owner (from the 0.9.3 work); change the words as you like.
    installNote:
      'Already on 0.8.0 or newer? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.9.3.exe` over your current RWall. It keeps all your settings and pictures.',
    kickstart: [
      'Open Settings → **Home** and scroll to **Backup**. Click **Export settings…** and save the file somewhere safe.',
      'On another PC (or after a reinstall), click **Import settings…** and pick that file. Changed your mind? **Undo** brings your old settings back.',
      'Pictures aren’t in the file, only where they are. If one isn’t on this PC, choose it again on the Pictures page.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          '💾 Back up your settings: export them all to one file and import them back, here or on another PC',
          '↩️ Importing keeps your old settings, so Undo brings them back',
        ],
      },
      {
        heading: '🧹 Cleaned up',
        items: [
          '🌧 The “Rain on glass” and “Wave” sliders are gone: they no longer did anything (rain shows as raindrops on the water)',
        ],
      },
    ],
  },
  {
    version: '0.9.2',
    date: '2026-12-01',
    title: '🌊 RWall 0.9.2 — Paint your own wave lines',
    file: 'rwall-setup-0.9.2.exe',
    sizeBytes: 35452840,
    sha256: '58cfd204aa12e69e40e54a29b152c830e8da928376e50fc40c8685252a3ad107',
    // Written by Claude for the owner (from the 0.9.2 work); change the words as you like.
    installNote:
      'Already on 0.8.0 or newer? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.9.2.exe` over your current RWall. It keeps all your settings and pictures.',
    kickstart: [
      'Open your mask picture in any paint app and draw thin pure magenta (#FF00FF) lines on the red water, a little off the shore.',
      'Settings → **Pictures**: choose that mask. The small wave dashes now run only along your lines, thinner and shorter toward the top of the picture.',
      'No magenta in your mask? Nothing changes: the dashes still run along every shore.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          '🌊 Paint magenta lines on the water in your mask, and the little wave dashes follow them',
          '📐 The lines get thinner and the dashes shorter toward the top, so far water looks far away',
          '🖼 Masks without magenta work just like before',
        ],
      },
    ],
  },
  {
    version: '0.9.1',
    date: '2026-11-28',
    title: '🧭 RWall 0.9.1 — A simpler Settings window',
    file: 'rwall-setup-0.9.1.exe',
    sizeBytes: 35227426,
    sha256: 'ef164453f8eec3b7af03309276e4871f5b5a25d7bb513cd0f99a97cf12df665a',
    // Written by Claude for the owner (from the 0.9.1 work); change the words as you like.
    installNote:
      'Already on 0.8.0 or newer? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.9.1.exe` over your current RWall. It keeps all your settings and pictures.',
    kickstart: [
      'Open Settings: the new **Home** page shows what is on your desktop, with Start, Stop and your quick settings.',
      'Click **Look**, **Weather**, **Widgets** or **About** in the menu: the pages that belong together are tabs at the top.',
      'Everything is still there. Can\'t find a setting? Press **Ctrl K** and type a word like “rain” or “fps”.',
    ],
    sections: [
      {
        heading: '✨ A simpler Settings window',
        items: [
          '🧭 The menu has 7 items instead of 15: Home, Pictures, Look, Weather, Widgets, Get more and About',
          '🗂 Pages that belong together are tabs, for example Look has Effects, Light & colour and Weather looks',
          '🏠 New Home page: your wallpaper, the version you have and shortcuts to What\'s new, Get more and Pictures',
          '💬 Messages show in a popup instead of a bar at the top: adding a theme, a new version, and errors',
          '⌨️ Escape closes a popup, also after you clicked inside it',
        ],
      },
    ],
  },
  {
    version: '0.9.0',
    date: '2026-11-27',
    title: '🎁 RWall 0.9.0 — Get more themes',
    file: 'rwall-setup-0.9.0.exe',
    sizeBytes: 35248082,
    sha256: '71969b9868cbd624d1f563e7903d2943329549335628f70b737ed85b878c854d',
    // Written by Claude for the owner (from the 0.9.0 work); change the words as you like.
    installNote:
      'Already on 0.8.0 or newer? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.9.0.exe` over your current RWall. It keeps all your settings and pictures.',
    kickstart: [
      'Open Settings → **Get more**. Click **Add** on a theme, then **Add** again on the card. When it is done, click **Use it now**.',
      'On the Pictures page, **Get more themes** takes you there too. On the Widgets page, **Get more widgets**.',
      'On this website, open a theme and click **Add to RWall**: RWall opens and asks before it adds anything.',
      'Add a theme you already have and pick **Keep both** to get a second copy named "<name> (2)".',
    ],
    sections: [
      {
        heading: '✨ New: a theme list inside RWall',
        items: [
          '🎁 New Get more page in Settings: add themes and widgets from this website with one click',
          '🔗 Add to RWall buttons on this website open RWall right on that theme or widget',
          '✋ RWall always asks first, and nothing downloads before you click Add',
          '🔒 Every download is checked: its size, its checksum and every file in the pack',
          '🖼 A theme becomes a new scene on the Pictures page; your own pictures and settings stay as they are',
          '🔁 Same name already there? You choose Replace or Keep both',
          '🕵️ RWall only goes online for the list when you open Get more',
        ],
      },
    ],
  },
  {
    version: '0.8.1',
    date: '2026-11-27',
    title: '📡 RWall 0.8.1 — Widgets with live data',
    file: 'rwall-setup-0.8.1.exe',
    sizeBytes: 35125004,
    sha256: '884ef5067b62a214fe978e53997a560d3ea05e0276ac52549454a6de50391fcf',
    // Written by Claude for the owner (from the 0.8.1 commits); change the words as you like.
    installNote:
      'Already on 0.8.0? RWall offers this update by itself: click **Update now**. Or run `rwall-setup-0.8.1.exe` over your current RWall. It keeps all your settings and pictures.',
    kickstart: [
      'Settings → Updates: click **Check now** to get 0.8.1 if RWall has not offered it yet.',
      'Making a widget? Add a `[feed]` with an https:// address to its `widget.toml`, and RWall fetches it for your widget every 15 minutes (see the Widgets page).',
      'Settings → Widgets: **Import .zip…** now also takes a zip with `widget.toml` right at the top.',
    ],
    sections: [
      {
        heading: '✨ New',
        items: [
          '📡 Widgets can show live data from the web: a widget names one https:// address, and RWall fetches it in the background (every 15 minutes, or as often as the widget says)',
          '🔑 A widget can send a key you type in its settings, for services that need one. Change the key and RWall fetches again at once',
          '🔒 The widget itself still has no network: RWall fetches only the one address the widget names, at most 16 KB',
        ],
      },
      {
        heading: '🛠 Fixes',
        items: [
          '💥 Importing a widget zip with widget.toml at the top no longer crashes Settings',
          '⏻ Updating no longer turns "Start with Windows" back on when you had switched it off',
          '📰 After an update, Settings opens on the What\'s new page as it should',
          '🧩 The app and the live preview on this site now share one engine, so a theme looks the same in both',
        ],
      },
    ],
  },
  {
    version: '0.8.0',
    date: '2026-11-26',
    title: '🔔 RWall 0.8.0 — Updates come to you',
    file: 'rwall-setup-0.8.0.exe',
    sizeBytes: 35086608,
    sha256: 'e81fbde0de76b9c68c583ad6ead9e8be7fd456532fcc44c9e9e4dfa4f2a92abf',
    // Written by Claude for the owner (0.8.0 had no release post yet).
    installNote:
      'Run `rwall-setup-0.8.0.exe` over your current RWall. It keeps all your settings and pictures, and keeps "Start with Windows" the way you set it.',
    kickstart: [
      'Open Settings → Updates: it shows the version you have. Click **Check now** to look for a newer one any time.',
      'From now on, when a new version is out, RWall tells you with a small notification and a blue dot on the weather widget. Click **Update now** and it installs by itself.',
      'Not now? Click **Later** (it asks again in 7 days) or **Skip this version**.',
      'Don\'t want checks at all? Switch off **Check for updates** in Settings → Updates.',
    ],
    sections: [
      {
        heading: '✨ New: updates come to you',
        items: [
          '🔔 RWall tells you when a new version is out, with a notification and a blue dot on the widget',
          '⬇️ One click on Update now: it downloads, installs and restarts the wallpaper, and keeps your settings',
          '🔒 Updates are signed, so RWall only installs real RWall updates',
          '🕵️ The check sends nothing about you or your PC: it only reads a small public file once a day',
          '⏰ Later (asks again in 7 days) or Skip this version, and a switch to turn checks off',
          '📰 New What\'s new page in Settings, with tips for each new version',
        ],
      },
      {
        heading: '🛠 Fixes',
        items: [
          '🚀 Updating no longer switches "Start with Windows" back on if you turned it off',
          '📝 Settings keeps your comments and blank lines in wallpaper.toml',
          '🎬 Renaming a scene keeps it in its place; deleting one selects the scene next to it',
          '🖼 Fixed picture previews in Settings that could keep reloading',
          '🪟 Settings opens only one window: opening it again brings the open one to the front',
        ],
      },
    ],
    outro: [
      '💾 Updating keeps all your settings. This is the last time you have to download RWall by hand: from 0.8.0 on, updates come to you.',
    ],
  },
  {
    version: '0.7.0',
    date: '2026-11-18',
    title: '🌿 RWall 0.7.0 — Living nature',
    file: 'rwall-setup-0.7.0.exe',
    sizeBytes: 34942471,
    // From the "Install" section of RWall's README, which describes the 0.7.0 installer.
    installNote:
      'Run `rwall-setup-0.7.0.exe`. It installs for your user only (no admin rights) into `%LOCALAPPDATA%\\Programs\\rwall`, together with the piano recordings and sheets, and it can also start the wallpaper with Windows.',
    kickstart: [
      "The Retro scene comes with its mask, so it moves right away.",
      "To make your own scene move, give it a mask in Settings → Pictures, under \"Pond water & trees in the wind\": click **Copy prompt**, attach your Day picture in ChatGPT and paste it, then pick the mask it makes with **Choose mask…**.",
      "Or paint the mask yourself: red = water, cyan = waterfalls, green = trees, blue = bushes, black = still. Pick it with **Choose mask…** too.",
      "When it rains, look at the ponds: raindrops make little rings on them. To see it now, set **Weather shown** to Rain in Settings → Wallpaper.",
    ],
    sections: [
      {
        heading: '✨ New: your picture comes alive',
        items: [
          '🌊 Ponds ripple and sparkle',
          '💧 Waterfalls flow, with glints at the top and foam at the bottom',
          '🌳 Trees sway in the wind, leaf clump by leaf clump, with gusts sweeping across the scene',
          '🌱 Small trees and bushes sway gently; grass and flowers stay still',
          '🌧 Raindrops make little rings on the ponds when it rains',
        ],
      },
      {
        heading: '🎨 You choose what moves',
        items: [
          '🖌 Paint a mask: red = water, cyan = waterfalls, green = trees, blue = bushes, black = still',
          '🤖 Ready-made prompt in Settings → Pictures: copy it, attach your Day picture, and ChatGPT makes the mask',
          '🖼 The Retro scene comes with its mask, so it moves right away',
        ],
      },
      {
        heading: '🌦 Weather',
        items: [
          '🌬 Rain brings strong wind, and a storm blows even harder',
          '⛈ Real thunderstorms always blow hard',
          '🚫 No more wavy "rain on glass" distortion: the rain shows on the ponds instead',
          '🧹 Wind slider removed: the trees follow the weather',
        ],
      },
    ],
    outro: [
      '💾 Updating keeps all your settings (to make an older scene move, add its mask in Settings → Pictures)',
    ],
  },
  {
    version: '0.6.0',
    date: '2026-11-17',
    title: '🧩 RWall 0.6.0 — Widgets',
    file: 'rwall-setup-0.6.0.exe',
    sizeBytes: 33123674,
    kickstart: [
      "Open Settings → Widgets: widgets sit on top of your live wallpaper. Add one with **Import .zip…** or **Import folder…**, switch it on with **Show it**, and take it off again with **Remove widget**.",
      "The Clock is the first widget and comes with RWall: switch on **Show it** on its card. It shows the time and date, synced from the internet.",
      "Set the Clock's options on its card: **24-hour time**, **Seconds**, **Main time zone**, and **Other time zones**, as many as you like, with your own names (Asia/Tokyo=Tokyo office).",
      "Multiple screens: the wallpaper runs on every screen. Drag the clock to any screen: it remembers where you put it.",
      "Choose which screen shows the weather panel and the piano: **Screen** in Settings → Weather widget, and **Screen** in Settings → Piano (Advanced).",
    ],
    sections: [
      {
        heading: '✨ New: widgets on your desktop',
        items: [
          '🕐 Clock widget: time and date synced from the internet (right even if your PC clock is wrong)',
          '🌍 Add as many time zones as you like, with your own names (Asia/Tokyo=Tokyo office)',
          '⚙️ Clock options: 24-hour or AM/PM, seconds on or off, main time zone',
          '📦 Import widgets from a .zip or folder in Settings → Widgets, or remove them',
          '🔒 Widgets run sandboxed: no files, no network, no other programs',
        ],
      },
      {
        heading: '🖥 Multiple screens',
        items: [
          '🖼 Wallpaper runs on every screen',
          '🖱 Drag the clock to any screen, and it remembers where you put it',
          '📍 Choose which screen shows the weather panel (top-left) and the piano (bottom centre) in Settings → Screen',
        ],
      },
    ],
    outro: ['💾 Updating keeps all your settings'],
  },
  {
    version: '0.5.1',
    date: '2026-11-13',
    title: '🎬 RWall 0.5.1',
    file: 'rwall-setup-0.5.1.exe',
    sizeBytes: 32742304,
    // fixes only: nothing new to try
    kickstart: [],
    sections: [
      {
        items: [
          '✅ Changing pictures/videos works again (it got stuck after the first change)',
          '✨ Videos loop now no black flash',
        ],
      },
    ],
  },
  {
    version: '0.5.0',
    date: '2026-11-10',
    title: '🌧 RWall 0.5.0 is out!',
    file: 'rwall-setup-0.5.0.exe',
    sizeBytes: 32724381,
    kickstart: [
      "Use your own mp4/mov/wmv clip as the wallpaper: in Settings → Pictures, pick it with **Choose picture…**. It loops forever, and the effects and weather still play on top. The notes warn that it is very slow.",
      "In rain or storm, tone down or turn off the wavy \"rain on glass\" in Settings → Weather → Rain on glass (**In rain**, **In a storm**).",
    ],
    sections: [
      {
        items: [
          '🎬 Video wallpapers: use your own mp4/mov/wmv clips (loops forever) for swaying animations. Effects and weather still play on top. (Very Very Slow)',
          '💧 Rain distortion slider: tone down or turn off the wavy "rain on glass" in rain and storm.',
        ],
      },
    ],
  },
  {
    // The post's first line is "0.4.0 Changelog (includes 0.3.0)", not a headline, so no title.
    version: '0.4.0',
    date: '2026-11-05',
    file: 'rwall-setup-0.4.0.exe',
    sizeBytes: 32711196,
    kickstart: [
      "Open the new Settings app and search for any setting with Ctrl K. Switch between Simple and Advanced.",
      "Read the help under each setting, and use ↺ to put a setting back to its default.",
      "Turn the sounds on in Settings → Sound with **Play sounds** (they are off by default), or with the ♪ button on the widget.",
      "In Settings → Pictures (Advanced), drag the sky line on your Day picture under **Where the sky ends** to set where cloud shadows stop.",
    ],
    sections: [
      {
        heading: '⚙️ New Settings app',
        items: [
          'A new, modern settings window with search (Ctrl K) and a Simple/Advanced switch.',
          'Help text sits under every setting, and a ↺ button puts any setting back to its default.',
          'Drag the sky line on your Day picture to set where cloud shadows stop.',
          'The old window is still there as a backup: rwall.exe --settings --egui.',
        ],
      },
      {
        heading: '🔊 Sounds',
        items: [
          'Rain, storm with thunder after each lightning flash, wind, morning birds, and crickets, a gecko and an owl at night.',
          'They follow the real weather and time of day, fade smoothly, and go quiet behind fullscreen apps.',
          'Sounds are built into the exe and switched off by default. Turn them on with the new ♪ button on the widget, or in Settings → Sound.',
        ],
      },
      {
        heading: '🖼 Pictures',
        items: [
          'New installs come with the Retro scene, its pictures compressed to 6 MB.',
          'The AI prompts no longer force an art style (no more "pixel art" everywhere). Add a style to your own scene description if you want one.',
          'The prompts still keep the top-down view with no sky, which works best with the moving cloud shadows.',
          'The example scene is now a cosy forest cottage with ponds and a little waterfall.',
        ],
      },
      {
        heading: '🐛 Fixes',
        items: [
          'The wallpaper could stay invisible on newer Windows 11 builds. It now attaches behind the desktop icons correctly.',
        ],
      },
    ],
  },
  {
    // No separate post for 0.3.0. The installer was built on 2026-11-05, the same day its
    // notes were posted inside the 0.4.0 changelog.
    version: '0.3.0',
    date: null,
    file: 'rwall-setup-0.3.0.exe',
    sizeBytes: 21357432,
    sections: [],
    note: 'Installer built on 5 November 2026. Its changes are listed in 0.4.0 (which includes 0.3.0).',
  },
  {
    // The post's first line is "0.2.0 Changelog", not a headline, so no title.
    version: '0.2.0',
    date: '2026-11-05',
    file: 'rwall-setup-0.2.0.exe',
    sizeBytes: 21349073,
    kickstart: [
      "On the piano, press Ear: you hear a mystery note and click the key you think it was. There are five levels, from C D E to two octaves.",
      "Press Wait: the song waits for you. The next key lights blue, and the song moves on once you play it.",
      "Keep several sets of 4 pictures as Scenes: in Settings → Pictures, add one with **+ New scene** and switch with one click on its card.",
      "Edit each weather's particles and effects in Settings → Weather looks, with Preview on the desktop.",
    ],
    sections: [
      {
        heading: '🎹 Piano learning',
        items: [
          {
            text: 'Ear training (the Ear button): you hear a mystery note and click the key you think it was. Right turns green, wrong turns red and plays the right note so you can hear the difference.',
            items: [
              'Five levels: C D E → C to G → C major → plus sharps → two octaves.',
              'C first plays middle C as a "home" note first. Replay hears it again.',
              'The score shows right/total, streak and best. Note names stay hidden until you answer.',
            ],
          },
          'Wait mode (the Wait button): the song waits for you. The next key lights blue and the song moves on once you play it, chords included. A wrong key flashes red. It works with Loop.',
        ],
      },
      {
        heading: '🖼 Pictures',
        items: [
          'Scenes: keep several sets of 4 pictures and switch with one click from the gallery in Settings → Pictures. You can add, rename, duplicate and delete scenes. Your existing pictures become "My pictures".',
          "Adaptive dawn/dusk tint: already-warm AI pictures get no extra tint, so they're never over-orange. Cool pictures still get a gentle tint.",
        ],
      },
      {
        heading: '🌦 Weather look',
        items: [
          "Weather looks settings page: edit each weather's particles and effects, with Preview on the desktop.",
          'Weather darkens in a natural order (cloudy, then rain, then storm), with colour kept.',
          'Fog is no longer brighter than clear weather.',
          'Moving cloud shadows follow the real cloud cover.',
        ],
      },
      {
        heading: '⚙️ Settings & startup',
        items: [
          'Reset all settings, with undo.',
          '--settings <page> opens the settings on a given page.',
          'At sign-in, the wallpaper waits for the desktop to be ready, and it restarts itself if Explorer resets.',
          'The installer closes an open Settings window before updating, and the version is now 0.2.0.',
        ],
      },
      {
        heading: '🐛 Fixes',
        items: [
          'A wrong key that was also the next key to play showed red instead of blue.',
          'Editing one value of a built-in weather look replaced the whole look.',
          'Empty [presets] / [tone] headers were left behind in the config file.',
        ],
      },
    ],
  },
  {
    // The post's first line is "0.1.1 Changelog", not a headline, so no title.
    version: '0.1.1',
    date: '2026-11-05',
    file: 'rwall-setup-0.1.1.exe',
    sizeBytes: 21317215,
    kickstart: [
      "Open the settings window: every option on 9 pages, with live preview and ↺ to reset each value.",
      "Turn on the **Start with Windows** switch in Settings → Wallpaper.",
      "Edit each weather's particles and effects in Settings → Weather looks.",
      "In Settings → Pictures, copy a card's ready AI prompt with its Copy button.",
    ],
    sections: [
      {
        heading: 'Weather',
        items: [
          'Live weather is on by default.',
          'Bad weather darkens with Shadows/Highlights instead of plain darkening, so stormy nights are no longer black and lit windows keep glowing.',
          'Moving cloud shadows follow the real cloud cover.',
          'Colour stays in every weather. Fog is a light mist instead of a white sheet.',
          'Each weather darkens in a natural order: cloudy, then rain, then storm.',
        ],
      },
      {
        heading: 'Settings window (RWall Settings)',
        items: [
          'Every option on 9 pages, with live preview and ↺ to reset each value.',
          "A Weather looks page to edit each weather's particles and effects.",
          'Pictures page cards, each with a ready AI prompt and a Copy button.',
          'Reset all settings, with undo.',
          'Start with Windows switch.',
        ],
      },
    ],
  },
]

/** The releases the site shows. A new entry from scripts/version.mjs is a draft until
 * `node scripts/release.mjs prepare` fills its sha256, so an unfinished version never goes live
 * with an empty changelog and a missing installer. (The scripts read `releases` itself.) */
export const shipped: Release[] = releases.filter((r) => r.sha256 !== '')
