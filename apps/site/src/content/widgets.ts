import type { Addon, CodeBlock, Widget } from './types'

// The /widgets page. Facts come from RWall's widgets/README.md, widgets/clock/widget.toml and
// the 0.6.0 changelog (widgets arrived then). Since 0.9.4 the installer carries no widgets:
// the Clock is added from Settings -> Get more like any other.
// Pack sizes come from release/widgets/summary.json (npm run widgets).

export const widgets: Widget[] = [
  {
    id: 'clock',
    name: 'Clock',
    description: 'Internet-synced time and date, plus as many time zones as you like. Drag it anywhere.',
    version: '2.0.0',
    // widget.toml says author = "rwall". TODO(owner): a real author name, if wanted.
    author: 'RWall',
    draggable: true,
    settings: [
      {
        key: 'zones',
        label: 'Other time zones',
        type: 'zones',
        default: 'Europe/London, America/New_York',
        help: 'Shown under the clock. Names like Asia/Tokyo; add =Name for your own label (Asia/Tokyo=Tokyo office).',
      },
      {
        key: 'home',
        label: 'Main time zone',
        type: 'text',
        default: '',
        help: "The big time. Empty uses Windows' time zone; set one (Asia/Phnom_Penh) if Windows' zone is wrong.",
      },
      { key: 'h24', label: '24-hour time', type: 'switch', default: true },
      { key: 'seconds', label: 'Seconds', type: 'switch', default: true },
    ],
    file: 'rwall-widget-clock-2.0.0.zip',
    sizeBytes: 8120,
    sha256: '26c1a908e316cb282ea7c4b3a4a2d456fd7f0a88c8ac48575f4420518bdf9012',
    thumb: '/media/features/settings-widgets.webp',
    // since 0.9.4 it is added from Get more, not put there by the installer
    bundled: false,
  },
  {
    // Lives with the Lorsothy Savings app (saving-plan/rwall-widget/savings), not in RWall.
    // api 4 (feed picture, open link: RWall 0.10.1+): RWall fetches its [feed] (the savings API)
    // every 10 minutes with the widget key.
    id: 'savings',
    name: 'Savings',
    description:
      'Your Lorsothy Savings tree on its floating moss island: the same picture the app shows. Shows the tree only, never amounts. Drag it anywhere; View tree opens it in your browser.',
    version: '1.3.0',
    // widget.toml says author = "rwall"
    author: 'RWall',
    draggable: true,
    settings: [
      {
        key: 'key',
        label: 'Widget key',
        type: 'text',
        default: '',
        help: 'In the savings app (saving.lorsothy.app), signed in: Plans -> Desktop widget -> Make a widget key, then paste it here.',
      },
    ],
    file: 'rwall-widget-savings-1.3.0.zip',
    sizeBytes: 23409,
    sha256: '5da359cc7fcd18950eca26ea0adbf8e93a8bd7f17815b75768219c363c5ad2c9',
    // the real widget.wasm drawn with sample data, over the Turquoise lake sanctuary
    thumb: '/media/features/widget-savings.webp',
    minVersion: '0.10.1',
    bundled: false,
  },
  {
    id: 'notes',
    name: 'Notes',
    description:
      'Movable, resizable sticky notes on your desktop with normal text and interactive todo lists. Create as many notes as you like, check off todos directly, or click Edit.',
    version: '1.0.0',
    author: 'RWall',
    draggable: true,
    settings: [
      {
        key: 'color',
        label: 'Default colour',
        type: 'select',
        default: 'amber',
        help: 'Colour for new notes before you pick one in the editor (amber, slate, sage, sky, rose, lavender).',
      },
    ],
    file: 'rwall-widget-notes-1.0.0.zip',
    sizeBytes: 10684,
    sha256: 'd1e842e315b3c43491d18822b08f233c036b859864de2f44d5eb0e896ad287b4',
    thumb: '/media/features/widget-notes.png',
    minVersion: '0.10.3',
    bundled: false,
  },
  {
    id: 'piano',
    name: 'Piano',
    description:
      'Playable desktop keyboard with real piano sound, sheet auto-play, Wait mode, and ear training. Drag it anywhere or press Ctrl+Alt+P.',
    version: '1.0.0',
    author: 'RWall',
    draggable: true,
    settings: [
      { key: 'open', label: 'Start open', type: 'switch', default: false, help: 'Start with the keyboard open instead of the small Piano pill.' },
      { key: 'low', label: 'Lowest key', type: 'select', default: 'C3' },
      { key: 'high', label: 'Highest key', type: 'select', default: 'C6' },
      { key: 'volume', label: 'Volume', type: 'select', default: '1.0', help: 'Piano loudness (0.2 to 1.0).' },
    ],
    file: 'rwall-widget-piano-1.0.0.zip',
    sizeBytes: 57337,
    sha256: '2c9be758e5a49d402e1241ba91a5c26e2caf4f619ff74547226587126b15aed4',
    thumb: '/media/features/widget-piano.png',
    minVersion: '0.10.3',
    bundled: false,
  },
]

