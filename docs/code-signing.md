# Code signing (Windows)

Without a signature, Windows shows "Windows protected your PC" (SmartScreen) and Edge says the
download "isn't commonly downloaded". A signature puts a verified publisher on the installer.
SmartScreen then learns that publisher: the warnings fade as more people download builds signed
with the **same certificate**. No certificate removes them on day one; EV certificates stopped
doing that in 2024.

What gets signed: `rwall.exe`, `rwall-settings.exe` and `rwall-setup-x.y.z.exe`, all with a
timestamp, so a signature stays valid after the certificate expires. The local route also signs
the uninstaller.

The minisign key in `docs/signing-key-setup.md` is a different thing: it signs `latest.json`
for the in-app updater. You need both.

## Two routes

| Route | Cost | Publisher people see | Where it builds |
|---|---|---|---|
| **SignPath Foundation** (current choice) | free, for open-source projects | SignPath Foundation | GitHub Actions: `.github/workflows/release-windows.yml` |
| Your own certificate (Certum, SSL.com) | from €49 to ~$310 a year | your name | this PC: `installer\build-setup.cmd` |

Both stay in the repo. The installer's Inno Setup script and `release.mjs prepare` work the same
for either. Checked 2026-11-29: Azure Artifact Signing is closed to individuals outside the US
and Canada, so it is not an option from Cambodia.

## Route 1: SignPath Foundation (free, in CI)

