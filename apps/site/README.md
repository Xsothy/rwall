# RWall site

A small static website about **RWall** (Rust Wallpaper), a live wallpaper engine for Windows.
RWall uses a Rust + wgpu engine and a Tauri/Svelte settings app. The site has:

| Page | What it shows |
|---|---|
| `/` | A short home page: `#top` hero (plain picture vs live slider), `#light` four numbers, `#features` cards that open each walkthrough, `#origin` a four-step summary, `#install` three steps and "Attach a theme", then cards for the latest release, themes and widgets |
| `/features` | Every feature with its walkthrough (each at `#<slug>`, its steps folded in "How it works and how it was built") |
| `/origin` | The story as a scroll timeline (each step at its chapter id, with links to sources, release notes and walkthroughs), then `#sources`, `#trials`, `#ideas` and `#credits` |
| `/releases` | Every version, newest first: download, the first changelog lines, a link to its page |
| `/releases/<version>` | One page per version: big download, a **kickstart** (download, run, open the settings, try what's new), the full release notes, what shipped in it, previous/next version |
| `/themes` | Theme gallery (each time of day and the mask), pack downloads, the owner's Telegram for theme ideas, `#attach` attaching a theme, and the pack format |
| `/widgets` | The widget system (add-ons on top of the live wallpaper, added in Settings → Widgets), the widget list (the Clock first), making your own |

The home page sends old section links on to their new place (`/#piano` → `/features#piano`,
`/#trials` → `/origin#trials`, `/#theme` → `/themes#attach`). The host redirects the older pages:
`/features/<slug>` → `/features#<slug>` (`/features/clock-and-screens` → `/features#widgets`),
`/journey` → `/origin#trials`, `/ideas` → `/origin#ideas`, `/install` → `/#install`.

The header links to Features, Origin, Install (`/#install`), Releases, Themes and Widgets, plus a
download button for the latest version. Every section heading has a `#` anchor link.

It is built with TanStack Start (React) and Vite. Every page is prerendered to plain HTML, so
the output is a folder of static files that any static host can serve. There is no UI kit, and
the only runtime dependencies are React, TanStack Router/Start and two self-hosted fonts.

## Run, build, preview

Node 22.12 or newer.

```bash
npm install
npm run dev         # dev server on http://localhost:3000
npm run typecheck   # tsc --noEmit over the whole project
npm run build       # prerenders every page into dist/client
npm run preview     # serves dist/client on http://localhost:4173 like a static host
```

The build output is **`dist/client/`**. It contains one `index.html` per route
(`releases/<version>/index.html`, `widgets/index.html`, …) plus `404.html`. Upload that folder
as it is, and never `dist/server/`: that holds build internals, including local file paths. Unknown paths should be answered with `404.html`. Most static hosts do this
automatically, and `npm run preview` does too.

All links assume the site sits at the domain root (`/`). Hosting under a sub-path (for example
a GitHub Pages project site) would need a base path set in `vite.config.ts` and the router.

## Where the content lives

Pages never hold content. Everything comes from data files in `src/content/`. Those files
follow the types in [`src/content/types.ts`](src/content/types.ts), and `npm run typecheck`
fails if a file does not match them.

| File | Holds |
|---|---|
| `site.ts` | Name, tagline, pitch, performance numbers |
| `features.ts` | The feature walkthroughs (`Feature[]`), shown on the home page in this order |
| `journey.ts` | The trials-and-fixes entries (`JourneyEntry[]`), in the home page's story |
| `sources.ts` | Sources (`Source[]`), credits (`Credit[]`), and licence links (`creditLicenseUrls`) |
| `releases.ts` | Every release, newest first (`Release[]`), with its kickstart steps |
| `themes.ts` | The theme gallery (`Theme[]`) |
| `widgets.ts` | The widget list (`Widget[]`) and the texts of `/widgets` |
| `install.ts` | The home page's install section: installing RWall and attaching a theme in rwall Settings |
| `downloads.ts` | **Every download URL**, for installers, theme packs and widget packs |

Media lives under `public/` and is referenced by its path from the site root:

- `public/media/features/` holds feature clips and stills.
- `public/media/journey/` holds journey clips and stills.
- `public/themes/<id>/{dawn,day,dusk,night}.webp` holds the theme thumbnails.

Media on the home page loads lazily: only the hero clip and poster load up front, other posters
load when they come near the screen, clips play only while on screen, and media inside a folded
walkthrough loads when it is opened.

Clips are H.264 MP4 files (at most 1280 px wide, about 2.5 MB at most), each with a `.webp`
poster of the same name. Stills are `.webp`. Every media entry records its real `width` and
`height`. If a screenshot is still missing, use `{ kind: 'todo', alt, note }`. The site shows a
clearly marked "Screenshot to add" box for it, never a fake image.

### How-tos: Settings first, the file folded away

Every how-to on the site (walkthrough steps, the install and attach-a-theme steps, `/widgets`,
the release kickstarts) leads with the **rwall Settings** way: the page and the control names
exactly as the settings app shows them, e.g. **Settings → Pictures → + New scene**,
**Choose mask…**, **Settings → Widgets → Import .zip…**, **Settings → Weather widget → Screen**.
Check every name in the settings app's source (`engine/settings-app/src/lib/schema.js` for pages,
groups and labels; `Pictures.svelte`, `Group.svelte`, `Row.svelte` for buttons) and say
"(Advanced)" when the setting only shows in Advanced mode. If something can only be done in the
file, say so plainly ("only in `wallpaper.toml`"); never invent a setting.

