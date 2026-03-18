# P1 - Render Dedupe And Unification
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.3-Codex)
Related: docs/RFC_RENDER_REQUEST.md -> P1 Task Group + Execution Notes; AGENTS.md -> single consolidated render/export/status surface and debounce contract
Depends on: p0-render-core-state-integrity.md, p0-render-test-hardening.md

Branch: p1-dedupe-and-unification
Task file: tasks/p1-dedupe-and-unification
Outcome file (on completion): task-outcomes/p1-dedupe-and-unification.md
Next:
- Inventory all render trigger emitters and local debounce timers, then classify each by semantic cause category.
- Collapse duplicate trigger paths into one canonical dispatch route per cause class.
- Establish one debounce owner and retire overlapping component-local timers where redundant.
- Add tests and instrumentation to prove dispatch count reduction and stable responsiveness.

## Purpose
Reduce redundant render scheduling and policy drift by consolidating render trigger ownership and debounce control into a single coherent model. The intended outcome is fewer duplicate backend requests, more predictable user-perceived responsiveness, and simpler maintenance boundaries for future feature work.

## Scope
- In-scope: Trigger-site consolidation across `src/app_provider.rs`, `src/components/split_layout.rs`, and render-initiating component callbacks.
- In-scope: Dispatcher-level cause mapping and canonical request emission path through `src/render_dispatcher.rs`.
- In-scope: Debounce ownership unification using existing persistence policy knobs (`render_debounce_ms`, trigger policy).
- In-scope: Cleanup of redundant component-local debounce timers that duplicate orchestrator behavior.
- Out-of-scope: Backend concurrency gate internals (P0 backend task).
- Out-of-scope: Cancellation semantics for in-progress backend jobs.
- Out-of-scope: New UI feature additions unrelated to render trigger semantics.

## Assumptions & constraints
- Assumption: P0 lifecycle and regression hardening are complete, providing a stable base for trigger refactoring.
- Assumption: Existing `RenderDispatcher` abstraction remains the canonical dispatch API.
- Constraint: Preserve current user-visible behavior for manual vs auto policy semantics.
- Constraint: Keep persistence behavior feature-gated (`persist`) and keyed under existing `pfse:*` namespace.
- Constraint: Do not introduce hidden or duplicated size/render controls outside consolidated surfaces.

## Invariants & contracts
- Determinism: Equivalent user interactions must produce one semantically consistent dispatch sequence.
- Performance budget: Eliminate redundant dispatches; do not increase average render latency from control-plane overhead.
- Error handling: Blocked/ignored dispatches should remain visible through diagnostics snapshot semantics.
- Public API surface: Keep endpoint shapes unchanged; internal frontend event topology may be refactored.

## Deliverables
- Code:
	- Consolidate trigger emission pathways in `src/app_provider.rs` and `src/components/split_layout.rs`.
	- Normalize dispatch intent through `src/render_dispatcher.rs` request kinds and causes.
	- Remove redundant local debounce logic where orchestrator/dispatcher policy already applies.
	- Keep policy visibility surfaced through existing status cluster if touched.
- Tests:
	- Dispatcher and orchestrator behavior tests proving dedupe and policy correctness.
	- Component-level Rust tests (where practical) validating no duplicate semantic dispatches.
- Docs:
	- Update `docs/RFC_RENDER_REQUEST.md` with post-unification trigger topology.
	- Update any relevant UX/UI layout docs if trigger ownership description changes.
	- Add changelog line for dedupe/unification improvements.

## Acceptance (verifier checklist)
- [ ] Trigger inventory documents before-and-after dispatch ownership, with duplicate sites removed or justified.
- [ ] Equivalent interaction classes (composition change, activation change, size change, explicit render) emit one semantic dispatch path each.
- [ ] Debounce ownership is centralized; redundant component-local debounce timers are removed or explicitly justified.
- [ ] Render policy behavior (`Manual`, `Auto*`) remains unchanged from user perspective.
- [ ] Status/diagnostic visibility still reports trigger kind/cause and blocked state correctly.
- [ ] A11y: Existing keyboard and control flows are unaffected (no regression in control accessibility).
- [ ] No new console warnings/errors in happy path.

## Tasks
- [ ] Produce a trigger map table: emitter location, cause category, current debounce layer, target owner.
- [ ] Refactor app-provider and split-layout emitters to route through canonical dispatcher helpers.
- [ ] Remove or simplify component-local `Timeout` debounces where they duplicate orchestrator debounce policy.
- [ ] Preserve and verify explicit render actions bypass manual-policy blocks as currently designed.
- [ ] Add instrumentation/log statements to compare dispatch volume before vs after.
- [ ] Add/adjust tests for dispatcher cause mapping and policy gating behavior.
- [ ] Add regression tests for double-fire scenarios identified during inventory.
- [ ] Validate behavior under fast edit bursts and quick tab/panel interaction changes.
- [ ] Update RFC/changelog documentation.

## Tests
- Unit:
	- `dispatcher_maps_each_cause_to_expected_trigger_kind` - proves semantic mapping stability.
	- `manual_policy_blocks_auto_after_unification` - proves gating contract is preserved.
	- `explicit_render_still_passes_under_manual_policy` - proves manual override safety.
	- `deduped_sites_emit_single_dispatch_per_interaction` - proves duplicate dispatch removal.
- Integration/WASM (if UI/async):
	- No new wasm tests required in this phase.
- Benches (optional, hot paths):
	- Optional measurement of dispatch calls per synthetic interaction burst before and after unification.

## Edge cases
- Rapid composition and activation edits in same debounce window - expected: one canonical auto-settings dispatch sequence.
- Manual policy toggled while debounced timer pending - expected: resulting dispatch honors current policy at dispatch time.
- Explicit render triggered during auto-policy suppression - expected: explicit request still dispatches.
- Size changes from multiple UI surfaces - expected: no duplicate semantic dispatches.

## Quality gates (to be filled before merge)
- Build: `cargo check --quiet` - PENDING
- Examples (only when touched): `cargo check --quiet --examples` - PENDING
- Tests: `cargo test --quiet` - PENDING
- Lint: clippy new warnings? - PENDING (document any allow with TODO)

## Risks & mitigations
- Risk: Removing local debounce could expose hidden event storms.
	- Mitigation: Stage removals with dispatch-count instrumentation and revert threshold criteria.
- Risk: Refactor could alter user-perceived responsiveness.
	- Mitigation: Compare latency/throughput snapshots and verify no regressions in quick interaction scenarios.
- Risk: Trigger consolidation may break uncommon workflows.
	- Mitigation: Preserve cause taxonomy and add explicit regression tests for previously distinct flows.

## Rollback / roll-forward
- Rollback: Revert trigger-site consolidation changes and restore previous local debounce paths.
- Roll-forward: If residual duplication remains, split a focused follow-up task for remaining edge emitters.

## Docs impact
- README.md - none expected unless user-visible render policy controls are clarified.
- docs/RFC_RENDER_REQUEST.md - update trigger/debounce architecture and measured improvement notes.
- CHANGELOG.md - Unreleased: "Unified render trigger ownership and reduced duplicate dispatch/debounce layering."

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task Next cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

