# 65b — Replicator K/ghost handling
Status: completed
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65-frontend-doc-transform (epic), 65a-trace-expansion-and-styles, 65c-ordering-and-serialization
Depends on: 65a-trace-expansion-and-styles

Branch: 65b-replicator-k-ghost
Task file: tasks/65b-replicator-k-ghost.md
Outcome file: task-outcomes/65b-replicator-k-ghost.md
Next:
- None (completed)

## Purpose
Extend base entries with Replicator semantics: produce replicated entries per K, apply ghost/material toggles, and keep deterministic ordering without reordering layers/traces.

## Scope
- In-scope: Replicator duplication of already-expanded entries; ghost/material handling; per-replica parameter adjustments if defined; deterministic ordering of replicas.
- Out-of-scope: base trace expansion (65a), ordering/hashing/serialization (65c), backend wiring (66).

## Assumptions & constraints
- Replicator config provides K (count) and ghost flag; offsets/rotations per replica reuse existing placement unless specified otherwise.
- Clamp K to at least 1; replica index 0 is fundamental, index 1 first copy. If K==1, ghost is forced/ignored to false to avoid empty docs; ghost only applies when K>1 so a material copy remains.
- No additional FX; replicas inherit style/theta/placement from base entry unless modified by Replicator spec.

## Invariants & contracts
- Deterministic replica ordering: for each entry, replicas emitted in index order 0..K-1.
- Ghost handling is explicit and tested (e.g., ghost=true may omit material stroke/fill if spec demands).
- No data races or random seeds; pure transformation.

## Deliverables
- Code: Replicator duplication helper that consumes base entries and returns expanded entries with replica metadata applied.
- Tests: unit tests for K>1 duplication, ghost/material handling, K=1 ghost policy, and deterministic ordering.
- Docs: update `docs/api/frontend_to_canvas_doc.md` to note Replicator behavior.

## Acceptance (verifier checklist)
- [x] Entries are duplicated K times per Replicator config with deterministic ordering.
- [x] Ghost flag enforced: when K==1 ghost is ignored/false; when K>1 ghost applies to fundamental while copies stay material; tests cover both.
- [x] Styles/theta/placement carry to replicas unless explicitly changed by Replicator rules (if any).
- [x] Unit tests for duplication and ghost behavior are green.

## Tasks
- [x] Implement duplication over base entries with per-replica iteration (0..K-1) maintaining order; clamp K>=1.
- [x] Implement ghost handling: ghost only applied when K>1 to fundamental (replica 0); when K==1 force ghost=false.
- [x] Add unit tests for K>1 duplication, ghost handling, K=1 ghost case, ordering determinism.
- [x] Update docs/frontend_to_canvas_doc.md Replicator section.

## Tests
- `replicator_duplicates_entries_k_times`
- `ghost_true_applies_expected_style_behavior`
- `k1_ghost_policy_is_stable`
- `replica_order_is_stable`

## Edge cases
- K=1 ghost=true: ghost ignored/forced false to avoid empty document.
- K=0: clamp to 1 and ghost=false.
- Large K: ensure no overflow in placement calc; consider cap if needed (future).

## Quality gates (fill before merge)
- Build: cargo test -p pf-synth-preset-editor — PASS
- Tests: cargo test -p pf-synth-preset-editor payload::tests:: — PASS
- Lint: clippy new warnings? not run (unchanged)

## Risks & mitigations
- Risk: unclear ghost semantics → decide and lock in tests + docs.
- Risk: combinatorial blow-up for large K → optionally add guard or TODO for cap.

## Rollback / roll-forward
- Rollback: bypass Replicator duplication; keep base entries only.
- Roll-forward: extend to richer FX once stable.

## Docs impact
- Update Replicator behavior in frontend_to_canvas_doc.

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs updated
- [x] Outcome file authored
- [x] Task “Next” cleared or follow-ups filed