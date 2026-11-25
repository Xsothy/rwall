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

## Phase 2: theme list and "Add to RWall" (agreed, not started)

- `catalog.json` on the site: themes, widgets, latest version, sizes, sha256, thumbnails,
  `min_version` per item.
- A "Get more" gallery in Settings (Pictures, Widgets) with one-click install.
- A theme pack importer following `apps/site/docs/theme-pack-format.md` (format 1; RWall can't
  import packs yet).
- An `rwall://` link handler registered by the installer, with "Add to RWall" / "Open in RWall"
  buttons on the site.
- Safety: always confirm in the app, download only from `https://s3.lorsothy.app`, validate packs.

## Phase 3: usage numbers and the rest (agreed, not started)

- Usage numbers, asked ONCE at first launch (Yes / No thanks; nothing is sent before an answer),
  plus a Settings switch. Anonymous events go to the existing stats service.
- Real performance numbers on the site.
- Theme uploads with safeguards: a hidden R2 waiting folder that auto-deletes after 14 days unless
  approved, about 30 MB cap, format-1 packs only, a rate limit, owner review.
- A web theme maker with a mask painter (WASM preview), a Settings playground on the web, a widget
  playground (widgets are already wasm and run in wasmi), and one shared source for help text and
  docs.
