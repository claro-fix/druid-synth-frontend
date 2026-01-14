# Outcome — Task 65c: Ordering and serialization

## Summary
- Enforced explicit layer → trace → replica ordering by staging entries with indices and sorting before emit, covering meta-missing cases.
- Kept cache keys stable and style-sensitive: payload hash now validated against style changes; geometry hash continues to include placement/args.
- Added unit coverage for ordering (layer/trace/replica), style-driven hash changes, and serde round-trip ordering preservation.
- Added wasm integration test ensuring two traces are present and ordered pre-dispatch with distinct stroke colors.
- Updated API doc to note explicit ordering, hash inputs (placement/style), and serialization expectations.

## Rationale
Guarantee deterministic emit order and hashing/serialization stability so caching and downstream hashing stay correct and pre-dispatch assertions remain reliable.

## Invariants Preserved
- Deterministic ordering (layer → trace → replica) even with future refactors.
- Geometry hash includes placement; style hash isolates style; cache key combines both with size/label flags.
- Serialization retains ordering; wasm test verifies pre-dispatch document content.

## Files Changed / Added
- Updated: `src/render_orchestrator/payload.rs` (ordered staging, ordering/hash/serde tests)
- Added: `tests_wasm/pre_dispatch_document.rs` (two-trace pre-dispatch assertion)
- Updated: `docs/api/frontend_to_canvas_doc.md` (ordering/hash/serialization contract)
- Updated: `tasks/65c-ordering-and-serialization.md` (status, gates, checklists)

## Tests
- `cargo test -p pf-synth-preset-editor payload::tests::`

## Follow-ups
- None for 65c; proceed to subsequent roadmap items as needed.
