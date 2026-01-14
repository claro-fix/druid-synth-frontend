# 65c — Ordering and serialization
Status: completed
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65-frontend-doc-transform (epic), 65a-trace-expansion-and-styles, 65b-replicator-k-ghost
Depends on: 65a-trace-expansion-and-styles, 65b-replicator-k-ghost

Branch: 65c-ordering-and-serialization
Task file: tasks/65c-ordering-and-serialization.md
Outcome file: task-outcomes/65c-ordering-and-serialization.md
Next:
- None (completed)

## Purpose
Lock down deterministic ordering, hashing, and serialization for the assembled `CanvasDocument` so cache keys stay stable and wasm/integration tests can assert pre-dispatch contents.

## Scope
- In-scope: ordering enforcement after Replicator expansion; hash inputs updated to include style/placement; serialization round-trip checks; wasm/integration test asserting two-trace doc before backend call.
- Out-of-scope: base expansion (65a) and Replicator duplication (65b) logic changes beyond ordering hooks; backend wiring (66).

## Assumptions & constraints
- Ordering must be exactly layer → trace → replica and stable across runs/platforms.
- Hashing should include geometry + style + placement (and legacy PfSynthArgs if still part of cache key) to avoid stale caches; verify current hash inputs and extend to doc fields.
- Serialization uses existing serde for `CanvasDocument` and must round-trip without loss.

## Invariants & contracts
- Deterministic sort/emit order; no use of hash maps with non-deterministic iteration without ordering.
- Hash function (or cache key) derived from ordered document content.
- wasm/integration test validates assembled doc prior to network dispatch.

## Deliverables
- Code: ordering enforcement and hash update in transform path; serialization round-trip check helper if needed.
- Tests: unit tests for ordering and hash stability; wasm/integration test asserting two-trace doc is present pre-dispatch and serializes correctly.
- Docs: update `docs/api/frontend_to_canvas_doc.md` noting ordering/hashing contract.

## Acceptance (verifier checklist)
- [x] Entries emitted in layer → trace → replica order; test covers ordering.
- [x] Hash/key includes style+placement so cache invalidates on style changes.
- [x] Serialization round-trip preserves entries and ordering.
- [x] wasm/integration test asserts two-trace document exists pre-dispatch with distinct colors/theta.

## Tasks
- [x] Enforce/confirm ordering after Replicator expansion; add explicit sort or stable emit as needed.
- [x] Update cache/hash derivation to include ordered document content (geom + style + placement + any PfSynthArgs components currently hashed); document exact fields.
- [x] Add unit tests for ordering and hash stability; add round-trip serialization test.
- [x] Add wasm/integration test for two-trace doc presence pre-dispatch.
- [x] Update docs/frontend_to_canvas_doc.md for ordering/hash contract.

## Tests
- `ordering_is_layer_trace_replica`
- `document_hash_changes_on_style_change`
- `serialization_round_trip_preserves_order`
- wasm/integration: `two_traces_present_before_backend_call`

## Edge cases
- Empty document → error surfaced (covered by parent 65 acceptance).
- Platform differences: avoid non-deterministic map iteration.

## Quality gates (fill before merge)
- Build: cargo test -p pf-synth-preset-editor — PASS
- Tests: cargo test -p pf-synth-preset-editor payload::tests:: — PASS
- Lint: clippy new warnings? not run (unchanged)

## Risks & mitigations
- Risk: ordering regression from future refactors → guard with ordering tests and comments.
- Risk: hash misses style fields → include explicit fields and test changes.

## Rollback / roll-forward
- Rollback: keep existing ordering/hash (params-era) while leaving expansion intact.
- Roll-forward: extend hash to include future FX fields when added.

## Docs impact
- Note ordering/hash contract in frontend_to_canvas_doc.

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs updated
- [x] Outcome file authored
- [x] Task “Next” cleared or follow-ups filed