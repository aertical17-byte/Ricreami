# Agent session example

A transcript of an AI agent building a small scene through Ricreami's MCP server.
Each block is a tool call; the reply is what `ricreami_command` returns.

---

**Agent → `ricreami_scene`**

> `{"frame":0,"fps":24,"object_count":3,"light_count":2,…}`

The agent reads the scene first to learn existing ids instead of guessing.

**Agent → `ricreami_command`**

```json
{"command": {"op": "add_primitive", "kind": "torus", "name": "Ring"}}
```

> `creato 'Ring' (id 6)`
> `{"id": 6, "name": "Ring"}`

**Agent → `ricreami_command`**

```json
{"command": {"op": "transform", "id": 6, "location": [0, 1.5, 0], "rotation_deg": [90, 0, 0]}}
```

> `trasformato 'Ring'`

**Agent → `ricreami_command`**

```json
{"command": {"op": "set_material", "id": 6, "color": [0.85, 0.65, 0.2, 1.0], "metallic": 1.0, "roughness": 0.15}}
```

> `materiale aggiornato: 'Ring'`

**Agent → `ricreami_command`**

```json
{"command": {"op": "keyframe", "id": 6, "property": "rotation", "frame": 0, "value": [90, 0, 0]}}
```

> `keyframe rotation @0 su 6`

```json
{"command": {"op": "keyframe", "id": 6, "property": "rotation", "frame": 60, "value": [90, 360, 0]}}
```

> `keyframe rotation @60 su 6`

**Agent → `ricreami_command`**

```json
{"command": {"op": "render", "path": "ring.png", "width": 1600, "height": 1200}}
```

> `render PNG salvato: ring.png`

---

## What this shows

- Read before writing: `ricreami_scene` gives ids and the current state.
- Rotations are in degrees, matching the editor's fields.
- Every mutating call persists the scene, so the editor picks it up with *Apri*.
- Rendering is a command like any other: no separate build step, no GPU required.
