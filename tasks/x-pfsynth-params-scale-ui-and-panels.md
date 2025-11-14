# X — PF Synth Params: Scale UI + Panels
Status: in-progress
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: src/components/{evolyarn_panel.rs,activations_grid.rs,render_orchestrator.rs,split_layout.rs}
Depends on: SplitLayout shell; Orchestrator debounce/policy; Toast/Status infra

Branch: x-pfsynth-params-scale-ui-and-panels
Task file: tasks/x-pfsynth-params-scale-ui-and-panels.md
Outcome file (on completion): task-outcomes/x-pfsynth-params-scale-ui-and-panels.md
Next:
- Add baseline persistence (feature-gated) and unify Save/Reset across sections
- Add unit + wasm tests; update README/CHANGELOG snippets

Notes
- Implemented: `RenderScaleSection` and `PfSynthParamsPanel`, orchestrator instantiated in shell, payload includes `r_scale_px` and fixed `r_bias_px=0`.
- Integrated into Easel left panel; debounced SettingsChanged respected; ExplicitUserRequest path handled.# X — PF Synth Params: Scale UI + Panels
Status: in-progress
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: src/components/{evolyarn_panel.rs,activations_grid.rs,render_orchestrator.rs,split_layout.rs}
Depends on: SplitLayout shell; Orchestrator debounce/policy; Toast/Status infra

Branch: x-pfsynth-params-scale-ui-and-panels
Task file: tasks/x-pfsynth-params-scale-ui-and-panels.md
Outcome file (on completion): task-outcomes/x-pfsynth-params-scale-ui-and-panels.md
Next:
- Implement RenderScaleSection and integrate into PfSynthParamsPanel
- Wire orchestrator payload to use r_scale_px and r_bias_px=0
- Add baseline Save/Reset controls and persistence (feature-gated)
- Add unit + wasm tests; update README/CHANGELOG snippets

## Purpose
Introduce a unified, accessible UI for PF Synth parameters with a specific focus on:
- A robust Scale (px) editor with presets and min/max bounds.
- Grouped Evolution/Yarn editors.
- Integration with the Activation Grid (existing) in a single Parameters area.
- Strict input validation (reject, do not silently clamp), debounced renders.

## Assumptions & constraints
- Assumption: Backend remains params-only for rendering; no preset CRUD needed for this task.
- Constraint: Bias is fixed at 0.0 and must not be editable.
- Constraint: Debounce interval 250 ms shared across params; Manual policy requires explicit render.

## Invariants & contracts
- Determinism: UI changes trigger deterministic payloads; no time-based inputs.
- Performance budget: Keep event handlers lightweight; no allocations in hot paths beyond UI state.
- Error handling: Invalid inputs show toasts and are rejected; do not silently clamp.
- Public API surface: No new public Rust APIs; UI component props/types contained in crate.

## Deliverables
- Code: `src/components/render_scale_section.rs`, `src/components/pf_synth_params_panel.rs` (if new), wiring in existing panels.
- Tests: unit (validation helpers) and wasm (debounced renders, Save/Reset behavior).
- Docs: README snippets updated if UI changes are user-visible; CHANGELOG Unreleased line.

## Scope
- Left column (Parameters):
  - Evolution (Eα/Eβ) sliders in [0,1]. Expose key breakpoints at increments of 1/24 (≈0.041666…), allow arbitrary numeric input, and support fine-grained slider step (0.001) when the user needs continuous adjustment.
  - Yarn (Yα/Yβ) sliders in [0,1]. Expose key breakpoints at increments of 1/24, allow arbitrary numeric input, and support fine-grained slider step (0.001).
  - Scale (px): numeric input + dropdown of common square sizes; min=12, max=5600 (UltraHD upper bound). Bias is fixed at 0px (hidden, non-editable).
  - Activation Grid (existing): virtualized, filters, batch ops, accessibility.
  - Baseline controls: Save (set current as baseline) and Reset (revert to baseline) for Evolution, Yarn, Scale, and Activations.
- Right column: unchanged (Runtime Header, Primary Canvas Row, History Strip).

## UI/Components
- New `RenderScaleSection`:
  - Number input for Scale (px) with live validation.
  - Preset dropdown (Square sizes): [128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600].
  - Emits a debounced `SettingsChanged` render trigger on commit (shared 250 ms timer with pair sliders).
  - Never renders/accepts Bias (always 0.0 in payload).
- Existing `EvolYarnPanel` kept, with validation toast on out-of-range.
- Optional wrapper `PfSynthParamsPanel` aggregates sections under one `.panel`.

