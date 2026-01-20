# LLM Context — PF Synth Preset Editor

Purpose
- A single-file briefing for an LLM to onboard quickly without cross-referencing multiple docs.

Related docs
- `AGENTS.md` — operational scope and invariants.
- `TASK_OPENING_CLOSING_WORKFLOW.md` — task intake/close governance.

Scope
- System: Single-user editor with Rust backend (Axum) and Yew frontend. Filesystem persistence.
- Data: Preset identity = SHA-256 of canonical structural JSON (sorted keys, arrays in order, f32 raw-bits hex; UTF-8; no whitespace). Exclude user metadata from hash.
- API
  - GET /api/presets → { entries: [{ name, hash }] }
  - GET /api/presets/:hash → PfSynthPreset JSON
  - POST /api/presets { preset, name } → 201 { hash, name } (idempotent also 201)
  - DELETE /api/presets/:hash → 200 OK (no body)
  - POST /api/render … (see backend docs for current body shape)
- Rendering
  - Deterministic; square black background; orange stroke; sizes: 512/1080/2160; label overlay toggle.
- Storage
  - DATA_DIR (default ./data). presets under data/presets/ as <hash>.json. renders under data/renders/ (temporary).
  - Index filename: INDEX_NAME (default index-local.json): name → hash.
  - Name collision: append -YYYYMMDD-HHMMSS or 409 with ?fail_on_conflict=1.
- Frontend
  - Split panes: left controls, right image.
  - Activation grid: binary/counts; per-cell undo (depth 16); filters; keyboard/touch parity.
  - Sliders: Eα/Eβ/Yα/Yβ in [0,1]; lock toggles; legend 3 decimals; rationals ≤ 24 shown as fractions.
  - Preview via POST /api/render (small), 250ms debounce; cancel in-flight.
  - Session: localStorage recovery with 3‑day TTL.
- Errors
  - 400 invalid_preset { details }, 404 not_found, 409 name_conflict, 500 internal { trace_id }.
- Config
  - DATA_DIR, RENDER_TMP_DIR, INDEX_NAME, ALLOW_ORIGIN (dev), BIND_ADDR.
- Accessibility/Perf
  - ARIA roles, visible focus, skip-to-content; virtualized grid 60fps.

Data types (shared model)
- Activation: Binary { v: Vec<bool> } | Counts { v: Vec<u32> }
- Pair: { alpha: f32, beta: f32 }
- PfSynthPreset: { label?: String, activation: Activation, evolution: Pair, yarn: Pair, resolution: NonZeroU32, expected_l_len: usize, version: u32 }

Start coding sequence (use with `TASK_OPENING_CLOSING_WORKFLOW.md`)
1) Create shared crate for types + hashing (with tests).
2) Backend Axum skeleton + config + CORS.
3) Index storage + presets API (with tests).
4) Render API (stub → integrate renderer) with binary PNG responses.
5) Yew app shell; list/load; preview with debounce; then grid + sliders; save/reset/delete; render large.

Dev-only features
- Any developer/diagnostic UI (e.g., render metrics overlay) must be compile-time gated behind a Cargo feature (default OFF) and, when specified by tasks, guarded with a release compile-time error to prevent accidental shipping.

Testing status
- Unit tests are the acceptance gate. The wasm test harness is experimental, not run in CI, and should not be treated as release coverage until scaffolding is agreed.
