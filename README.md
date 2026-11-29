# RWall

A lightweight live wallpaper for Windows, built on top of a plain wallpaper, with Rust for
performance. One repo for the engine, the Windows app, the website and the services around it.

```
rwall/
├── Cargo.toml              Rust workspace
├── crates/
│   ├── core/               rwall-core: everything that decides how a scene looks — config and
│   │                       presets, weather looks, light and colour grade, leaves (sway), water
│   │                       mask (motion), sky, the renderer and shader.wgsl. No window, desktop,
│   │                       sound or video code. Live weather is behind the `net` feature.
│   ├── web/                rwall-web: the core in a browser <canvas> (WebAssembly; WebGPU, with
│   │                       WebGL2 as the fallback)
│   └── desktop/            rwall.exe: the wallpaper itself, with the files it ships (bundled
│                           pictures, piano sheets, widgets, sounds). See its README.
├── apps/
│   ├── settings/           rwall Settings (Tauri 2 + Svelte), the Settings window
│   ├── site/               rwall.lorsothy.app (TanStack Start, prerendered). Its try pages
│   │                       (/themes/<id>/try) run crates/web, built by the site's own build.
│   └── web-preview/        a bare local test page for crates/web
├── installer/              Inno Setup script and build-setup.cmd
├── docs/                   plans
└── server/stats/           the site's anonymous usage events (Node + Drizzle + Postgres)
```

The Windows app moved here from `Workspace\Tools\wallpaper` on 2026-11-21. That folder is kept
as the old copy; build and edit here. One engine: `crates/desktop` and `apps/settings` use
`crates/core` for config and presets, light, sky, leaves, water, live weather and (the desktop
app only) the renderer, like `crates/web`. Settings turns the core's `render` feature off, so it
has no GPU code. The desktop-only files Settings still borrows from `crates/desktop` with
`#[path]` (doc, desktop, ambience, synth, video, widget, widgetpack, piano) stay for now.

## Commands

| What | Command |
|---|---|
| Check the core for Windows and the browser | `cargo check -p rwall-core` and `cargo check -p rwall-core --target wasm32-unknown-unknown` |
| Test the Windows app and Settings | `npm --prefix apps/settings run build` once, then `cargo test -p rwall -p rwall-settings -p rwall-core` |
| Build the installer to `installer/output` | `installer\build-setup.cmd` |
| Run the site locally (builds the engine first) | `npm run site:dev` |
| Build the site (engine, pages, 404) to `apps/site/dist/client` | `npm run site:build` |
| Bare engine test page | `node apps/web-preview/build.mjs`, then `node apps/web-preview/serve.mjs` |

Building the engine for the browser needs Rust's `wasm32-unknown-unknown` target and
`wasm-bindgen-cli` at the version in `Cargo.lock` (`apps/site/scripts/build-wasm.mjs` checks it
and says what to install). Building the installer needs Node and ffmpeg (for the piano
recordings, fetched once into `crates/desktop/piano-samples`) and Inno Setup 6
(`winget install JRSoftware.InnoSetup`).

Never run a test build of `rwall.exe` without `--settings`: starting it replaces the running
wallpaper, and `--quit` stops whichever one is running.

Deploying the site, the theme packs on R2 and the stats service: see `apps/site/README.md`.

## Download

Get the Windows installer from [rwall.lorsothy.app](https://rwall.lorsothy.app) or
[GitHub Releases](https://github.com/Xsothy/rwall/releases). Windows releases use free code
signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org): see the [code signing policy](CODE_SIGNING_POLICY.md).
Until the first signed release, Windows may warn about the installer.

## Licence

RWall is open source. You may use it under any one of these licences, whichever suits you:
the [MIT licence](LICENSE-MIT), the [Apache License 2.0](LICENSE-APACHE) or the
[GNU GPL 3.0](LICENSE-GPL) (SPDX: `MIT OR Apache-2.0 OR GPL-3.0-only`). Material by other people keeps its own
terms: the built-in sounds are public domain or CC0 (`crates/desktop/sounds/SOURCES.md`), the
Salamander Grand Piano recordings that the installer build downloads are CC BY 3.0, the fonts
are under the SIL Open Font License, and the site's Sources & credits list the rest.
