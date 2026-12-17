# Packaging

How Hanami's downloads are made. The release workflow
(`.github/workflows/release.yml`) runs all of this when a tag like `v0.2.0`
is pushed; the tag must match `version` in `hanami/Cargo.toml`.

| Asset | Made by |
|---|---|
| `hanami-linux-x86_64.tar.gz` | the workflow: binary, README, GUIDE, LICENSE |
| `hanami-x86_64.AppImage` | `linux/appimage.sh` with appimagetool |
| `hanami-windows-x86_64.zip` | the workflow: exe, README, GUIDE, LICENSE |
| `hanami-setup-x86_64.exe` | `windows/hanami.iss` with Inno Setup 6 (`iscc`, on the GitHub Windows runners) |
| `hanami-macos-universal.dmg` | `macos/bundle.sh`: Hanami.app on a disk image |
| `hanami-macos-universal.zip` | `macos/bundle.sh`: the same Hanami.app, zipped |
| AUR `hanami-bin` | `aur/hanami-bin/`, published by hand (below) |

## Linux: AppImage

`linux/appimage.sh target/release/hanami` builds `hanami-x86_64.AppImage`
from the binary, `linux/hanami.desktop`, `assets/hanami-icon.svg` and
`assets/hanami-icon.png`. It downloads appimagetool
(github.com/AppImage/appimagetool, continuous build)
unless `APPIMAGETOOL` points at one. Inside are the Hanami binary and
copies of libxkbcommon, libxkbcommon-x11 and libxcb-xkb, which winit opens
as it starts and which aren't installed everywhere; the script finds them
on the build machine (`libxkbcommon-x11-0`) and needs `patchelf`. The
release builds in an Ubuntu 22.04 container, so the AppImage and the tar.gz
need glibc 2.35 or newer (anything from 2022 on) and fontconfig, which every
desktop has.

The desktop file is in `Game;Utility;`, so Hanami's own app-menu search
leaves it out even when an AppImage tool installs it under another name.

## Windows: installer

`windows/hanami.iss` is an Inno Setup 6 script:

- per user (`PrivilegesRequired=lowest`), into `%LOCALAPPDATA%\Programs\Hanami`
- Start menu shortcut, optional desktop shortcut
- a task "Start Hanami when Windows starts", unticked every time
  (`UsePreviousTasks=no`), that writes `"...\hanami.exe" --hidden` to
  `HKCU\...\CurrentVersion\Run`; the tray's "Open at login" uses the same
  value, so leaving the box unticked never removes it
- uninstall first asks a running Hanami to close (`hanami.exe --quit`),
  then removes the program, shortcuts, the Run entry (however it was set)
  and the cache in `%LOCALAPPDATA%\hanami` (the update stamp and
  `ports.toml`); settings in `%APPDATA%\hanami` and what was played
  (`state.toml`) stay

Build: `iscc /DVersion=0.2.0 /DSource=C:\path\to\dist\hanami packaging\windows\hanami.iss`
(Source is a folder with hanami.exe, README.md, GUIDE.md and LICENSE).
On Linux it also compiles under Wine after installing Inno Setup there
(`wine innosetup-6.x.exe /VERYSILENT`, then `wine .../ISCC.exe ...`).

`windows/hanami.ico` was made from `assets/hanami-icon.svg` with
`rsvg-convert` at 16 to 256 px, stored as PNG frames.

## macOS: app bundle (beta)

`macos/bundle.sh VERSION OUT_DIR BINARY...` makes `Hanami.app` and both
downloads from built binaries. The release builds Hanami for
`aarch64-apple-darwin` and `x86_64-apple-darwin` with
`MACOSX_DEPLOYMENT_TARGET=11.0` and passes both; `lipo` joins them into one
universal program. To make it yourself on a Mac:

    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    export MACOSX_DEPLOYMENT_TARGET=11.0
    cargo build --release -p hanami --target aarch64-apple-darwin
    cargo build --release -p hanami --target x86_64-apple-darwin
    packaging/macos/bundle.sh 0.3.0 dist target/aarch64-apple-darwin/release/hanami target/x86_64-apple-darwin/release/hanami

