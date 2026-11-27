# Plan: connect the RWall app with the website

Agreed with the owner on 2026-11-21. Phase 1 ships as **RWall 0.8.0**.

The app may talk to the server (rwall.lorsothy.app and the R2 downloads at s3.lorsothy.app):
update check, What's new, and later the theme and widget list and "Add to RWall" links.

## Rules for all phases

- **Privacy:** anonymous only. No IP stored, no cookies, respect DNT/GPC.
- **The update check sends nothing about the user:** no version, no ID, nothing in the URL. It
  downloads one public file and compares on the PC. nginx has `access_log off` for that file,
  like `/api/e`.
- **Never break old installs:**
  - Never remove or rename a setting or preset without keeping the old name working. `config.rs`
    ignores unknown keys, but a removed preset makes `load()` fail with `unknown preset`.
  - Readers of `latest.json` (and later `catalog.json`) ignore unknown fields.
  - `https://rwall.lorsothy.app/update/latest.json` never moves.
- **Keep every old download on R2.** Never overwrite or delete an old installer or pack. A bad
  release is fixed forward with a new version.
- **Ask the owner before:** deploying the site, uploading to R2, installing over the owner's own
  RWall, pushing to GitHub, committing.

## What was checked (2026-11-21)

**Installer (`installer/rwall.iss`)**
- Stable `AppId`, `PrivilegesRequired=lowest`, per-user `{localappdata}\Programs\rwall`: a silent
  update needs no admin prompt.
- `PrepareToInstall` runs `rwall.exe --quit`, then kills anything left.
- `wallpaper.toml` is not in `[Files]`, so settings survive upgrades and uninstalls.
- All 8 versions (0.1.1 to 0.7.0) were installers. The 0.2.0 notes already talk about updating
  over an older copy.

**Two installer bugs (fixed in 0.8.0)**
1. `[Registry]` writes the HKCU `Run` value `rwall` with `Tasks: startup`, and Inno remembers the
   tasks from the last install. So an upgrade turns "Start with Windows" back on for people who
   switched it off in Settings (`desktop::set_startup_for` uses the same value).
   Fix: only write it on a fresh install, or keep the user's current state.
