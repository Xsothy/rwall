# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

## What is signed

The Windows release of RWall: `rwall-setup-x.y.z.exe` and the two programs it installs,
`rwall.exe` and `rwall-settings.exe`. They are built from this repository by the GitHub Actions
workflow [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) on
GitHub-hosted runners, from a version tag. Nothing built on a personal computer is signed with
the SignPath Foundation certificate.

## Team roles

- Committers and reviewers: [Sothy (@Xsothy)](https://github.com/Xsothy)
- Approvers: [Sothy (@Xsothy)](https://github.com/Xsothy)

Every signing request is approved by hand. All team members use multi-factor authentication on
GitHub and SignPath.

## Privacy

The RWall app sends no usage data and has no accounts, tracking or analytics. It goes online
only for the weather, the exact time, the daily update check, and the themes, widgets and
updates you choose to download. The weather and the update check can be switched off in
Settings. The full list of what it connects to, what it sends and why:
[rwall.lorsothy.app/privacy](https://rwall.lorsothy.app/privacy).
