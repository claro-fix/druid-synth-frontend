# 74 — Orchestrator debounce upgrade
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: none
Depends on: none

Branch: 74-orchestrator-debounce-upgrade
Task file: tasks/74-orchestrator-debounce-upgrade.md
Outcome file (on completion): task-outcomes/74-orchestrator-debounce-upgrade.md
Next:
- Remove max-wait logic from orchestrator core/service and update call sites to avoid forced fire
- Gate auto/debounced triggers by render method; manual mode accepts explicit renders only
- Raise production default debounce to 400 ms (single trailing timer, no leading fire) and align orchestrator/UI/persistence
- Add visible invalidated/loading indicator on the main image while a render is pending/in-flight (ARIA-labelled, tokenized)
- Coalesce trace deletes into the shared debounced path (no per-delete explicit render)
- Add RenderCause/RenderRequestKind enums + dispatcher hook/context for pooled inputs
- Update tests/docs per new behavior

## Purpose
Eliminate forced max-wait renders and prevent render thrash by making auto rendering opt-in to the selected render method, while surfacing a clear “updating” state on the main image when a new render is pending or in-flight.

## Scope
- In-scope: orchestrator core/service; render method gating for auto vs manual; UI indicator on the primary canvas/image; render trigger mapping for delete/edit flows.
- Out-of-scope: backend API shape (`/api/render_doc`), persistence keys, non-render UI flows.

## Assumptions & constraints
- Determinism and latest-wins stay intact; decode-before-swap preserved.
- Auto mode is the only path that may debounce; manual mode uses explicit requests only (button/shortcut/API).
- Debounce uses a single trailing 400 ms delay; a new request resets the timer; no leading or max-wait emission.
- No new feature flags; persistence remains gated by existing `persist` feature rules.

## Invariants & contracts
- Keep 400 ms trailing debounce for auto triggers; remove max-wait fallback entirely.
- Respect render orchestration contract: retries/backoff unchanged; latest-wins enforced; decode-before-swap.
- Do not send renders from trace deletes as explicit-per-delete events; they must coalesce via debounce.
- Cached image remains displayed until a new render successfully decodes; the loading indicator tracks pending/in-flight state only.

## Deliverables
- Code: orchestrator core/service, render method gating, RenderCause/RenderRequestKind enums + dispatcher hook/context, UI indicator for invalidated/loading main image, aligned 400 ms debounce defaults.
- Tests: unit for core (no max-wait, gating, 400 ms), UI/state for indicator, integration for coalesced deletes.
- Docs: task file, outcome file; update any spec/status text if user-visible behavior changes.

## Acceptance (verifier checklist)
- Auto renders fire only when render method = auto; manual mode accepts only explicit triggers (button/shortcut/API) and does not start the debounce timer.
- Max-wait/force-fire path removed; auto uses a single trailing 400 ms debounce that reschedules on new inputs.
- Main canvas/image shows an “updating/loading” state while orchestrator snapshot reports pending or in-flight (ARIA label: Render in progress); it clears immediately after the snapshot returns to idle (success or handled failure) and the cached image remains until a successful swap.
- Multi-trace delete bursts coalesce to a single render in auto mode (one debounced request, no mid-flight thrash); explicit delete renders are removed.
- RenderCause/RenderRequestKind dispatcher in place; pooled auto inputs use the shared debounce; explicit path unchanged and immediate.
- Latest-wins and decode-before-swap semantics preserved for all render paths.
- Tests updated/added to cover gating, 400 ms trailing debounce, removal of max-wait, and the loading indicator state machine.

## Tasks
- [ ] Remove max-wait fields/logic from orchestrator core/service and constructors
- [ ] Gate auto/debounced triggers by render method; keep explicit renders available in manual mode
- [ ] Raise default debounce to 400 ms (trailing only) across orchestrator construction, UI, and persistence defaults
- [ ] Add RenderCause/RenderRequestKind enums and RenderRequestDispatcher hook/context; map UI inputs to pooled auto queue
- [ ] Route trace deletes and similar noisy events through shared debounce (no explicit per-delete render)
- [ ] Add UI indicator on the main image for pending/in-flight renders (accessible, tokenized)
- [ ] Update tests (core + UI/state) and docs/outcome file

