# Release checklist

How to ship a new RWall version. Do the steps in this order. Run every command from the repo
root (`Workspace\rwall`), in a terminal where `node` and `cargo` work.

`x.y.z` below is the new version, for example `0.8.1`.

## The very first time only

1. **Make the signing key.** Follow `docs/signing-key-setup.md`. Without it you can't sign
   `latest.json`, and the site build refuses to ship it unsigned.
2. **Set up code signing**: SignPath (free, in GitHub Actions) or your own certificate, see
   `docs/code-signing.md`. Without it Windows warns everyone who downloads the installer, and
   `prepare` refuses it.
3. **Add the nginx block on the server** before the first 0.8.0 goes out. In the
   `rwall.lorsothy.app` server block:

   ```nginx
   location ^~ /update/ {
       access_log off;
       expires 5m;
   }
   ```

   Then `sudo nginx -t` and `sudo systemctl reload nginx`. `access_log off` keeps the update
   check anonymous (no log line per PC). `expires 5m` lets a new version reach people quickly.

## Every release

### 1. Set the version

```bat
node scripts\version.mjs x.y.z
```

This sets `x.y.z` in Cargo.toml, Cargo.lock, the Settings package files and `installer\rwall.iss`.
It also adds a draft `x.y.z` entry at the top of `apps\site\src\content\releases.ts`, and an
`installer('x.y.z')` line to `apps\site\src\content\downloads.ts`.

Now fill the `TODO(release)` lines in the new `releases.ts` entry:

- `date`: the day it ships.
- `title`: the headline from your release post.
- `sections`: the changelog, in your own words. The first 3 lines also show in the app's update
  banner, so make them the most important ones.
- `kickstart`: a few "try what's new" tips. The app shows them on its What's new page.
- Optional: `minSupported: 'a.b.c'` (versions below it get a stronger "please update" message,
  never blocked) and `updateMessage: '...'` (one short line shown with the update).

Leave `sizeBytes` and `sha256` alone: the next step fills them.

Add a `patch: { file: 'rwall-update-x.y.z.exe', sizeBytes: 0, sha256: '', from: 'a.b.c' },` line
(one line, since 0.9.4) and `updater('x.y.z')` next to `installer('x.y.z')` in `downloads.ts`.
It lists the small update-only installer. `from` is the oldest installed version it works on:
set it to `x.y.z` when this release changes the default pictures (the update-only installer
leaves them out), otherwise keep the last release's value.

Run `node scripts\version.mjs` (no version) any time to check that every file agrees.

### 2. Build and sign the installer

**With SignPath (GitHub Actions):** commit the version change, then tag and push:

```bat
git push origin main
git tag vx.y.z
git push origin vx.y.z
```

GitHub → Actions → **Release (Windows)** runs. Approve its two signing requests on
[app.signpath.io](https://app.signpath.io) (the exes, then the installer). When it is green,
there is a draft release `vx.y.z` with the signed installer. Download it into `installer\output`:

```bat
gh release download vx.y.z --repo Xsothy/rwall --pattern "rwall-setup-*" --dir installer\output --clobber
```

**With your own certificate (this PC):** open SimplySign Desktop and log in with a code from the
phone app (with SSL.com: make sure eSigner CKA is signed in), then:

```bat
installer\build-setup.cmd
```

It checks the versions, builds both exes, signs them, and makes
`installer\output\rwall-setup-x.y.z.exe` (signed, uninstaller too) and the update-only
`installer\output\rwall-update-x.y.z.exe`. It must end with "Done,
signed". It refuses to build while a copy from `target\release` is running (your installed RWall
is left alone).

### 3. Measure, sign the update file

```bat
node scripts\release.mjs prepare
node scripts\release.mjs manifest
node scripts\release.mjs sign --key <path to your private key>
node scripts\release.mjs verify
```

- `prepare` refuses an installer without a valid, timestamped signature (`--allow-unsigned`
  skips that check with a warning; SmartScreen then warns people). It measures the
  update-only installer too, when the entry has a `patch` line. It writes the
  installer's size and sha256 into the `x.y.z` entry of `releases.ts`, and
  `installer\output\rwall-setup-x.y.z.exe.sha256`.
- `manifest` writes `apps\site\public\update\latest.json` from `releases.ts` (it refuses if
  anything is missing) and deletes the old `.sig`.
- `sign` asks for your passphrase, then writes `latest.json.sig`. The key file must be outside
  every git folder, or it refuses. To avoid typing, `--passphrase-file <file>` works too: keep
  that file outside git and delete it right after.
- `verify` checks the signature, and that the installer in `installer\output` matches it.

If you change `releases.ts` after this (even a typo), run `manifest`, `sign` and `verify` again.
If you rebuild the installer, run steps 2 and 3 again (on GitHub: delete the draft release and
the tag, then tag again).

