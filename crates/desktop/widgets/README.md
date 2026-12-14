# rwall widgets

A widget is a small program that draws itself on the desktop, on top of the wallpaper.
It runs inside rwall in a sandbox (WebAssembly): it can draw, read the time (any time
zone), its own settings and the one feed its widget.toml names, and nothing else: no
files, no other network, no other programs.

## Importing a widget

Settings -> Widgets -> **Import .zip…** or **Import folder…**. The zip may hold the
widget files at its root or in one folder. It is checked (widget.toml, the module) and
copied to the widgets folder; importing one that is already there updates it.
**Remove widget** deletes it and its settings.

To share yours: zip the folder holding `widget.toml` and `widget.wasm` (the source is optional).

## Internet time

PCs with a wrong clock (dead CMOS battery, Windows time sync broken or blocked) still show
the right time: rwall asks NTP servers (time.cloudflare.com, time.google.com, pool.ntp.org,
time.windows.com; UDP 123) every 30 minutes how far the PC clock is off, falling back to
the `Date` header of an HTTPS site when UDP is blocked. Every time a widget reads
(`time`, `utc_ms`, `zone`) is corrected by that. Windows' own clock is not changed.
Offsets of other time zones come from timeapi.io (else worldtimeapi.org), are checked every
hour and kept in `nettime-zones.txt` next to the settings file for offline starts.
Lines starting with `time:` in rwall.log say what happened.

## A widget is a folder

```
widgets/
  clock/              <- the folder name is the widget's id
    widget.toml       <- what it is
    widget.wasm       <- its code (WebAssembly module)
    src/...           <- its source (optional, not read by rwall)
```

### widget.toml

```toml
name = "Clock"                       # shown in Settings
description = "Time and date."       # shown in Settings
version = "1.0.0"
author = "you"
api = 2                              # the interface below; rwall refuses newer ones
entry = "widget.wasm"                # default
draggable = true                     # only used when the module has no `hit` export

# settings shown in Settings -> Widgets, saved to [widgets.<id>].<key> (api 2)
[[settings]]
key = "zones"
label = "Other time zones"
type = "zones"                       # text | switch | select (with options = [...]) | zones
default = "Europe/London, America/New_York"
help = "Shown under the clock."
```

The widget reads a setting with `setting` (below); when the file doesn't set it, it gets
the `default` from here.

### A feed (api 3)

```toml
[feed]
url = "https://example.com/my-data"   # https only; fixed here, the widget can't change it
key_setting = "key"                   # optional: this setting's value is sent as
                                      # Authorization: Bearer <value>
minutes = 10                          # how often (default 15)
```

rwall fetches the URL on its own thread (at most 16 KB, as text) and fetches again at once
when the key setting changes. The widget reads the last good answer with `feed` and how the
last fetch went with `feed_status`.

**api 4: a picture and a link.** When the feed's text has `key=value` lines, two of them mean
something to rwall:

```
image=/widget/island/round.jpg    # a picture rwall downloads for the widget (feed_image)
link=/tree                        # the page a click may open in the browser (open_link)
```

Both must be plain paths on the feed's own site (`/...`, no `//`, `..` or `?`); rwall puts the
feed's `https://host` in front, so a feed can never send the widget, or the user, elsewhere.
The picture (JPEG, PNG, WebP; at most 2 MB and 2048 px a side) is fetched again only when the
path changes, so serve a changed picture under a new name. It is kept in memory only: after a
restart the widget draws without it until the feed has been read.

### Turning it on: wallpaper.toml

Settings -> Widgets does this. By hand:

```toml
[widgets.clock]       # the folder name
enabled = true
scale = 1.0           # size, 0.5..3 (on top of the screen's own scaling)
x = 120               # where it is, in screen pixels; written when you drag it
y = 80                # (leave both out: top left of the main screen)
```

## The interface (api 5; api 1 to 4 widgets still run)

Plain WebAssembly: any language that compiles to a `wasm32` module works (Rust, C, Zig,
AssemblyScript, ...). Units are **design pixels**: rwall multiplies them by the screen's
scaling and `scale`, so a widget never needs to know the DPI. Colours are one `i32`,
`0xRRGGBBAA` (alpha 255 = solid).

### What the widget exports

| export | signature | |
|---|---|---|
| `memory` | memory | required |
| `draw` | `() -> i32` | required. Draw everything (see imports). Returns how many ms until it wants to draw again; `0` or less = only after a click. |
| `init` | `()` | optional, called once after loading |
| `hit` | `(x: f32, y: f32) -> i32` | optional. The mouse went down at (x, y) in the widget: `0` = not mine (nothing happens), `1` = drag the widget, `2` = a click (rwall calls `click`), `3` = **api 5:** resize drag (rwall calls `resize` as you drag and saves `w`/`h`), `4` = **api 5:** pointer capture (rwall calls `pointer(0/1/2, x, y)` for down/move/up). Without it, `draggable` in widget.toml decides. |
| `click` | `(x: f32, y: f32)` | optional. Called for `hit` = 2, then the widget is drawn again. |
| `resize` | `(w: f32, h: f32)` | **api 5.** Optional. Called while resizing (`hit` = 3) with the new design size. |
| `pointer` | `(kind: i32, x: f32, y: f32)` | **api 5.** Optional. Called for `hit` = 4: `kind` is `0` (down), `1` (move), or `2` (up). |
| `toggle` | `()` | **api 5.** Optional. Called when the widget's toggle hotkey fires (e.g. `Ctrl+Alt+P` for `piano`). |