## Acceptance (verifier checklist)
- [ ] A single Parameters panel shows Evolution, Yarn, and Scale (px). Bias is not visible.
- [ ] Scale editor supports quick-pick presets and direct number entry (12..5600 px).
- [ ] Edits coalesce into debounced renders; Manual policy requires explicit Render.
- [ ] Activation Grid remains present and performant.
- [ ] A11y roles and labels are present and consistent.
- [ ] Save/Reset present: Save updates the in-session (and optionally persisted) baseline; Reset fully restores baseline across all edited areas and clears grid undo/redo.

## Validation
- Scale (px): finite number, integerish display, bounds [12, 5600]. On invalid input → error toast, value rejected.
- Evolution/Yarn: [0,1] inclusive; present 1/24 key breakpoints (UI affordance such as a discrete tick dropdown or click-to-jump), while accepting arbitrary values via input; on invalid → error toast.
- Activation edits: unchanged; destructive ops (ToBinary) keep existing guards (skip muted).

## Baseline (Save/Reset)
- Baseline definition: the reference preset state used by Reset; includes Evolution, Yarn, Scale, Activations (values + muted) and resolution.
- On mount: capture an initial baseline from the current preset state.
- Save: updates the baseline to the current UI state (local only; no backend CRUD). Under Manual policy, do not auto-render; under Auto/Hybrid, fire SettingsChanged.
- Reset: restores baseline across all sections and clears/rehydrates grid undo/redo stacks; fires SettingsChanged per policy.
- Persistence: when `persist` feature is enabled, store baseline fields under flat keys so it survives reloads.

## Accessibility
- Labels via `<label for>` and helpful `aria-describedby` on numeric inputs (ranges listed).
- Scale preset dropdown has `aria-label="Scale preset"` and keyboard navigation.
- Grouping with `role="group"` and `<h3 id>` per section.

## Data Flow → Request Mapping
- v: Activation Grid values (mute-applied zeroing) as today.
- c: Intensity parameter (if present in orchestrator; else deferred).
- Eα/Eβ/Yα/Yβ: from sliders.
- r_scale_px: from Scale UI; r_bias_px: 0.0 (hidden).
- Orchestrator: fires per policy (Manual/Hybrid/AutoDebounced).

## Repo Baselines (follow-up)
- Provide an optional read-only "Load baseline from repo" picker backed by static JSON presets (e.g., `data/presets/*.json`) bundled at build time or served statically. This avoids backend changes and gives stable reference states.
- A separate backend task can add a read-only endpoint (e.g., `GET /api/baselines/:name`) if needed.

## Persistence (optional)
- If `persist` feature is enabled, store last chosen scale and pairs using flat keys:
  - `pfse:preset_scale_px`, `pfse:preset_evolution_alpha`, `pfse:preset_evolution_beta`, `pfse:preset_yarn_alpha`, `pfse:preset_yarn_beta`.

## Tests
- Unit: `validate_scale_px` happy path and bounds; reject NaN/inf/underflow/overflow.
- Wasm: editing Scale via input and via preset dropdown coalesces into a single debounced render; invalid input → toast; sliders behaviour unchanged.
- Wasm: Save then Reset returns state exactly; Manual policy does not render on Save; Reset triggers a single render via SettingsChanged.

## Edge cases
- Zero-length activation lists (empty v) — UI remains stable; no render flood.
- Slider precise inputs at 0/1 boundaries — accepted; rounded display consistent.
- Persisted baseline older schema (missing fields) — defaults applied safely.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Examples (if touched): cargo check --examples — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? yes/no with TODO if allowed

## Risks & Mitigations
- Slider drag floods → shared 250 ms debounce (already in orchestrator policy).
- Large activation sets → grid virtualization continues to protect perf.
- Confusion between Scale and canvas zoom → label and helper text clarifies that Scale sets output size.

## Rollback / Roll-forward
- Rollback: hide the new Scale UI; keep existing panels.
- Roll-forward: hook additional numeric params (e.g., theta presets) if needed.

## Next
- Implement `RenderScaleSection` and integrate into `PfSynthParamsPanel`.
- Wire orchestrator to source r_scale_px and r_bias_px=0 when building payload.
- Add persistence helpers/keys (behind feature).
- Add tests (unit + wasm).
- Add Save/Reset controls to the Parameters panel with the baseline semantics above.
- (Follow-up) Add repo-baseline picker backed by static JSONs.

## Docs impact
- README.md — brief note on Scale editor and baseline controls
- CHANGELOG.md — Unreleased: “UI: Parameters panel adds Scale editor with presets; Save/Reset baseline”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] “Next” reflects no pending items or follow-ups created