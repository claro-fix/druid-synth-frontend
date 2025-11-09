# PF Synth Preset Editor – System Specification

## Overview

This document defines the system design for the **PF Synth Preset Editor**, a Yew-based internal web application used to design, visualize, and persist synth preset data. The backend is a lightweight Rust HTTP service that stores preset JSON files and generates images on demand.

---

## System Architecture

### Components

| Layer | Technology | Purpose |
|:------|:------------|:--------|
| Frontend | **Yew (Rust → WebAssembly)** | Interactive preset editor, validation, and live preview. |
| Backend | **Rust HTTP service (Axum or Actix)** | Serves preset JSON files, generates images on demand, manages persistence. |
| Storage | **Filesystem** | Each preset = one JSON file. No database. |

---

## Persistence Model

- Each preset is stored as a standalone `.json` file in `data/presets/`.
- There is a single-user environment (no authentication, no concurrency).  
- Only valid `PfSynthPreset` structs are persisted.  
- No history or versioning — presets are immutable data snapshots.  
- An index file maintains a mapping of user-defined names to preset hashes.  
   - Default filename: `index-local.json` (single-user).  
   - Override via env var `INDEX_NAME` (e.g., `index-$USER.json`).  
- Usernames, if any, appear only in the index filename, not in URLs or queries.

### Hashing

- A preset’s canonical identity is derived from a **hash of its structural data**, excluding user metadata like `name`, `label`, and freeform notes.  
- Canonicalization rules for hashing (deterministic across platforms):
   - Keys sorted lexicographically at every object level.
   - Numbers serialized using IEEE-754 binary32 (f32) raw bits encoded as lowercase hex (no locale or exponent formatting); avoids `-0`/`+0` ambiguity and JSON float normalization issues.  
   - Arrays serialized in order.  
   - No whitespace; UTF-8 encoding.  
- Hash algorithm: **SHA-256**, output as lowercase hex (64 chars).  
- The hash may be returned by the server but is not embedded in the canonical data.

---

## Backend API

### Endpoints

| Method | Endpoint | Purpose | Payload | Returns |
|:-------|:----------|:---------|:---------|:---------|
| `GET` | `/api/presets` | List available presets | – | Contents of `index-*.json` as `{ entries: Array<{ name, hash }> }` |
| `GET` | `/api/presets/:hash` | Retrieve preset by hash | – | `PfSynthPreset` JSON |
| `POST` | `/api/presets` | Save a new preset | `{ preset, name }` | `201 { hash, path, name }` (final stored name) or `200` if already exists |
| `DELETE` | `/api/presets/:hash` | Remove preset | – | `{ ok: true }` |
| `POST` | `/api/render` | Generate an image from preset | `{ preset, size, show_label? }` | Binary PNG (`image/png`) |
| `GET` (optional) | `/api/render/:hash?size=<S|M|L>&show_label=<0|1>` | Render previously saved preset by hash | – | Binary PNG (`image/png`) |

### Rendering Parameters

- `size`: `"small" | "medium" | "large"`
   - `small` = 512×512 px
   - `medium` = 1080×1080 px
   - `large` = 2160×2160 px
- `show_label` (optional, default `true`): overlay preset label text.

Rendering defaults: square black background, orange stroke, pixel-aligned lines, deterministic layout and sampling.  
Images are **temporary** — stored in `/tmp` or `data/renders/` and may be overwritten or GC’d. They can be regenerated from the preset JSON at any time.

---

## Frontend (Yew App)

### State Management

- Each browser tab is its own **session**.  
- A random **session ID** is generated on load.  
- `localStorage` may be used *only* for temporary tab state (unsaved preset recovery) with a TTL of **3 days**; after TTL, state is discarded.  
- No persistent storage in browser.

### Editing Semantics

- Always operates on valid, in-memory structs.  
- Validation happens client-side before POST requests.  
- User explicitly saves presets to persist.  
- Hash identity remains stable; renaming doesn’t affect hash.

### Live Preview
Images are **temporary** — stored in `/tmp` or `data/renders/` and may be overwritten or GC’d. They can be regenerated from the preset JSON at any time.

### Theta window policy (render preview)

- The frontend always sends an explicit theta window `[theta_min, theta_max]` with preview render requests.
- Selection modes (DomainMode): Left half-SD `[-SD/2, 0]`, Full half-SD `[-SD/2, SD/2]`, Right half-SD `[0, SD/2]`, and Custom `{ min, max }`.
- Validation: only requires both values present and `min ≤ max` (equality allowed). No clamping is performed by the client; values are forwarded verbatim to the backend.
- Cache keys include the theta window so different windows produce distinct cached previews.
- Calls `POST /api/render` with current preset and `size: "small"`.
- Image returned as binary `image/png`. If the request includes `Accept: application/json`, server may return `{ png_base64: string }`.

