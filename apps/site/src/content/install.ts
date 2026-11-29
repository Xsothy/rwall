// The home page's install section (/#install). Written only from RWall's README ("Install", "Settings window",
// "[images]" scenes, "Pond water and trees in the wind") and docs/theme-pack-format.md.
// Every Settings label was checked against the settings app (schema.js, Pictures.svelte):
// "+ New scene", "Save name", "Choose picture…", "Choose mask…" (saved into the scene being
// edited, [scenes."<name>"] mask) and Wallpaper → Quick settings → Scene. The wallpaper.toml
// way stays folded in a "Advanced: edit wallpaper.toml directly" block.
import type { CodeBlock } from './types'

export type InstallStep = { title: string; body: string[]; code?: CodeBlock }
export type InstallSection = { id: string; title: string; intro?: string; steps: InstallStep[] }

export const installIntro =
  'RWall runs on Windows 10 / 11. Installing takes one setup file; a theme is added as a scene in rwall Settings.'

export const installSections: InstallSection[] = [
  {
    id: 'install-steps',
    title: 'Step by step',
    steps: [
      {
        title: 'Run the installer',
        body: [
          'Download the latest `rwall-setup-<version>.exe` (the button above, or any version on the releases page) and run it.',
          'The installer is not code-signed yet, so your browser or Windows may warn you. In the browser, choose **Keep**; on "Windows protected your PC", click **More info** → **Run anyway**.',
          'It installs for your user only, with no admin rights, into `%LOCALAPPDATA%\\Programs\\rwall`, together with the piano recordings and sheets.',
          'It can also start the wallpaper with Windows (the installer offers "Start the wallpaper with Windows"; the same switch is **Start with Windows** in Settings → Wallpaper).',
        ],
      },
      {
        title: 'Open the settings',
        body: [
          'Open **rwall Settings** from the Start menu. There are also **Start rwall** and **Stop rwall** shortcuts.',
          'The settings window edits `wallpaper.toml` and keeps its comments. The running wallpaper picks up each change within a second.',
        ],
      },
      {
        title: 'Uninstall',
        body: ["Uninstall it from Windows' Installed apps. Your `wallpaper.toml` is kept."],
      },
    ],
  },
  {
    id: 'theme',
    title: 'Attach a theme',
    intro:
      'Since RWall 0.9.0 the quickest way is Add to RWall on a theme card above, or Get more in rwall Settings. On an older RWall, or to add a pack by hand, add it as a scene in rwall Settings:',
    steps: [
      {
        title: 'Unzip the pack',
        body: [
          'Unzip `rwall-theme-<id>-<version>.zip` into a folder you keep, one folder per theme. RWall reads the pictures from there, so leave the folder in place.',
          'The pack holds `day`, `dawn`, `dusk` and `night` pictures, an optional `mask.png`, and a `theme.toml` that names them.',
        ],
      },
      {
        title: 'Add it as a scene',
        body: [
          'Open **rwall Settings** → **Pictures** and click **+ New scene**. Give it the theme name and click **Save name**.',
          'In the Day, Dawn, Dusk and Night cards, click **Choose picture…** and pick the matching file from the pack.',
        ],
      },
      {
        title: 'Add its mask',
        body: [
          'If the pack has a `mask.png`, click **Choose mask…** under "Pond water & trees in the wind" on the same page and pick it. The mask belongs to this scene; without it nothing moves.',
        ],
      },
      {
        title: 'Switch scenes',
        body: [
          'Click a scene card on the Pictures page to show it on the desktop. **Scene** under Quick settings in **Settings → Wallpaper** switches too.',
        ],
        code: {
          lang: 'toml',
          summary: 'Advanced: edit wallpaper.toml directly',
          text: String.raw`# A scene by hand. Single-quoted paths need
# no escaping. "scene" shows it right away.
# horizon (optional, if the pack gives one):
# where the sky ends, % from the top.
[images]
scene = "Turquoise lake sanctuary"

[scenes."Turquoise lake sanctuary"]
day = 'C:\path\to\themes\turquoise-lake-sanctuary\day.png'
dawn = 'C:\path\to\themes\turquoise-lake-sanctuary\dawn.png'
dusk = 'C:\path\to\themes\turquoise-lake-sanctuary\dusk.png'
night = 'C:\path\to\themes\turquoise-lake-sanctuary\night.png'
mask = 'C:\path\to\themes\turquoise-lake-sanctuary\mask.png'`,
        },
      },
    ],
  },
]
