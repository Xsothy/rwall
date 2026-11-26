# Update system (0.8.0): handover notes and decisions

Plan: `docs/plan-app-site.md`. This file records what is already done and the design decided
so far (2026-11-21/23). Build Phase 1 from here.

## Done

- Desktop app copied into the monorepo from `Workspace\Tools\wallpaper` (left untouched as the
  old copy; never run git there):
  - `crates/desktop` = rwall.exe (+ `default-pictures/`, `sheets/`, `widgets/`, `sounds/`,
    `tools/`, `piano-samples/` (gitignored, 31 files copied locally), app `README.md`).
  - `apps/settings` = Tauri 2 + Svelte Settings. Borrows `crates/desktop/src/*.rs` via
    `#[path = "../../../../crates/desktop/src/x.rs"]`.
  - `installer/rwall.iss` + `build-setup.cmd`, paths updated (exes from `target\release`).
  - Workspace members: core, web, desktop, update, apps/settings/src-tauri. Desktop and Settings
    use `version.workspace = true`; `version` removed from `tauri.conf.json` (Tauri falls back
    to the Cargo version: verify on the built exe).
  - Cargo.lock merged so every desktop library is at the version 0.7.0 used (tauri 2.12.5,
    winit 0.30.13, eframe 0.31.1, wasmi 2.0.0, wgpu 24.0.5, wasm-bindgen 0.2.130).
  - Tests pass: `npm --prefix apps/settings ci && npm --prefix apps/settings run build`, then
    `cargo test -p rwall -p rwall-settings` → 72 + 43 passed.
  - `build-setup.cmd` no longer quits/kills the installed RWall: it only refuses to build if
    `target\release\rwall.exe` / `rwall-settings.exe` is running (checked by opening for append).
- `crates/update` (rwall-update) exists as an empty crate, already a workspace member.
- Site, for people on old versions (2026-11-24):
  - `apps/site/src/components/UpdateBanner.tsx`: `UpdateBanner` ("Already have RWall? Install
    <newest> over it. Your settings stay." + "From now on RWall tells you about updates." only
    when the newest is >= 0.8.0) on `/releases` and every `/releases/<version>` page;
    `OldVersionNotice` ("This is an old version. The newest is X →", links to
    `/releases/<newest>`) at the top of release pages older than the newest. Newest =
    `releases[0]` in `src/content/releases.ts`.
  - Helpers in `src/lib/releases.ts`: `tellsAboutUpdates(v)`, `isOlderThan(v, newest)`
    (numeric compare via `compareVersions`). The site has no test runner; checked with
    assertions through vite's `ssrLoadModule`, plus typecheck and a full build.
  - Styles `.update-banner`, `.old-version` in `src/styles.css` (site tokens, both themes).
- `docs/release-checklist.md` written (version → build/prepare/manifest/sign/verify → R2 as a
  new file → site deploy → Telegram; first-time key + nginx; fix forward; spare-PC test).
- `docs/signing-key-setup.md` rewritten for the current `release.mjs`: `keygen --out <file>`
  required (no default path; `Documents` is a git folder, so the old default would be refused),
  passphrase >= 12 chars, `--passphrase-file`, backup, lost/leaked key.

- Installer fixes after 0.8.0 (2026-11-26, ship in 0.8.1). The 0.8.0 installer had them wrong:
  - `FreshInstall` looked for `{{6C2D…}_is1` (the doubled brace is only unescaped in
    `[Setup]`), so every install counted as fresh. Installing 0.8.0 over 0.7.0 therefore turned
    "Start with Windows" back on.
  - `/WHATSNEW=1` was looked up as `//WHATSNEW=`, so it never opened What's new.
  - The TEST build wrote and removed the real `rwall` Run value. It now uses `rwall-test` and
    its own valid GUID.
  - All three are checked with the TEST installer: fresh install, startup off, update with
    `/WHATSNEW=1`, uninstall. The real Run value stayed unchanged.

## Safety (must keep)

- Never run a test `rwall.exe` with no flag (it replaces the owner's running wallpaper), never
  `--quit` (stops whichever is running), never `--help` (starts it). Settings can be tested
  with a copied wallpaper.toml (see memory note on WEBVIEW2 user data folder + CDP).
- Never run the real installer: `PrepareToInstall` runs `rwall.exe --quit` and
  `taskkill /IM rwall.exe /IM rwall-settings.exe`. To test the installer, build a TEST variant
  (`ISCC /DTEST`) with another AppId/AppName/dir, no `--quit`, no taskkill by image name,
  registry writes to a harmless test key, stub exes that log their arguments.
- Node: the default `node` on PATH is not accessible. Use
  `C:\Users\Sothy\.config\herd\bin\nvm\node-v22.23.2-win-x64` (has npm). Cargo is in
  `%USERPROFILE%\.cargo\bin`.
- Ask the owner before: deploy, R2 upload, installing over their RWall, git push, commit.

## Decided design

**Signing (tested 2026-11-21):** Ed25519 in minisign format. A Node script signs with Node's
built-in crypto: secret key = passphrase-encrypted PKCS#8 PEM (`generateKeyPairSync('ed25519')`,
`cipher: 'aes-256-cbc'`), public key file = minisign format
(`untrusted comment: minisign public key <ID>` + base64("Ed" ‖ keyid 8 B ‖ pk 32 B)), signature
= minisign "ED" prehashed: sig = Ed25519(BLAKE2b-512(file)) (`createHash('blake2b512')`), global
sig = Ed25519(sig ‖ trusted comment). Rust verifies with `minisign-verify` 0.2.5 (zero deps).
Scratch proof: Node-made signature verified in Rust, tampered file refused.
- Public key: `crates/update/keys/rwall-update.pub`, read by Rust (`include_str!`) and by the
  site check. Until the owner makes the real key it holds a placeholder and verification
  refuses everything; the release script refuses to build a release with the placeholder.
