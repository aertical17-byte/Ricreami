# Ricreami

<img src="assets/logo.svg" alt="Ricreami logo" width="120" height="120">

**Documentation:** https://aertical17-byte.github.io/Ricreami/

[Documentation](https://aertical17-byte.github.io/Ricreami/) ·
[Install](docs/install.md) · [Usage](docs/usage.md) · [MCP](docs/mcp.md) ·
[Architecture](docs/architecture.md)

A Blender-inspired 3D studio written in Rust: fast geometry core, native desktop
editor, built-in MCP server for AI agents, and WebAssembly bindings from the same
engine.

Ricreami is **not** a reimplementation of Blender. It is a small, focused 3D
modeler that keeps Blender's dark, panel-based workflow and a familiar vocabulary
(Outliner, Properties, Timeline, Edit Mode) while staying hackable: one Rust
workspace, no scripting layer between you and the geometry.

```
┌──────────────────────────────────────────────────────────────┐
│ RICREAMI   File  Render  ?                    ▶ Play  Frame  │
├──────────────────────────────────────────────────────────────┤
│ Primitive: Cubo Sfera Piano Cilindro Cono Toro   Duplica …    │
├───────────────────────────────────────────┬──────────────────┤
│                                           │  Collezione      │
│              viewport (CPU)               │  Proprietà       │
│         orbit / zoom / click-select        │  Materiale       │
│                                           │  Luci            │
├───────────────────────────────────────────┴──────────────────┤
│ Frame 0/120 · ● modifiche non salvate                        │
└──────────────────────────────────────────────────────────────┘
```

## Contents

- [What it does](#what-it-does)
- [Documentation](#documentation)
- [How it works](#how-it-works)
- [Requirements](#requirements)
- [Install](#install)
- [Usage](#usage)
- [MCP: driving Ricreami from an AI agent](#mcp-driving-ricreami-from-an-ai-agent)
- [WebAssembly](#webassembly)
- [Project layout](#project-layout)
- [Status and limitations](#status-and-limitations)
- [License](#license)

## What it does

| Area | Supported |
| --- | --- |
| Primitives | cube, sphere, plane, cylinder, cone, torus |
| Object transforms | location, rotation (Euler, degrees), uniform/non-uniform scale |
| Mesh editing | vertex and face selection, subdivide (1→4), extrude a face |
| Materials | base color (RGBA), metallic, roughness |
| Lighting | sun, point, area lights with color and energy |
| Camera | orbit (yaw/pitch), distance, field of view |
| Animation | keyframes on location / rotation / scale, linear or smooth easing, 0–120 frames |
| Render | CPU rasterizer to PNG (1600×1200 or any size via MCP) |
| Export | binary glTF (`.glb`), Wavefront (`.obj`), scene JSON |
| Automation | MCP over stdio, plus an in-app command console |
| Embedding | WebAssembly bindings for the same core |

Everything is stored in a plain JSON scene file (`scene.ric.json`), which is the
contract between the editor and any agent connected over MCP.

## Documentation

Published at **https://aertical17-byte.github.io/Ricreami/**.

The manual lives in [`docs/`](docs) and is a
[Docsify](https://docsify.js.org) site: plain Markdown rendered in the browser,
with no build step and no generated HTML.

- [Overview](docs/README.md) · [Install](docs/install.md) · [Usage](docs/usage.md)
  · [MCP](docs/mcp.md) · [Architecture](docs/architecture.md)
- `docs/_sidebar.md` and `docs/_navbar.md` define the navigation,
  `docs/assets/theme.css` applies the editor's palette.

That address is published by `.github/workflows/docs.yml`. On its first run the
workflow enables GitHub Pages for the repository (`configure-pages` with
`enablement: true`) and deploys the folder, so there is nothing to switch on by
hand.

If you prefer a deployment without CI, the same folder can be served by Pages
directly: *Settings → Pages → Source: **Deploy from a branch***, branch `main`,
folder `/docs`. Both paths work because `docs/.nojekyll` stops Jekyll from
dropping the files Docsify fetches (`_sidebar.md`, `_navbar.md`, `_coverpage.md`).

Until the site is up, read the same pages in the repository, or serve them
locally:

```bash
python3 -m http.server -d docs 8080    # then open http://localhost:8080
```

Opening `docs/index.html` directly from the filesystem does not work: Docsify
fetches the Markdown over HTTP, so it needs a server.

## How it works

Ricreami is a Cargo workspace of four crates. All geometry, math, animation and
serialization live in one core, so the desktop app, the MCP server and the WASM
build cannot drift apart.

```
        ┌──────────────────┐
        │  ricreami-core   │  meshes, scene, animation, render, export
        └────────┬─────────┘
      ┌──────────┼───────────┬─────────────────┐
      │          │           │                 │
┌─────▼─────┐ ┌──▼───────┐ ┌─▼──────────┐ ┌────▼─────────┐
│ricreami-  │ │ricreami- │ │ricreami-   │ │ricreami-wasm │
│app (egui) │ │mcp (io)  │ │core (lib)  │ │(wasm-bindgen)│
└───────────┘ └──────────┘ └────────────┘ └──────────────┘
```

**Geometry.** `Mesh` holds a vertex list and a triangle list (`[u32; 3]`).
Normals are derived, not stored: face normals come from the cross product of two
edges, vertex normals are the normalized sum of adjacent face normals. Subdivision
inserts edge midpoints with a cache so shared edges are split once, producing four
triangles per face. Extrusion duplicates the three vertices of a face, offsets
them, rebuilds the face and stitches three side quads.

**Math.** `glam` provides `Vec3`, `Mat4`, `Quat`. A model matrix is built as
scale → rotation → translation, and the renderer multiplies model, view and
projection into a single matrix per object.

**Rendering.** The viewport is not a GPU pipeline. `render_to_image` projects
every triangle to screen space and fills it with a scanline-free bounding-box
test: for each pixel inside the triangle's box, three edge functions decide
whether the pixel is inside. Shading is flat: an ambient term plus a directional
sun term `max(dot(n, sun), 0) * 0.65`. The resulting RGB buffer becomes an egui
texture each frame when the scene changes. That keeps the dependency graph small
and the output deterministic, at the cost of smooth shading and shadows.

**Scene format.** `Scene::to_file` / `Scene::from_file` convert between the runtime
types (with `HashSet` selections, `Vec3`, `Quat`) and a JSON DTO with plain arrays.
The DTO is what the editor saves and what an agent reads and writes. This is why a
single `scene.ric.json` is enough to keep a human and an agent on the same scene.

**Commands.** `Command` is a serde-tagged enum (`{"op": "add_primitive", …}`) and
`apply_command` is the only mutation entry point. The GUI buttons, the in-app
console and every MCP tool call all go through it, so behaviour cannot diverge.

**MCP.** The server speaks JSON-RPC 2.0 over stdio (newline-delimited messages).
It answers `initialize`, `ping`, `tools/list`, `tools/call`, exposes three tools
and, after each mutating call, writes the scene file back to disk. Start the editor
on the same file and both sides stay in sync.

## Requirements

- Rust **1.88 or newer** (stable). `rustup` is the easiest way to get it.
- Linux: `libxkbcommon-dev`, `libx11-dev`, `libgl1-mesa-dev` (egui/glow backend).
- macOS: Xcode command line tools.
- Windows: MSVC build tools.
- Optional: `wasm32-unknown-unknown` target and `wasm-bindgen-cli` for the WASM build.

## Install

### From source (recommended for now)

```bash
git clone https://github.com/aertical17-byte/Ricreami.git
cd Ricreami

# build everything
cargo build --release

# run the editor
cargo run --release -p ricreami-app
```

The editor binary is written to `target/release/ricreami`, the MCP server to
`target/release/ricreami-mcp`.

Install them on your `PATH`:

```bash
cargo install --path crates/ricreami-app
cargo install --path crates/ricreami-mcp
```

Linux system packages, for reference:

```bash
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libx11-dev libgl1-mesa-dev
```

### Prebuilt packages

Every release ships installers for the three desktop platforms. They are built by
`.github/workflows/release.yml` from the same commit, so the binaries match the
source you are reading.

| Platform | File | How to install |
| --- | --- | --- |
| macOS 11+ (Apple Silicon) | `Ricreami-<version>-macos-aarch64.dmg` | Open the image, drag **Ricreami** onto **Applications** |
| Windows 10/11 (x64) | `Ricreami-<version>-windows-x86_64-setup.exe` | Run the installer wizard; Start Menu and optional desktop shortcut, uninstall from *Apps* |
| Linux (portable) | `Ricreami-<version>-linux-x86_64.AppImage` | `chmod +x` the file and run it |
| Debian / Ubuntu | `Ricreami-<version>-linux-amd64.deb` | `sudo apt install ./Ricreami-<version>-linux-amd64.deb` |
| Any | `…-linux-x86_64.tar.gz`, `…-windows-x86_64.zip`, `…-macos-aarch64.tar.gz` | Raw binaries, no installer |

`ricreami-mcp`, the MCP server, is packaged next to `ricreami` in every one of
them.

**macOS.** The `.app` inside the disk image carries an ad-hoc signature, which is
what Apple Silicon requires to launch a locally built binary. Gatekeeper still
treats it as an unidentified developer: right-click the app and choose *Open* the
first time, or allow it under *System Settings → Privacy & Security*.

**Windows.** `Ricreami-<version>-windows-x86_64-setup.exe` is a single,
self-contained setup program compiled from `packaging/windows/ricreami.iss` with
Inno Setup; the `.iss` is only its source and is never shipped. It installs
per-user (no admin prompt), carries full file-version metadata (open
*Properties → Details* to see product, version, publisher and description), and
**upgrades in place**: the AppId is a fixed GUID, so a newer setup replaces the
existing installation in the same folder and keeps its shortcuts, desktop icon
and uninstall entry instead of adding a second Ricreami.

The build is unsigned unless a certificate is provided. Without one, SmartScreen
shows *Windows protected your PC* on first run: choose *More info → Run anyway*,
or check the SHA-256 digest first. To sign, add the repository secrets
`WINDOWS_PFX_BASE64` (base64 of your `.pfx`) and `WINDOWS_PFX_PASSWORD`; the
release workflow then signs both binaries and the installer with `signtool`,
timestamping them and verifying the signature.

**Linux.** The AppImage needs no installation and no root. The `.deb` pulls
`libxkbcommon0`, `libgl1` and `libx11-6`, which every desktop system already has.

### Verifying a download

Each release includes `SHA256SUMS.txt`:

```bash
sha256sum -c SHA256SUMS.txt        # Linux
shasum -a 256 -c SHA256SUMS.txt    # macOS
certutil -hashfile <file> SHA256   # Windows
```

If a digest does not match, do not run the file: download it again from the
release page and, if it still fails, open an issue.

`scripts/install.sh` automates the download of the latest release on Linux and
macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/aertical17-byte/Ricreami/main/scripts/install.sh | sh
```

### Building the installers yourself

The same scripts the release workflow uses are runnable locally, on the matching
operating system:

```bash
bash packaging/build-all.sh            # uses the version in Cargo.toml
bash packaging/build-all.sh 0.1.0      # or an explicit version
```

This produces `.dmg` and `.tar.gz` on macOS, `.AppImage`, `.deb` and `.tar.gz` on
Linux, and the Inno Setup `.exe` plus `.zip` on Windows (run it from Git Bash with
Inno Setup 6 installed). Icons are rendered from `assets/*.svg` when
`rsvg-convert`, ImageMagick or Inkscape is available, and skipped otherwise.

### Verifying a build yourself

```bash
cargo check --workspace --all-targets
cargo test -p ricreami-core
rustup target add wasm32-unknown-unknown
cargo check -p ricreami-wasm --target wasm32-unknown-unknown
```

## Usage

Ricreami opens with a demo scene: a ground plane, a cube, a sphere, a sun and a
point light. Nothing is hidden behind a modal — the panels behave like Blender's.

**Viewport**

| Input | Action |
| --- | --- |
| drag (primary button) | orbit the camera |
| mouse wheel | zoom in / out |
| click | select the object under the cursor |

**Adding and changing things**

- `Primitive:` buttons add a cube, sphere, plane, cylinder, cone or torus.
- The right panel has four tabs:
  - **Scena** — outliner, name, location / rotation / scale, material, lights.
  - **Render** — camera sliders, PNG render, GLB and OBJ export.
  - **Animazione** — frame slider, play / pause, keyframes for the selected object.
  - **MCP / AI** — the command console and the agent log.
- **Modalità Modifica** switches the viewport to mesh editing: selected vertices
  are drawn in orange, and the property panel gains *Suddividi* (subdivide) and
  *Estrudi faccia 0* (extrude the first face).

**Files.** *Salva* writes `scene.ric.json` in the working directory, *Apri* reads it.
*Render PNG* writes `render.png`, *GLB* writes `scene.glb`, *OBJ* writes `scene.obj`.

The status bar shows whether the scene has unsaved changes.

## MCP: driving Ricreami from an AI agent

The MCP server is a normal stdio MCP server, so any MCP-capable client can drive
it. It exposes:

| Tool | Purpose |
| --- | --- |
| `ricreami_command` | run one operation (`{"op": "...", ...}`) |
| `ricreami_scene` | return the whole scene as JSON (read-only) |
| `ricreami_help` | list every operation and its arguments |

Start it on the scene file the editor has open:

```bash
ricreami-mcp --scene scene.ric.json
```

A typical client configuration (for example a `mcp.json`):

```json
{
  "mcpServers": {
    "ricreami": {
      "command": "/absolute/path/to/ricreami-mcp",
      "args": ["--scene", "/absolute/path/to/scene.ric.json"]
    }
  }
}
```

Then ask the agent for things like *“add a torus, make it metallic blue and
keyframe a rotation over 60 frames”*, and reload the scene in the editor
(*Apri*) to see the result. After each mutating call the server persists the scene,
so the file on disk is always the current state.

The full operation list is in [docs/mcp.md](docs/mcp.md). Quick example:

```json
{"op": "add_primitive", "kind": "torus"}
{"op": "transform", "id": 2, "location": [0, 1.2, 0], "rotation_deg": [0, 30, 0]}
{"op": "set_material", "id": 2, "color": [0.2, 0.45, 0.95, 1.0], "metallic": 0.9, "roughness": 0.2}
{"op": "keyframe", "id": 2, "property": "rotation", "frame": 0, "value": [0, 0, 0]}
{"op": "keyframe", "id": 2, "property": "rotation", "frame": 60, "value": [0, 360, 0]}
{"op": "render", "path": "render.png", "width": 1600, "height": 1200}
```

You can try the same commands without a client: paste them into the **MCP / AI**
tab in the app and press *Esegui comando*.

## WebAssembly

`ricreami-wasm` compiles the core to `wasm32-unknown-unknown`:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
cargo build -p ricreami-wasm --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/ricreami_wasm.wasm \
  --target web --out-dir ./pkg
```

The generated module exposes a `Ricreami` class:

```js
import init, { Ricreami } from "./pkg/ricreami_wasm.js";

await init();
const app = new Ricreami();

app.command(JSON.stringify({ op: "add_primitive", kind: "sphere" }));
const bytes = app.render(640, 480);   // RGBA8, 640*480*4
console.log(JSON.parse(app.sceneJson()));
```

This is the same engine the desktop app runs, so a browser front-end and the
native editor operate on identical geometry.

## Project layout

```
.
├── Cargo.toml                  workspace, shared version and release profile
├── crates
│   ├── ricreami-core           engine: math, mesh, scene, animation, render, export, commands
│   ├── ricreami-app            native desktop editor (egui / eframe)
│   ├── ricreami-mcp            MCP stdio server
│   └── ricreami-wasm           wasm-bindgen bindings
├── docs                        Docsify site: overview, install, usage, MCP, architecture
├── examples                    agent sessions and command snippets
├── assets                      logo and disk image background (SVG sources)
├── packaging                   macOS bundle + dmg, Windows Inno Setup, Linux AppImage/deb
├── scripts                     install helper
└── .github/workflows           CI and release builds
```

## Status and limitations

Version **0.1.1**. The engine, editor, MCP server and WASM bindings are
implemented and covered by CI (`cargo check` for every crate, including the WASM
target, and the core test suite).

Known gaps, stated plainly:

- The viewport is a CPU rasterizer: flat shading, no shadows, no transparency,
  no textures. It is fast for the scene sizes this tool is built for, not a
  replacement for a real-time renderer.
- Mesh editing is intentionally small: selection, subdivide and extrude. There is
  no bevel, loop cut, knife, UV unwrap or modifier stack.
- Animation supports one track per object per property, with linear or smooth
  easing. No curve editor, no NLA, no constraints.
- No undo stack yet; *Salva* / *Apri* is the safety net.
- The material model is a small subset of glTF PBR (base color, metallic,
  roughness); it exports to glTF, but not every glTF feature imports back.
- The scene file is JSON and rewritten whole on each save, which is fine at this
  scale and not intended for very large scenes.

## License

MIT. See [LICENSE](LICENSE).