## Implementation plan and touch points (permitted updates)
- Orchestrator core/service: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs), [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs) — remove max-wait, set debounce=400 ms at construction, keep latest-wins.
- Debounce default surfaces: [src/app_provider.rs](src/app_provider.rs) (constructor args), [src/components/render_export_cluster.rs](src/components/render_export_cluster.rs), [src/components/render_controls.rs](src/components/render_controls.rs), [src/components/settings_panel.rs](src/components/settings_panel.rs), [src/components/settings/render_policy_section.rs](src/components/settings/render_policy_section.rs), [src/persistence.rs](src/persistence.rs) — align default to 400 ms trailing (persisted value default; do not change keys).
- Render input pooling: new enums/context/hook (e.g., [src/render_orchestrator/render_inputs.rs](src/render_orchestrator/render_inputs.rs) or adjacent module) plus wiring in [src/app_provider.rs](src/app_provider.rs) to provide dispatcher via context; update input handlers in components that currently call the orchestrator directly (V grid/mute, theta inputs, trace style/fill/stroke/shading/blend, layer visibility, add/dup/del/reorder, FX/replicator, placement/size/rotation, render size, include label, domain preset/custom, preset load, radius params) to emit pooled auto requests when method=auto and call explicit when manual.
- UI indicator: primary image/canvas component (e.g., render preview in [src/components/render_controls.rs](src/components/render_controls.rs) or main canvas consumer) — add a dim/overlay/spinner driven by orchestrator snapshot pending/in-flight flag (no new feature flags; respect tokens and ARIA label text: "Render in progress"); indicator does not hide or blur the cached image.
- Docs/task: this task file; outcome file later under task-outcomes/.

## Example code sketch (enum + dispatcher API)
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderCause {
	Activations,
	ThetaWindow,
	TraceStyle,
	LayerVisibility,
	LayerStructure,
	FxReplicator,
	Placement,
	CanvasSize,
	IncludeLabel,
	DomainMode,
	PresetChange,
	RadiusParams,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderRequestKind {
	Auto(RenderCause),
	Explicit,
}

pub struct RenderRequestDispatcher {
	// holds orchestrator service + state handles
}

impl RenderRequestDispatcher {
	pub fn queue_auto(&self, cause: RenderCause) {
		// if render method is auto: build payload, call orchestrator.request(RenderTrigger::SettingsChanged, payload)
	}
	pub fn render_now(&self) {
		// build payload, call orchestrator.request(RenderTrigger::ExplicitUserRequest, payload)
	}
}
```

Integration note: `use_render_requests()` hook constructs the dispatcher from orchestrator + state handles and is exposed via `RenderRequestContext`. Components call `queue_auto(RenderCause::Activations)` (etc.) in on_change handlers; manual button/shortcut calls `render_now()`. This keeps all auto inputs pooled under one shared 400 ms debounce while explicit renders stay immediate.

## Tests
- Unit: orchestrator core should_execute without max-wait; auto gating rejects when method != auto; explicit still accepted; defaults use 400 ms
- State/UI: pending/in-flight flag drives “updating/loading” indicator and clears on completion
- Integration: delete burst coalesces to one render in auto mode (hash dedupe + debounce); dispatcher maps causes to pooled auto renders

## Edge cases
- Empty document guard still errors early (no render) and surfaces message
- Rapid toggles between auto/manual do not double-trigger
- Cached image remains until new render completes; indicator reflects pending state

## Quality gates (to fill during implementation)
- Build: cargo check — TODO
- Tests: cargo test (workspace or focused crate) — TODO
- Lint: clippy warnings? — TODO

## Risks & mitigations
- Risk: render starvation if debounce never fires; Mitigation: ensure trailing timeout always scheduled and manual remains available
- Risk: UI indicator desync with backend state; Mitigation: derive from orchestrator snapshot (pending/in-flight) only

## Rollback / roll-forward
- Rollback: restore previous orchestrator core/service with max-wait; remove gating and indicator
- Roll-forward: adjust debounce interval or add per-source throttle if noisy sources persist

## Docs impact
- Update status/indicator description in relevant UI spec if behavior is user-visible
- Outcome file captures rationale and test results

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG (if user-visible) updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” reflects remaining or follow-up items