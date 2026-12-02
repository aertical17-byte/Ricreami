#!/usr/bin/env bash
# Build the release packages for the machine you are on.
#
#   bash packaging/build-all.sh [version]
#
# macOS   -> Ricreami-<v>-macos-aarch64.dmg and .tar.gz
# Linux   -> Ricreami-<v>-linux-x86_64.AppImage, .deb and .tar.gz
# Windows -> Ricreami-<v>-windows-x86_64-setup.exe and .zip (run from Git Bash)
#
# Icons are generated from the SVG sources when a converter is available; they
# are optional everywhere except the Windows installer, where the script falls
# back to the default Inno Setup icon.
set -euo pipefail

VERSION="${1:-$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')}"
case "$(uname -s)" in
  Darwin) PLATFORM="macos" ;;
  Linux) PLATFORM="linux" ;;
  MINGW*|MSYS*|CYGWIN*) PLATFORM="windows" ;;
  *) echo "unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac

echo "Ricreami ${VERSION} on ${PLATFORM}"

cargo build --release -p ricreami-app -p ricreami-mcp

# --- icons -------------------------------------------------------------------
render_svg() {
  local source="$1" size="$2" out="$3"
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w "$size" -h "$size" "$source" -o "$out"
  elif command -v magick >/dev/null 2>&1; then
    magick -background none -density 512 "$source" -resize "${size}x${size}" "$out"
  elif command -v inkscape >/dev/null 2>&1; then
    inkscape "$source" -w "$size" -h "$size" -o "$out"
  else
    return 1
  fi
}

render_background() {
  local source="assets/dmg-background.svg" out="icons/dmg-background.png"
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w 640 -h 420 "$source" -o "$out"
  elif command -v magick >/dev/null 2>&1; then
    magick -background none -density 192 "$source" -resize 640x420! "$out"
  elif command -v inkscape >/dev/null 2>&1; then
    inkscape "$source" -w 640 -h 420 -o "$out"
  else
    return 1
  fi
}

if [ ! -d icons ]; then
  mkdir -p icons
  if render_svg assets/logo.svg 256 icons/ricreami.png; then
    for size in 1024 512 256 128 64 32; do
      render_svg assets/logo.svg "$size" "icons/ricreami-${size}.png" || true
    done
    render_background || true
    if command -v icotool >/dev/null 2>&1 && [ -f icons/ricreami-32.png ]; then
      icotool -c -o icons/ricreami.ico \
        icons/ricreami-256.png icons/ricreami-128.png \
        icons/ricreami-64.png icons/ricreami-32.png || true
    fi
    if command -v png2icns >/dev/null 2>&1 && [ -f icons/ricreami-32.png ]; then
      png2icns icons/AppIcon.icns \
        icons/ricreami-512.png icons/ricreami-256.png \
        icons/ricreami-128.png icons/ricreami-32.png || true
    fi
  else
    echo "note: no SVG converter found, packaging without custom icons"
  fi
fi

# --- packages ----------------------------------------------------------------
mkdir -p dist

case "$PLATFORM" in
  macos)
    bash packaging/macos/bundle.sh "$VERSION"
    ;;
  linux)
    bash packaging/linux/appimage.sh "$VERSION"
    bash packaging/linux/deb.sh "$VERSION"
    tar -czf "dist/Ricreami-${VERSION}-linux-x86_64.tar.gz" \
      -C target/release ricreami ricreami-mcp
    ;;
  windows)
    ISCC="/c/Program Files (x86)/Inno Setup 6/ISCC.exe"
    if [ -x "$ISCC" ]; then
      RICREAMI_VERSION="$VERSION" "$ISCC" "packaging/windows/ricreami.iss"
    else
      echo "Inno Setup not found; skipping the .exe installer" >&2
      echo "install it from https://jrsoftware.org/isinfo.php and rerun" >&2
    fi
    if command -v powershell >/dev/null 2>&1; then
      powershell -NoProfile -Command \
        "Compress-Archive -Force -Path target/release/ricreami.exe,target/release/ricreami-mcp.exe,README.md,LICENSE -DestinationPath 'dist/Ricreami-${VERSION}-windows-x86_64.zip'"
    fi
    ;;
esac

cd dist && sha256sum ./* 2>/dev/null > SHA256SUMS.txt || shasum -a 256 ./* > SHA256SUMS.txt
echo
echo "packages in dist/:"
ls -l