Config snippets never show open in the main flow. A `CodeBlock` (see `types.ts`) takes:

| Field | |
|---|---|
| `lang`, `text` | the snippet |
| `summary` | the label of the fold it sits in, e.g. `'Advanced: edit wallpaper.toml directly'` (exported as `ADV_TOML` from `features.ts`), `'Advanced: widget.toml'`, or `'Sheet file format'` for a file format |
| `open` | `true` starts the fold open; leave it out (closed) for config |

A block without `summary` renders open, with no fold: keep that for things that are not
settings, such as the widget folder layout and the build commands on `/widgets`.
Text in steps can use `` `code` ``, `**bold**` and links to the site's own pages written
`[text](/path)`.

### Add a release

1. In `src/content/releases.ts`, add an entry at the **top** of the list with `version`,
   `date` (ISO, or `null`), an optional `title`, `file: 'rwall-setup-<version>.exe'`,
   `sizeBytes`, and the changelog in `sections` (plus optional `intro`, `outro` and `note`).
   Keep the changelog in the owner's words, but write the app's name as "RWall".
   A line with sub-points is written as `{ text, items: [...] }`.
2. Add its **kickstart**: `kickstart: [...]`, two to five short "try what's new" steps written
   only from that version's own changelog (where to click in rwall Settings, what to look at). Use `[]` for a
   release that only fixes things; the page then says there is nothing new to try. The rest of
   the kickstart (download, run the installer, open **rwall Settings**) is written by the page.
   When an `outro` line says updating keeps the settings, the kickstart shows it as a note.
   Optionally add `installNote`, the "Run it" step for that installer (what it installs and
   where), only once it is checked against that installer; without it the page just says to
   run the installer.
3. In `src/content/downloads.ts`, add `installer('<version>')` to the table.
4. Upload the installer to the download host. Do not commit `.exe` files.

`/releases/<version>` is prerendered for every entry (see `vite.config.ts`). The highest version
is shown as "latest" on the home page and `/releases`. Its page lists the features whose `since`
and the journey entries whose `version` match it.

### Add a theme

1. Add the theme to the list in `scripts/build-themes.mjs` (its id, name, version and source
   pictures), then run `npm run themes` (see below).
2. Add a `Theme` to `src/content/themes.ts`. Take the sizes and resolutions from
   `release/themes/summary.json`.
3. In `src/content/downloads.ts`, add `themePack('<id>', '<version>')`.
4. Upload `release/themes/rwall-theme-<id>-<version>.zip` to the download host.

### Add a feature walkthrough

1. Add a `Feature` to `src/content/features.ts`. It needs a `slug`, `title`, `summary`, a
   `cover` media and `steps`. Optional fields are `since`, `sourceIds` and `interactive`.
   It appears on the home page at `/#<slug>`, in list order; its steps sit in the folded
   "How it works and how it was built". The slug must not clash with another id on the home
   page (section ids, journey slugs, `sources`, `trials`, `ideas`, `credits`, `theme`, …).