- Private key: with the owner, offline + backed up, never in git. **Ask the owner where.**
  Passphrase via `request_secret` (delivery file) or the owner types it.
- Test vectors (test-only key, may be committed): `crates/update/tests/data/`.

**latest.json (schema 1)** — committed at `apps/site/public/update/latest.json` +
`latest.json.sig`, written and signed only at release time (so ordinary site deploys need no
key). Site prebuild verifies the signature (fail if invalid) and warns if it doesn't match the
newest entry in `releases.ts`.
```json
{ "schema": 1, "version": "0.8.0", "date": "2026-11-28", "title": "…",
  "notes": ["first 3 changelog items"], "tips": ["kickstart steps"],
  "release_url": "https://rwall.lorsothy.app/releases/0.8.0",
  "installer_url": "https://s3.lorsothy.app/rwall/installers/rwall-setup-0.8.0.exe",
  "size": 35123456, "sha256": "64 hex", "min_supported": "0.5.0", "message": "…" }
```
Required: schema(=1), version, release_url, installer_url, size, sha256. Readers ignore unknown
fields. Rust validates: x.y.z version, release_url on `https://rwall.lorsothy.app/`,
installer_url on `https://s3.lorsothy.app/` ending `.exe`, size ≤ 200 MB, json ≤ 64 KiB.
Source: `releases.ts` newest entry (`version`, `date`, `title`, `sections` items, `kickstart`,
`file`, `sizeBytes`; add `sha256?`, `minSupported?`, `updateMessage?` to the `Release` type) and
`downloadUrl(file)` from `downloads.ts`.

**Requests send nothing about the user:** plain GET of the two URLs, no query, User-Agent
`RWall` (no version). nginx: `location ^~ /update/ { access_log off; expires 5m; }`.

**State file:** `rwall-state.json` next to wallpaper.toml, atomic write (temp + rename), bad
file = defaults: `update.{last_check, last_attempt, latest (cached manifest, display only),
skipped, remind_after, notified}`. The update button always fetches a fresh signed manifest.

**Setting:** wallpaper.toml `[updates] check = true` (config.rs struct + TEMPLATE; old versions
ignore unknown keys: verify). Settings row on a new "Updates" page.

**rules:** check due 24 h after last success, retry 1 h after a failure; wallpaper's first
check ~4 min after start. Toast once per version (`notified`), buttons Update / Later.
Banner + widget dot when newer, not skipped and now ≥ remind_after. Later = 7 days. Skip =
until the next version. `min_supported` above current → stronger text, ignores Later, never
blocks.

**rwall-update crate API (suggested):** `Version` + compare; `Manifest`;
`verify_signed(json, sig)` / `verify_signed_with(json, sig, pubkey)`; `fetch_latest()` /
`fetch_latest_from(urls, key)`; `State::{path_for, load, save}`; `offer()`, `should_notify()`,
`due()`; `download(manifest, dir, progress, cancel)` checking size + sha256; `launch_installer
(path, whatsnew)` → detached, `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART [/WHATSNEW=1]
/LOG=<temp>`. Shared constant `AUMID = "dev.sothy.rwall"`. Test fetch/download with a local
TcpListener server.

**Settings:** commands `update_status`, `update_check`, `update_later`, `update_skip`,
`update_install` (thread, emits progress events, then starts the installer and exits),
`open_link` (allow only rwall.lorsothy.app / s3.lorsothy.app). Network only on the Rust side
(CSP). Checks on open (if on, ≥1 h since last attempt) and on "Check now". Args `--page updates`,
`--update-now` (from the toast), `--page whatsnew` (shows cached manifest tips/notes when its
version = current, else a link to the release page). Failure → run nothing, link to the site.

**rwall.exe:** daily check thread, WinRT toast (windows crate 0.58 + UI_Notifications,
Data_Xml_Dom features; in-process Activated handler; Update → `rwall-settings.exe <cfg> --page
updates --update-now`; Later → remind_after), dot on the weather widget, click dot → Settings
updates page. Toast failure = silent (dot and banner still work).

**Installer:** startup task only on fresh install (`Check:` uninstall key
`HKCU\…\Uninstall\{6C2D1B6E-6A43-4C1E-9E5A-1F0B7E2C4A11}_is1` absent) + an unconditional
`ValueType: none; Flags: uninsdeletevalue` entry so uninstall always removes the Run value;
desktop icon task fresh-install only too. `skipifsilent` on the interactive postinstall
entries; in silent mode restart the wallpaper only if it was running (detect in
`PrepareToInstall`, e.g. `FindWindowByClassName` with rwall's window class from desktop.rs);
`--settings whatsnew` only with `/WHATSNEW=1`; `DeinitializeSetup` restarts the wallpaper if
it was running and the install failed. `AppUserModelID: "dev.sothy.rwall"` on the Start-menu
"rwall Settings" shortcut. `[UninstallDelete]` `rwall-state.json`.

**Version:** `scripts/version.mjs [x.y.z]` sets/checks root Cargo.toml workspace version,
apps/settings package.json + package-lock.json, rwall.iss `AppVersion`, Cargo.lock workspace
entries, and adds a `releases.ts` skeleton entry. build-setup.cmd runs the check first.

**Release:** `scripts/release.mjs keygen | prepare | sign | verify`; checklist in
`docs/release-checklist.md`.

**Site:** banner on the download page / releases list ("Already have RWall? Install 0.8.0 over
it, your settings stay. From now on RWall tells you about updates."), old release pages say
"This is an old version. The newest is X →". Another chat edits the home page slider: don't
touch the home page files.