SignPath signs builds of open-source projects for free with a certificate issued to SignPath
Foundation ([terms](https://signpath.org/terms)). The conditions that matter for RWall:

- An OSI-approved licence without commercial dual-licensing (RWall: MIT OR Apache-2.0 OR GPL-3.0).
- The project is already released, maintained and documented.
- Every signed binary is built from this public repository by GitHub Actions on GitHub-hosted
  runners. Nothing built on your PC may be signed with their certificate.
- Every release is approved by hand. You and anyone on the team use 2-factor login on GitHub
  and SignPath.
- `CODE_SIGNING_POLICY.md` (in the repo root) stays published with their attribution line.

### Your checklist: get accepted (once)

1. Turn on 2-factor authentication on your GitHub account, if it isn't already.
2. Apply at [signpath.org/apply](https://signpath.org/apply). Give: the repository
   `https://github.com/Xsothy/rwall`, the homepage `https://rwall.lorsothy.app`, the licence,
   a one-line description ("Living wallpaper for Windows with weather and a piano"), and the code
   signing policy `https://github.com/Xsothy/rwall/blob/main/CODE_SIGNING_POLICY.md`.
3. Wait for their e-mail. They set up an organization and an `rwall` project for you on
   [app.signpath.io](https://app.signpath.io), with a test certificate and the Foundation's
   release certificate. Turn on 2-factor login there too.
4. In the SignPath project:
   - **Trusted build systems:** add the predefined **GitHub.com** one and link it to the project.
     Set the project's repository URL to `https://github.com/Xsothy/rwall`.
   - **Artifact configurations:** make two, with exactly these slugs, and paste the XML from
     the repo: `exes` ← `.signpath/artifact-configurations/exes.xml`, `installer` ←
     `.signpath/artifact-configurations/installer.xml`.
   - **Signing policies:** the workflow uses the slugs `test-signing` and `release-signing`. If
     yours are named differently, change them in the workflow's `workflow_dispatch` options and
     `SIGNING_POLICY` line. Turn on approval for `release-signing`, with you as approver.
   - **Users:** create a CI user with the *Submitter* role on the project and copy its API token.
5. In GitHub: `Xsothy/rwall` → Settings → Secrets and variables → Actions:
   - Secret `SIGNPATH_API_TOKEN` = the CI user's token. Never put it in a file or a chat.
   - Variables `SIGNPATH_ORGANIZATION_ID` (the organization's ID from SignPath) and
     `SIGNPATH_PROJECT_SLUG` (`rwall`, or whatever slug they gave).
6. Try it: GitHub → Actions → **Release (Windows)** → Run workflow, with `test-signing`. It
   builds, signs with the test certificate and keeps the result as a build artifact. Nothing
   gets published.

### What the workflow does

On a pushed tag `vX.Y.Z` (it checks that the tag matches the app version):

1. builds the Settings page, `rwall.exe` and `rwall-settings.exe`;
2. sends the two exes to SignPath (configuration `exes`). **Approve it on signpath.io**;
3. builds the installer with Inno Setup from the signed exes;
4. sends the installer to SignPath (configuration `installer`). **Approve again**;
5. checks all three with `signtool verify /pa` and checks the timestamp, then writes
   `rwall-setup-X.Y.Z.exe.sha256`;
6. creates a **draft** GitHub Release with the installer and its `.sha256`. You publish it.

Each approval waits up to 2 hours. If you miss it, re-run the workflow.

The uninstaller is not signed on this route: Inno Setup can only sign it while compiling, with a
local tool. SmartScreen doesn't check the uninstaller, because it never comes from a download.

## Route 2: your own certificate (paid, on this PC)

Choose this route if you want your own name as publisher. Prices checked 2026-11-29:

| Certificate | Cost / year | Notes |
|---|---|---|
| Certum Open Source Code Signing | from €49 | individuals; shows "Open Source Developer, <name>" |
| Certum Standard Code Signing in the Cloud | from €209 gross | individuals or companies |
| SSL.com IV Code Signing + eSigner | $129 + from $180 | eSigner can sign in CI without a phone |

Since February 2026 a certificate is valid for at most 459 days, and each reissue has a new
thumbprint.

### Your checklist: buy and verify (Certum)

1. At [shop.certum.eu](https://shop.certum.eu) buy the Open Source or Standard **Code Signing in
   the Cloud** product (SimplySign), 1 year.
2. Get ready, in your own name:
   - a passport or ID card, valid on the issue day, photos of the complete document (both sides);
   - a utility bill issued **to you**, not older than 13 months. If none is in your name, ask
     Certum support which other proof of address it accepts, before paying.
3. In the Certum Store account → "Data security products": activate the certificate and fill in
   your legal name exactly as on the passport.
4. Verify your identity: **automatic identity verification** (online), or upload the ID photos.
   Upload the utility bill. The list:
   [support.certum.eu/en/code-signing-required-documents](https://support.certum.eu/en/code-signing-required-documents/).
5. Install the **SimplySign** phone app, and activate it with the link Certum e-mails you.
6. Install **SimplySign Desktop** on this PC and log in with a code from the phone app. Check:
   `Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Format-List Subject, Thumbprint, NotAfter`
7. Save the thumbprint for your user (it is not secret):

   ```powershell
   [Environment]::SetEnvironmentVariable('RWALL_SIGN_THUMBPRINT', '<thumbprint>', 'User')
   ```

   With SSL.com, also set `RWALL_SIGN_TIMESTAMP` to `http://ts.ssl.com`.
8. Keep the Certum login and the SimplySign recovery details in your password manager, and set
   a reminder 30 days before the certificate ends.

### How the local build uses it

- `installer\build-setup.cmd`: when `RWALL_SIGN_THUMBPRINT` is set, it signs both exes, then has
  Inno Setup sign the uninstaller and the installer. Without it, the build is unsigned and says
  so at the end.
- `installer\sign-file.cmd <file>`: signs one file (SHA-256, timestamped, three tries), then
  runs `signtool verify /pa`. signtool comes from the Windows SDK:
  `winget install Microsoft.WindowsSDK.10.0.26100`.

## Both routes

`node scripts\release.mjs prepare` refuses an installer without a valid, timestamped signature,
and writes `installer\output\rwall-setup-x.y.z.exe.sha256`.

Check a file by hand:

```powershell
& (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1) verify /pa /v installer\output\rwall-setup-x.y.z.exe
```

It should end with "Successfully verified" and show "The signature is timestamped".

### Building reputation

- Sign **every** release on the same route. Switching to your own certificate later starts the
  reputation from zero for the new publisher.
- Submit each new signed installer to Microsoft at
  [microsoft.com/wdsi/filesubmission](https://www.microsoft.com/en-us/wdsi/filesubmission): sign
  in as a software developer, upload `rwall-setup-x.y.z.exe`, say it is your own clean, signed
  release, and paste the SmartScreen / Edge warning text in the comments. It is free. The
  form's options change: pick the one closest to "incorrectly detected / warning on a clean file".
- Never change a released file. Every rebuild is a new file with no reputation.
- Also free: list RWall on winget (`microsoft/winget-pkgs`). Installs through `winget install`
  don't carry the "downloaded from the internet" mark that triggers SmartScreen.