/**
 * Add-ons: optional extra packs added from Settings -> Get more (empty now that Piano is a
 * standalone widget in `widgets` above).
 */
export const addons: Addon[] = []

/** The RWall version that brought widgets (0.6.0 changelog). */
export const widgetsSince = '0.6.0'

export const widgetIntro =
  'RWall has a widget system: widgets are small add-ons that sit on top of your live wallpaper. Add as many as you like from rwall Settings → Get more, or from a .zip or a folder.'

/** What a widget is, under the intro. */
export const widgetWhat: string[] = [
  'A widget is a small program that draws itself on the desktop, on top of the wallpaper. It runs inside RWall in a sandbox (WebAssembly): it can draw, read the time (any time zone) and its own settings, and nothing else: no files, no network, no other programs.',
]

// Labels checked against the settings app: schema.js (Widgets page: "Add widgets", "Show it",
// "Size", "Place"), Group.svelte ("Import .zip…", "Import folder…", "Open widgets folder",
// "Remove widget") and Row.svelte ("Move back").
export const importSteps: string[] = [
  'Open **rwall Settings** → **Widgets**. Under "Add widgets", click **Import .zip…** or **Import folder…**.',
  'The zip may hold the widget files at its root or in one folder. RWall checks it (`widget.toml`, the module) and copies it to its widgets folder.',
  'The widget gets its own card on the page. Switch on **Show it** to put it on the desktop; **Size** makes it bigger or smaller, and its own settings sit under that.',
  'Drag it on the desktop to move it (if the widget lets you), to any screen: RWall remembers where you put it. **Move back** returns it to the top left.',
  'Importing a widget that is already there updates it. **Remove widget** (click it twice) deletes it and its settings.',
]

/** The [widgets.<id>] table that Settings → Widgets writes, folded away under the import steps. */
export const enableToml: CodeBlock = {
  lang: 'toml',
  summary: 'Advanced: edit wallpaper.toml directly',
  text: `# [widgets.<folder name>]
[widgets.clock]
enabled = true  # Show it
scale = 1.0     # Size, 0.5..3
# x, y: written when you drag it
# (leave out: top left)
x = 120
y = 80`,
}

export const shareNote =
  'To share yours: zip the folder holding `widget.toml` and `widget.wasm` (the source is optional).'

export const folderLayout: CodeBlock = {
  lang: 'text',
  text: `widgets/
  clock/
    widget.toml
    widget.wasm
    src/...`,
}

/** What each entry of folderLayout is, listed under it (kept out of the block so it fits a phone). */
export const folderNotes: string[] = [
  "`clock/`: the folder name is the widget's id.",
  '`widget.toml`: what it is.',
  '`widget.wasm`: its code (a WebAssembly module).',
  '`src/...`: its source (optional, not read by RWall).',
]

// Comments sit on their own lines, at most ~42 characters, so the block fits a phone screen.
export const tomlExample: CodeBlock = {
  lang: 'toml',
  summary: 'Advanced: widget.toml',
  text: `# name and description: shown in Settings
name = "Clock"
description = "Time and date."
version = "1.0.0"
author = "you"
# the interface; RWall refuses newer ones
api = 2
entry = "widget.wasm"  # default
# used only without a \`hit\` export
draggable = true

# settings shown in Settings -> Widgets,
# saved to [widgets.<id>].<key> (api 2)
[[settings]]
key = "zones"
label = "Other time zones"
# text | switch | zones | select
# (select takes options = [...])
type = "zones"
default = "Europe/London, America/New_York"
help = "Shown under the clock."`,
}

export const buildCommands: CodeBlock = {
  lang: 'bash',
  text: `rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown`,
}

export const makeYourOwn: string[] = [
  'Any language that compiles to a plain `wasm32` WebAssembly module works (Rust, C, Zig, AssemblyScript, …). The widget draws with a few calls RWall provides (rectangles, circles, rings, lines, text), in design pixels that RWall scales for the screen.',
  'The Clock is a Rust crate. Build it with the commands below and copy `target/wasm32-unknown-unknown/release/clock.wasm` to `widget.wasm`. RWall picks up a changed widget the next time its settings change or it restarts.',
  'A call that runs too long, or a module that asks for more than 16 MB of memory, is stopped, and the widget is switched off with a line in rwall.log saying why.',
]

export const fullGuideNote =
  'The full guide, with every function a widget exports and every call RWall provides, is the `README.md` in RWall\'s `widgets` folder, which the installer puts next to the widgets.'
