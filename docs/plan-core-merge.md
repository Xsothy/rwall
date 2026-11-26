# Plan: one core for the desktop app, Settings and the web

Owner asked on 2026-11-23: desktop and web must use the same core package. Start AFTER the
0.8.0 update-system work is done (it edits the same files).

## Today

- `crates/core` (rwall-core) is used by `crates/web` (the site's live preview).
- `crates/desktop` (rwall.exe) still has its own copies of `config.rs`, `gpu.rs`, `grade.rs`,
  `motion.rs`, `piano.rs`, `sky.rs`, `sway.rs`, `weather.rs`, `shader.wgsl`.
- `apps/settings` borrows some of those copies with `#[path]`.

Differences found 2026-11-21: core's `gpu.rs` is generic over the window type and async
(`Gpu::<W>::from_surfaces(instance, targets)` instead of `Gpu::new(Vec<Arc<Window>>)`); live
weather is behind core's `net` feature; core's `piano.rs` only has `parse_note` (the keyboard
stays in desktop); core makes `builtin_preset_names`, `moment_defaults` public and adds
`config::load_str`; the lightning timing moved to core's `flash.rs`. `motion.rs`, `sky.rs`,
`sway.rs`, `shader.wgsl` are identical.

## Steps

1. Bring any desktop-only changes made since 2026-11-20 into core first (diff each file;
   e.g. the 0.8.0 `[updates]` setting in `config.rs`). Keep core building for wasm32
   (`cargo check -p rwall-core --target wasm32-unknown-unknown`) and the site's try pages working.
2. `crates/desktop` depends on `rwall-core` (features `net`) and deletes its copies; `main.rs`,
   `record.rs`, `settings.rs`, `widget.rs` etc. use `rwall_core::…`. Create surfaces from the
   winit windows and call `pollster::block_on(Gpu::from_surfaces(..))`, DX12-only instance as
   before (keeps ~100 MB RAM saving).
3. `apps/settings` depends on `rwall-core` instead of `#[path]` for those modules. It must not
   pull the renderer in: put `gpu` behind a default-on core feature (e.g. `render`) and use
   `default-features = false` in Settings. Desktop-only borrowed modules (doc, desktop,
   ambience, synth, video, widget, widgetpack) can stay `#[path]` for now, or move into a
   small shared crate.
4. Same behaviour, proven: all tests pass (`cargo test -p rwall -p rwall-settings -p rwall-core
   -p rwall-update`, site build). Render check without touching the owner's wallpaper:
   `rwall.exe --record` (renders to a file and exits before the single-instance code) with the
   same config, before and after: frames must match. Never run rwall.exe with no flag,
   `--quit` or `--help`.
5. Update READMEs (root, crates/desktop) and memory.

## Done (2026-11-26)

Desktop and Settings now use `crates/core` (rwall-core). Nothing was committed.

**Now from core:** `config` (with the `[updates]` template text, `updates_enabled`, the
piano-samples search), `grade`, `sky`, `sway`, `motion`, `weather` (live weather, `net`
feature, on in both apps), `flash` (lightning timing), `gpu` + `shader.wgsl` (desktop only), and
`piano::parse_note`. The desktop copies of these files are deleted. `main.rs` (desktop and
Settings) has `use rwall_core::config;` etc., so `crate::config::…` in the other files still
works. The renderer is behind core's new default `render` feature; Settings uses
`default-features = false`, and `cargo tree` shows no wgpu in Settings. The desktop makes the
DX12-only instance itself (`dx12_instance()` in `main.rs`, also used by `--record`) and calls
`pollster::block_on(Gpu::from_surfaces(..))`. A few core functions became `pub` because the
desktop and Settings call them (`find_preset`, `scene_pictures`, `grade::TONES`, `gpu::bloom`).
`bytemuck` and `naga` left the desktop's Cargo.toml (they were only for gpu).

**Still duplicated or still borrowed:**
- Settings still borrows `doc`, `desktop`, `ambience`, `synth`, `video`, `widget`,
  `widgetpack` and `piano` from `crates/desktop` with `#[path]`. They are desktop-only (sound,
  video, Win32, panels) and use `crate::config` etc., so moving them needs a new small shared
  crate. Not part of this step.
- `piano.rs` (keyboard, sheets) stays in the desktop; only `parse_note` is in core. Its old
  `notes` test stays in the desktop and the same asserts are now also in core.
- Nothing else is duplicated: the old `piano.rs` copy of `parse_note` is a `pub use`.

**Tests** (`cargo test -p rwall -p rwall-settings -p rwall-core`, plus `-p rwall-update`):

| | before | after |
|---|---|---|
| rwall | 81 passed, 9 ignored | 56 passed, 9 ignored |
| rwall-settings | 55 passed, 7 ignored | 43 passed, 7 ignored |
| rwall-core | 21 passed | 26 passed |
| rwall-update | – | 23 passed |

(The brief said 72 and 43 before; the repo had grown to 81 and 55 when I started.) No test was
lost: every removed test was a copy of one already in core (same names, checked against git
HEAD), and the lightning test moved into core's `flash.rs`. rwall lost 25 copies (config 2,
grade 5, sky 1, motion 2, sway 9, weather 3, gpu 2, lightning 1); Settings lost 12 (config 2,
grade 5, sky 1, weather 3, lightning 1). Core gained the weather tests (they run now that
`net` is on), the lightning test and a `parse_note` test.
`cargo build -p rwall-web --target wasm32-unknown-unknown` and `cargo check -p rwall-core
--no-default-features` pass after every module; release builds of `rwall` and `rwall-settings`
pass. The site's own build (`npm run site:build`) was not run.

**`--record` comparison:** before and after, with a copy of the test config in a scratch folder
(not the owner's), 640x360, 3 s at 30 fps: storm at dusk, clear day, snow at 23:00, and day
with no weather look (rain, lightning, water and leaves on). The decoded frames
of all 4 clips (360 frames) are identical (checked with ffmpeg `framemd5`). The mp4 files
themselves differ in bytes between any two runs, even of the same build, so the frames are
the fair test. No difference to report.

The owner's installed RWall (`AppData\Local\Programs\rwall`) was never touched or stopped; only
`--record` was run, and Settings was only run through its tests.
