# rwall — living wallpaper engine

A lightweight animated-wallpaper engine for Windows, written in Rust. It turns still
pictures into a live desktop: effects and particles, a picture for each part of the day
blended along the real sun, light that follows the weather, a weather widget and a
playable piano on the desktop. It doesn't play a video: everything is drawn live on the GPU.

```
rwall/                      # the monorepo (website, stats service and shared core live here too)
├── apps/settings/          # rwall Settings (Tauri + Svelte), borrows modules from crates/desktop
├── installer/              # Inno Setup script + build-setup.cmd -> installer/output/rwall-setup-*.exe
└── crates/desktop/         # rwall.exe — the native Rust engine (this README)
    ├── Cargo.toml
    ├── default-pictures/   # the bundled Retro scene
    ├── sheets/             # example piano sheets (scale, ear training, songs, chords)
    ├── widgets/            # widget packages (clock), with their source
    ├── sounds/             # ambience and thunder (built into the exe)
    ├── tools/              # fetch-piano-samples.mjs, make-sounds.py
    └── src/
        ├── main.rs     # app loop, timing, input, config/weather/time-of-day glue
        ├── desktop.rs  # Win32: attach behind desktop icons, fullscreen check, input polling
        ├── widget.rs   # weather panel, drawn on the CPU only when it changes
        ├── piano.rs    # piano panel: keys, sheet parser, auto-play
        ├── record.rs   # --record: the same frame, rendered into an MP4
        ├── synth.rs    # piano sound (own thread, waveOut), only while the piano is open
        └── settings.rs # settings window (rwall.exe --settings, egui), edits wallpaper.toml
```

The rest of the engine comes from `crates/core` (rwall-core), shared with Settings and the
browser preview: `config` (wallpaper.toml, presets, template), `grade`, `sky`, `sway`, `motion`,
`weather` (live weather, `net` feature), `flash` (lightning timing) and `gpu` with
`shader.wgsl` (the renderer). `piano.rs` here keeps the keyboard; the note parser is in core.

## Performance

Measured on a laptop with AMD Radeon integrated graphics at 1920×1080 and 20 fps:

| | rwall |
|---|---|
| GPU | ~4–5 % |
| CPU | < 0.5 % |
| RAM | ~100–160 MB (most of it is the DirectX driver) |
| Program size | ~6.5 MB |

Why it's light:
- DirectX 12 only, on the **low-power GPU** (the discrete GPU can stay asleep).
- Particles are **stateless**: each one's position is computed on the GPU from its id and the
  time, so the CPU never updates particles.
- Bloom is pre-blurred **once per image**; only pictures with weight are sampled (one most of
  the day, two during a transition).
- The widget is drawn on the CPU **only when its data changes** and pasted as one quad.
  The fonts, which take ~80 MB when parsed, are released after 10 s idle.
- The frame rate is capped exactly, and rendering **stops while a fullscreen app** is in front.
- One HTTPS request (~1 KB) per weather check, every 30 min.

**Optional savings** (Settings → Performance, all off by default, or `[performance]` in the file),
measured on this laptop (AMD Radeon integrated, 1920×1080, one frame = 2.4 ms of GPU):

| Switch | What it does | Saving |
|---|---|---|
| `pause_when_covered` | stop drawing a screen while a maximized window hides its whole desktop (cloaked, minimized and click-through overlay windows are ignored) | **GPU 0 %** while covered |
| `smart_fps` | 20 fps for slow looks (fireflies, dust, drift); full rate for falling rain, snow and lightning | ~33 % at 30 fps (7.1 → 4.8 %) |
| `fast_sampling` | read the picture once per pixel when the colour fringe is off | ~6 % (2.38 → 2.22 ms per frame) |

The log notes the frame rate whenever it changes (`frame rate: 20 fps`).

**Frame rate (`fps`) is what drives GPU use**: 30 fps ≈ 7.8 %, 20 fps ≈ 4.9 %, 15 fps ≈ 3.6 %.
Rendering at lower resolution (`render_scale`) doesn't help at 1080p.

