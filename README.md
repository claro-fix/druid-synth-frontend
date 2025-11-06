# PF Synth Preset Editor

This repo contains a Yew-based web UI and a Rust backend for editing and rendering PF synth presets.

Quick links
- System Spec: pf_synth_preset_editor_spec.md
- Frontend Style Spec: pf_synth_preset_editor_frontend_spec.md
- User Stories & E2E: USER_STORIES.md
- Project Scope (early umbrella): PROJECT_SPEC.md

What you need to know
- Single-user, filesystem storage. Each preset = one JSON file under `data/presets/`.
- Identity = SHA-256 of canonical structural JSON (sorted keys; f32 raw bits as hex).
- API endpoints (Axum): list/load/save/delete presets; render to PNG (POST and optional GET by hash).
- Rendering: square black canvas, orange stroke; sizes: 512/1080/2160; deterministic outputs.
- Frontend: split panes (left controls, right image), activation grid (binary/counts), per-cell undo, debounce render, accessible.

## API errors and CORS

- Error JSON shape is consistent across endpoints:
	- `{ "code": string, "message": string, "trace_id"?: string }`
	- `trace_id` appears only for HTTP 500 responses and is also logged at error level for correlation.
- Canonical error codes:
	- `not_found` — the requested resource does not exist (404)
	- `name_conflict` — creating a preset with an existing name and different content when `fail_on_conflict=1` (409)
	- `invalid_preset` — submitted payload is semantically invalid (400)
	- `internal` — unexpected server failure; see `trace_id` in response (500)
- CORS configuration via environment variable `ALLOW_ORIGIN`:
	- Unset → very permissive (development convenience)
	- `*` → allow any origin/headers/methods
	- Comma-separated list (e.g. `https://a.com, https://b.com`) → only listed origins are allowed
	- Preflight requests are handled by the server’s CORS layer.

### Trace correlation (500 errors)

- Each request is assigned a `trace_id` (UUID v4) via middleware.
- When an unexpected server error occurs (HTTP 500), the response JSON includes this `trace_id` and the same value is logged at error level.
- Example log line (tracing):
	- `ERROR internal error trace=6f7f4d3a-97b8-4a7f-8f8b-4a6d3b6d8e21 detail="post_preset foo: io error: write index /.../index.json: Permission denied"`
- Example response body:
	- `{ "code": "internal", "message": "internal error", "trace_id": "6f7f4d3a-97b8-4a7f-8f8b-4a6d3b6d8e21" }`

Getting started
- Backend: see pf_synth_preset_editor_spec.md → API & config (DATA_DIR, INDEX_NAME, RENDER_TMP_DIR).
- Frontend: Yew + Trunk; use split layout, call POST /api/render for preview.

Local dev quickstart
- In one terminal: run the backend
	- cargo run -p pf-synth-backend
- In another terminal: serve the frontend (Trunk injects the wasm app and proxies /api/* to the backend per Trunk.toml)
	- trunk serve
- Open http://127.0.0.1:8081 and try:
	- New → tweak activation length and toggles → Render → Download PNG
	- Save with a name → it appears in the Presets dropdown
	- Delete, Reset, Rename, Export SDIF, Import SDIF as needed

LLM hint
- For full context, read pf_synth_preset_editor_spec.md first, then the frontend spec, then USER_STORIES.md.