2. Put its media in `public/media/features/`.
3. To make the build check for the new slug, add it to `expectedSlugs` in `vite.config.ts`.

The widget system's walkthrough has the slug `widgets` (`/#widgets`; it was `clock-and-screens`
before, and `/features/clock-and-screens` should redirect to `/#widgets`). So no other element on
the home page may use the id `widgets`.

### Add a widget

1. Add the widget to `LIST` in `scripts/build-widgets.mjs` (its folder name in RWall's
   `widgets/`), then run `npm run widgets` (see below).
2. Add a `Widget` to `src/content/widgets.ts`: copy `name`, `description`, `version`,
   `draggable` and the `[[settings]]` from its `widget.toml`, and take `file` and `sizeBytes`
   from `release/widgets/summary.json`. Set `bundled: true` only if the RWall installer ships it.
3. In `src/content/downloads.ts`, add `widgetPack('<id>', '<version>')`. Until the pack is
   uploaded, wrap it as `notUploaded(widgetPack(...))` so the page shows "coming soon".
4. Upload `release/widgets/rwall-widget-<id>-<version>.zip` to the download host.

### Add a source or credit

Add a `Source` to `sources` in `src/content/sources.ts`:

- `status: 'used'` means it shaped a shipped feature.
- `'idea'` means it is not built yet.
- `'to-add'` is a slot to fill later, with `url: null`.

Link it to features with `featureSlugs`, and from a feature with `sourceIds`. The source with
id `origin` is shown first in the home page's story, highlighted. Credits go in `credits`. A licence link
goes in `creditLicenseUrls`, keyed by the credit id. Never add a source you cannot point to.

## Theme packs

```bash
npm run themes      # = node scripts/build-themes.mjs
```

The script reads each theme's source pictures (paths relative to your home folder) and writes:

- `public/themes/<id>/<slot>.webp`: 960 px thumbnails (committed)
- `release/themes/rwall-theme-<id>-<version>.zip`: the packs (gitignored, uploaded to the host)
- `release/themes/summary.json`: sizes and resolutions for `themes.ts`

It needs ffmpeg/ffprobe. The script looks in `$FFMPEG` / `$FFPROBE` first, then the WinGet
install, then `PATH`. The output is reproducible: rerunning it gives byte-identical zips.

Both pack scripts share the zip writer in `scripts/lib/zip.mjs`.

The format of a pack (file name, `theme.toml`, pictures, mask) is specified in
[`docs/theme-pack-format.md`](docs/theme-pack-format.md). The `/themes` page also shows it.

## Widget packs

```bash
npm run widgets     # = node scripts/build-widgets.mjs
```

It zips `widget.toml`, `widget.wasm`, `Cargo.toml` and `src/` of each widget in RWall's
`widgets/` folder (never `target/` or `Cargo.lock`) into
`release/widgets/rwall-widget-<id>-<version>.zip`, and writes `release/widgets/summary.json`.
The files sit in one folder named after the widget's id (`clock/…`): RWall names a widget
imported from a zip with loose files after the zip file, so this keeps the id `clock` and makes a
re-import update it. The output is reproducible.

## Download links

**Every** download URL is built in [`src/content/downloads.ts`](src/content/downloads.ts).
`HOST` is the download host (`https://s3.lorsothy.app`); files live under `rwall/installers/`,
`rwall/themes/` and `rwall/widgets/`. Setting `HOST` to `null` makes every download button show
"Link coming soon". To change it:

