#!/usr/bin/env sh
# Install the latest Ricreami release on Linux or macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/aertical17-byte/Ricreami/main/scripts/install.sh | sh
#
# Environment:
#   RICREAMI_VERSION  release tag to install (default: latest)
#   RICREAMI_PREFIX   install directory (default: $HOME/.local)

set -eu

REPO="aertical17-byte/Ricreami"
VERSION="${RICREAMI_VERSION:-latest}"
PREFIX="${RICREAMI_PREFIX:-$HOME/.local}"
BINDIR="$PREFIX/bin"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)  os_part="linux" ;;
  Darwin) os_part="macos" ;;
  *) echo "unsupported OS: $os (use the release archive for your platform)" >&2; exit 1 ;;
esac

case "$arch" in
  x86_64|amd64) arch_part="x86_64" ;;
  arm64|aarch64) arch_part="aarch64" ;;
  *) echo "unsupported architecture: $arch" >&2; exit 1 ;;
esac

asset="ricreami-${os_part}-${arch_part}.tar.gz"

if [ "$VERSION" = "latest" ]; then
  url="https://github.com/${REPO}/releases/latest/download/${asset}"
else
  url="https://github.com/${REPO}/releases/download/${VERSION}/${asset}"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "downloading $url"
if ! curl -fsSL "$url" -o "$tmp/ricreami.tar.gz"; then
  echo "download failed. Check that a release with ${asset} exists:" >&2
  echo "  https://github.com/${REPO}/releases" >&2
  exit 1
fi

tar -xzf "$tmp/ricreami.tar.gz" -C "$tmp"

mkdir -p "$BINDIR"
for bin in ricreami ricreami-mcp; do
  if [ -f "$tmp/$bin" ]; then
    install -m 755 "$tmp/$bin" "$BINDIR/$bin"
    echo "installed $BINDIR/$bin"
  fi
done

case ":$PATH:" in
  *":$BINDIR:"*) ;;
  *) echo "note: add $BINDIR to your PATH to run ricreami from anywhere" ;;
esac
