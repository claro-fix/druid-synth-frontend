# 77b — Fix fill style not rendering
Status: in progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → render orchestration
Depends on: none

Branch: 77b-fix-fill-style
Task file: tasks/77b-fix-fill-style.md
Outcome file (on completion): task-outcomes/77b-fix-fill-style.md
Next:
- Reproduce fill toggle + color/alpha in UI and confirm payload carries fill.
- Patch backend renderer to apply fill color/alpha (currently dropped) for all render paths.
- Add/adjust tests to prove fill survives to render payload and is visible in the rendered PNG.

## Purpose
When “Fill” is enabled and a fill color is chosen, renders still come back stroke-only. Frontend payload already contains fill, but `pf-synth-backend` drops it (ignores `fill_color_opt` and renders stroke-only). We need the backend to honor fill and the frontend to keep propagating it.

## Observed problems (current state)
- Frontend sends fill payload (color + alpha) when Fill is on, but `pf-synth-backend` ignores it: `fill_color_opt` is parsed then discarded and all render paths build stroke-only layers [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs).
- Because backend never applies fill, output images match stroke-only even when payload includes fill.
- Frontend defaults for traces currently use nonzero fill alpha (0.35), so UI is fine; primary fix is backend application of fill.

## Expected behavior
- Any trace with Fill turned on should render a visible interior: backend must honor fill color/alpha for all render paths (polyline large/small and points fallback).
- render_doc payload continues to carry `CanvasFill::Flat` with chosen color/alpha from frontend.
- Points mode remains auto-fill (alpha 1.0) as today.

## Scope
- In-scope: Backend render pipeline in `pf-synth-backend` to apply fill color/alpha; frontend payload wiring verification; tests.
- Out-of-scope: New color picker features, persistence key changes, south_north API changes beyond consuming existing fill.

## Assumptions & constraints
- Assumption: south_north supports filled layers when provided a fill color (confirmed by available Layer constructors); we only need to pass fill through.
- Constraint: Deterministic payloads; no timing-based state. Keep feature gating/persist rules unchanged.

## Invariants & contracts
- Determinism: Fill/shading data must be purely state-derived; no randomness/wall-clock.
- Performance: No extra renders beyond existing orchestration; reuse debounce/latest-wins.
- Error handling: Invalid inputs stay rejected by existing validation; no silent fallback to stroke-only.
- Public API surface: None new; render_doc payload shape unchanged.

## Deliverables
- Code: `pf-synth-backend/src/lib.rs` (apply fill in render paths); frontend files only if minor wiring tweaks needed.
- Tests: Backend unit/integration test proving fill-on yields nonzero interior alpha; optional frontend serde/payload check.
- Docs: Task outcome summary; changelog note if user-visible.

## Acceptance (verifier checklist)
- [ ] Enabling Fill on a stroke trace with custom fill color/alpha produces a render with visible fill (PNG interior alpha > 0) and the render_doc payload carries that color/alpha via `CanvasFill::Flat`.
- [ ] Backend uses fill across all render paths (large/small polyline and points fallback) instead of stroke-only.
- [ ] Points mode continues to auto-fill from stroke color with alpha=1.0.
- [ ] Existing stroke-only behavior remains unchanged when Fill is off.
- [ ] Tests cover fill-on rendering and pass.

## Tasks
- [ ] Backend: apply fill color/alpha when provided — wire `fill_color_opt` into rendered layers for large/small polyline paths and points fallback in [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs); ensure blend mode respected.
- [ ] Backend test: request with fill on (nonzero alpha) yields rendered frame with interior alpha > 0 and distinct from stroke-only.
- [ ] Frontend: validate payload still carries fill; no major changes expected.
- [ ] Update task outcome; add changelog entry if user-visible.

## Tests
- Backend unit/integration: fill-on request produces nonzero interior alpha; stroke-only control stays unchanged.
- Frontend (optional): serde/payload check that fill fields remain present.

## Edge cases
- Fill off → stroke-only, no fill sent.
- Zero/negative stroke width with fill on: stroke may drop, fill still renders.
- Points mode ignores manual fill toggle but still paints fill from stroke color (alpha 1.0).

## Quality gates (to be filled before merge)
- Build: cargo check — TODO
- Tests: cargo test (relevant crates) — TODO
- Lint: clippy new warnings? — TODO

## Risks & mitigations
- Risk: UI state not persisted between tabs causing regressions → keep defaults and state wiring unchanged except fill fields.
- Risk: Payload hash churn due to style changes → ensure style hashing already accounts for fill; document any expected cache invalidation.

## Rollback / roll-forward
- Rollback: revert Layer Inspector/payload changes to prior stroke-only behavior.
- Roll-forward: Add UI test coverage or feature flag if further issues observed.

## Docs impact
- README/CHANGELOG: note that fill styling is now honored in renders (if user-visible).

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests updated/added and green
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-ups