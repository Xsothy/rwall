# Plan: RWall on Linux

Owner asked for Linux support on 2026-11-23. Start after 0.8.0 ships (the update system is
being built in `crates/desktop`, `apps/settings` and `installer/` right now).

## What already works on Linux

- `crates/core`: the scene, renderer and shader (wgpu runs on Vulkan, and on OpenGL as a
  fallback). It already runs in browsers through `crates/web`.
- `apps/settings`: Tauri 2 runs on Linux (WebKitGTK).
- Live weather (ureq) and widgets (wasmi) are plain Rust.

## What is Windows-only today

| Part | Windows code | Linux replacement |
|---|---|---|
| Sit behind the desktop icons | `desktop.rs` (WorkerW / Progman) | X11: a window with `_NET_WM_WINDOW_TYPE_DESKTOP`, below everything. Wayland: `wlr-layer-shell` background layer (KDE, Sway, Hyprland, Cosmic). GNOME has no layer-shell: show a clear message, or fall back to a still picture via `gsettings` |
| Clicks on the widget / piano | polls the cursor + `WindowFromPoint` | Layer-shell / X11 desktop windows get input directly when no icons cover them; many Linux desktops have no icons at all |
| Pause when fullscreen / covered | Win32 window checks | X11: `_NET_ACTIVE_WINDOW` + fullscreen state; Wayland: not available everywhere, keep it simple |
| Sound (piano, rain, thunder) | waveOut | `cpal` (ALSA / PulseAudio / PipeWire), also works on Windows |
| Video wallpapers | Media Foundation | GStreamer, or leave out at first |
| Put the normal wallpaper back on exit | `SystemParametersInfo` | not needed with a separate window |
| Start with login | HKCU Run value | `~/.config/autostart/rwall.desktop` |
| Single instance / `--quit` | find our window | a lock file + a local socket, or `$XDG_RUNTIME_DIR/rwall.pid` |
| Settings borrows `desktop.rs` etc. via `#[path]` | — | split OS code behind `cfg(windows)` / `cfg(target_os = "linux")` |
| Installer + updates | Inno Setup, silent `.exe` | AppImage (one file, runs on most distros) + a `.deb`; updates replace the AppImage after the same signed `latest.json` check (add a `linux` entry to the file; readers ignore unknown fields, so 0.8.0 is safe) |
| Notifications | WinRT toast | `notify-rust` (freedesktop notifications) |

## Steps

1. **Use `crates/core` in rwall.exe** (remove the duplicated engine modules from
   `crates/desktop`). Needed before any other system. Test on Windows that nothing changes.
2. **Split OS code**: a `platform` module with one file per system (`windows.rs`, `linux.rs`)
   for: desktop surface, input, fullscreen check, startup, single instance, notifications.
   Move sound to `cpal` for both.
3. **Linux surface**: X11 first (works on most desktops, including GNOME on X11), then Wayland
   layer-shell (`smithay-client-toolkit`). GNOME on Wayland: say plainly it isn't supported yet.
4. **Settings on Linux**: build the Tauri app, hide Windows-only rows (video, Start with
   Windows becomes Start at login).
5. **Packaging**: AppImage + `.deb`, built by a CI runner (GitHub Actions `ubuntu-latest`),
   since building on this Windows PC is awkward. Add to `downloads.ts` and the site.
6. **Updates on Linux**: extend `latest.json` with a `linux` block (URL, size, sha256), same
   signature.
7. **Test** on a real Linux machine or VM: Ubuntu (GNOME), Fedora/KDE (Wayland), one X11 desktop.

## Effort (rough)

Step 1: 1–2 days. Steps 2–4: about a week. Packaging + updates: 2–3 days. Plus testing on
real desktops, which needs a Linux PC or VM.

## Owner's answers (2026-11-23)

- **Target: Ubuntu** (GNOME, Wayland by default). This is the hard case: GNOME has no
  layer-shell. So the main path for Ubuntu is a **small GNOME Shell extension shipped with
  RWall** that places RWall's window in the background layer, below the desktop icons (the
  approach the Hanabi live-wallpaper extension uses). Fallback: the "Ubuntu on Xorg" session
  with an X11 desktop-type window. KDE/Sway layer-shell support comes later.
- GNOME extensions often need small fixes after each big Ubuntu/GNOME release (April and
  October). Budget for that.
- **Testing:** final checks on a friend's Ubuntu PC. For everyday tests, add a free Ubuntu VM
  on the owner's PC (Hyper-V or VirtualBox); graphics are slow there but fine for checking
  behaviour.
- Still open: OK to build the Linux files with GitHub Actions?

So step 3 becomes: GNOME Shell extension (Ubuntu default) first, X11 second, layer-shell later.
