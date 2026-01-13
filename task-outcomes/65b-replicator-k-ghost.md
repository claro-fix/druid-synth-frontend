# Outcome — Task 65b: Replicator K/ghost handling

## Summary
- Added a Replicator resolver that clamps `k >= 1`, treats bypassed/missing Replicators as identity, and applies ghost only when `k > 1` so fundamentals stay present for `k == 1`.
- Extended `expand_traces` to duplicate entries per replica index (0..k-1) while preserving layer → trace → replica ordering and dropping the fundamental when ghosted.
- Added unit coverage for duplication counts, ghost policy, the `k == 1` ghost ignore rule, and deterministic ordering.
- Updated `docs/api/frontend_to_canvas_doc.md` to document the clamped K/ghost policy and bypass identity behavior.

## Rationale
Ensure the frontend emits deterministic, policy-compliant replicated entries so downstream ordering/hashing work (65c) can rely on a stable surface.

## Invariants Preserved
- Deterministic ordering: layer index → trace index → replica index; no randomness or timing dependence.
- Style/theta/placement fields are carried to all replicas; ghost only removes the fundamental when `k > 1`; bypass leaves entries untouched.

## Files Changed / Added
- Updated: `src/render_orchestrator/payload.rs` (Replicator resolution, duplication, tests)
- Updated: `docs/api/frontend_to_canvas_doc.md` (Replicator contract and pseudo-code)
- Updated: `tasks/65b-replicator-k-ghost.md` (status, gates, checklists)

## Tests
- `cargo test -p pf-synth-preset-editor payload::tests::` (pass)

## Follow-ups
- Proceed to 65c to finalize ordering/serialization/hash once Replicator duplication is stable.
