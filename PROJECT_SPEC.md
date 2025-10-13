# PF Synth Preset Editor — Grand Project Spec

Author: you + pairing engineer
Status: Draft for review (pass 1)
Scope: Frontend (Yew/Trunk) + Backend (Rust HTTP) + Persistence + Rendering via south_north

## 0) Goalpost (M1)

Edit the "butterfly" preset in a web UI, render a large image preview (square canvas), and save it as a new preset. Ship a Git tag on completion.

- Start preset: butterfly (Binary V begins [0,1,1,0,0], rest zeros)
- User edits some activation cells (binary mode)
- User clicks "Render (Large)" to fetch a PNG
- User clicks "Save Preset" to persist JSON
- Tag the repository (see Milestones)

## 1) Product outcomes

- Deterministic, fast editing of pf_synth presets in the browser
- Consistent images: same JSON input → same image output
- Clean separation of concerns: data model and renderer live outside the UI
  - south_north for rendering/preset data model
  - this project for HTTP + Yew app

## 2) Architecture overview

- Frontend: Yew (Rust → Wasm), built with Trunk
- Backend: Rust HTTP (Axum; conventional, async, easy to maintain)
- Storage: Filesystem under `data/` (no database)
- Rendering: call into `south_north` to synthesize square-canvas PNGs
- Optional support: `prime_lut` for fast prime/exponent lookups in future ops

```
+--------------------+         HTTP/PNG/JSON         +---------------------+
|  Yew (Trunk) SPA   | <---------------------------> |  Axum HTTP service  |
|  - Activation grid |   /api/render, /api/presets   |  - Persist presets  |
|  - Metadata panel  |                                |  - Render via SN     |
|  - Preview panel   |                                |  - Index & hashing  |
+--------------------+                                +---------------------+
```

## 3) Data models

We reuse `PfSynthPreset` from the `south_north` crate (module `pf_synth_preset`). JSON representation via serde.

- Activation (enum):
  - Binary: `{ "kind": "binary", "v": [bool; N] }`
  - Counts: `{ "kind": "counts", "v": [u32; N] }`
- Pair: `{ "alpha": f32, "beta": f32 }` with values in [0, 1]
- Preset: `{ label?: string, activation: Activation, evolution: Pair, yarn: Pair, resolution: NonZeroU32, expected_l_len: usize, version: u32 }`

Notes/metadata are explicitly separate from presets (see §6).

### Hash canonicalization (identity)

- Purpose: derive a stable hash from the preset’s structural fields only, excluding: name, label, notes, and any external metadata.
- Canonicalization pipeline for hashing only (not persisted):
  1) Transform `PfSynthPreset` into a canonical JSON Value shape with sorted keys recursively.
  2) Floats: encode as their exact f32 raw bits (hex string, e.g. `0x3F800000`), avoiding decimal formatting issues.
  3) Serialize to UTF-8 bytes and compute SHA-256.
- Persisted preset JSON remains human-readable (floats as numbers). Only the hashing transform rewrites floats-as-bits for stability.

## 4) Persistence & naming

- Directory layout:
  - `data/presets/<hash>.json`
  - `data/index-local.json` (single-user index; configurable name via env)
  - `data/renders/` (temporary outputs; not indexed)
- Index format (example):
  ```json
  {
    "nameToHash": {
      "butterfly": "<hash>",
      "frank": "<hash>",
      "sally": "<hash>"
    },
    "meta": {
      "createdAt": "ISO-8601",
      "updatedAt": "ISO-8601"
    }
  }
  ```
- Name collisions: If POST /api/presets receives a `name` that already exists:
  - Server saves the new preset under an auto-generated timestamped name (e.g., `name-2025-10-13T15-22-09Z`) and returns that name in the response.
  - The UI prompts the user to rename or delete as desired. A name cannot be reused until the old mapping is deleted.
- Filesystem: server ensures directories exist on boot; exact placement is implementation choice.

## 5) Rendering specs

- Canvas: square. Content may occupy less than the square; do not artificially center based on content extent (use renderer defaults). Focus on canvas size.
- Background: opaque black (no alpha)
- Stroke: bright orange (current style from south_north defaults)
- Label overlay: optional; controlled by a request parameter
- Sizes (configurable via env; defaults below):
  - small: 512×512
  - medium: 1080×1080
  - large: 2160×2160

## 6) Metadata & style (separate from preset)

- Separate entity: style/notes are not part of `PfSynthPreset` and do not affect its hash.
- Initial scope (M1): minimal metadata file stored alongside presets (by hash), e.g. `data/styles/<hash>.json` with:
  ```json
  {
    "notes": "optional text",
    "includeLabel": true,
    "stroke": {
      "variant": "full" | "point" | "segmented",
      "endcaps": "round" | "square" | "butt"
    },
    "text": {
      "labelEnabled": true
    }
  }
  ```
- Future: expand to include color assignments, period subplots, typography; align with south_north’s render options. UI toggles will live in a separate "Style" panel.

## 7) HTTP API (Axum)

All responses are JSON unless noted; errors are structured with code/message.

- `GET /api/presets` → list index
  - 200: `{ nameToHash: {name: hash, ...} }`
- `GET /api/presets/:hash` → load preset
  - 200: `PfSynthPreset`
  - 404 if unknown
- `POST /api/presets` → save new preset
  - Body: `{ preset: PfSynthPreset, name: string }`
  - Validates preset; computes hash; writes `data/presets/<hash>.json`; updates index.
  - On collision: auto-saves under `name-<timestamp>`. Returns `201` with `{ hash, name: <finalName>, path }` and a field `renamed: true` when collision occurred.
