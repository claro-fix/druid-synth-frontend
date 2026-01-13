# Outcome — Task 64c: Backend docs and error surfacing for render_doc

## Summary
- Hardened `/api/render_doc` to surface renderer panics/invalid frames as `render_failed` (500) instead of generic internals, including join-error panics.
- Added environment-gated panic hook plus test-time mutex guard to keep failure injection isolated from other cases.
- Expanded backend tests to cover malformed JSON, unknown enum (blend_mode) deserialization errors, and forced render failures with code/message assertions.
- Updated backend README to document `/api/render_doc` payload, limits, and the aligned error envelope/status codes.

## Rationale
Align the document render endpoint with the existing render error contract and make failure modes explicit for consumers and tests.

## Invariants Preserved
- Deterministic outputs and metadata; no time-based fields added.
- Per-axis size caps and empty-document validation unchanged.
- Error envelope remains `{ code, message }`; no trace leakage on render failures.

## Files Changed / Added
- Updated: `pf-synth-backend/src/lib.rs` (render_failed mapping for panics/encode issues)
- Updated: `pf-synth-backend/tests/render_doc_api.rs` (error-path coverage, env guard)
- Updated: `pf-synth-backend/README.md` (document render payload + error codes)
- Updated: `tasks/64c-backend-docs-and-errors.md` (task state, deliverables)

## Tests
- `cargo test -p pf-synth-backend` (pass; existing render_halves example emits unused variable warning)

## Follow-ups
- None beyond standard review.
