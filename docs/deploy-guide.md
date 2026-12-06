# Deploy guide

Two flows. Run everything from the repo root (`Workspace\rwall`). The full step-by-step detail for
an app release (signing, R2, spare-PC test) is in `docs/release-checklist.md`; this page is the
short route through it plus the site deploy.

The site lives in `apps/site`. It is built by `apps/site/Dockerfile` (build context: repo root)
and served by nginx in Dokploy, behind Traefik and Cloudflare. The stats service is a separate
Dokploy app (`server/stats/Dockerfile`).

---

## A. New app version (x.y.z) + site

| # | Step | Command / where | Check |
|---|---|---|---|
| 1 | Set the version everywhere | `node scripts\version.mjs x.y.z` | `node scripts\version.mjs` (no arg) says all files agree |
| 2 | Write the release entry | `apps\site\src\content\releases.ts`: fill every `TODO(release)` (date, title, sections, kickstart); add the `patch: {…}` line. `downloads.ts`: add `updater('x.y.z')` next to `installer('x.y.z')` | First 3 changelog lines are the most important (they show in the app's update banner) |
| 3 | Build the installer | Today (no certificate yet): `installer\build-setup.cmd` builds unsigned, then use `prepare --allow-unsigned` in step 4. Later, SignPath: commit, `git push origin main`, `git tag vx.y.z`, `git push origin vx.y.z`, approve both signing requests, then `gh release download vx.y.z --repo Xsothy/rwall --pattern "rwall-setup-*" --dir installer\output --clobber`. Own cert: `installer\build-setup.cmd` | Ends with "Done, signed" / Actions green |
| 4 | Measure + sign the update file | `node scripts\release.mjs prepare` → `manifest` → `sign --key <key outside git>` → `verify` | `verify` passes. Changed `releases.ts` afterwards? Redo `manifest`, `sign`, `verify` |
| 5 | Upload to R2 (bucket `lorsothy`), as **new** files | `rwall/installers/rwall-setup-x.y.z.exe` (+ `.sha256`), `rwall/installers/rwall-update-x.y.z.exe` (+ `.sha256`) | Download `https://s3.lorsothy.app/rwall/installers/rwall-setup-x.y.z.exe`; its SHA256 equals `sha256` in `apps\site\public\update\latest.json` |
| 6 | Test the build locally | `npm run site:typecheck` then `npm run site:build` then `npm --prefix apps\site run preview` | Build passes (it refuses an unsigned or wrong `latest.json`); open `/releases/x.y.z` and `/update/latest.json` locally |
| 7 | Commit + push | commit `releases.ts`, `downloads.ts`, `apps/site/public/update/latest.json(.sig)` and the version files; `git push origin main` | `git status` clean |
| 8 | Deploy the site | Automatic: Dokploy deploys on every push to `main` (about 5–10 min) | `/update/latest.json` shows the new version |
| 9 | Check live | see "After every deploy" below, plus `https://rwall.lorsothy.app/update/latest.json` shows `x.y.z` | |
| 10 | Publish | SignPath: `gh release edit vx.y.z --repo Xsothy/rwall --draft=false`. Submit the installer at microsoft.com/wdsi/filesubmission. Post on Telegram | |

Order matters: **R2 upload (5) before site deploy (8)**. The moment `latest.json` is live, every
RWall 0.8.0+ starts offering the update, and its download must already exist.

---

## B. Site-only update (text, pages, themes, widgets, fixes)

| # | Step | Command / where |
|---|---|---|
| 1 | Make the change in `apps/site` | content lives in `apps/site/src/content/*.ts` |
| 2 | New theme or widget pack? | build it (`npm --prefix apps\site run themes` / `widgets`), upload the zip to R2 as a **new** file (`rwall/themes/`, `rwall/widgets/`, `rwall/addons/`), add it to `downloads.ts` + `themes.ts`/`widgets.ts`, then `npm --prefix apps\site run hash-packs` |
| 3 | Test locally | `npm run site:typecheck`, `npm run site:build`, `npm --prefix apps\site run preview` |
| 4 | Commit + push | `git push origin main` |
| 5 | Deploy | Automatic on push to `main` (about 5–10 min) |
| 6 | Check live | "After every deploy" below; for a pack, also `https://rwall.lorsothy.app/catalog.json` |

No signing key is needed: an ordinary build only checks that the committed `latest.json` is still
validly signed. If it warns that `releases.ts` changed since signing, run flow A step 4 again.

---

## After every deploy (2 minutes)

- `https://rwall.lorsothy.app/` loads, the header download button shows the latest version.
- `/releases`, the newest `/releases/x.y.z`, `/themes`, one `/themes/<id>/try` (the live preview starts), `/widgets`.
- A bad path such as `/zzz` shows the "Nothing here" 404 page.
- `/update/latest.json` and `/catalog.json` open and show the right versions.
- One download button per new file actually downloads (a brand-new R2 file can 404 once from cache: retry).
- Cloudflare still serves old HTML? Purge the cache for `rwall.lorsothy.app` (HTML only; `/assets/` files have new names each build).

## Stats service (only when `server/stats` changed)

Edit `server/stats/src/schema.ts` → `npm run db:generate` in `server/stats` → review the SQL in
`drizzle/` → commit, push → Dokploy → stats app → **Deploy**. The container runs pending
migrations on start, then serves `/api/e`.

## Never

- Overwrite or delete a file on R2 that has shipped (installers, packs): RWall checks its sha256.
  Fix forward with a new version.
- Put an older version in `latest.json` (a roll-back reaches nobody).
- Commit `.exe` files, packs, `release/`, `dist/`, or the signing key / passphrase file.
- Deploy `dist/server` (the Dockerfile already deletes it).

## Roll back the site (not the app)

Dokploy → site app → Deployments → redeploy the previous one. This rolls back pages only. If the
bad deploy carried a new `latest.json`, do not roll it back to an older version: ship x.y.z+1.
