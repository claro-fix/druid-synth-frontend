 # PF Synth Backend (Axum)
 
 Small Axum service that renders PF Synth presets to PNG and serves preset CRUD for the editor.
 
## Endpoints
- GET /health — liveness probe
- GET /api/limits — server limits (max_render_px, render_timeout_ms)
- GET /api/render_queue — render queue monitor (`max_concurrency`, `active_jobs`, `queued_jobs`)
- POST /api/presets — save preset {preset,name} (local storage)
- GET /api/presets — list presets
- GET /api/presets/:hash — fetch preset by hash
- DELETE /api/presets/:hash — delete preset by hash
- POST /api/render_doc — document-based render (PNG response)
  - Body: { document: CanvasDocument, size: { width: u32, height: u32 }, include_label?: bool }
  - Validation: width/height > 0 and <= max_render_px (each axis); document.entries non-empty
  - Errors (JSON envelope `{ code, message }`):
    - 400: `invalid_json` (malformed JSON or unknown enum such as blend_mode), `size_non_positive`, `empty_document`
    - 413: `size_too_large`
    - 500: `render_failed` (renderer panic or invalid frame)
  - Response: image/png (bytes); when include_label=true a `tEXt` chunk `pfse:include_label=true` is added
  - Example:
    - curl -s -X POST localhost:8080/api/render_doc -H 'Content-Type: application/json' -d '{"document":{...},"size":{"width":640,"height":640},"include_label":false}' -o render_doc.png
 
 ## Dev run
 - From repo root of pf-synth-preset-editor:
   - Backend: cargo run -p pf-synth-backend
   - Frontend: trunk serve (proxy configured in Trunk.toml)
 
## Notes
- PNGs are returned with Content-Type: image/png and Cache-Control: no-store.

## Render Concurrency Controls
- `MAX_RENDER_CONCURRENCY` (default `4`) controls the maximum number of concurrent backend render jobs.
- Queue metrics are exposed at `/api/render_queue` for local operational visibility.
- Existing timeout behavior is preserved; timed out requests return `504`, while queue counters reconcile when background jobs finish.
# PF Synth Backend

This service provides a simple filesystem-backed API for managing PfSynth presets.

## Presets API (filesystem-backed)

- GET `/api/presets` → `{ entries: [{ name, hash }] }`
- GET `/api/presets/{hash}` → PfSynthPreset JSON
- POST `/api/presets` with body `{ preset, name }` and optional `?fail_on_conflict=1`
  - 201 `{ hash, name }` (idempotent also 201)
  - Conflict without flag → timestamp-suffixed `name-YYYYMMDD-HHMMSS`
  - Conflict with `fail_on_conflict=1` → 409 `{ code: "name_conflict" }`
- DELETE `/api/presets/{hash}` → 200 OK (no body); 404 if not found

## SDIF export

- Endpoint: `GET /api/presets/{hash}/sdif`
- Description: Exports a preset as a single-frame SDIF file (Big Endian) using EOSC/EENV with Frequency/Amplitude columns. The payload is returned as a binary attachment with filename `{hash}.sdif`.
- Content type: `application/octet-stream`
- Notes:
  - Binary activation → prime exponent 1; Counts activation → prime exponent = count (1-based prime indices).
  - The export is implemented via the `sdif-crate` writer utilities.

See `docs/openapi.json` for the formal contract.

## Development

Run locally:

```sh
cargo run -p pf-synth-backend
```

### Save rendered PNGs to disk for debugging

The render endpoint can write each produced PNG to a temporary directory to help troubleshoot frontend preview issues. This is compile-time gated to avoid unintended I/O in production builds.

Enable with the feature flag and optional environment variable:

1) Build and run with the `debug-save-renders` feature:

```sh
cargo run -p pf-synth-backend --features debug-save-renders
```

2) Optionally set the output directory (defaults to $TMPDIR/pfse-renders when unset):

```sh
export PFSE_DEBUG_SAVE_DIR=/tmp/pfse-renders
cargo run -p pf-synth-backend --features debug-save-renders
```

Every successful render will log a path like:

```
server debug: wrote render-YYYY-MM-DD_HH-MM-SS.mmm-<uuid>-theta_[…].png
```
