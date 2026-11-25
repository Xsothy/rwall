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
