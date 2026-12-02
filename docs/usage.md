# Usage

Ricreami opens with a demo scene: a ground plane, a cube, a sphere, a sun and a
point light. Nothing is hidden behind a modal — the panels behave like Blender's.

## Viewport

| Input | Action |
| --- | --- |
| drag (primary button) | orbit the camera |
| mouse wheel | zoom in / out |
| click | select the object under the cursor |

Selected objects get a wireframe overlay; in edit mode the selected vertices are
drawn as orange dots.

## Panels

The right side has four tabs.

### Scena

- **Collezione** — the outliner. Click to select, `×` to delete.
- **Proprietà** — name, location, rotation (degrees) and scale. Each axis has its
  own drag field, prefixed `X`, `Y`, `Z`.
- **Materiale** — base colour (RGBA), metallic, roughness.
- **Luci** — the current lights and a button to add a point light.

In *Modalità Modifica* this tab also exposes **Suddividi** (split every triangle
into four) and **Estrudi faccia 0** (offset the first face and stitch the sides).

### Render

Camera sliders (yaw, pitch, distance), **Render PNG** (1600×1200 to `render.png`),
**Esporta GLB** (`scene.glb`) and **Esporta OBJ** (`scene.obj`).

### Animazione

Frame slider over 0–120, transport buttons, *Loop*, and keyframe insertion for
location, rotation and scale of the selected object. Existing tracks are listed
with their key count and can be removed.

Rotation keyframes are in **degrees**, matching the fields above.

### MCP / AI

A console for the same JSON commands an agent sends over MCP, an example list,
and a log of what was executed. Useful for trying a command before wiring an agent
to it.

## Files

| Action | File |
| --- | --- |
| *Salva* | `scene.ric.json` in the working directory |
| *Apri* | reads the same file |
| *Render PNG* | `render.png` |
| *GLB* | `scene.glb` |
| *OBJ* | `scene.obj` |

The status bar shows whether the scene has unsaved changes. There is no undo
stack yet: *Salva* before an experiment is the safety net.

## Driving it from an agent

Start the MCP server on the scene file the editor has open:

```bash
ricreami-mcp --scene scene.ric.json
```

Then ask for something concrete:

```json
{"command": {"op": "add_primitive", "kind": "torus", "name": "Ring"}}
{"command": {"op": "transform", "id": 4, "location": [0, 1.5, 0], "rotation_deg": [90, 0, 0]}}
{"command": {"op": "set_material", "id": 4, "color": [0.85, 0.65, 0.2, 1.0], "metallic": 1.0}}
{"command": {"op": "keyframe", "id": 4, "property": "rotation", "frame": 0, "value": [90, 0, 0]}}
{"command": {"op": "keyframe", "id": 4, "property": "rotation", "frame": 60, "value": [90, 360, 0]}}
{"command": {"op": "render", "path": "ring.png", "width": 1600, "height": 1200}}
```

Reload the scene in the editor with *Apri* to see the result. The full operation
list and client configuration are in [MCP server](mcp.md).

## WebAssembly

```js
import init, { Ricreami } from "./pkg/ricreami_wasm.js";

await init();
const app = new Ricreami();

app.command(JSON.stringify({ op: "add_primitive", kind: "sphere" }));
const rgba = app.render(640, 480);          // RGBA8, 640 * 480 * 4 bytes
console.log(JSON.parse(app.sceneJson()));
```

The same engine the desktop app runs, so geometry matches exactly.

## Limits worth knowing

- The viewport is a CPU rasterizer: flat shading, no shadows, no textures.
- Mesh editing is selection, subdivide and extrude — no bevel, knife or UVs.
- One keyframe track per object per property; no curve editor.
- The scene is JSON, rewritten whole on each save.