### 4. Upload the installer to R2

Upload `installer\output\rwall-setup-x.y.z.exe` and its checksum as **new** files:

```
rwall/installers/rwall-setup-x.y.z.exe          (bucket "lorsothy")
rwall/installers/rwall-setup-x.y.z.exe.sha256
rwall/installers/rwall-update-x.y.z.exe          (the update-only installer)
rwall/installers/rwall-update-x.y.z.exe.sha256
```

- Never overwrite or delete an old installer. Old release pages and old links still use them.
- Check it: open `https://s3.lorsothy.app/rwall/installers/rwall-setup-x.y.z.exe` and download it
  (a brand-new file can 404 once from a stale cache: try again). Its sha256 must match:

  ```powershell
  (Get-FileHash .\rwall-setup-x.y.z.exe -Algorithm SHA256).Hash.ToLower()
  ```

  It must equal the `sha256` in `apps\site\public\update\latest.json`.

### 5. Build and deploy the site

```bat
npm --prefix apps\site run build
```

Then deploy `apps\site\dist\client` as usual. `latest.json` and `latest.json.sig` go live with
the site, at `https://rwall.lorsothy.app/update/latest.json`. From that moment every RWall 0.8.0
or newer can offer the update (within a day, and 5 minutes of cache).

The site build checks the update file first. It stops if `latest.json` is unsigned or its
signature is wrong. It only warns if `releases.ts` changed since signing: if you see that
warning, go back to step 3.

After the deploy, check that `https://rwall.lorsothy.app/update/latest.json` shows `x.y.z`.

With SignPath: publish the draft release on GitHub (`gh release edit vx.y.z --repo Xsothy/rwall
--draft=false`), and commit and push the `releases.ts` and `latest.json` changes from step 3.

### 6. Submit the installer to Microsoft

Upload the new signed `rwall-setup-x.y.z.exe` at
[microsoft.com/wdsi/filesubmission](https://www.microsoft.com/en-us/wdsi/filesubmission) as a
software developer (how: `docs/code-signing.md`, "Building reputation"). This helps SmartScreen
learn the new file sooner.

### 7. Tell people

Post on Telegram. People on 0.7.0 or older don't get the update in the app: the post and the
website are how they hear about it.

### Adding a theme or widget pack

Packs are not part of an app release, but the in-app "Get more" list reads them. After you add
one:

1. Upload the zip to R2 as a **new** file (`rwall/themes/`, `rwall/widgets/`, or `rwall/addons/`
   for an add-on such as the piano's notes, listed under `addons` in `widgets.ts`). Never overwrite
   an old pack: RWall checks its sha256.
2. Add it to `downloads.ts`, `themes.ts` or `widgets.ts` (with `sizeBytes`).
3. Run `npm --prefix apps\site run hash-packs`. It downloads the pack, checks the size and writes
   its sha256.
4. Build and deploy the site. The build writes `catalog.json` and fails if anything is missing.
   Check `https://rwall.lorsothy.app/catalog.json` after the deploy.

## If a release is bad

Fix it forward: make a new version (`x.y.z+1`) and go through the whole list again.

- Never edit, replace or delete a shipped installer on R2. RWall checks its sha256, and people may
  already have it.
- Never put an older version in `latest.json`. RWall only offers versions newer than its own, so
  a roll-back reaches nobody.

## Test an update on a spare PC or a VM

Never test on your own PC: the installer stops and restarts the running wallpaper.

**Before the first 0.8.0 is out** (people coming from an old version):

1. On the spare PC, install 0.7.0 (or older). Change a few settings, and switch off "Start with
   Windows" in Settings.
2. Run the new `rwall-setup-x.y.z.exe` over it, normally, then once more silently:
   `rwall-setup-x.y.z.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART`.
3. Check: your settings are still there, "Start with Windows" is still off, the wallpaper is
   running again, and the silent run opened no windows.

**The in-app update** (needs a version on the site that is newer than the one on the spare PC):

1. On the spare PC, install the older version (0.8.0 or newer), then deploy the new one (steps 4
   and 5 above), before posting on Telegram.
2. Open rwall Settings → Updates → **Check now**. It should show the new version and its first
   changelog lines. Click **Update to x.y.z** (or **Update now** in the banner): it downloads, installs, restarts the wallpaper and opens the
   What's new page with your kickstart tips.
3. The notification: the wallpaper checks about 4 minutes after it starts, then once a day. To
   see the notification again, close RWall, delete `rwall-state.json` next to `wallpaper.toml`
   (in `%LOCALAPPDATA%\Programs\rwall`), and start RWall again.
4. Also try **Later** (quiet for 7 days) and **Skip this version** (quiet until the next one), and
   the switch "Check for updates" set to off (no automatic check and no notification; "Check now" still works).

If anything fails, the app runs nothing and shows a link to the website. Fix it forward with a
new version.
