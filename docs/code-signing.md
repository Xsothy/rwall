# Code signing (Windows)

Without a signature, Windows shows "Windows protected your PC" (SmartScreen) and Edge says the
download "isn't commonly downloaded". A signature puts your verified name on the installer as
publisher. SmartScreen then learns that name: the warnings fade as more people download builds
signed with the **same certificate**. No certificate removes them on day one; EV certificates
stopped doing that in 2024.

What gets signed, with an RFC 3161 timestamp (so signatures stay valid after the certificate
expires): `rwall.exe`, `rwall-settings.exe`, the uninstaller and `rwall-setup-x.y.z.exe`.

The minisign key in `docs/signing-key-setup.md` is a different thing: it signs `latest.json`
for the in-app updater. You need both.

## Which certificate (checked 2026-11-29)

| Route | Fits rwall? | Cost / year |
|---|---|---|
| Azure Artifact Signing (ex Trusted Signing) | **No.** Individuals must be in the US or Canada ([quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)) | ~$10/month |
| Certum Open Source Code Signing | **Yes, since rwall became open source** (MIT, public repo on GitHub). Individuals only; the publisher shows as "Open Source Developer, <name>" | from €49 |
| **Certum Standard Code Signing in the Cloud** (recommended) | Yes: natural persons, identity by documents or online check | from €209 gross |
| SSL.com IV Code Signing + eSigner | Yes: individual, government ID | $129 + eSigner from $180/year (240 signatures) |

Microsoft's own guide says an OV/IV certificate is "functionally equivalent" to Artifact
Signing for SmartScreen ([code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)).
Since February 2026 a certificate is valid for at most 459 days: a 2- or 3-year order is
reissued (free) along the way, and each reissue is a new certificate thumbprint.

**Pick Certum** while releases are built on this PC: cheapest, and SimplySign Desktop makes the
certificate usable by `signtool` like a smart card. **Pick SSL.com** if you later want signing
in CI (GitHub Actions): its eSigner CKA can log in with a TOTP secret, no phone needed. Both work
with the build below unchanged, because both put the certificate in the Windows certificate store.

A release signs 4 files. Certum's cloud allows 5,000 signatures a month. SSL.com's annual
240-signature tier covers about 60 releases.

## Your checklist: buy and verify (Certum)

1. Make an account at [shop.certum.eu](https://shop.certum.eu) and buy **Standard Code Signing in
   the Cloud** (not "set" with a card reader, not EV, not Open Source), 1 year.
2. Get ready, in your own name, matching exactly how the certificate will read:
   - Passport or ID card, valid on the issue day, photos of the complete document (both sides).
   - A utility bill (electricity, water, phone, internet) issued **to you**, not older than 13
     months. If none is in your name, ask Certum support before paying which other proof of
     address it accepts.
3. In the Certum Store account, go to "Data security products", activate the certificate, and
   fill in the data. Common name = your legal name as on the passport (that is what people see as
   "Verified publisher"). Leave e-mail fields as you are happy to publish them.
4. Choose identity verification: **automatic identity verification** (online, the quickest), or
   upload the photos of the ID. Upload the utility bill. Required documents:
   [support.certum.eu/en/code-signing-required-documents](https://support.certum.eu/en/code-signing-required-documents/).
5. Install the **SimplySign** app on your phone and activate it with the link Certum e-mails you.
6. Install **SimplySign Desktop** on this PC. Log in with a code from the phone app. Windows now
   sees the certificate: check with
   `Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Format-List Subject, Thumbprint, NotAfter`
7. Copy the `Thumbprint` (40 hex characters). That is `RWALL_SIGN_THUMBPRINT` below.
8. Save in your password manager: the Certum account, the SimplySign phone app recovery details,
   and the certificate's end date. Set a reminder 30 days before it ends.

Never paste a password, a SimplySign code or the certificate into a chat. The thumbprint is not
secret (it is printed on every signed file).

**If you pick SSL.com instead:** buy "IV Code Signing" + an eSigner tier at ssl.com, pass the
ID check, enroll in eSigner, install **eSigner CKA**, sign in, and take the thumbprint the same
way (step 6). Use `RWALL_SIGN_TIMESTAMP=http://ts.ssl.com`.

## Set up this PC (once)

1. signtool: `winget install Microsoft.WindowsSDK.10.0.26100` (already here if
   `installer\find-signtool.cmd` finds it).
2. Save the thumbprint for your user (it is not secret):

   ```powershell
   [Environment]::SetEnvironmentVariable('RWALL_SIGN_THUMBPRINT', '<thumbprint>', 'User')
   ```

   Open a new terminal afterwards. With SSL.com also set `RWALL_SIGN_TIMESTAMP` to
   `http://ts.ssl.com`. Certum's `http://time.certum.pl` is the default.

## How the build uses it

- `installer\build-setup.cmd`: when `RWALL_SIGN_THUMBPRINT` is set, it signs both exes, then runs
  Inno Setup with `/DSIGN`, which signs the uninstaller and the installer. Without it, the build is
  unsigned and says so at the end (fine for testing, never for release).
- `installer\sign-file.cmd <file>`: signs one file (SHA-256, timestamped, three tries if the
  timestamp server is down), then runs `signtool verify /pa` and fails if it doesn't pass.
- `node scripts\release.mjs prepare` refuses an installer without a valid, timestamped signature,
  and writes `installer\output\rwall-setup-x.y.z.exe.sha256` for upload.

Check a file by hand:

```powershell
& (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1) verify /pa /v installer\output\rwall-setup-x.y.z.exe
```

It should end with "Successfully verified" and show a "The signature is timestamped" line.

## Building reputation

- Sign **every** release, always with the same certificate. When you renew, the publisher name
  stays the same, so reputation mostly carries over, but expect some warnings again for a while.
- Submit each new signed installer to Microsoft:
  [microsoft.com/wdsi/filesubmission](https://www.microsoft.com/en-us/wdsi/filesubmission).
  Sign in as a software developer, upload `rwall-setup-x.y.z.exe`, say it is your own signed
  release that is clean, and paste the SmartScreen / Edge warning text in the comments. It is
  free. The form's options change from time to time: pick the closest to "incorrectly
  detected / warning on a clean file".
- Never change a released file. Every rebuild is a new file with no reputation.
