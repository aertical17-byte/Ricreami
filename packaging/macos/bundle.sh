#!/usr/bin/env bash
# Build Ricreami.app and a styled disk image.
#
# Expects target/release/ricreami and icons/AppIcon.icns + icons/dmg-background.png
# to exist (the release workflow generates the icons from assets/).
#
# Usage: bash packaging/macos/bundle.sh <version>
set -euo pipefail

VERSION="${1:?usage: bundle.sh <version>}"
NAME="Ricreami"
BUNDLE="build/${NAME}.app"
DMG="dist/${NAME}-${VERSION}-macos-aarch64.dmg"

rm -rf build dist
mkdir -p "${BUNDLE}/Contents/MacOS" "${BUNDLE}/Contents/Resources" dist

install -m755 target/release/ricreami "${BUNDLE}/Contents/MacOS/ricreami"
install -m755 target/release/ricreami-mcp "${BUNDLE}/Contents/MacOS/ricreami-mcp"
install -m644 packaging/macos/Info.plist "${BUNDLE}/Contents/Info.plist"
if [ -f icons/AppIcon.icns ]; then
  install -m644 icons/AppIcon.icns "${BUNDLE}/Contents/Resources/AppIcon.icns"
fi

/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString ${VERSION}" "${BUNDLE}/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion ${VERSION}" "${BUNDLE}/Contents/Info.plist"

# Ad-hoc signature: without one, Apple Silicon refuses to launch the bundle.
if ! codesign --force --deep --sign - "${BUNDLE}"; then
  echo "warning: ad-hoc codesign failed, the bundle stays unsigned" >&2
fi

BACKGROUND=""
if [ -f icons/dmg-background.png ]; then
  BACKGROUND="--background icons/dmg-background.png"
fi

if command -v create-dmg >/dev/null 2>&1; then
  # create-dmg styles the window through Finder; if that is unavailable in the
  # runner the fallback below still produces a working image.
  create-dmg \
    --volname "${NAME} ${VERSION}" \
    ${BACKGROUND} \
    --window-pos 120 120 \
    --window-size 640 420 \
    --icon-size 128 \
    --icon "${NAME}.app" 170 200 \
    --app-drop-link 470 200 \
    --no-internet-enable \
    --overwrite \
    "${DMG}" "${BUNDLE}" || true
fi

if [ ! -f "${DMG}" ]; then
  echo "falling back to a plain hdiutil image"
  hdiutil create -volname "${NAME} ${VERSION}" -srcfolder "${BUNDLE}" -ov -format UDZO "${DMG}"
fi

tar -czf "dist/${NAME}-${VERSION}-macos-aarch64.tar.gz" -C build "${NAME}.app"

ls -l dist
