# Changelog

All notable changes to Ricreami are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-02

First public packaged release.

### Changed

- Repository is public, so GitHub Actions and GitHub Pages are available.
- Documentation is served from the `docs` folder on `main` (branch deployment),
  at https://aertical17-byte.github.io/Ricreami/.

### Fixed

- Editor compiles on all targets (`rust` and `wasm` jobs are green), and the
  Desktop docs theme now uses Docsify 5 CSS variables.

## [0.1.0] - 2026-10-23

First working release.

### Added

- `ricreami-core` engine crate:
  - `Mesh` with triangle storage, derived face and vertex normals, and six
    primitives (cube, sphere, plane, cylinder, cone, torus).
  - Mesh operations: vertex/face selection sets, subdivide (1 → 4 triangles),
    face extrude, face deletion with index remapping.
  - `Scene` with objects, lights (sun / point / area), orbit camera, and a JSON
    DTO round-trip (`scene.ric.json`).
  - Keyframe animation on location, rotation and scale, with linear and smooth
    easing, sampled per frame.
  - CPU rasterizer producing PNG output (`render_to_image`, `render_png`).
  - glTF 2.0 binary export (`.glb`) and Wavefront export (`.obj`).
  - Single mutation entry point: the `Command` enum and `apply_command`.
- `ricreami-app` desktop editor built on egui/eframe:
  - Dark Blender-style layout: top bar, primitive toolbar, viewport, right
    property panel, status bar.
  - Orbit / zoom / click-to-select viewport, wireframe overlay for the selection.
  - Object mode and Edit mode (vertex/face selection, subdivide, extrude).
  - Material editor (base color, metallic, roughness), light list, camera sliders.
  - Animation tab with frame slider, play/pause and keyframe insertion.
  - MCP/AI tab with a command console and log.
  - Save / open of `scene.ric.json`; PNG, GLB and OBJ export.
- `ricreami-mcp`: MCP server over stdio exposing `ricreami_command`,
  `ricreami_scene` and `ricreami_help`, persisting to the shared scene file.
- `ricreami-wasm`: `wasm-bindgen` bindings (`Ricreami` class with `command`,
  `sceneJson`, `setSceneJson`, `render`, `projectScene`).
- CI on GitHub Actions: `cargo check` for all crates, core tests, and a WASM
  target check.
- Documentation site in `docs/` built with Docsify (copy `docs/` behind any static
  server): overview, install, usage, MCP reference and architecture, with a dark
  palette matching the editor. Published with GitHub Pages from the `docs` folder,
  so it needs no build step and no CI.
- Release workflow building installers for all three desktop platforms on `v*`
  tags, on manual runs, and on version changes to `Cargo.toml`:
  - macOS `.dmg` with a styled window (background, icon layout, Applications
    drop link) and an ad-hoc signed `Ricreami.app` bundle.
  - Windows `.exe` installer compiled from `packaging/windows/ricreami.iss` with
    Inno Setup: welcome/license wizard pages, Start Menu entry, optional desktop
    shortcut, uninstaller, full file-version metadata, and a fixed AppId so a
    newer setup upgrades the same installation in place; plus a portable zip.
    The workflow signs binaries and installer with `signtool` when certificate
    secrets are configured.
  - Linux `.AppImage`, `.deb` (with desktop entry and icon) and a tarball.
  - `SHA256SUMS.txt` with the digest of every published file.
- Icons generated at build time from the SVG sources (`assets/logo.svg`,
  `assets/dmg-background.svg`) into PNG, ICO and ICNS.

### Known limitations

- Flat-shaded CPU rendering; no shadows, textures or transparency.
- No undo stack, no modifier stack, no UV editing.
- One keyframe track per object per property.
