# Signing key setup (once, ever)

Do this yourself. The key and its passphrase are yours alone: never paste them into a chat.

## What the key does

Every RWall from 0.8.0 on has the public key built in. It only accepts an update file
(`latest.json`) signed with your private key.

- **Lose the private key or the passphrase** = no more automatic updates. Every installed RWall
  only trusts this one key. People would have to download a new installer from the website by
  hand.
- **Leak both the key file and the passphrase** = someone could push a fake update to everyone.
- The key file alone is useless without the passphrase (it is encrypted), and the other way round.

## 1. Pick where the key lives

The private key must be **outside every git folder**. The scripts check this and refuse
otherwise. Note: `Documents` is a git folder on this PC, so anywhere under it is refused.

A good place: `%USERPROFILE%\rwall-keys\rwall-update.key`, or a USB stick.

## 2. Make the key

From the repo root (`Workspace\rwall`):

```bat
node scripts\release.mjs keygen --out %USERPROFILE%\rwall-keys\rwall-update.key
```

- `--out <file>` is required. There is no default path.
- It asks for a passphrase twice (nothing shows while you type). Use **at least 12 characters**,
  not used anywhere else. A few random words work well.
- Instead of typing, `--passphrase-file <file>` reads it from a file. Keep that file outside git
  and delete it right after.
- It refuses to overwrite an existing key file, and refuses to replace a real public key.

It writes two files:

| File | What | Where |
|---|---|---|
| `rwall-update.key` | private key, encrypted with your passphrase | where you said with `--out`; never in git |
| `crates\update\keys\rwall-update.pub` | public key, built into RWall | in the repo; commit it |

## 3. Back up, right away

1. Copy the private key file to a second safe place: a USB stick kept somewhere safe, or an
   encrypted cloud folder. One copy only on this PC is not enough: if the disk dies, updates end.
2. Save the passphrase in your password manager, with a note of where both key copies are.
3. Never put the passphrase in a plain text file (except briefly for `--passphrase-file`), and
   never send it by chat or email.

## 4. Commit the public key

The new `crates\update\keys\rwall-update.pub` replaces the placeholder. Commit it before you
build 0.8.0: RWall builds with the placeholder accept no update at all, and `release.mjs`
refuses to sign while the placeholder is there.

## 5. Use it

Each release signs `latest.json` with:

```bat
node scripts\release.mjs sign --key %USERPROFILE%\rwall-keys\rwall-update.key
node scripts\release.mjs verify
```

The full order is in `docs/release-checklist.md`. `sign` checks that the key matches the public
key in the repo, and checks the new signature before writing it.

To sign on another PC, copy the key file there (outside git) and pass its path with `--key`.

## If the key is lost or leaked

There is no clean fix: every installed RWall only trusts the old key.

- `keygen` can make a new key with `--replace-public-key`. Only versions built after that trust
  it. Everyone on an older version must install the new version by hand from the website: tell
  them on Telegram.
- If it leaked, do this at once, and keep `latest.json` on the site signed with the new key only.