## Install

Run `installer\output\rwall-setup-0.7.0.exe`. It installs for your user only (no admin
rights) into `%LOCALAPPDATA%\Programs\rwall`, together with the piano recordings and
sheets. It can also start the wallpaper with Windows. Then open **rwall Settings** from
the Start menu. There are also **Start rwall** and **Stop rwall** shortcuts. Uninstall
it from Windows' *Installed apps*. Your `wallpaper.toml` is kept.

To rebuild the installer (needs Rust, Node + ffmpeg for the recordings, and Inno Setup 6
via `winget install JRSoftware.InnoSetup`):

```bat
installer\build-setup.cmd
```

## Settings window

`rwall.exe --settings` (the **rwall Settings** shortcut) opens a window with every option:

| Page | What |
|---|---|
| Wallpaper | start / stop / restart, **Start with Windows**, fps, render scale, pause on fullscreen |
| Pictures | **scenes** (several sets of 4 pictures, switch in one click), night / dawn / day / dusk pictures with thumbnails, time shown, dawn/dusk hold, fast-forward, and **Make your own pictures with AI** |
| Effects | preset, then every effect slider and the particles |
| Weather | city, airport, update times, *Try a look*, and the preset for each weather |
| Weather looks | pick a weather (clear day/night, cloudy, rain, storm, fog, snow), **preview it on the desktop**, and change its particles and picture effects. Saved into that weather's preset. A change to a built-in look keeps the rest of it. |
| Light & colour | time-of-day colour strength, and tint / exposure / contrast / saturation for each moment |
| Bad weather | Shadows / Highlights for cloudy, rain, storm, fog and snow |
| Weather widget, Piano | position, size, screen, keys, volume, sheet, recordings |