So **whether a widget can be dragged is up to its code**: a clock can say `1` everywhere,
a player only on its title bar, a fixed overlay never.

### What rwall provides (import module `"rwall"`)

| import | signature | |
|---|---|---|
| `size` | `(w: f32, h: f32)` | the widget's size; call first in `draw` (default 100 x 100) |
| `rect` | `(x, y, w, h, radius: f32, rgba: i32)` | filled rectangle, rounded corners |
| `circle` | `(cx, cy, r: f32, rgba: i32)` | filled circle |
| `ring` | `(cx, cy, r, width: f32, rgba: i32)` | circle outline |
| `line` | `(x1, y1, x2, y2, width: f32, rgba: i32)` | line with round ends |
| `text` | `(ptr, len: i32, x, y, px: f32, rgba, align, weight: i32)` | UTF-8 text from memory. `y` is the baseline. `align`: 0 left, 1 centre, 2 right of `x`. `weight`: 0 regular, 1 semibold (Segoe UI). |
| `text_width` | `(ptr, len: i32, px: f32, weight: i32) -> f32` | width the text would take |
| `time` | `(ptr: i32)` | writes the local time (internet-corrected) as 8 `i32`: year, month (1-12), day, hour, minute, second, millisecond, weekday (0 = Sunday) |
| `log` | `(ptr, len: i32)` | a line in rwall.log |
| `utc_ms` | `() -> f64` | **api 2.** Internet-corrected UTC, ms since 1970 |
| `zone` | `(name_ptr, name_len, out_ptr: i32) -> i32` | **api 2.** Time in a zone: writes 9 `i32` (the 8 of `time`, then the UTC offset in minutes). `name`: an IANA name (`Asia/Tokyo`), `UTC+7` / `GMT-3:30`, or empty = Windows' zone. Returns 1, or 0 while rwall is still looking the zone up (draw "loading", ask again next draw). |
| `sync` | `(out_ptr: i32)` | **api 2.** Writes 3 `i32`: state (0 = not synced yet, PC clock; 1 = internet time; 2 = synced before, last check failed), how far the PC clock is off in ms (+ = slow), seconds since the last good check (-1 = never) |
| `feed` | `(out_ptr, cap: i32) -> i32` | **api 3.** The last good feed body into `out`, at most `cap` bytes. Returns its full length, -1 while there is none. |
| `feed_image` | `(x, y, w, h, radius: f32) -> i32` | **api 4.** Draws the feed's `image=` picture filling the box (cut to fit, like CSS `object-fit: cover`), corners rounded. Returns 1, or 0 when there is no picture (yet): draw something else. With `w` or `h` 0 it only answers whether there is one (to lay out the widget before drawing). |
| `open_link` | `() -> i32` | **api 4.** Opens the feed's `link=` page in the default browser. Works only inside `click`; returns 1 if it opened, else 0. |
| `feed_status` | `() -> i32` | **api 3.** 0 = not fetched yet, 1 = ok, 2 = last fetch failed (`feed` has the older answer), 3 = the key was refused (401/403), 4 = no key set |
| `setting` | `(key_ptr, key_len, out_ptr, cap: i32) -> i32` | **api 2.** The widget's `[widgets.<id>].<key>` as text (lists joined with commas, `true`/`false`, numbers) into `out`, at most `cap` bytes. Returns its full length, -1 if not set and no default. |
| `bounds` | `(out_ptr: i32)` | **api 5.** Writes saved `[widgets.<id>]` `w` and `h` as 2 `f32`s (`0.0` if unset). |
| `store_read` | `(out_ptr, cap: i32) -> i32` | **api 5.** Reads this instance's sandboxed UTF-8 store (`widgets-data/<id>.txt`, max 64 KB) into `out`. Returns full length, or -1 if empty. |
| `store_write` | `(ptr, len: i32) -> i32` | **api 5.** Saves this instance's sandboxed UTF-8 store (max 64 KB). Returns 1 on success, else 0. |
| `edit_store` | `() -> i32` | **api 5.** Inside `click` only: opens RWall's focused note/todo editor window for this instance's store. |
| `spawn_copy` | `() -> i32` | **api 5.** Inside `click` only (when `multiple = true` in `widget.toml`): creates a new desktop instance of this widget (`[widgets.<id>-2]` with `package = "<id>"`). |
| `close_self` | `() -> i32` | **api 5.** Inside `click` only (when `multiple = true` in `widget.toml`): closes/removes this instance. |
| `note_on` | `(midi: i32, volume: f32)` | **api 5.** Plays piano note `midi` (0–127) at `volume` (0–1) using `piano-samples` (or the built-in piano synth). |
| `note_off` | `(midi: i32)` | **api 5.** Releases piano note `midi`. |
| `audio_stop` | `()` | **api 5.** Closes the piano audio device and frees sample memory until the next `note_on`. |
| `pick_text_file` | `() -> i32` | **api 5.** Inside `click` only: opens the user's native file dialog for a UTF-8 text file (max 64 KB). |
| `picked_file` | `(out, cap, name, name_cap: i32) -> i32` | **api 5.** Reads the file picked via `pick_text_file`: `-1` while open, `0` if cancelled/none, else content length. |

Everything is drawn on a transparent canvas, in order, anti-aliased.

### Limits

A call that runs too long (an endless loop) or a module that asks for more than 16 MB of
memory is stopped, and the widget is switched off with a line in rwall.log saying why.

## Making one

See `clock/`: a Rust crate. Build it with

```
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

and copy `target/wasm32-unknown-unknown/release/clock.wasm` to `widget.wasm`.
rwall picks up a changed widget the next time its settings change or it restarts.
