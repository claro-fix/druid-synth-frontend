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
