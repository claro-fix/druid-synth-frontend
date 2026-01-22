# 64 — CanvasDocument render pipeline
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: PLAN.md → rendering; IMPLEMENTATION_PROMPT.md → render; AGENTS.md → render orchestration
Depends on: none

Branch: 64-render-doc-endpoint
Task file: tasks/64-render-doc-endpoint.md
Outcome file (on completion): task-outcomes/64-render-doc-endpoint.md
Next:
- Lock API contract for `/api/render_doc` (JSON `CanvasDocument`)
- Implement backend document render path and PNG response
- Expand frontend into `CanvasDocument` + orchestrator wiring; add tests/PNG checks

## Purpose
Provide a unified document-based render flow so every visible trace (stroke + points), style, placement, and replicator expansion reaches the backend and renders together. Eliminate the params-only bottleneck and ensure the rendered PNG matches the authored canvas state.

## Drivers
- Current params-only endpoint drops multi-trace styling; stroke/points cannot co-render with distinct colors/theta.
- Replicator outputs are invisible in renders; users cannot see duplicated entries.
- Cache keys ignore style/placement, causing stale previews.
- Acceptance requires two-trace, multi-color output and deterministic ordering.

## Scope (birds-eye)
- In-scope: document expansion on frontend; `/api/render_doc` backend endpoint; document → south_north render; orchestrator wiring + cache/hash; tests and docs.
- Out-of-scope: new FX beyond replicator; persistence/storage changes; south_north core API changes.

## Deliverables (by stream)
- API/Backend contract: `/api/render_doc` JSON schema, limits, typed errors, docs updated.
- Backend render: handler converts `CanvasDocument` → south_north canvas, renders PNG, honors include_label/size, enforces limits.
- Frontend transform: deterministic expansion of layers/traces/replicator into `CanvasDocument` with ordering (layer → trace → replica); serialization tested.
- Orchestrator wiring: new render path behind flag/kill switch; cache keys include document hash (geom + style + placement); legacy `/api/render` kept as fallback.
- Quality: unit tests for transform/ordering/replicator; backend tests for endpoint happy/invalid paths; optional wasm/integration golden or color assertions; docs/CHANGELOG updated.

## Assumptions & constraints
- Replicator is the only active FX; others pass through untouched.
- Deterministic ordering: layer → trace → replica.
- Rectangular sizes allowed; each axis capped by max_render_px (same as limits endpoint).
- Render size and include_label preserved; persistence feature flags honored.

## Invariants & contracts
- Determinism: no time-based seeds; stable entry order and hashes.
- Performance: reuse existing caches; avoid extra allocations in hot path.
- Errors: empty document → surfaced error; endpoint enforces size limits.
- Public API: new `/api/render_doc` (JSON `CanvasDocument`); legacy `/api/render` retained until migration complete.

## Acceptance (verifier checklist)
- [ ] Two traces (stroke + points, distinct colors/theta) produce both entries in the request document; backend render shows both colors/styles in one PNG.
- [ ] Placement offsets/rotation are honored in output image.
- [ ] Replicator K>1 duplicates entries; ghost/material respected; order deterministic.
- [ ] Cache/hash updated to include style+placement (document-based).
- [ ] Backend `/api/render_doc` accepts `CanvasDocument` JSON and enforces size limits; returns PNG.
- [ ] Tests added and passing (unit + backend + wasm/integration if applicable).

## Workstreams / Tasks
- API/Contract (64a): define schema/limits/errors for `/api/render_doc`; route + validation stub; doc page.
- Backend Render (64b): convert doc to south_north canvas, render PNG, return response; tests for multi-layer, blend, label.
- Docs & Errors (64c): harmonize error schema, document endpoint payloads/limits, add HTTP error tests.
- Frontend Transform (65): expand traces + replicator into `CanvasDocument`, serialize deterministically, unit tests.
- Frontend Wiring (66): orchestrator path to `/api/render_doc`, cache key update, feature flag/kill switch, golden/PNG checks.
- Docs/Acceptance (67): update docs/CHANGELOG; record outcomes.

## Tests
- Unit:
  - `doc_expansion_applies_trace_style_and_theta`
  - `replicator_duplicates_entries_with_ghost`
  - `geometry_style_hashes_stable_with_document`
- Integration/WASM:
  - `two_traces_emit_two_entries_pre_dispatch`
  - Optional golden/color sample once backend endpoint is live
- Backend:
  - `/api/render_doc` happy path (small doc, size limit)
  - Reject oversize request

