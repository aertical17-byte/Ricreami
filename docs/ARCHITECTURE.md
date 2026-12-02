# Architecture

This document explains how the pieces of Ricreami fit together. It is meant for
someone about to change the code, not for a first-time user (see the
[README](../README.md) for that).

## Workspace

```
crates/
  ricreami-core/   library, no UI, no I/O beyond the scene file and exporters
  ricreami-app/    binary `ricreami`, egui desktop editor
  ricreami-mcp/    binary `ricreami-mcp`, JSON-RPC over stdio
  ricreami-wasm/   cdylib, wasm-bindgen bindings
```

`ricreami-core` is the only crate with real logic. The other three are thin
shells so that the editor, an agent and a browser cannot behave differently.

## Data model

```rust
struct Scene {
    objects: Vec<Object>,      // meshes with a transform and a material
    lights:  Vec<Light>,       // sun / point / area
    tracks:  Vec<Track>,       // keyframes, one per object+property
    camera:  Camera,           // orbit camera: target, yaw, pitch, distance, fov
    frame:   u32,
    fps:     u32,
    next_id: u64,
}

struct Object {
    id: u64,
    name: String,
    mesh: Mesh,
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
    material: Material,
    visible: bool,
    selected_vertices: HashSet<u32>,
    selected_faces: HashSet<u32>,
}

struct Mesh {
    vertices: Vec<Vec3>,
    faces: Vec<[u32; 3]>,      // triangles only
}
```

Triangles only is a deliberate simplification: it keeps picking, normals,
subdivision and the rasterizer simple, and it matches what glTF wants.

Normals are never stored. `face_normals()` computes the normalized cross product
of two edges; `vertex_normals()` sums adjacent face normals and normalizes. Both
are cheap enough at this scale and avoid a whole class of stale-data bugs.

## Serialization

Runtime types cannot be serialized directly (`HashSet`, `Quat`, `Vec3` are all
awkward or version-specific in JSON). `Scene::to_file` projects them onto
`SceneFile`, a DTO of plain arrays, and `Scene::from_file` rebuilds the runtime
form. This mapping is the only place that knows the on-disk shape, so the format
can evolve without touching the engine.

The file is written whole on each save. That is fine for scenes of this size and
keeps the editor and the MCP server from having to coordinate partial writes.

## Commands

Every mutation is a value:

```rust
enum Command {
    AddPrimitive { kind: String, name: Option<String> },
    Transform { id: u64, location: Option<[f32; 3]>, … },
    Keyframe { id: u64, property: String, frame: u32, value: [f32; 3], … },
    …
}

fn apply_command(scene: &mut Scene, cmd: &Command) -> CommandResult;
```

`Command` is a serde-tagged enum (`{"op": "…"}`), which means the same value is
usable from Rust, from JSON on stdin (MCP) and from JavaScript (WASM). Button
handlers in the editor construct a `Command`; they do not touch the scene directly
except for live-drag fields (sliders and drag values), which are applied in place
to avoid an allocation per frame.

`CommandResult` carries `ok`, a human-readable `message` and optional `data`. The
message is what the MCP client shows the agent, so it is written for a reader, not
as a log line.

## Rendering

`render::render_to_image(scene, width, height) -> Vec<u8>` is a small software
rasterizer:

1. Build `view` (look-at from the orbit camera) and `projection` (perspective).
2. For each visible object, compose `mvp = projection * view * model`.
3. Transform every vertex to normalized device coordinates, map to pixels.
4. For each triangle, take its screen-space bounding box and test each pixel with
   three edge functions. Inside pixels get the flat-shaded color.
5. Shading is `ambient 0.35 + max(dot(n, sun), 0) * 0.65`, where `n` is the face
   normal in world space.

The editor converts that buffer to an `egui::ColorImage` and uploads it as a
texture. There is no depth buffer: triangles are painted in the order they are
emitted, sorted by projected area so that small faces land on top. This is a
known shortcut and the reason large flat surfaces can occasionally bleed through
each other.

## Editor state

`RicreamiApp` owns the `Scene`, the current selection, the active panel, the
playback flag and one cached texture. `update` does, in order:

1. `handle_pending` — applies a deferred PNG render, advances animation playback.
2. Applies the dark palette to the egui context.
3. Draws the panels; button handlers call `self.run(command, note)`.
4. Draws the viewport, which regenerates the texture before painting it.

`self.run` is the single bridge between UI intent and the command layer, and it
also sets the dirty flag that the status bar reads.

## MCP server

`ricreami-mcp` is a blocking loop:

```rust
for line in stdin.lock().lines() {
    let request: Value = serde_json::from_str(&line)?;
    if let Some(response) = handle_request(&request, &mut scene, &scene_path) {
        writeln!(stdout, "{}", response)?;
    }
}
```

It keeps the scene in memory, loads it from `--scene` at startup (falling back to
the demo scene), and writes it back after each mutating call. Everything else is
protocol plumbing: `initialize`, `ping`, `tools/list`, `tools/call`, and JSON-RPC
errors for anything unknown.

The tests worth having here are protocol-level: send a `tools/call`, assert the
JSON shape. That is why the command layer returns structured data instead of
printing.

## WebAssembly

`ricreami-wasm` holds a `Scene` behind a `Ricreami` handle and exposes string-in,
string-out methods (`command`, `sceneJson`, `setSceneJson`) plus a `render` that
returns raw RGBA bytes. Keeping the boundary JSON-shaped means the WASM API needs
no reflection and stays in step with MCP.

## Where to change things

| Task | Files |
| --- | --- |
| New primitive | `core/src/mesh.rs` (`PrimitiveKind`, generator) |
| New mesh operation | `core/src/mesh.rs`, then wire it in `core/src/commands.rs` |
| New command | `core/src/commands.rs` (`Command` + `apply_command` arm) |
| Renderer change | `core/src/render.rs` |
| New export format | `core/src/export.rs`, then a `Command` arm |
| Panel or widget | `app/src/app.rs` |
| New MCP tool | `mcp/src/main.rs` (`tools()` + dispatch) |
| New WASM method | `wasm/src/lib.rs` |
