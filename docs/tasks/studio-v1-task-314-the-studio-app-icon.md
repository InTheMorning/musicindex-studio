# Studio v1 Task 314: The Studio App Icon

Decision: the operator asked for the Studio app icon on 2026-12-09. The source is musicindex-assets `f029c2d` (`brand/studio-icon-dark.svg`, `brand/studio-icon-dark-1024.png` and `brand/studio-mark.svg`). [ADR 0059](../adr/0059-uploads-in-parts-and-the-home-screen-app.md) items 9 and 10 own the web app icons. They come from the brand files of `musicindex-assets`.

Status: done in the main session. `tools/gate.sh` passed. The renders are in `.studio-dev/task-314/shots`.

Orchestrator choices: use the dark icon. The light icon stays only in musicindex-assets.

Main session choice: the made files of the web app start with `studio-`. `check.py compare` compares each file that has the name of a brand file. A made file with the name `apple-touch-icon.png` is not the same as `brand/apple-touch-icon.png`, so the compare fails.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Served UI files | extend | crates/api/src/ui.rs | The table of embedded files gets the new names and loses the previous names. |
| Web app manifest | extend | crates/api/ui/manifest.webmanifest | The icon paths change. |
| Tauri bundle icons | extend | crates/desktop-app/icons/32x32.png | The same names, with new bytes. `tauri.conf.json` does not change. |

## Work

1. **Tauri, `crates/desktop-app/icons/`.** Make `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png` (256 px), `icon.png` (512 px) and `icon.ico` (16, 24, 32, 48, 64 and 256 px) from `studio-icon-dark-1024.png` with the full square. Make `icon.icns` from the icon at 824 px in the center of a transparent canvas of 1024 px. The tray uses `default_window_icon` (`crates/desktop-app/src/main.rs:534`), so the tray icon changes too.
2. **Web app, `crates/api/ui/assets/`.**
    - Copy `brand/studio-icon-dark.svg` with its name and with no change to its bytes. The favicon link of `index.html` points to it.
    - Make `studio-icon-192.png` and `studio-icon-512.png` from the Studio PNG.
    - Make `studio-icon-maskable-512.png` and `studio-apple-touch-icon.png` (180 px) from `brand/studio-mark.svg` on a full square of `#0D0D0D`. The mark has 72 % of the width, the same as in the icon, so it is in the safe zone (the center 80 %). iOS rounds the corners itself, so the touch icon has no transparent corners.
    - Change `manifest.webmanifest` and `index.html` to the new names.
    - Remove `favicon.svg`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png` and `icon-maskable-512.png`. No file uses them after the change.

## Checks

Mechanical:

- `python3 ../musicindex-assets/scripts/check.py compare crates/api/ui/assets` shows `same` for `studio-icon-dark.svg` and no `differs` line.
- `tools/gate.sh` passes.

Visual (the main session examines renders):

- The Tauri icon at 32 px and at 128 px.
- The tray icon at 22 px and 24 px.
- The browser tab with the favicon, in headless Chromium.
