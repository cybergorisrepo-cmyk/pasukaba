#!/usr/bin/env bash
# Builds Pasukaba-Linux.AppImage from target/release/Pasukaba.
# Usage: packaging/linux/build-appimage.sh [path/to/appimagetool]
set -euo pipefail
cd "$(dirname "$0")/../.."
TOOL="${1:-appimagetool}"
APP=target/appimage/Pasukaba.AppDir
rm -rf target/appimage && mkdir -p "$APP/usr/bin" "$APP/usr/share/applications" "$APP/usr/share/icons/hicolor/512x512/apps"
cp target/release/Pasukaba "$APP/usr/bin/Pasukaba"
cp packaging/linux/pasukaba.desktop "$APP/pasukaba.desktop"
cp packaging/linux/pasukaba.desktop "$APP/usr/share/applications/"
cp packaging/linux/pasukaba.png "$APP/pasukaba.png"
cp packaging/linux/pasukaba.png "$APP/usr/share/icons/hicolor/512x512/apps/"
cat > "$APP/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/Pasukaba" "$@"
RUN
chmod +x "$APP/AppRun" "$APP/usr/bin/Pasukaba"
ARCH=x86_64 "$TOOL" --no-appstream "$APP" target/Pasukaba-Linux.AppImage
echo "built target/Pasukaba-Linux.AppImage"
