# Outcome — Task 64b: Backend CanvasDocument render implementation

## Summary
- Implemented `/api/render_doc` to render `CanvasDocument` payloads via `south_north::canvas::Canvas`, honoring rectangular sizes and existing max-per-axis limits, and returning PNG bytes with standard headers.
- Added deterministic optional `tEXt` chunk `pfse:include_label=true` when `include_label` is set, keeping validation for empty docs and oversize canvases intact.
- Introduced a shared PNG encoder helper and panic guard around canvas rendering to avoid worker crashes; kept stub-era validations untouched.
- Expanded backend tests to cover rendering success (PNG decode + nonzero alpha), label metadata chunk, multi-entry layering, and existing validation failures.

## Rationale
Bring document-based rendering to parity with the params path so the frontend can switch to `/api/render_doc` while preserving deterministic behavior and per-axis caps.

## Invariants Preserved
- Deterministic outputs: no wall-clock inputs; fixed metadata chunk text; no RNG.
- Size caps enforced per axis using `max_render_px` (rectangular allowed) and empty docs rejected.
- Error envelope unchanged; render panics are caught and surfaced as internal errors rather than crashing.

## Files Changed / Added
- Updated: `pf-synth-backend/src/lib.rs` (render_doc implementation, PNG encoder helper)
- Updated: `pf-synth-backend/README.md` (render_doc now returns PNG; metadata chunk note)
- Updated: `tasks/64b-backend-canvas-render.md` (status, checklists, gates)
- Added tests: `pf-synth-backend/tests/render_doc_api.rs`
- Added dev-dependency: `png` for test-side PNG decoding (`pf-synth-backend/Cargo.toml`)

## Tests
- `cargo test -p pf-synth-backend` (pass; existing example warning about `nz_full` persists)

## Follow-ups
- 64c to document any additional error wording/contract details and to extend metadata beyond the include_label tEXt chunk if needed.
