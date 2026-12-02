# Install

Three ways, in order of convenience.

## Prebuilt packages

Every release ships installers built from the same commit as the source, by
`.github/workflows/release.yml`.

| Platform | File | How to install |
| --- | --- | --- |
| macOS 11+ (Apple Silicon) | `Ricreami-<version>-macos-aarch64.dmg` | Open the image, drag **Ricreami** onto **Applications** |
| Windows 10/11 (x64) | `Ricreami-<version>-windows-x86_64-setup.exe` | Run the wizard; Start Menu entry and optional desktop shortcut, uninstall from *Apps* |
| Linux (portable) | `Ricreami-<version>-linux-x86_64.AppImage` | `chmod +x` the file and run it |
| Debian / Ubuntu | `Ricreami-<version>-linux-amd64.deb` | `sudo apt install ./Ricreami-<version>-linux-amd64.deb` |
| Any | `…-linux-x86_64.tar.gz`, `…-windows-x86_64.zip`, `…-macos-aarch64.tar.gz` | Raw binaries, no installer |

`ricreami-mcp`, the MCP server, ships next to `ricreami` in every package.

### macOS

The `.app` inside the disk image carries an ad-hoc signature, which is what Apple
Silicon requires to launch a locally built binary. Gatekeeper still treats it as
an unidentified developer: right-click the app and choose *Open* the first time,
or allow it under *System Settings → Privacy & Security*.

### Windows

The setup is a single self-contained `.exe` compiled with Inno Setup, with full
file-version metadata in *Properties → Details*. It installs per-user (no admin
prompt) and **upgrades in place**: the application id is fixed, so a newer setup
replaces the existing installation in the same folder and keeps its shortcuts and
uninstall entry.

It is unsigned unless a certificate is configured, so SmartScreen may show
*Windows protected your PC*: choose *More info → Run anyway*, or verify the
SHA-256 digest first. To enable signing, set the repository secrets
`WINDOWS_PFX_BASE64` and `WINDOWS_PFX_PASSWORD`; the release workflow then signs
both binaries and the installer with `signtool`.

### Linux

The AppImage needs no installation and no root. The `.deb` depends on
`libxkbcommon0`, `libgl1` and `libx11-6`, which desktop systems already have.

## From source

Requires Rust **1.88 or newer**.

```bash
git clone https://github.com/aertical17-byte/Ricreami.git
cd Ricreami

cargo build --release
cargo run --release -p ricreami-app
```

The binaries are written to `target/release/ricreami` (editor) and
`target/release/ricreami-mcp` (MCP server). To put them on your `PATH`:

```bash
cargo install --path crates/ricreami-app
cargo install --path crates/ricreami-mcp
```

System packages, if the build complains:

```bash
# Debian / Ubuntu
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libx11-dev libgl1-mesa-dev
```

On macOS the Xcode command line tools are enough; on Windows you need the MSVC
build tools (`rustup default stable-msvc`).

## Building the installers yourself

The scripts the release workflow uses run locally, on the matching platform:

```bash
bash packaging/build-all.sh          # version from Cargo.toml
bash packaging/build-all.sh 0.1.0    # or explicit
```

That produces `.dmg` on macOS, `.AppImage` + `.deb` on Linux, and the Inno Setup
`.exe` on Windows (from Git Bash, with Inno Setup 6 installed). Icons are rendered
from `assets/*.svg` when `rsvg-convert`, ImageMagick or Inkscape is available.

## Verifying a download

Each release includes `SHA256SUMS.txt`:

```bash
sha256sum -c SHA256SUMS.txt        # Linux
shasum -a 256 -c SHA256SUMS.txt    # macOS
certutil -hashfile <file> SHA256   # Windows
```

If a digest does not match, do not run the file: download it again and, if it
still fails, open an issue.

## WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
cargo build -p ricreami-wasm --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/ricreami_wasm.wasm \
  --target web --out-dir ./pkg
```

See [Usage](usage.md?id=webassembly) for the JavaScript side.