- `DELETE /api/presets/:hash` → remove preset (optional in M1)
  - 200: `{ ok: true }`
- `POST /api/render` → render from full preset JSON
  - Body: `{ preset: PfSynthPreset, size: "small"|"medium"|"large", includeLabel?: bool }`
  - Returns: PNG (binary)
- `GET /api/render/:hash?size=S|M|L&includeLabel=0|1` → render from saved preset
  - Returns: PNG (binary)
- `GET /api/primes` → first 1000 primes (optional)
  - 200: `{ primes: [u64; 1000] }`

Notes:
- POST /api/render supports ad-hoc unsaved edits (core for live preview)
- GET by hash is for library items
- Images are not cached permanently; `data/renders/` is a temp workspace

## 8) Frontend (Yew + Trunk)

Layout:
- Left panel: Preset controls (metadata, activation, E/Y sliders, actions)
- Right panel: Rendered image (PNG) + legend
- Optional top bar: New, Save, Load, Settings

Panels:
1) Metadata panel
   - Fields: Name (nickname), read-only expected L length
   - Buttons: Regenerate Image, Save Preset, Reset Changes, New Preset
2) Activation editor
   - Initial mode: Binary (on/off per prime)
   - Counts mode toggle (future or M1-light)
   - Grid shows prime (and/or index) per cell
   - Filtering: min/max value, prime_min/max (index or magnitude)
   - Click behavior:
     - Click toggles 0 ↔ 1 in binary mode
     - Shift+click resets to zero
   - Undo/redo: per-cell ring buffer (size 16), client-only, session-scoped
   - View modes: by index, by prime, or both (index top, prime bottom when both)
   - Virtualization: not required for 1000 cells; can be added later for perf polish
3) Evolution & Yarn sliders
   - α, β in [0,1]; lock toggles for pair-locked motion
4) Preview panel
   - Calls POST /api/render with `size: "small"` on change or explicit Regenerate
   - Legend: show Eα, Eβ, Yα, Yβ as decimals (truncate to 3 places); ignore rational fraction view for M1
   - Action bar: [Save Image], [Zoom]

Sessions:
- Each tab has a generated session ID stored in `localStorage`
- Local unsaved changes: stored per session (activation diffs, sliders, mode)
- Session expiry: 3 days since last activity; clear on stale detection
- On tab close: mark session closed if possible; backend remains stateless

## 9) Validation rules

- Activation length == expected L length
- E/Y in [0,1]
- Resolution > 0
- Only valid presets accepted by the server (400 on validation errors)

## 10) Determinism & testing

- Hash determinism: same struct → same SHA-256 under canonicalization
- Image determinism: golden test for a known preset (butterfly) and size
- Backend tests: validation, index operations, name-collision rename
- Frontend tests: component logic where practical; manual E2E during M1

## 11) Dependencies

Backend:
- axum, tokio, serde/serde_json, thiserror, sha2, hex, time, anyhow
- south_north (renderer; uses pf_synth_preset types)
- optional: prime_lut (future advanced ops)

Frontend:
- yew, wasm-bindgen, web-sys, gloo, serde/serde_json
- trunk (build/dev)

## 12) Milestones & tag

- M1 (Goalpost): edit butterfly, render large, save as preset
  - Endpoints: POST /api/render, POST /api/presets, GET /api/presets, GET /api/presets/:hash
  - Yew app: binary activation editor, sliders, preview, save
  - Tag: `editor-v0.1.0`

- M2: counts mode UI, per-cell undo/redo ring, style panel (stroke variants, endcaps, includeLabel), GET /api/render/:hash, GET /api/primes
  - Tag: `editor-v0.2.0`

- M3: performance polish (virtual scrolling if needed), large render UX, session recovery flows

## 13) Open/closed questions (resolved by stakeholder)

- Canvas/background: square, opaque black; orange stroke; do not center by content extent
- Hashing: stable/safe canonicalization; recursive sorted keys; floats by raw f32 bits
- Name collisions: cannot reuse until deleted; server auto-saves with timestamped variant and returns that name
- Notes/style: separate from preset and excluded from hash; will expand to stroke, endcaps, text/labels, colors
- Frontend tech: Yew + Trunk
- Initial mode: Binary
- Counts upper bound: not constrained initially; UI can clamp to practical ranges later
- Virtualization: not needed in M1 (1000 entries OK); revisit if necessary
- Sessions: client-only, session ID in localStorage; expire after 3 days; mark closed on tab close
- Prime display: support index, prime, or both (index top, prime bottom for both)
- Save image: whichever path is most reliable (server attachment likely)
- Legend: decimal truncation to 3 places; no rational display in M1

## 14) Implementation plan (high level)

Backend
- Bootstrap Axum server, create `data/` directories
- Implement hashing util and validation
- Implement /api/presets (GET, GET/:hash, POST)
- Implement /api/render (POST); optional GET by hash
- south_north render adapter: square canvas sizes; includeLabel toggle

Frontend
- Trunk project scaffold
- Pages: single SPA with left controls/right preview
- Components: Metadata panel, Activation grid (binary), Sliders, Preview
- Session store in localStorage with 3-day expiry
- Call POST /api/render for preview; POST /api/presets for save

Acceptance (M1)
- Manual E2E: start with butterfly, edit, render (Large), save as new name
- Tag repo as `editor-v0.1.0`

---

This spec consolidates the two attached specs plus the clarifications provided. Please review the defaults (canvas sizes, tag name, index filename `index-local.json`) and we’ll iterate.
