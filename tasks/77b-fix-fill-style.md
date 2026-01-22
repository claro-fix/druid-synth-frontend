# 77b — Fix fill style not rendering
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → render orchestration
Depends on: none

Branch: 77b-fix-fill-style
Task file: tasks/77b-fix-fill-style.md
Outcome file (on completion): task-outcomes/77b-fix-fill-style.md
Next:
- Reproduce fill toggle + color/alpha in UI and inspect outgoing render_doc payload.
- Ensure trace fill/shading fields flow from Layer Inspector state into `LayerMeta` and expanded `CanvasDocument`.
- Add/adjust tests to prove fill color/alpha reach render_doc JSON and the rendered PNG shows non-default fill.

## Purpose
When “Fill” is enabled and a fill color is chosen, renders still come back stroke-only. We need the frontend to propagate trace fill (color + alpha) into the render_doc payload so the backend can paint fills as already supported.

## Observed problems (current state)
- New traces added from the UI call `TraceState::default`, which sets `fill_color` alpha to 0.0, so enabling Fill yields a transparent fill unless the user re-picks color; default trace creation is in [src/components/layer_inspector.rs](src/components/layer_inspector.rs) and `TraceState` defaults live in [src/model/trace.rs](src/model/trace.rs).
- Layer Inspector exposes fill toggle and color but no fill alpha control; alpha remains whatever default the trace carried, which for new traces is 0.0, leading to invisible fills; fill UI is in the “Fill color” card in [src/components/layer_inspector.rs](src/components/layer_inspector.rs).
- Payload expansion already maps fill/shading into `CanvasFill` via `expand_traces` in [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs); however, if `fill_color` or `fill_alpha` stay at transparent defaults, the backend receives a valid payload but renders stroke-only.
- Fill style is effectively absent by default for new traces (fill=false and alpha=0), and the UI offers only a binary on/off; we only need a solid fill (no style dropdown), reusing the existing color swatch chip already present in the trace UI.

## Expected behavior
- Any trace with Fill turned on should send a `CanvasFill::Flat` using the chosen color and alpha in the render_doc payload built by `expand_traces` ([src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs)).
- New traces should start with a visible, nonzero fill alpha (or inherit the seeded layer defaults) so Fill-on produces visible interior without extra clicks.
- UI should allow setting or at least preserving nonzero fill alpha alongside color for stroke-mode traces in [src/components/layer_inspector.rs](src/components/layer_inspector.rs); Points mode keeps its existing auto-fill behavior. Fill style remains “solid only” (no dropdown), using the existing color swatch chip for selection.

## Scope
- In-scope: Frontend state → payload wiring for trace fill/shading; UI controls in Layer Inspector; render payload assembly/tests.
- Out-of-scope: Backend render_doc handler (already supports fill), new color picker features, persistence key changes.

## Assumptions & constraints
- Assumption: Backend render_doc applies `CanvasFill` and style as sent (confirmed by backend examples/tests).
- Constraint: Deterministic payloads; no timing-based state. Keep feature gating/persist rules unchanged.

## Invariants & contracts
- Determinism: Fill/shading data must be purely state-derived; no randomness/wall-clock.
- Performance: No extra renders beyond existing orchestration; reuse debounce/latest-wins.
- Error handling: Invalid inputs stay rejected by existing validation; no silent fallback to stroke-only.
- Public API surface: None new; render_doc payload shape unchanged.

## Deliverables
- Code: `src/components/layer_inspector.rs`, `src/model/trace.rs` (if needed), `src/render_orchestrator/payload.rs`.
- Tests: Frontend unit/serde tests for fill propagation; optional wasm/integration if feasible.
- Docs: Task outcome summary; changelog note if user-visible.

## Acceptance (verifier checklist)
- [ ] Enabling Fill on a stroke trace with custom fill color/alpha produces a render with visible fill (PNG shows non-stroke interior) and the render_doc payload carries that color/alpha via `CanvasFill::Flat` (see mapping in [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs)).
- [ ] New traces created via the UI no longer start with transparent fill (defaults in [src/model/trace.rs](src/model/trace.rs) or creation callsites in [src/components/layer_inspector.rs](src/components/layer_inspector.rs) yield a nonzero alpha when Fill is on).
- [ ] Points mode continues to auto-fill from stroke color with alpha=1.0.
- [ ] render_doc payload JSON contains the chosen fill color/alpha and blend/shading as set in the UI.
- [ ] Existing stroke-only behavior remains unchanged when Fill is off.

## Tasks
- [ ] Fix trace defaults so newly added traces (created in [src/components/layer_inspector.rs](src/components/layer_inspector.rs)) inherit a nontransparent fill alpha/color when Fill is enabled; adjust `TraceState::default` in [src/model/trace.rs](src/model/trace.rs) or set explicit defaults at creation.
- [ ] Audit Layer Inspector bindings to `TraceState.fill`, `fill_color`, `fill_alpha`, `render_mode`, `shading` and expose/preserve fill alpha so user choice survives UI round-trips (card in [src/components/layer_inspector.rs](src/components/layer_inspector.rs)); keep fill style “solid only” and reuse the existing ColorChip component for selection.
- [ ] Ensure `apply_activations_and_visibility`/`expand_traces` map trace fill/shading into `CanvasFill` and style without clobbering user values (already in [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs); adjust only if needed).
- [ ] Add/update unit test asserting fill survives serialization (`render_doc_payload_carries_trace_styles` or new case) and yields flat fill with provided alpha.
- [ ] (Optional) Add wasm/integration check: toggle fill, set color/alpha, verify payload or rendered alpha > 0 inside shape.
- [ ] Update task outcome; add changelog entry if UI-visible.

## Tests
- Unit: `fill_toggle_sets_canvasfill` — fill=true yields `CanvasFill::Flat` with chosen color/alpha in serialized doc.
- Unit: `points_mode_forces_fill_alpha_one` — points mode uses stroke color with alpha=1.0.
- (Optional wasm) `fill_ui_updates_payload` — toggle fill in UI and assert payload contains fill fields (feature `test-api`).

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