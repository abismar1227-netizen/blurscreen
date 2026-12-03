# Code signing policy

> **Status:** BlurScreen has applied to the SignPath Foundation open source program.
> Until the application is approved, Windows releases are **not** signed.

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## What is signed

- Only the Windows executable `BlurScreen.exe` published on the
  [GitHub Releases](https://github.com/abismar1227-netizen/blurscreen/releases) page.
- Every signed binary is built from the tagged source code in this repository by
  the GitHub Actions workflow [`.github/workflows/release.yml`](.github/workflows/release.yml)
  on GitHub-hosted runners. No binary built on a personal computer is ever signed.
- The executable carries the metadata `ProductName = BlurScreen` and
  `ProductVersion` equal to the `version` in `Cargo.toml`.
- The C runtime is linked statically, so the release contains no other DLLs of its own.
- The signing key is held by SignPath. Project members never have access to it.

## Team roles

| Role | Members |
|---|---|
| Committers and reviewers | [abismar1227-netizen](https://github.com/abismar1227-netizen) |
| Approvers | [abismar1227-netizen](https://github.com/abismar1227-netizen) |

- **Committers** may change the source code without additional review.
- **Reviewers** review every change from outside contributors (pull requests) before it is merged.
- **Approvers** manually approve each signing request in SignPath. Every release needs this approval.

All members use multi-factor authentication for GitHub and SignPath.

## Privacy policy

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it.

What BlurScreen does locally:

- It captures the screen with the operating system's official API
  (Windows Graphics Capture / macOS ScreenCaptureKit) and shows only a blurred,
  downscaled copy in its own window. Captured images are never saved or sent anywhere.
- It saves settings to `~/.blurscreen.conf` (Windows: `%USERPROFILE%\.blurscreen.conf`).
- It writes an activity log with event names, numbers and timestamps only, never screen contents,
  to `%LOCALAPPDATA%\BlurScreen\logs` (Windows) or `~/Library/Logs/BlurScreen` (macOS).
- It registers one global shortcut (Ctrl+Alt+Shift+B on Windows) while it is running.

What other people see depends only on which window **you** choose to share in
Discord or another screen-sharing app.

## Installing and uninstalling

BlurScreen has no installer. To remove it, quit the app and delete `BlurScreen.exe`.
To also remove its data, delete `%USERPROFILE%\.blurscreen.conf` and the folder
`%LOCALAPPDATA%\BlurScreen`.

## Reporting problems

Please open an issue at <https://github.com/abismar1227-netizen/blurscreen/issues>.
