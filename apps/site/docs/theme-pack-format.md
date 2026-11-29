# RWall theme pack format (format = 1)

A theme pack is one RWall scene, meaning its four time-of-day pictures plus an optional
mask, in a single zip file. RWall imports packs since 0.9.0 (Settings > Get more, or the "Add to RWall" button on the site). This spec is for
that importer (`crates/packs`), for `scripts/build-themes.mjs`, which writes the packs on this site, and for
Settings → Pictures → **Export theme…** (`export_theme_pack` in `crates/packs`), which writes a pack from one
of your scenes. **Import theme…** on the same page adds a pack from a file, with the same checks as Get more.

## File name

`rwall-theme-<id>-<version>.zip`, for example `rwall-theme-retro-1.0.0.zip`.

## Zip layout

Every file sits at the zip root. There are no folders.

| File                     | Required | Notes |
|--------------------------|----------|-------|
| `theme.toml`             | yes      | Described below. |
| `day.<ext>`              | yes      | `<ext>` is `png` or `jpg` (the original format is kept). |
| `dawn.<ext>`             | no       | Recommended. |
| `dusk.<ext>`             | no       | Recommended. |
| `night.<ext>`            | no       | Recommended. |
| `mask.png` or `mask.jpg` | no       | PNG preferred (JPEG works: RWall judges each colour by how much it stands out, so compression noise is fine). Red = water, cyan = waterfalls, green = tree crowns, blue = bushes, black = still. Without it, nothing moves. |

Any other file makes the pack invalid.

**Why only `day` is required:** RWall needs no particular picture, because missing ones fall
back to a neighbour (dawn/dusk → day → night → `image`, see the RWall README). Format 1 still
requires `day`, so every pack has the picture that the fallback chain and the mask prompt
rely on. All packs on this site ship all four pictures.

RWall crops and scales every picture to the size of the first one, so the pictures should
show the same scene with the same framing. The mask can be any size with the same shape
(aspect ratio). For example, Retro's mask is 1672×941 while its pictures are 2560×1440.

## theme.toml

```toml
format = 1                      # integer, required; this spec

[theme]
id = "retro"                    # string, required: [a-z0-9-]+, the same as in the file name
name = "Retro"                  # string, required: the scene name shown in RWall
author = "RWall"                # string, required
version = "1.0.0"               # string, required: x.y.z, the same as in the file name

[scene]
day = "day.jpg"                 # string, required: a file name at the zip root
dawn = "dawn.jpg"               # string, optional
dusk = "dusk.jpg"               # string, optional
night = "night.jpg"             # string, optional
mask = "mask.png"               # string, optional (mask.png or mask.jpg)
horizon = 40                    # number, optional: where the sky ends, % from the top
pixel_rows = 270                # number, optional: art pixels in the picture's height
```

Packs leave out `horizon` and `pixel_rows` unless the value is known. When `horizon` is
missing, RWall finds the horizon in each picture by itself. When `pixel_rows` is missing,
RWall's own setting is used (default 270).

### Path rules

- Values under `[scene]` are bare file names relative to the zip root: no `/`, no `\`, no `..`.
- Each value must name a file that is in the zip. Each file in the zip (other than
  `theme.toml`) must be named by exactly one key.

## Mapping onto wallpaper.toml

| theme.toml          | wallpaper.toml |
|---------------------|----------------|
| `[theme] name`      | the scene key: `[scenes."<name>"]` |
| `[scene] day`, `dawn`, `dusk`, `night`, `mask` | the same keys in `[scenes."<name>"]`, written as the full path of the installed file |
| `[scene] horizon`   | `horizon` in `[scenes."<name>"]` (% from the top; RWall clamps it to 0..90) |
| `[scene] pixel_rows`| `[effects] pixel_rows`. **This is not a scene key in RWall today.** It is global, so applying it changes every scene. An importer should only set it after asking, or skip it. |
| `format`, `[theme] id`, `author`, `version` | not written; the importer may keep them for updates |

Write paths in wallpaper.toml as single-quoted TOML literal strings, so Windows backslashes
need no escaping (`'C:\...\day.png'`). RWall's default config writes its scene paths the same way. If the
scene name already exists, the importer should ask before replacing it, or add a suffix.
Optionally, it can switch to the new scene with `[images] scene = "<name>"`.

### Install folder (suggestion only)

Unpack each pack into its own folder, for example `<RWall config folder>\themes\<id>\`.
RWall resolves relative paths against the folder that holds `wallpaper.toml` (its default
scene uses `'default-pictures\retro-day.jpg'`). That means `'themes\<id>\day.png'` would
also work. Full paths are the safer default.

## Validation

An importer must reject the pack when any of these is true:

- `format` is missing or isn't `1`. A future format bumps this number. Fields that only
  add to format 1 can be ignored by older readers.
- `[theme] id`, `name`, `author`, `version` or `[scene] day` is missing, or the wrong type.
- A `[scene]` file name breaks the path rules, or names a file that is missing from the zip.
- The zip holds a file that is not in the layout table, or a folder.
- A picture can't be decoded.

It should only warn when:

- a picture has a different size from `day` (RWall still scales it, but the framing may be off);
- the mask has a different aspect ratio from `day`;
- `horizon` is outside 0..90 (RWall clamps it), or `pixel_rows` is outside 60..2000 (the
  engine clamps it to that range).

## Worked example

`rwall-theme-turquoise-lake-sanctuary-1.0.0.zip` contains:

```text
theme.toml
dawn.png
day.png
dusk.png
night.png
mask.png
```

Its `theme.toml`:

```toml
format = 1

[theme]
id = "turquoise-lake-sanctuary"
name = "Turquoise lake sanctuary"
author = "RWall"
version = "1.0.0"

[scene]
day = "day.png"
dawn = "dawn.png"
dusk = "dusk.png"
night = "night.png"
mask = "mask.png"
```

After it is installed to `C:\path\to\themes\turquoise-lake-sanctuary\`
(an example path), the importer adds this to wallpaper.toml:

```toml
[scenes."Turquoise lake sanctuary"]
day = 'C:\path\to\themes\turquoise-lake-sanctuary\day.png'
dawn = 'C:\path\to\themes\turquoise-lake-sanctuary\dawn.png'
dusk = 'C:\path\to\themes\turquoise-lake-sanctuary\dusk.png'
night = 'C:\path\to\themes\turquoise-lake-sanctuary\night.png'
mask = 'C:\path\to\themes\turquoise-lake-sanctuary\mask.png'
```

To show it straight away, it also sets `[images] scene = "Turquoise lake sanctuary"`.
