# Outcome — Task 64a: Render doc endpoint API contract

## Summary
- Added POST `/api/render_doc` route with `RenderDocBody`/`RenderDocSizeBody` and stub handler that validates JSON, per-axis size caps, and non-empty documents before returning a deterministic 501 placeholder.
- Introduced `ApiError::TooLarge` mapping to HTTP 413 so oversize canvas requests surface a structured error.
- Documented the endpoint contract (payload, validation, error codes, stub response) in `pf-synth-backend/README.md` and added in-code doc comments for the request structs and handler.
- Added backend tests covering empty document (400), oversize axis (413), and minimal happy path (501 stub) under `pf-synth-backend/tests/render_doc_api.rs`.

## Rationale
Locking the API contract and validation semantics now unblocks 64b render implementation and frontend wiring while keeping responses deterministic and well-typed.

## Invariants Preserved
- Deterministic, validation-only behavior; no render side effects added.
- Max render size governed by existing `max_render_px` config per axis (rectangular allowed).
- Error envelope remains stable and trace-aware for internal errors only.

## Files Changed / Added
- Updated: `pf-synth-backend/src/lib.rs`
- Updated: `pf-synth-backend/src/errors.rs`
- Updated: `pf-synth-backend/README.md`
- Added tests: `pf-synth-backend/tests/render_doc_api.rs`
- Updated task tracking: `tasks/64a-render-doc-endpoint-api.md`

## Tests
- `cargo test -p pf-synth-backend` (pass; last run before doc-only edits)
- `cargo check` (pass; last run before doc-only edits)

## Follow-ups
- Implement actual document rendering and label flag handling in 64b.
