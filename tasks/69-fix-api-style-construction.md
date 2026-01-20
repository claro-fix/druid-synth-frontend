# 69 — Fix API style construction
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → frontend orchestration; pf-synth-backend/lib.rs → render endpoints
Depends on: none

Branch: 69-fix-api-style-construction
Task file: tasks/69-fix-api-style-construction.md
Outcome file (on completion): task-outcomes/69-fix-api-style-construction.md
Next:
- Choose payload path for style-carrying renders (switch to render_doc or extend /api/render schema).
- Plumb per-trace stroke/fill/blend style into the outbound payload from orchestrator.
- Teach backend to honor supplied styles and keep defaults stable when absent.
- Add tests that prove a non-default trace color reaches the rendered image path.
- Update docs/CHANGELOG and record outcome.

## Purpose
Ensure render requests carry per-trace style (stroke/fill/blend) so colored traces reach the backend. Currently `/api/render` only receives params + theta, dropping user-selected colors; this task makes style construction explicit and deterministic.

## Scope
- In-scope: frontend payload construction, choice of render endpoint, backend request/body handling for style, serialization tests.
- Out-of-scope: new UI controls beyond existing trace color/fill inputs; persistence changes; broader render feature work.

## Assumptions & constraints
- Assumption: Trace style source of truth remains `LayerMeta.traces[*]`.
- Constraint: Keep outputs deterministic; no time-based values in payloads; feature gating unchanged.

## Invariants & contracts
- Determinism: Payloads must be stable given identical inputs; ordering preserved.
- Performance budget: No extra render passes; minimal hashing overhead.
- Error handling: Clear error when payload empty or style decode fails; fall back to defaults if style omitted.
- Public API surface: Update `/api/render` schema or adopt `/api/render_doc` with documented fields.

## Deliverables
- Code: `src/render_orchestrator/*`, `pf-synth-backend/src/lib.rs` (or adapter), optional `src/api2/*` wiring.
- Tests: unit/integration covering style serialization and backend acceptance.
- Docs: CHANGELOG entry; brief note in README or relevant spec if API shape changes.

## Acceptance (verifier checklist)
- [ ] A render request includes per-trace stroke color (and fill/blend when set) and backend applies it.
- [ ] Discontinuous theta slices remain honored alongside style data.
- [ ] Deterministic payload ordering/hashes unchanged except for added style fields.
- [ ] No new console warnings; backend logs show received style fields.

## Tasks
- [ ] Decide payload path (render_doc vs extended render_png params) and update orchestrator call.
- [ ] Serialize trace style (stroke color/width, fill color/alpha, blend, mode) with entries.
- [ ] Backend consumes style fields and defaults gracefully when absent.
- [ ] Add tests: payload carries non-default color; backend render stub verifies style application.
- [ ] Update docs/CHANGELOG and add outcome summary.

## Tests
- Unit: payload serialization preserves trace stroke color and ordering.
- Integration/WASM (if feasible with test-api): render_png_params captures style fields when feature `test-api` is enabled.
- Benches: none.

## Edge cases
- Missing style fields → backend uses default stroke/fill safely.
- Multiple traces with different blend modes → each preserved.

## Quality gates (to be filled before merge)
- Build: cargo check — TODO
- Examples: cargo check --examples (if touched) — TODO
- Tests: cargo test — TODO
- Lint: clippy new warnings? — TODO

## Risks & mitigations
- Schema mismatch between frontend/backend → document and version payload; add tests to lock shape.
- Cache hash changes → update hashing inputs deliberately and note in CHANGELOG.

## Rollback / roll‑forward
- Rollback: revert orchestrator/backend schema changes; restore params-only payload.
- Roll‑forward: add feature flag to gate style payload if issues arise.

## Docs impact
- README.md — note style-aware render path if visible to users.
- CHANGELOG.md — Unreleased: “Render payload now carries per-trace style (stroke/fill/blend).”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