It edits `wallpaper.toml` and keeps the file's comments. It saves a moment after each
change, and the running wallpaper picks the change up within a second. Every changed value
has a ↺ button that puts it back to the default (or the preset's value). Hover any setting
for an explanation. The settings window is a separate process, so it adds nothing to the
running wallpaper.

**Make your own pictures with AI:** under each picture (Day, Dawn, Dusk, Night) there's a
ready-made **prompt with a Copy button**. Paste it into any AI image generator (ChatGPT,
Gemini, Copilot, Midjourney…). Make **Day** first. For the other three, give the
generator the Day picture as the reference image. Their prompts ask for exactly the same
scene, camera angle and objects, with only the light, sky and colours changed, so the four
pictures line up and blend smoothly. The prompts use an example scene. To use your own,
open *Change the scene in the prompts (optional)* (stored as `[images] idea`).

`rwall.exe --settings pictures` opens the settings on a given page (any page name works:
`weather`, `piano`…).

## Build & run

Requires Rust (stable, MSVC toolchain) on Windows 10/11.

```bash
cargo build --release -p rwall
```

```bash
target/release/rwall.exe            # start (replaces a running instance)
```

```bash
target/release/rwall.exe --quit     # stop and restore the normal wallpaper
```

On first run it writes `wallpaper.toml` next to the exe. **Saved changes apply within a
second**, with no restart. Errors and weather readings go to `rwall.log` next to the exe.

To start with Windows, tick **Start with Windows** in the settings (it sets
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\rwall`).

### Record a video

```bat
rwall.exe --record strong-wind.mp4 --wind 2 --seconds 12
```

Renders the scene from `wallpaper.toml` into an MP4 (H.264, Windows' own encoder) without
touching the desktop. Options: `--config file.toml`, `--seconds`, `--fps` (30),
`--size 1920x1080`, `--time day|dawn|dusk|night`, `--wind` (-2..2, 2 = a gale),
`--trees`, `--water`, `--particles`, `--clumps cut.png` (save how the mask's leaves
were cut into clumps, then stop).

## Controls

| Action | How |
|---|---|
| Preview a time of day | click or drag the widget's 24 h timeline |
| Back to the real time | widget **Auto** |
| Fast-forward the day | widget **Fast**: ×360 (a day in 4 min) → ×1440 (a day in 1 min) → off, or **Ctrl+Alt+T** |
| Step dawn → day → dusk → night → live | **Ctrl+Alt+D** |
| Try a weather look | widget chips: Live, ☀ Clear, ☁ Cloudy, ☂ Rain, ⛈ Storm, ≡ Fog, ❄ Snow |
| Shrink / open the widget | widget **–** button / click the pill, or **Ctrl+Alt+W** |
| Open / close the piano | click the **♪ Piano** tab at the bottom, its **–** button, or **Ctrl+Alt+P** |

The widget sits behind the desktop icons, so **clicks only work where the desktop is visible**
(use Win+D). Clicks on windows covering it are ignored. The hotkeys work anywhere.
Previews, speed, weather look and collapse last until restart; changing the matching config
key overrides them.

## Configuration (`wallpaper.toml`)

Use **single quotes** for Windows paths: `'C:\Users\me\Pictures\wall.png'`. Inside double
quotes a backslash starts an escape code (`\U` breaks the file).

### Top level

```toml
image = 'C:\path\to\picture.png'   # used when [images] has no night picture
fps = 20                 # biggest GPU lever
render_scale = 1.0       # <1 renders fewer pixels; only helps on 4K / weak GPUs
pause_on_fullscreen = true
preset = "fireflies"     # base effects preset (see Presets)
```

### `[effects]`: overrides the preset

| Key | Range | What |
|---|---|---|
| `speed` | 0–3 | global animation speed |
| `zoom`, `pan` | 0–1 | slow zoom pulse, slow drift |
| `wave`, `wave_scale` | 0–1, 1–40 | wavy distortion of the whole picture |
| `heat` | 0–1 | heat haze (fades in strong wind). `wave`, `wave_scale`, `ripple` still work in the file but are hidden from Settings, and no weather look uses them any more (rain shows as raindrop rings on the ponds); only the `underwater` and `psychedelic` presets do |
| `water` | 0–1 | ponds and lakes in the picture ripple and sparkle (default 0.5) |
| `trees` | 0–1 | tree crowns sway in the wind; gusts follow the real wind (default 0.5) |
| `hue`, `saturation`, `brightness` | 0–1, 0–2, 0.3–1.7 | colour |
| `glow`, `sweep`, `vignette`, `chroma`, `grain` | 0–1 | bloom, light band, edges, colour fringe, film grain |
| `particles` | | `none snow rain fireflies bokeh dust stars petals` |
| `amount`, `size`, `fall_speed`, `wind`, `color` | | particle look (`fall_speed` < 0 = rise) |
| `lightning` | 0–1 | storm flashes |

### `[images]`: a picture for each part of the day

```toml
[images]
night = '...\cottage-night.png'
dawn  = '...\cottage-dawn.png'
day   = '...\cottage-day.png'
dusk  = '...\cottage-dusk.png'
mode = "auto"          # auto = live time; or dawn | day | dusk | night | "17:30"
dawn_minutes = 60      # dawn picture fully visible this long, centred on sunrise
dusk_minutes = 60      # dusk picture fully visible this long, centred on sunset
timelapse = 0          # 360 / 1440 = fast-forward demo, 0 = off
```

Pictures blend along the real sun: night → dawn → day → dusk → night, with ~1 h fades.
Missing ones fall back to a neighbour (dawn/dusk → day → night → `image`). All are
cropped and scaled to the first one's size, so they should show the **same scene with the
same framing**. The easiest way is to generate the variants from one picture, using it as
the reference.

**Scenes:** keep several sets of 4 pictures and switch between them in one click
(Settings → Pictures: click a scene card; **+ New scene**, Rename, Duplicate, Delete). The
first time you add a scene, the pictures you already had become a scene called
"My pictures". In the file:

```toml
[images]
scene = "Enchanted forest"      # the scene being shown

[scenes.Cottage]
day = 'C:\path\to\cottage-day.png'
night = 'C:\path\to\cottage-night.png'

[scenes."Enchanted forest"]
day = '...'
dawn = '...'
dusk = '...'
night = '...'
```

Without `[scenes]`, or if `scene` names one that doesn't exist, the pictures in `[images]`
are used, as before.

### Pond water and trees in the wind

`water` and `trees` (in `[effects]`) animate the ponds and tree crowns in the picture. Where
they are comes from a **mask**: red = water, cyan = waterfalls, green = tree crowns, blue =
bushes, black = still.

Without a mask nothing moves. Add one per scene: `mask = 'cottage-mask.png'` in `[images]` (or in a `[scenes.<name>]`). Any size with the same shape as the pictures. Make it with an AI
image generator (Settings → Pictures has a ready prompt with a Copy button; attach the Day picture), or paint it
over the Day picture in any paint program. Only pure red / cyan / green / blue count.

The leaves move the way SpriteCook's pixel-art articles describe. When the scene loads, every
crown is cut into **leaf clumps** along the picture's own shading: bright spots are clump
centres, and the darker lines between them are the borders. Each clump then moves as a
cut-out, posed every frame in half-art-pixel steps (the article poses 10 times a second by
whole art pixels, which looked choppy at wallpaper size). Where a clump moves off, the gap
shows what lay just behind it (the leaves next to it, or the background at the outline), so
the canopy never opens a dark crack. Gusts sweep across the scene and each tree
leans on a spring. Clumps in the middle of a crown move about a third as far as those at the
edge, and in still air nothing moves. Big trees (about 40 art px across and more) sway the
article's full amount. Smaller trees and bushes are stiffer for their size and sway less than
in proportion (a tree half as wide about a third as far), so a bush nods gently in a gust
instead of being thrown about. Green patches too small to be a bush (grass tufts,
crops, flowers) stay still on their own. Big green crowns move like oaks; small ones and blue
areas move like bushes (smaller clumps, a quicker spring). `pixel_rows` (Art pixel rows) is
how many art pixels tall the picture is, so movement snaps to its pixel grid.

Waterfalls fall as light bands with a darker shade behind them, sagging and darkening on the
way down and breaking apart near the base, with glints along the lip and foam at the base
(after Slynyrd's pixelblog "Water in Motion"). A fall that runs off the bottom of the picture
shows no splash.

When it rains (rain particles: the rain or storm preset, or live rain), raindrops ring out on
the ponds: a splash pixel growing into flat rings up to 11 × 5 art px that break into dots as
they fade, about half a second each. How many follows how hard it rains, from a few in a
drizzle to about one per 300 art px² of pond in steady rain, more in a storm. The sunny
sparkle on the water mostly goes out in rain.

To check how a mask was cut, `rwall.exe --clumps cut.png` saves a picture with every clump in
its own colour (pale = bush, grey = stays still).

The trees follow the real wind from the live weather (or `wind` in `[effects]` when weather is
off). Strong wind brings bigger gusts and, in a gale, keeps the leaves going between gusts.
Picking rain on the widget blows hard (35 km/h) and a storm as hard as it goes (50 km/h); a
live thunderstorm blows at least 40 km/h, since a forecast gives the mean wind, not its gusts.

### `[light]`: colour of the light

On top of the pictures, a colour grade follows the time of day (blue hour, pink sunrise,
golden hour, orange sunset, purple dusk) and the weather (clouds dull and cool it, fog adds
haze). When a real dawn/dusk picture is showing, the tint adapts to it. When a picture
loads, rwall measures how warm it already is (red against blue). An already-warm sunrise or
sunset picture, as AI generators usually make, gets **no tint**, so it shows exactly as
painted and never turns over-orange. A cool or neutral one gets a gentle 25 % of the tint.
(Measured on an AI dusk picture: before this, the sunset tint pushed red up 12 % and blue
down 22 %. Now it's unchanged.)

```toml
[light]
amount = 1.0            # time-of-day colour, 0 = off
weather_amount = 1.0    # weather's effect on the light, 0 = off

[light.golden]          # override any moment:
tint = "#ff9a3c"        # night blue_dawn sunrise morning midday golden sunset blue_dusk
strength = 0.65
exposure = 1.0
contrast = 1.08
saturation = 1.25
```

### `[tone]`: how dark bad weather gets (Shadows / Highlights)

Bad weather doesn't darken the whole picture evenly. Like Photoshop's Shadows/Highlights,
it pulls down the **bright, sunlit areas** and leaves the shade alone. That reads as
overcast, and the picture stays clear instead of going muddy. At night it does much less,
because the night picture is already dark.

A pixel counts as shadow or highlight by its own brightness **mixed with its
surroundings'**. The surroundings are blurred once per picture and kept in the bloom
texture's spare alpha channel, so the cost per frame is one texture read. Because of this,
a lit window in a dark night scene isn't treated as a highlight and keeps its glow.

```toml
[tone.storm]           # also cloudy, rain, fog, snow (built-in values shown)
shadows = -18          # -100..100  + lifts the dark areas, - deepens them
highlights = -95       # -100..100  - pulls the bright areas down, + boosts them
tone = 90              #    0..100  how far into the midtones they reach
local = 60             #    0..100  0 = judge each pixel alone, 100 = by its surroundings
night = 30             #    0..100  strength at night, in %
```

**Cloud shadows: automatic per picture** (`[light] cloud_shadow_mode = "auto"`, or `on` / `off`):

- **Pictures with little or no sky** (seen from above, like the cottage) get **moving
  cloud-shadow patches**. Soft patches drift with the wind, cover more of the land the cloudier
  it is, and merge into an even dim under full overcast. On top of that comes a light overall
  dim (cloudy `-5 / -30`, rain `-12 / -85`, storm `-18 / -95`, shadows / highlights).
- **Pictures with sky** get **no patches**, because a shadow in the sky looks wrong. They get a
  stronger, even dim instead (cloudy `-15 / -90`, rain `-25 / -100`, storm `-35 / -100`), so
  the overall darkness is about the same.

When a picture loads, rwall finds its open sky (the smooth area joined to the top edge) and
the horizon below it. A scene can mix both kinds, and the switch blends smoothly between its
pictures. If the line is off for a scene, move it with **Sky ends at** on the Pictures page
(`horizon = 40` in `[scenes.<name>]`, % from the top). Fog `0 / -30`, snow `10 / 0`. Colour is
kept: weather greys it only a little (rain −8 %, storm −12 %, half that at night), so the scene
stays colourful and warm windows keep their glow.

The AI prompts on the Pictures page (and `prompts\100-prompts.txt`) ask for a **high top-down
angle with no sky or horizon**, the kind of picture where the moving cloud shadows look best.

Measured on the cottage day picture (average brightness 0–255 / colour), with the
`fireflies` base preset. Patches and an even dim come out about equally dark:

| | Clear | Cloudy 45 % | Cloudy 90 % | Rain | Storm | Fog |
|---|---|---|---|---|---|---|
| with patches (no sky) | 90 / 26 | 79 / 23 | 71 / 20 | 72 / 19 | 62 / 14 | 95 / 15 (grey mist) |
| even (with sky) | 90 / 26 | 79 / 23 | 69 / 20 | 71 / 18 | 60 / 14 | 95 / 15 |

At night all of it is gentler (30 % strength), because the night picture is already dark.

To see a change, save the file (it applies within a second) and click the widget's ⛈ / ☂
chips to preview the look in any weather.

### `[weather]`: real observations + Open-Meteo forecast

Free, no account or API key needed.

**What it's like now** comes from the nearest airport's weather report (METAR, via
aviationweather.gov). These are real observations, updated every 30–60 minutes. For
Phnom Penh that's Techo International (VDTI), 23 km away. Open-Meteo's "current" values
are a forecast model's guess for the current 15 minutes. In the tropics they can be badly
wrong: on 2026-11-04 the default model said thunderstorm while it was only cloudy, and
nine models disagreed between "storm" and "clear". Open-Meteo still supplies the 6-hour
forecast, sunrise/sunset, feels-like and humidity. It's also used for the current weather
when no airport is within `station_max_km` or the latest report is older than
`observation_max_minutes`. The widget shows the source next to the city (`VDTI 16:30` or
`forecast`).

How a report maps to a look:

| Report | Look |
|---|---|
| `TS` thunderstorm at the airport | storm |
| `RA` / `SHRA` / `DZ` rain, showers, drizzle (`-` light, `+` heavy) | rain, at ~1.5 / 4 / 10 mm/h |
| `SN` snow | snow |
| `FG` fog *and* visibility under 1 km (mist `BR` is not fog) | fog |
| `VCSH` / `VCTS` showers or storm *nearby* | cloudy |
| clouds `SCT` / `BKN` / `OVC` (scattered and more) | cloudy |
| clouds `FEW` or none | clear |

```toml
[weather]
enabled = true
city = "Phnom Penh"          # or latitude = / longitude =
check_minutes = 30
min_rain_mm_per_hour = 1.0   # lighter drizzle counts as cloudy (models over-report drizzle)
station = ""                 # "" = nearest airport, an ICAO code like "VDTI", or "off"
station_max_km = 40          # farther than this: use the forecast
observation_max_minutes = 90 # older reports: use the forecast
simulate = "live"            # live | clear | cloudy | rain | storm | fog | snow
# preset for each condition (built-in defaults shown):
clear_day = "sunny"
clear_night = "night"
cloudy = "cloudy"
fog = "fog"
rain = "rain"
snow = "snowfall"
storm = "storm"
```

- **Conditions:** the WMO weather code maps to `clear_day clear_night cloudy fog rain snow storm`.
- **Wind:** the real wind speed sets the particles' `wind` (25 km/h = 1.0).
- **Rain strength:** drops and speed scale with the rain rate, from ~1 mm/h (light) to 8+ mm/h (full preset).
- **Sun times:** sunrise and sunset come from the same request and drive the day timeline.
  Without weather, 06:00 / 18:00 are used.

### `[widget]`

```toml
[widget]
enabled = true
corner = "top-right"     # top-right | top-left | bottom-right | bottom-left
margin = 32
scale = 1.0
monitor = 0
collapsed = false
```

`corner` picks the corner of the screen (also in Settings → Weather widget), kept clear of
the taskbar; top-right unless you pick another. An old `position` line from before 0.7 had
stopped doing anything; on update it becomes `corner`. It shows the temperature, condition, feels like, humidity, wind, chance of rain, the next
6 hours, sunrise and sunset, and the time-of-day and weather controls. It uses the Segoe UI
fonts that come with Windows.

### `[widgets.<id>]`: widget packages

Small programs from the `widgets` folder, drawn on the desktop, e.g. the clock:

```toml
[widgets.clock]
enabled = true
scale = 1.0     # 0.5..3
x = 120         # written when you drag it (leave out: top left)
y = 80
```

Each widget is a folder with a `widget.toml` and a WebAssembly module. It runs sandboxed
(it can only draw and read the time) and its own code decides whether it can be dragged.
How to make one: [`widgets/README.md`](widgets/README.md).

### `[piano]`: a keyboard to learn by ear

A **♪ Piano** tab sits at the bottom centre of the screen. Click it to open a keyboard
(C3–C6 by default). Click a key to hear it; hold the button and slide across the keys to play
each one. The key lights up, and the panel shows the note name and its solfège
(`E4 · Mi`). Middle C (C4) has a blue dot.

- **Open sheet…** opens a `.txt` sheet; **▶ Play** plays it while each key lights up.
- **1×** slows the playback down: 1× → 0.75× → 0.5× → 0.25×.
- **↻ Loop** (on by default) starts the sheet again after one beat of silence, until you press
  **■ Stop**. The panel shows which time through you're on (`loop 3`).
- **Names** hides the note names, so you can test your ear and guess the note before you look.

```toml
[piano]
enabled = true     # show the tab
open = false       # start with the keyboard open
low = "C3"         # lowest / highest key
high = "C6"
volume = 0.8
scale = 1.0
margin = 12
monitor = 0
sheet = 'C:\path\to\sheets\03-twinkle.txt'   # optional: loaded at start
```

Sheet format (see `sheets/` for examples):

```text
title Twinkle Twinkle Little Star
tempo 100                     # beats per minute
C4 C4 G4 G4 | A4 A4 G4:2      # :2 = two beats (default 1; 0.5 or 1/2 also work)
C4+E4+G4:2  R  -:0.5          # + = notes together (chord), R or - = rest
F#3 Bb4 e                     # sharps (#), flats (b), octave 4 if left out
```

`#` at the start of a word begins a comment, and `|` bar lines are ignored.

**Sound.** The piano plays real recordings: the Salamander Grand Piano, a Yamaha C5
recorded by Alexander Holm (CC-BY 3.0). There is one recording every 3 semitones from A0 to
C8, and each note plays the nearest one, re-pitched by at most 1.5 semitones. Letting go
of a key damps the string, except in the top octave and a half, which has no dampers on a
real piano either. To get the recordings (36 MB, 30 WAV files in `piano-samples/`), run:

```bash
node crates/desktop/tools/fetch-piano-samples.mjs     # needs Node 18+ and ffmpeg on PATH
```

rwall looks for `piano-samples` next to `wallpaper.toml`, then in the folders above the exe,
or wherever `[piano] samples = '...'` points. Without it, a built-in piano model is used
instead (stretched overtones, two detuned strings, a hammer thump, a small reverb).

The sound runs only while the keyboard is open. The recordings take about 36 MB of RAM
then, and closing the keyboard frees them and closes the audio device. While it's open, the
mouse is checked every 8 ms so notes start right away.

### Presets

Built-in: `calm snowfall rain fireflies bokeh underwater psychedelic sakura night sunny
cloudy fog storm`. Define your own and use it by name, as `preset = "...."` or for a weather
condition:

```toml
[presets.my_night]
particles = "fireflies"
amount = 90
size = 1.6
color = "#ffe08a"
glow = 0.45
```

Settings are layered in this order: preset → `[effects]` → weather preset → real wind and rain strength.

## How it works

1. **Behind the icons:** `desktop.rs` sends Explorer message `0x052C`, which creates the
   `WorkerW` layer between the wallpaper and the icons, then parents one borderless window
   per monitor to it. On Windows 11 24H2+ the layer is a child of `Progman`, and the
   window is placed just below `SHELLDLL_DefView`. Both layouts are handled.
2. **Each frame** (at `fps`): `grade::light()` turns the shown time and the weather into
   4 picture weights and a colour grade. One uniform buffer goes to the shader, which draws
   the picture pass, an instanced particle pass and, on one monitor, the widget quad.
3. **Every second:** check the config file's modified time (hot reload), collect weather
   readings, check for a fullscreen app.
4. **Input:** the wallpaper never receives mouse messages, so rwall polls the button and
   cursor at the frame rate and only acts when the cursor is over the widget and
   `WindowFromPoint` shows the desktop there.
5. **On exit:** the normal wallpaper is reapplied, so no frozen frame is left behind.

## Tests

```bash
cargo test --release -p rwall -p rwall-settings
```

## Known limits

- Windows only. The taskbar can't be made transparent from here: Windows 11 draws its
  background inside Explorer. Use TranslucentTB or Windhawk alongside rwall.
- Mouse parallax isn't possible, because the desktop icons take the mouse input.
- The piano is behind the desktop icons too: clicking it can also select an icon or start
  a selection box, and it only responds where the desktop is visible.
- The airport is 23 km from the city centre and reports every 30–60 minutes, so a small
  local shower can be missed, or one at the airport can show up for you. Without a nearby
  airport, the Open-Meteo forecast is used, and it often over-reports light drizzle and
  tropical storms (that's what `min_rain_mm_per_hour` is for).
