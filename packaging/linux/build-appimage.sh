#!/usr/bin/env bash
# Builds Idzy-Linux.AppImage from target/release/Idzy.
# Usage: packaging/linux/build-appimage.sh [path/to/appimagetool]
set -euo pipefail
cd "$(dirname "$0")/../.."
TOOL="${1:-appimagetool}"
APP=target/appimage/Idzy.AppDir
rm -rf target/appimage && mkdir -p "$APP/usr/bin" "$APP/usr/share/applications" "$APP/usr/share/icons/hicolor/512x512/apps"
cp target/release/Idzy "$APP/usr/bin/Idzy"
cp packaging/linux/pasukaba.desktop "$APP/pasukaba.desktop"
cp packaging/linux/pasukaba.desktop "$APP/usr/share/applications/"
cp packaging/linux/pasukaba.png "$APP/pasukaba.png"
cp packaging/linux/pasukaba.png "$APP/usr/share/icons/hicolor/512x512/apps/"
cat > "$APP/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/Idzy" "$@"
RUN
chmod +x "$APP/AppRun" "$APP/usr/bin/Idzy"
ARCH=x86_64 "$TOOL" --no-appstream "$APP" target/Idzy-Linux.AppImage
echo "built target/Idzy-Linux.AppImage"
