# Outcome — 69: Fix API style construction

## Summary
- Switched the frontend render path to `/api/render_doc` and documented the contract, retiring the legacy render surface.
- Propagated per-trace style (stroke/fill/blend) from `LayerMeta.traces` through payload assembly and render hashing so styled traces are preserved deterministically.
- Added frontend serialization coverage asserting trace styles survive expansion and serde, and backend integration coverage proving distinct styles render via `render_doc`.

## Rationale
Ensure user-selected colors and blend modes reach the renderer reliably, with deterministic ordering/hashes and a single, style-aware render endpoint.

## Invariants Preserved
- Deterministic ordering (layer → trace → replica) and stable geometry/style hashing.
- Render payloads remain feature-gated and deterministic; no legacy endpoint fallback.
- Backend render_doc handler accepts and applies style fields without altering defaults when absent.

## Files Changed / Added
- Updated: `src/render_orchestrator/payload.rs` (style serialization test adjustments)
- Updated: `pf-synth-backend/tests/render_doc_api.rs` (style preservation integration test)
- Updated: task files `tasks/69*.md`, `tasks/completed/69a-render-doc-endpoint.md` (statuses/gates)

## Tests
- `cargo test -p pf-synth-backend --test render_doc_api`
- `cargo test -p pf-synth-preset-editor --lib render_orchestrator::payload::tests::render_doc_payload_carries_trace_styles -- --exact`
- `cargo test --workspace` (developer confirmation)

## Follow-ups
- None.