---

## UI Layout

### Main Layout

- **Left Panel:** Preset browser (names loaded from index).  
- **Right Panel:** Active editor and preview.

### Editor Panels

1. **Metadata Panel**
   - Fields: label (nickname), expected L length (read-only).
2. **Activation Editor**
   - Binary / Counts mode toggle.
   - Scrollable grid view for up to 1000 entries.
   - Cell states: Inactive, Active, Muted, SoloCandidate (visual-only; no render semantics yet).
   - Selection gestures: Click to select, Ctrl/Cmd+Click to toggle membership, Shift+Click to select inclusive range using the last anchor.
   - Batch operations: Activate (set to 1.0), Deactivate (set to 0.0), Toggle. Keyboard shortcuts: +/=, -, toolbar for Toggle.
   - History: Lightweight, in-memory undo/redo (Ctrl+Z / Ctrl+Shift+Z). Not persisted. History may be capped in a future task.
   - Render triggers: Batch operations emit a single orchestrated render trigger (debounced) rather than per-cell triggers.
3. **Evolution & Yarn**
   - α, β sliders with lock toggles.
4. **Preview**
   - Static image display (PNG).  
   - Live-updates on parameter changes.
5. **Legend**
   - Displays Greek parameters (Eα, Eβ, Yα, Yβ).
   - Values truncated to **three decimal places**.
   - If the truncated value is a rational number with denominator ≤ 24, it may be displayed as a **fraction** (optional optimization).
6. **Actions**
   - Save, Export JSON, Render (medium/large), New preset.

---

## Backend Storage Layout

```
data/
  presets/
    <hash>.json
   renders/ (temporary)
    <hash>-small.png
    <hash>-medium.png
    <hash>-large.png
  index-$username.json
```

- No permanent image cache.  
- The preset library can always be regenerated into images if needed.

---

## Validation Rules

- Activation vector length == expected L length.  
- Evolution and Yarn pair values ∈ [0, 1].  
- Resolution > 0.  
- Only valid presets accepted by server.

Server returns structured JSON errors for invalid submissions:
- 400 `{ code: "invalid_preset", message, details?: { field_errors } }`
- 404 `{ code: "not_found", message }`
- 409 `{ code: "name_conflict", message, suggestion?: { name } }`
- 500 `{ code: "internal", message, trace_id }`

---

## Image Generation

- `POST /api/render` receives full preset JSON.  
- Backend uses Rust library to synthesize image.  
- Output format: **PNG** (best for browsers).  
- Image is regenerated on demand — no persistent caching.  
- Optional `GET /api/render/:hash` path renders from saved preset.

---

## Notes

- Single-user tool; no authentication layer required.  
- Future operators (e.g. transformation of evolution/yarn pairs) will be handled by a separate API.  
- The system must remain deterministic: same input JSON → same image output.  
- Simplicity and performance are prioritized over persistence of transient data.

## Name Collision Policy

- The index maps unique `name` → `hash`.  
- When `POST /api/presets` receives `{ preset, name }`:
   - If `name` already maps to the same `hash`, the operation is idempotent: `200 { hash, path, name }`.
   - If `name` maps to a different `hash`, the server will disambiguate by appending a suffix `-YYYYMMDD-HHMMSS` to the requested name, update the index, and return `201 { hash, path, name: final_name }`.  
   - Alternatively, clients may pass `?fail_on_conflict=1` to receive `409 name_conflict` instead.

## Configuration

Environment variables (with defaults):
- `DATA_DIR=./data` – base directory for presets and index.
- `RENDER_TMP_DIR=./data/renders` – temporary render output directory.
- `INDEX_NAME=index-local.json` – index filename.
- `ALLOW_ORIGIN=*` (dev) – CORS allowed origin(s).
- `BIND_ADDR=127.0.0.1:8080` – server bind address.

## CORS (Dev)

- Enable CORS for the Yew dev server/trunk origin in development. In production, restrict to served origin.

---

## Future-Proofing

- Preset schema defined in Rust and shared between frontend and backend crates.  
- No “work in progress” states — only validated, complete data structures are ever serialized or saved.
- System designed for eventual extension into parameter animation and composite operators without changing current file structure.

---

**End of Specification**
