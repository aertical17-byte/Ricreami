# MCP reference

`ricreami-mcp` speaks the Model Context Protocol over stdio. Messages are
newline-delimited JSON-RPC 2.0.

```bash
ricreami-mcp --scene scene.ric.json
```

`--scene` defaults to `scene.ric.json` in the working directory. If the file does
not exist the server starts from the demo scene. After every mutating call the
scene is written back to that path, which is how the desktop editor and an agent
share one scene.

## Tools

### `ricreami_command`

Runs one operation. Arguments: `{ "command": { "op": "...", ... } }`.

Returns MCP content: a text block with a human-readable message, optionally
followed by pretty-printed JSON data. `isError` is set when the operation failed.

### `ricreami_scene`

Returns the full scene as pretty-printed JSON (`SceneFile`). Read-only.

### `ricreami_help`

Returns the operation list below as text. Useful for an agent that has no other
documentation in context.

## Operations

### Scene

| `op` | Arguments |
| --- | --- |
| `new_scene` | — |
| `reset_demo` | — |
| `list_objects` | — |
| `scene_json` | — |
| `save` | `path` |
| `load` | `path` |

### Objects

| `op` | Arguments |
| --- | --- |
| `add_primitive` | `kind` (`cube`, `sphere`, `plane`, `cylinder`, `cone`, `torus`), `name?` |
| `duplicate` | `id` |
| `delete_object` | `id` |
| `select` | `id` |
| `transform` | `id`, `location?`, `rotation_deg?`, `scale?` |
| `rename` | `id`, `name` |
| `set_material` | `id`, `color?` `[r,g,b,a]`, `metallic?` 0–1, `roughness?` 0–1 |

### Mesh

| `op` | Arguments |
| --- | --- |
| `subdivide` | `id` |
| `extrude` | `id`, `face` (index), `offset` `[x,y,z]` |

### Lights and camera

| `op` | Arguments |
| --- | --- |
| `add_light` | `name?`, `kind?` (`point`, `sun`, `area`), `position?`, `color?` `[r,g,b]`, `energy?` |
| `set_camera` | `target?`, `yaw_deg?`, `pitch_deg?`, `distance?` |

### Animation

| `op` | Arguments |
| --- | --- |
| `keyframe` | `id`, `property` (`location`, `rotation`, `scale`), `frame`, `value` `[x,y,z]`, `smooth?` |
| `remove_track` | `id`, `property` |
| `set_frame` | `frame` |
| `evaluate` | `frame` |

`rotation` values are **degrees**, matching the editor.

### Output

| `op` | Arguments |
| --- | --- |
| `render` | `path`, `width?`, `height?` (default 800×600, clamped 64–4096) |
| `export_glb` | `path` |
| `export_obj` | `path` |

## Example session

```json
{"command": {"op": "reset_demo"}}
{"command": {"op": "add_primitive", "kind": "torus", "name": "Ring"}}
{"command": {"op": "transform", "id": 4, "location": [0, 1.5, 0], "rotation_deg": [90, 0, 0]}}
{"command": {"op": "set_material", "id": 4, "color": [0.85, 0.65, 0.2, 1.0], "metallic": 1.0, "roughness": 0.15}}
{"command": {"op": "set_camera", "yaw_deg": 35, "pitch_deg": 25, "distance": 9}}
{"command": {"op": "render", "path": "ring.png", "width": 1600, "height": 1200}}
{"command": {"op": "export_glb", "path": "ring.glb"}}
```

## Notes for agent authors

- Call `ricreami_scene` or `list_objects` before guessing an `id`. Ids come from
  the scene, are stable across saves, and are what every other operation expects.
- `transform` replaces the fields you pass and leaves the others alone.
- `keyframe` with the same `frame` twice replaces the earlier key.
- Errors are reported as a normal tool result with `isError: true` and an
  explanatory message; they are not transport failures.
- The server writes the scene after each mutation, so the editor only needs
  *Apri* to pick up changes. Multiple concurrent writers are not coordinated.