(One binary, like a plain `target/release/hanami`, works too and gives an
app for that kind of Mac only.) It uses only tools that come with macOS:

- `macos/Info.plist`, with the version filled in: bundle id
  `dev.lilygrove.hanami`, `LSUIElement` so there's no Dock icon (Hanami also
  asks for that itself, for when the bare program runs), macOS 11 or newer
- `macos/hanami.icns`, made from `macos/icon.svg` (the tray icon's sakura on
  the panel's plum, in the rounded square macOS gives apps) at 16 to 1024 px
  with `iconutil`
- an ad hoc signature (`codesign --sign -`), which Apple Silicon needs to
  run the program at all; without an Apple Developer ID the app isn't
  notarized, so a downloaded copy needs System Settings, Privacy & Security,
  Open Anyway the first time
- the disk image opens to a styled window: the app and a link to
  Applications over `macos/background.png` (and `background@2x.png` for
  Retina screens), with an arrow, "Drag Hanami to Applications" and what to
  do when macOS won't open it the first time. `dmgbuild`
  (`pip install dmgbuild`) lays it out from `macos/dmg-settings.py`; without
  it the script makes a plain window. The background is drawn by
  `macos/background.py` (needs `fonttools`, like the README cards) and
  rendered to PNG at 660 x 440 and 1320 x 880 with resvg, for example
  `resvg -w 1320 background.svg background@2x.png`. Finder writes the two
  names under the icons itself, black or white with the system's look, so
  each sits on a mid-tone pill both read on
- the zip is made with `ditto` so the signature survives

CI runs the script on every pull request with a stand-in program.

## Arch Linux: AUR

`aur/hanami-bin/` holds the `PKGBUILD`, `.SRCINFO` and `hanami.desktop`
for the `hanami-bin` package: it installs the released binary, the desktop
file, the icon and the licence. The names `hanami` and `hanami-bin` were free
on aur.archlinux.org in October 2026.

### Publishing for the first time

1. Make an account at <https://aur.archlinux.org/register>.
2. Make an SSH key just for the AUR and add the public half in your AUR
   account page under "SSH Public Key":

       ssh-keygen -t ed25519 -f ~/.ssh/aur -C aur
       cat ~/.ssh/aur.pub

   Tell SSH to use it, in `~/.ssh/config`:

       Host aur.archlinux.org
         IdentityFile ~/.ssh/aur
         User aur

3. Clone the (empty) package repository. The clone creates the package name:

       git clone ssh://aur@aur.archlinux.org/hanami-bin.git
       cd hanami-bin

4. Copy `PKGBUILD`, `.SRCINFO` and `hanami.desktop` from
   `packaging/aur/hanami-bin/` into it, check them, then push:

       makepkg --printsrcinfo > .SRCINFO
       git add PKGBUILD .SRCINFO hanami.desktop
       git commit -m "hanami-bin 0.2.0-1"
       git push origin master

   The AUR accepts only the `master` branch and refuses pushes where
   `.SRCINFO` is missing or out of date.

### Every release after that

1. In `PKGBUILD`, set `pkgver` to the new version, `pkgrel=1`, and replace
   the first two `sha256sums` with the sums of the new tar.gz and icon:

       curl -sL https://github.com/sjdsjadjajdjsa/hanami/releases/download/v0.2.0/hanami-linux-x86_64.tar.gz | sha256sum
       curl -sL https://raw.githubusercontent.com/sjdsjadjajdjsa/hanami/v0.2.0/assets/hanami-icon.svg | sha256sum

   (`updpkgsums` from `pacman-contrib` does this for you.) If
   `hanami.desktop` changed, copy the new one and update its sum too.
2. Check it builds: `makepkg -f` in that folder, and `namcap PKGBUILD
   *.pkg.tar.zst` if namcap is installed.
3. `makepkg --printsrcinfo > .SRCINFO`, commit both files with the new
   version as the message, push to the AUR repository, and copy the files
   back into `packaging/aur/hanami-bin/` in this repository.