2. The `[Run]` postinstall entries have no `skipifsilent`, so a silent update would also open
   Settings. Fix: restart the wallpaper; open Settings only when the update was started from
   Settings (on a What's new page).

**The version is typed in 5 places**
`engine/Cargo.toml`, `settings-app/src-tauri/Cargo.toml`, `settings-app/src-tauri/tauri.conf.json`,
`settings-app/package.json`, `installer/rwall.iss` (`#define AppVersion`). One script sets them
all, plus the site's `apps/site/src/content/releases.ts` entry.

**Code facts the plan relies on**
- No update code exists anywhere yet. People on 0.7.0 or older can only be told outside the app
  (Telegram, the website).
- Widgets: `widgetpack.rs` refuses a widget whose `api` is above `API` (2), with a clear message.
- The Settings window's CSP is `connect-src 'self' ipc: http://ipc.localhost`, so all network
  calls happen on the Rust side (`ureq` is already a dependency of `settings-app/src-tauri`).
- Settings can open on a page with `--page <name>` (`start_page` in
  `settings-app/src-tauri/src/main.rs`), and `rwall.exe --settings` launches it.

## Phase 1: 0.8.0, the "bridge" release

1. **Installer fixes:** the two bugs above. A silent run must work:
   `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`.
2. **One version source:** the bump script above.
3. **Site update file:** the site build writes `https://rwall.lorsothy.app/update/latest.json`
   from `releases.ts` and `downloads.ts`:
   - `schema: 1`, `version`, `date`, `notes` (first changelog lines), release page URL,
     installer URL (R2), `size`, `sha256`, `min_supported` (optional), `message` (optional).
   - Short cache time. Readers ignore unknown fields.
4. **Signing:** `latest.json` is signed with an Ed25519 key, minisign style (`latest.json.sig`
   next to it). RWall has the public key built in and refuses anything unsigned or wrong.
   - The private key stays with the owner: offline, backed up, never in git.
   - Losing it means no more updates (every installed RWall only trusts that key).
   - Leaking it means someone could push a fake update.
5. **Update check in RWall (Rust)**
   - The wallpaper checks once a day, a few minutes after start (not at boot). Settings checks
     when it opens and on a "Check now" button.
   - Versions compare as numbers (0.10.0 is newer than 0.9.0).
   - Last check, skipped version and remind-after live in a separate state file next to
     `wallpaper.toml`.
   - Settings switch "Check for updates" (on by default), plus "You have X, the newest is Y".
6. **Telling people, without nagging**
   - One Windows notification per new version, with Update / Later (the Start-menu shortcut gets
     an AppUserModelID in Inno so toasts work).
   - A banner in Settings: version, 2-3 changelog lines, Update now / Release notes / Skip this
     version.
   - A small dot on the weather widget.
   - Later = quiet for 7 days. Skip = quiet until the next version.
   - `min_supported` gives a stronger message but never blocks the app.
7. **One-click update**
   - Download the installer to temp with progress. Check size, sha256 and the signature, then run
     it silently.
   - The wallpaper restarts. Settings reopens on a What's new page with that version's tips.
   - On any failure: run nothing, show a link to the website download.
8. **Site, for people on old versions**
   - Banner: "Already have RWall? Install 0.8.0 over it, your settings stay. From now on RWall
     tells you about updates."
   - Old release pages say "This is an old version. The newest is X →".
9. **Release checklist** (`docs/release-checklist.md`), in this order:
   1. Bump the version.
   2. Build, take the sha256, sign.
   3. Upload the installer to R2 as a NEW file.
   4. Deploy the site.
   5. The owner posts on Telegram.

## Next: snow that settles (winter look) (planned 2026-11-27, not started)

Idea from SpriteCook's "2D pixel art snow and ice" (2026-11-25):
https://www.spritecook.ai/blog/2d-pixel-art-snow-and-ice. Today RWall only has falling snow
(`particles = "snow"`). This adds snow that builds up on the ground, trees and roofs, and a pond
that freezes. It goes in `crates/core`, so the website's live preview and the app get it at the
same time.

How the article does it:
- **Bake once, switch in hard steps.** At load, each pixel gets a stage number and a snow tone.
  The shader only compares it with the current stage. A stage switches on in one frame and never
  fades, because a fade looks like a filter.
- **Ground, 4 stages:** small clusters (about 2% of the ground), then bigger clusters (about 7%),
  then most open ground (about 49%), then the rest. Edges are rough, with loose pixels and some
  holes left for the next stage. Sheltered spots (under trees, dark ground) come last.
- **Snow tones:** five cold tones (#546088 to #f8faff) taken from the ground's own brightness,
  so the grass and stone texture still shows through.
- **Caps on tree crowns, bushes, rocks and roofs:** only on lit tops. Big trees about 4 to 5
  rows deep, bushes and rocks about 3. The dark outline stays, and snow never goes on shaded
  sides, which looks like mould.
- **Winter colour grade:** colours slowly turn greyer and bluer as the stages come in, and the
  shadows turn blue.
- **Frozen pond:** the ice grows in from the shore, using a still copy of the water so ripples
  stop under it. It gets a light rim, two glare lines, a few cracks, and then snow on the ice.
- **Timing:** ground and trees use separate, uneven times, so it doesn't sound like a clock
  tick. In the clip, snow starts settling after about 5 s and is fully settled by about 15 s.

How it fits RWall:
- The scene masks already mark water (red), tree crowns (green) and bushes (blue), and
  `motion.rs` already knows each water pixel's distance from the shore. The ground is the
  black, "still" part of the mask.
- When the weather is snow (live or simulated), snow builds up over a few minutes, not
  15 s. When the snow stops, it stays for a while and then melts in reverse stages.
- A setting: `[effects] settle_snow = true` (new key; old config files keep working).
- Night: the snow tones dim with the scene, like the water glints do now.

Website:
- A "Snow" button on `/themes/<id>/try` that runs the whole build-up in about 15 s.
- A short before/after clip (summer and winter, same scene) on the features page and in the
  release notes.

Checks: stage 1 under 3% of the ground; the pond and paths never get ground snow; each stage
switches in exactly one frame; the `--record` frames for scenes without snow are unchanged;
the wasm build size and the phone frame rate stay about the same.

Decided by the owner (2026-11-27):
- **Speed:** in the app, snow builds up over a few minutes, not 15 s. The website's "Snow"
  button stays fast (about 15 s).
- **Only in snowy scenes:** snow settles and the pond freezes only when the look is snow
  (live snow weather, or snow picked by hand). Never in rain, sun or fog.
- **Live weather sets how far it goes:**
  - How hard it snows sets how many ground and tree stages appear: light snow stops at stage 1
    or 2, and heavy snow reaches stage 4.
  - How cold it is sets the pond: above 0 °C it stays open water, a little below 0 °C only an
    ice rim forms at the shore, and well below 0 °C (about −5 °C or colder) the pond freezes over
    and then gets snow on top.
  - Snow picked by hand (`simulate = "snow"`, or the website button) uses heavy snow and
    −5 °C, so the full effect shows.
  - The exact limits are to be tuned when it is built. Write them in one place in `crates/core`
    so they are easy to change.

## Also planned: one picture, four times of day (added 2026-11-27, not started)

Idea from SpriteCook's "Pixel art day and night cycle with a color lookup table":
https://www.spritecook.ai/blog/pixel-art-day-night-cycle-color-lookup-table (already listed as
an idea in the site's `sources.ts`, id `one-picture-four-times`).
- Goal: the user adds only the Day picture, and RWall makes dawn, dusk and night from it with
  colour lookup tables (each colour swapped one for one, so pixel art stays crisp).
- The user's own four pictures still work and take priority over the made ones.
- In `crates/core`, so the site's live preview and theme maker can use it too.
- Read the article in full before planning the details.

## Phase 2: theme list and "Add to RWall" (built for 0.9.0)

What was built:

- **`catalog.json`** at `https://rwall.lorsothy.app/catalog.json`, schema 1. The site build
  writes it (`apps/site/scripts/write-catalog.mjs`, run after `vite build`) from `themes.ts`,
  `widgets.ts` and `downloads.ts`. Items: `id, name, author, version, blurb, file, url, size,
  sha256, thumb, min_version` (every item has `min_version` 0.9.0). The build FAILS when a pack
  has no url, size or sha256, or when a url or thumbnail breaks the host rules (urls under
  `https://s3.lorsothy.app/rwall/themes/` or `/widgets/`, ending `.zip`, no `? # %`; thumb on
  `https://rwall.lorsothy.app/`; size at most 64 MB; id `[a-z0-9-]{1,64}`; no duplicate ids;
  file at most 256 KiB). The same check also runs in `prebuild`, so a bad catalog stops early.
  The rules match `crates/packs/src/catalog.rs`, which refuses the whole file on any bad item.
- **sha256** of every pack, in `themes.ts` / `widgets.ts` (optional `sha256` field).
  `npm run hash-packs` (in `apps/site`) downloads each pack from its public URL with a plain
  GET, checks the size equals `sizeBytes`, and writes the hash. An entry that already has a hash
  is re-checked: a changed online file fails the script (packs are never overwritten).
- **"Add to RWall"** buttons (`rwall://add/theme/<id>`, `rwall://add/widget/<id>`) on every
  theme card, theme live-preview page and widget card, beside Download, with the line "Needs
  RWall 0.9.0 or newer. Or download the zip." The link holds only the kind and the id.
- **The app** (crate `crates/packs`, Settings "Get more", the `rwall://` handler): fetches the
  catalog only when the Get more page opens, always shows a confirm card, downloads only from
  the allow-listed host, checks size and sha256, validates the pack, then installs.
- **Roadmap**: "A theme list inside RWall" shows "Done in 0.9.0" (anchor `#later-0` kept).
- nginx needs no rule for `catalog.json` (`access_log` may stay).

Decisions kept: the catalog is not signed (packs are data and sandboxed wasm, not programs);
integrity is HTTPS, the host allow-list, the sha256, strict validation and the user's
confirmation. Widget thumbnail: the clock uses the Settings widgets screenshot until it has its
own picture (`thumb` in `widgets.ts`).

## Phase 3: usage numbers and the rest (agreed, not started)

- Usage numbers, asked ONCE at first launch (Yes / No thanks; nothing is sent before an answer),
  plus a Settings switch. Anonymous events go to the existing stats service.
- Real performance numbers on the site.
- Theme uploads with safeguards: a hidden R2 waiting folder that auto-deletes after 14 days unless
  approved, about 30 MB cap, format-1 packs only, a rate limit, owner review.
- A web theme maker with a mask painter (WASM preview), a Settings playground on the web, a widget
  playground (widgets are already wasm and run in wasmi), and one shared source for help text and
  docs.
