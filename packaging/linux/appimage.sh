#!/usr/bin/env bash
# Build a portable AppImage.
#
# Usage: bash packaging/linux/appimage.sh <version>
set -euo pipefail

VERSION="${1:?usage: appimage.sh <version>}"
NAME="Ricreami"
APPDIR="build/${NAME}.AppDir"
OUT="dist/${NAME}-${VERSION}-linux-x86_64.AppImage"

rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin" \
         "${APPDIR}/usr/share/applications" \
         "${APPDIR}/usr/share/icons/hicolor/256x256/apps" \
         dist

install -m755 target/release/ricreami "${APPDIR}/usr/bin/ricreami"
install -m755 target/release/ricreami-mcp "${APPDIR}/usr/bin/ricreami-mcp"
install -m644 packaging/linux/ricreami.desktop "${APPDIR}/usr/share/applications/ricreami.desktop"
install -m644 packaging/linux/ricreami.desktop "${APPDIR}/ricreami.desktop"

if [ -f icons/ricreami.png ]; then
  install -m644 icons/ricreami.png "${APPDIR}/usr/share/icons/hicolor/256x256/apps/ricreami.png"
  install -m644 icons/ricreami.png "${APPDIR}/ricreami.png"
else
  echo "warning: icons/ricreami.png missing, the AppImage will use a generic icon" >&2
fi

cat > "${APPDIR}/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/ricreami" "$@"
RUN
chmod +x "${APPDIR}/AppRun"

TOOL="$(mktemp -d)/appimagetool"
if ! curl -fsSL -o "${TOOL}" \
  "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"; then
  # Older location, kept as a fallback if the project moves its releases again.
  curl -fsSL -o "${TOOL}" \
    "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage"
fi
chmod +x "${TOOL}"

# --appimage-extract-and-run avoids needing FUSE inside CI containers.
ARCH=x86_64 "${TOOL}" --appimage-extract-and-run "${APPDIR}" "${OUT}"

ls -l dist
