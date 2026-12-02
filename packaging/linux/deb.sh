#!/usr/bin/env bash
# Build a Debian package.
#
# Usage: bash packaging/linux/deb.sh <version>
set -euo pipefail

VERSION="${1:?usage: deb.sh <version>}"
PKG="build/deb"
OUT="dist/Ricreami-${VERSION}-linux-amd64.deb"

rm -rf "${PKG}"
mkdir -p "${PKG}/DEBIAN" \
         "${PKG}/usr/bin" \
         "${PKG}/usr/share/applications" \
         "${PKG}/usr/share/icons/hicolor/256x256/apps" \
         dist

install -m755 target/release/ricreami "${PKG}/usr/bin/ricreami"
install -m755 target/release/ricreami-mcp "${PKG}/usr/bin/ricreami-mcp"
install -m644 packaging/linux/ricreami.desktop "${PKG}/usr/share/applications/ricreami.desktop"

if [ -f icons/ricreami.png ]; then
  install -m644 icons/ricreami.png "${PKG}/usr/share/icons/hicolor/256x256/apps/ricreami.png"
fi

cat > "${PKG}/DEBIAN/control" <<CONTROL
Package: ricreami
Version: ${VERSION}
Section: graphics
Priority: optional
Architecture: amd64
Maintainer: Ricreami contributors <noreply@example.com>
Installed-Size: $(du -sk "${PKG}/usr" | cut -f1)
Depends: libxkbcommon0, libgl1, libx11-6
Recommends: fonts-dejavu-core
Description: Blender-inspired 3D studio written in Rust
 Ricreami is a small 3D modeler with a native desktop editor, a built-in MCP
 server for AI agents, and a shared Rust geometry engine.
CONTROL

dpkg-deb --build --root-owner-group "${PKG}" "${OUT}"

ls -l dist
