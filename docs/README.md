# Ricreami documentation

Ricreami is a small, focused 3D modeler written in Rust. It keeps Blender's dark,
panel-based workflow and its vocabulary — outliner, properties, timeline, edit
mode — and puts one shared geometry engine behind the desktop editor, an MCP
server for AI agents, and a WebAssembly build.

It is **not** a reimplementation of Blender. The viewport is a deterministic CPU
rasterizer, mesh editing is deliberately small, and the whole thing is a few
thousand lines you can read in an afternoon.

## What it does

| Area | Supported |
| --- | --- |
| Primitives | cube, sphere, plane, cylinder, cone, torus |
| Transforms | location, rotation (Euler, degrees), non-uniform scale |
| Mesh editing | vertex/face selection, subdivide (1→4), extrude a face |
| Materials | base colour (RGBA), metallic, roughness |
| Lighting | sun, point and area lights with colour and energy |
| Camera | orbit, distance, field of view |
| Animation | keyframes on location / rotation / scale, 0–120 frames |
| Render | CPU rasterizer to PNG |
| Export | binary glTF (`.glb`), Wavefront (`.obj`), scene JSON |
| Automation | MCP over stdio, plus an in-app command console |
| Embedding | WebAssembly bindings for the same core |

## A two-minute tour

1. Add a primitive from the toolbar; it appears at the origin and is selected.
2. Drag in the viewport to orbit, scroll to zoom, click an object to select it.
3. Use the **Scena** tab for name, transform, material and lights.
4. **Modalità Modifica** switches to mesh editing: select vertices, subdivide,
   extrude the first face.
5. **Animazione** inserts keyframes at the current frame; *Play* runs the range.
6. **Render PNG** writes `render.png`; *GLB* and *OBJ* export the scene.
7. **MCP / AI** accepts the same commands an agent would send over MCP.

## Where to go next

- [Install](install.md) — prebuilt packages per platform, or build from source.
- [Usage](usage.md) — viewport, panels, files and animation.
- [MCP server](mcp.md) — tools, configuration and every operation.
- [Architecture](architecture.md) — data model, renderer, command layer, and where
  to change things.

## How this site works

These pages are plain Markdown rendered by [Docsify](https://docsify.js.org): there
is no build step and no generated HTML. `docs/index.html` loads the Markdown on
demand, `_sidebar.md` and `_navbar.md` define the navigation, and
`assets/theme.css` applies the palette used by the editor.

To read them locally:

```bash
python3 -m http.server -d docs 8080
# then open http://localhost:8080
```

Opening `docs/index.html` straight from the filesystem does not work: Docsify
fetches the Markdown over HTTP, so it needs a server.
