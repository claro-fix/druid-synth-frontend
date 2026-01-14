# 65 — Frontend CanvasDocument transform
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: tasks/64-render-doc-endpoint; docs/api/frontend_to_canvas_doc.md
Depends on: 64-render-doc-endpoint (backend consumer)

Branch: 65-frontend-doc-transform
Task file: tasks/65-frontend-doc-transform.md
Outcome file: task-outcomes/65-frontend-doc-transform.md
Next:
- Lock deterministic trace→entry expansion with activations/mute
- Add Replicator K/ghost duplication
- Prove ordering/serialization via unit + wasm/integration tests

## Purpose
Deliver the frontend-side document construction so every visible trace, style, placement, and Replicator output is emitted as a deterministic `CanvasDocument` before calling the backend. Ensure hashes/ordering/serialization are stable so caching and goldens remain valid.

## Drivers
- Params-only flow drops style/placement and hides Replicator outputs; backend cannot render multi-trace correctly.
- Cache keys currently ignore style/placement; previews can be stale after style changes.
- Acceptance requires a two-trace (stroke + points) document visible pre-dispatch with distinct colors/theta.

## Scope (birds-eye)
- In-scope: trace→entry expansion; style/fill/blend mapping; Replicator MVP; ordering/hash/serialization correctness; unit + wasm/integration coverage; doc updates.
- Out-of-scope: non-Replicator FX; backend endpoint wiring (task 66); persistence changes.

## Assumptions & constraints
- Replicator is the only active FX; others are no-op.
- Ordering is layer → trace → replica; deterministic hashing required.
- No adaptive sampling; reuse entry theta.samples.

## Invariants & contracts
- Determinism: stable output for same inputs; no timers.
- Error handling: empty output surfaces an error; stroke_width < 0 clamped to 0.
- Public API: internal transform; no new public surface beyond tests/util helpers if needed.

## Deliverables
- Code: transform function(s) in `render_orchestrator/payload.rs` (or helper) covering activations/mute, style/fill/blend, placement, Replicator.
- Tests: unit for expansion/replicator/order/hash/serialization; wasm/integration asserting two traces (stroke + points, different colors/theta) are present pre-dispatch.
- Docs: update `docs/api/frontend_to_canvas_doc.md` to mark implemented portions; note cache/hash change if relevant.

## Acceptance (verifier checklist)
- [ ] Given doc + metas + activations/muted, output doc contains one entry per trace (after Replicator) with correct theta, stroke/fill colors, blend, placement.
- [ ] Replicator K>1 duplicates entries; ghost/material toggle respected; order deterministic.
- [ ] Geometry/style hashes reflect document content (no params-only fallback).
- [ ] wasm/integration test builds a two-trace doc (stroke + points, distinct colors/theta) and asserts both entries exist before backend call.
- [ ] Serialization round-trip of the assembled doc succeeds.

## Tasks
- 65a — Trace expansion & styles: activations/mute → entries; stroke/fill/blend mapping; defaults/clamps; unit tests.
- 65b — Replicator K/ghost: duplicate entries per K; ghost/material handling; error/skip policy; unit tests.
- 65c — Ordering & serialization: enforce layer→trace→replica ordering, hash/serialization stability, wasm/integration check for two-trace doc.
- Shared: update docs/frontend_to_canvas_doc.md; expose minimal test helpers (cfg(test) or wasm harness) as needed.

## Tests
- Unit:
  - `expands_traces_with_style_and_theta`
  - `replicator_k_and_ghost_behavior`
  - `ordering_is_layer_trace_replica`
  - `document_round_trip_preserves_entries`
- wasm/integration:
  - `two_traces_present_before_backend_call`

## Edge cases
- No visible layers → error.
- stroke_width = 0 → no stroke set.
- Points mode always gets fill color (from stroke_color, alpha=1).
- Replicator: clamp K to at least 1; replica index 0 is fundamental, 1 is first copy. If K==1, force ghost=false to avoid empty docs; ghost only applies when K>1 so a material copy remains.

## Quality gates (to fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: ordering mistakes break hashes → cover with ordering test.
- Risk: WASM/native divergence → keep logic shared and test under both targets where feasible.

## Rollback / roll-forward
- Rollback: revert transform helper; keep legacy params-only path.
- Roll-forward: extend FX handling (non-Replicator) in follow-up tasks.

## Docs impact
- Update `docs/api/frontend_to_canvas_doc.md` implemented status.
- Mention in README/CHANGELOG if user-facing behavior changes (colors/placement honored once wired).

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs updated
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
- [ ] `cargo test` completes within 3 minutes; <2 ignored tests
