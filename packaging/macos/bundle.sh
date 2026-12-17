#!/usr/bin/env bash
# Packs built hanami binaries into Hanami.app, then a disk image and a zip.
#
#   packaging/macos/bundle.sh VERSION OUT_DIR BINARY [BINARY...]
#
# Two binaries (Apple Silicon and Intel) become one universal program with
# lipo. Writes OUT_DIR/Hanami.app, OUT_DIR/hanami-macos-universal.dmg and
# OUT_DIR/hanami-macos-universal.zip. Uses tools that come with macOS (lipo,
# codesign, ditto, hdiutil) and, for the disk image's styled window,
# dmgbuild (pip install dmgbuild; set DMGBUILD to its path if it isn't on
# the PATH). Without dmgbuild the disk image is a plain window.
#
# The app is signed ad hoc (no Apple Developer ID), which Apple Silicon
# needs to run it at all; it isn't notarized, so the first start of a
# download needs System Settings, Privacy & Security, Open Anyway.
set -euo pipefail

version=${1:?version, like 0.3.0}
out=${2:?output folder}
shift 2
[ $# -ge 1 ] || { echo "give at least one hanami binary" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)

mkdir -p "$out"
app="$out/Hanami.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

if [ $# -eq 1 ]; then
  cp "$1" "$app/Contents/MacOS/hanami"
else
  lipo -create "$@" -output "$app/Contents/MacOS/hanami"
fi
chmod 755 "$app/Contents/MacOS/hanami"
sed "s/@VERSION@/$version/g" "$here/Info.plist" > "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
cp "$here/hanami.icns" "$app/Contents/Resources/hanami.icns"
cp "$root/README.md" "$root/GUIDE.md" "$root/LICENSE" "$app/Contents/Resources/"
plutil -lint "$app/Contents/Info.plist" >/dev/null

codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict "$app"

# The zip keeps the app's signature and permissions only when ditto makes it.
rm -f "$out/hanami-macos-universal.zip" "$out/hanami-macos-universal.dmg"
ditto -c -k --keepParent "$app" "$out/hanami-macos-universal.zip"

# The disk image opens to the app and a link to Applications to drag it onto,
# laid out over background.png (see dmg-settings.py).
dmgbuild=${DMGBUILD:-$(command -v dmgbuild || true)}
if [ -n "$dmgbuild" ]; then
  "$dmgbuild" -s "$here/dmg-settings.py" -D app="$app" -D here="$here" "Hanami $version" \
    "$out/hanami-macos-universal.dmg"
else
  echo "dmgbuild not found: making a plain disk image" >&2
  stage=$(mktemp -d)
  trap 'rm -rf "$stage"' EXIT
  ditto "$app" "$stage/Hanami.app"
  ln -s /Applications "$stage/Applications"
  hdiutil create -quiet -volname "Hanami $version" -srcfolder "$stage" -fs HFS+ -format UDZO \
    "$out/hanami-macos-universal.dmg"
fi