- set `HOST` to another base URL (the file's comments list the URL shapes);
- adjust the per-file paths if your tags or object keys differ;
- or give a single file a full-URL override.

No page builds a URL by itself.

## Usage events (stats)

The site counts a few anonymous events into Postgres, to be shown on a page later:

| Event | When | `target` / `detail` |
|---|---|---|
| `page_view` | every page shown (first load and each in-site navigation) | — (`referrer`: where the visit came from: the linking site's host, a `?ref=`/`?utm_source=` tag, or `facebook.com`/`linkedin.com`/`t.me` read from their click ids or in-app browser) |
| `theme_view` | a theme card was at least half on screen for a second | theme id |
| `theme_slot` | someone switched a theme preview to dawn/day/dusk/night/mask | theme id / slot |
| `theme_try` | a theme's live preview (`/themes/<id>/try`) started drawing, once per page view | theme id |
| `download` | a download button was clicked (installer, theme or widget pack) | file name / `installer`, `theme` or `widget` |

The browser side is [`src/lib/track.ts`](src/lib/track.ts): it sends events with `sendBeacon` to
`/api/e` on the site's own host. It stores no cookie and sends nothing personal: a random id
kept only in that tab (`sessionStorage`) groups one visit's events. Nothing is sent from dev, from
localhost, or when the browser has Do Not Track or Global Privacy Control turned on.

The server side is [`server/stats/`](../../server/stats/) at the repo root: a small Node service in TypeScript (Node
22.18+ runs the `.ts` files directly, no build step) that validates each event and inserts one row
into the `events` table with **Drizzle ORM** (`drizzle-orm` + `pg`). The IP address and user agent
are never stored; the country comes from Cloudflare's `CF-IPCountry` header, the device class
(phone/tablet/desktop) from the user agent. Requests from obvious bots are dropped.

| File | |
|---|---|
| `src/schema.ts` | the database: `events` table, `event_type` and `device` enums, views `daily`, `totals` and `theme_stats` (per theme: views, tries, downloads) |
| `src/server.ts` | the collector (`POST /api/e`) |
| `src/db.ts` | the Drizzle client (local socket, peer auth) |
| `src/migrate.ts` | applies `drizzle/` migrations |
| `drizzle/` | migrations generated by drizzle-kit (committed) |

To change the database: edit `src/schema.ts`, run `npm run db:generate` in `server/stats` (repo root) (writes
a new SQL file to `drizzle/`, no database needed), review it, then deploy and migrate.

On gsap it runs as:

- the systemd unit `rwall-stats` (`rwall-stats.service`), as the system user `rwall_stats`,
  from `/opt/rwall-stats`, listening on `127.0.0.1:8177`;
- the Postgres 16 database `rwall_stats`, owned by role `rwall_stats` (peer auth over the local
  socket, no password); Drizzle records applied migrations in `drizzle.__drizzle_migrations`;
- nginx: `location = /api/e` in the site's server block proxies to it, rate-limited by the zone in
  `/etc/nginx/conf.d/rwall-stats.conf` (both shown in the repo root's `server/stats/nginx.conf`).

```bash
ssh gsap 'sudo -u postgres psql -d rwall_stats -c "select * from totals order by events desc"'
ssh gsap 'sudo -u postgres psql -d rwall_stats -c "select * from theme_stats order by tries desc"'
```

To deploy a new version: copy `package.json`, `package-lock.json`, `src/` and `drizzle/` to
`/opt/rwall-stats`, run `sudo npm ci --omit=dev` there, then
`sudo -u rwall_stats node src/migrate.ts` and `sudo systemctl restart rwall-stats`.

## Update check endpoint

The app's anonymous update check fetches `/update/latest.json` and `/update/latest.json.sig`
(no query, User-Agent `RWall`, plain GET). nginx serves these static files with:

```nginx
location ^~ /update/ {
    access_log off;
    expires 5m;
}
```

Both files are written and signed only at release time, from the repo root:
`node scripts/release.mjs manifest` then `node scripts/release.mjs sign --key <file>`
(see `docs/release-checklist.md`). They are committed and deployed with the site. The prebuild
(`scripts/check-update-manifest.mjs`) only checks them: it fails the build if `latest.json` is
unsigned or its signature is wrong, so an ordinary deploy needs no key. The URL
`/update/latest.json` must never change: every installed RWall since 0.8.0 reads it.

## Rules for this repo

- Never commit `.exe` files, theme packs or widget packs. `release/` and `dist/` are gitignored.
- Never invent a source, number, date or quote. If something is unknown, leave it out or mark
  it `TODO(owner)`.
- No personal details on the site, and no local paths containing a user name.