## Edge cases
- No visible layers → return/emit “empty document” error.
- Trace with stroke_width=0 → no stroke.
- Points render mode always gets a fill color.
- Replicator: clamp K to at least 1; replica index 0 is the fundamental, index 1 the first copy. If K==1, ignore/force ghost=false to avoid empty docs; ghost applies only when K>1 so at least one material copy remains.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (if touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: Backend render_doc perf for large docs → enforce size/entry caps and log; reuse caches.
- Risk: Cache invalidation mismatch → align hashes on doc (geom/style) and update history_ring push.
- Risk: WASM/native divergence → keep cfg gates and test both paths.

## Rollback / roll-forward
- Rollback: revert endpoint + orchestrator wiring; keep legacy `/api/render` path.
- Roll-forward: keep feature flag to toggle doc path; add FX support later if stable.

## Docs impact
- README/CHANGELOG — note new document render path.
- docs/api/frontend_to_canvas_doc.md — mark implemented contract.
- Backend API doc — new `/api/render_doc` shape.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-ups
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Scope
- In-scope: frontend document expansion and orchestrator wiring; backend document endpoint; cache/hash updates; tests/docs.
- Out-of-scope: non-replicator FX boxes (keep as no-op); cloud/persistence changes; south_north core changes.

## Assumptions & constraints
- Replicator is the only active FX; others pass through untouched.
- Deterministic ordering: layer → trace → replica.
- Render size and include_label preserved; persistence feature flags honored.

## Invariants & contracts
- Determinism: no time-based seeds; stable entry order and hashes.
- Performance: reuse existing caches; avoid extra allocations in hot path.
- Errors: empty document → surfaced error; endpoint enforces size limits.
- Public API: new `/api/render_doc` (JSON `CanvasDocument`); legacy `/api/render` retained until migration complete.

## Deliverables
- Code: `src/render_orchestrator/*`, `src/components/*`, `pf-synth-backend/src/lib.rs`, `pf-synth-shared` if needed.
- Tests: unit for doc expansion/replicator; wasm/integration for two-trace render assembly; backend endpoint tests.
- Docs: `docs/api/frontend_to_canvas_doc.md`, `docs/api/south_north.md`, backend API doc; README/CHANGELOG notes.

## Acceptance (verifier checklist)
- [ ] Two traces (stroke + points, distinct colors/theta) produce both entries in the request document; backend render shows both colors/styles in one PNG.
- [ ] Placement offsets/rotation are honored in output image.
- [ ] Replicator K>1 duplicates entries; ghost/material respected; order deterministic.
- [ ] Cache/hash updated to include style+placement (document-based).
- [ ] Backend `/api/render_doc` accepts `CanvasDocument` JSON and enforces size limits; returns PNG.
- [ ] Tests added and passing (unit + backend + wasm/integration if applicable).

## Tasks
- [ ] Implement doc expansion: activations, visibility, trace → entries, shading/stroke/fill/blend, placement preserved; add Replicator K/ghost duplication.
- [ ] Add unit tests covering expansion, replicator, ordering, and serialization.
- [ ] Add backend `/api/render_doc` that consumes `CanvasDocument`, renders via south_north canvas, validates size, and returns PNG; add backend tests.
- [ ] Wire orchestrator to call `/api/render_doc` (feature flag/kill switch), update cache keys to document hash, keep legacy path as fallback.
- [ ] Update docs (frontend_to_canvas_doc, south_north API, backend API) and CHANGELOG/README as needed.

## Tests
- Unit:
  - `doc_expansion_applies_trace_style_and_theta`
  - `replicator_duplicates_entries_with_ghost`
  - `geometry_style_hashes_stable_with_document`
- Integration/WASM:
  - `two_traces_emit_two_entries_pre_dispatch`
  - Optional golden/color sample once backend endpoint is live
- Backend:
  - `/api/render_doc` happy path (small doc, size limit)
  - Reject oversize request

## Edge cases
- No visible layers → return/emit “empty document” error.
- Trace with stroke_width=0 → no stroke.
- Points render mode always gets a fill color.
- Replicator k=1 → no duplication; ghost=true with k=1 drops fundamental → error/skip? (define and test behavior).

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (if touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: Backend render_doc perf for large docs → enforce size/entry caps and log; reuse caches.
- Risk: Cache invalidation mismatch → align hashes on doc (geom/style) and update history_ring push.
- Risk: WASM/native divergence → keep cfg gates and test both paths.

## Rollback / roll-forward
- Rollback: revert endpoint + orchestrator wiring; keep legacy `/api/render` path.
- Roll-forward: keep feature flag to toggle doc path; add FX support later if stable.

## Docs impact
- README/CHANGELOG — note new document render path.
- docs/api/frontend_to_canvas_doc.md — mark implemented contract.
- Backend API doc — new `/api/render_doc` shape.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-ups
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
