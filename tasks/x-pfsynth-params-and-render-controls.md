# X — PF Synth Parameters & Render Controls Consolidated
Status: draft (awaiting review)
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm)
Branch (expected): x-pfsynth-params-and-render-controls
Outcome file (on completion): task-outcomes/x-pfsynth-params-and-render-controls.md
Absorbs: x-pfsynth-params-scale-ui-and-panels, x-pfsynth-params-ui-and-layout, x-pfsynth-render-controls-and-live-update

## Purpose
Provide a single, coherent task to finalize the PF Synth Parameters panel (Evolution/Yarn/Scale/Intensity C + Activation Grid), baseline Save/Reset mechanics with feature-gated persistence, and polished Render Controls (Render Now button, image preview, spinner, postbox log, accessibility). Eliminates duplication and drift across three partially overlapping task files.

## In-Scope
- Parameters aggregation (Evolution, Yarn, Scale editor, Intensity C, Activation Grid) under one panel/component tree.
- Scale editor: number input + preset dropdown (allowed sizes: [128,256,512,768,1024,1400,1920,2560,3840,4096,5120,5600]); validation (12..5600 inclusive); bias fixed at 0.
- Evolution/Yarn sliders: range [0,1]; step 0.001; optional key breakpoint affordance (1/24 increments) — can be minimal initial (just numeric display) if UI tokens not finalized.
- Intensity C: integer input in [1..12] inclusive, participates in the same debounce grouping as other parameters; show as a compact numeric input with min/max and keyboard step=1.
- Baseline Save/Reset: baseline snapshot across Evolution/Yarn/Scale/Activations/resolution/muted; Save updates snapshot; Reset restores and clears undo/redo stacks.
- Persistence (feature `persist`): flat keys for scale + evol/yarn + baseline; deterministic restore.
- Render Controls: Render Now button, in-flight spinner, preview placeholder → image swap, postbox (≤20 entries) with request summaries.
- Debounce & policy: Auto/Hybrid trigger debounced renders on param edits (including C); Manual only renders on explicit button.
- Accessibility: roles/labels; aria-live render status; postbox `role="log"` entries focusable.
- Tests: unit (validation, baseline logic), wasm (debounce coalescing, manual policy, Save/Reset determinism, postbox cap, first render lifecycle).
- Docs: README + CHANGELOG Unreleased update summarizing new unified panel and controls.

## Out-of-Scope
- Additional future params (Intensity C, theta presets) — future tasks.
- Repo baseline picker from static JSON — follow-up.
- Advanced a11y norm consolidation utilities (belongs to separate a11y task N2).

## Contracts & Invariants
- Deterministic: identical parameter state → same render args + object URL caching behavior.
- No silent clamping: invalid inputs rejected with toast; previous valid value retained.
- Baseline operations do not auto-render under Manual policy; under other policies they trigger a single debounced SettingsChanged render.
- Object URL lifecycle: reuse existing LRU + retention; no leaks after snapshot evictions.
- Logging: postbox newest first; stable ordering; truncation drops oldest beyond cap (20); no randomness.

## Data Flow
1. User edits param(s) → local state update.
2. Debounce window (250 ms) collects edits; if policy Auto/Hybrid → orchestrator SettingsChanged request; Manual waits.
3. Explicit Render Now → orchestrator ExplicitUserRequest.
4. Orchestrator completes → object URL set → preview updates; postbox adds summary (truncate >20).
5. Save baseline → record snapshot; Reset → restore baseline state and clear activation undo/redo; orchestrator triggers per policy.

## Accessibility Requirements
- Parameters panel: `role="group"` with heading `<h3 id>`; inputs linked via `aria-describedby` to range text.
- Render button: `id="render-now"`, `aria-label="Render Now"`; disabled + spinner text “Rendering…” while in-flight.
- Postbox: container `role="log"`; each entry `div` or `li` focusable with concise summary text.
- Status announcements: aria-live polite region announces start (“Rendering…”) and completion (“Render complete in N ms”). Dedup within short window to prevent spam.

## Persistence Keys (feature `persist`)
- `pfse:param_scale_px`
- `pfse:param_c`
- `pfse:param_e_alpha`, `pfse:param_e_beta`, `pfse:param_y_alpha`, `pfse:param_y_beta`
- `pfse:baseline_snapshot` (JSON: {scale_px, evol_alpha, evol_beta, yarn_alpha, yarn_beta, activations_values: [...], activations_muted: [...], resolution})

## Acceptance Criteria Checklist
- [ ] Unified Parameters panel visible on Easel page load (default landing).
- [ ] Scale editor validates and rejects out-of-range/NaN/Inf (toast).
- [ ] Evolution/Yarn sliders reject out-of-range; display value to 3 decimals.
- [ ] Intensity C validates integer in [1..12]; rejects out-of-range; included in debounce grouping.
- [ ] Save baseline captures full state; Reset restores precisely and clears grid undo/redo.
- [ ] Persistence restores parameters + baseline when feature is on (else no-op).
- [ ] Debounced render triggers under Auto/Hybrid; none under Manual until Render Now.
- [ ] Render Now produces immediate request even under Manual; spinner & disabled state accurate.
- [ ] Postbox shows request summaries with cap 20; oldest truncated; accessible.
- [ ] Placeholder preview replaced after first successful render; alt text includes short hash + size.
- [ ] No leaked object URLs (can be asserted by monitoring LRU eviction path in tests if feasible).
- [ ] Unit + wasm tests passing; coverage includes validation, baseline save/reset, debounce coalescing, manual policy bypass.
- [ ] README & CHANGELOG updated.
- [ ] Outcome file authored.

## Implementation Phases
1. Audit existing components: confirm presence & completeness (`render_scale_section.rs`, `pf_synth_params_panel.rs`, `render_controls.rs`).
2. Baseline system: implement capture, Save/Reset, undo stack clearing, persistence schema & gating.
3. Render Controls polish: spinner state, alt text, placeholder, policy enforcement re-check.
4. Postbox implementation & integration (struct + component + summarization logic).
5. Accessibility pass: labels, aria-live announcements; add test IDs if needed for wasm tests.
6. Tests: write unit helpers (validation, baseline serialization), wasm scenarios (debounce, manual policy, postbox cap) before final polish.
7. Docs & cleanup: README/CHANGELOG, mark absorbed tasks, create outcome file.
8. Remove absorbed task files (`x-pfsynth-params-scale-ui-and-panels.md`, `x-pfsynth-params-ui-and-layout.md`, `x-pfsynth-render-controls-and-live-update.md`).

## Risks & Mitigations
- Race between Save baseline and in-flight render: ensure baseline snapshot capture reads current committed state, not transient edits (call after state is set, before render trigger if Manual; rely on debounce for Auto/Hybrid). Mitigation: explicit ordering in handler.
- Postbox overflow demands memory vigilance: cap strictly at 20; avoid large strings.
- Persistence corruption: validate baseline JSON shape; fallback to initial mount state on parse failure.

## Test Plan (Detail)
Unit:
- `validate_scale_px(Ok)` for nominal sizes; reject <12, >5600, NaN, Inf.
 - `validate_c(Ok)` for 1..12; reject 0, 13, NaN/Inf/non-integer inputs.
- Baseline serialize/deserialize roundtrip.
- Postbox add/truncate logic.
Wasm:
- Rapid slider changes (<250 ms) produce one render under Auto.
- Manual policy: slider change then 500 ms → no render until button click.
- Save baseline → modify state → Reset restores exactly (values + muted + resolution).
- Postbox after 22 renders only keeps latest 20.
- First render replaces placeholder; alt text includes size + short hash.
 - Editing C multiple times within debounce window coalesces into a single render under Auto/Hybrid; Manual requires Render Now.

## Definition of Done
All acceptance criteria checked, tests green, docs updated, absorbed tasks removed, outcome file exists and references retired task IDs.

## Next (after approval)
- Implement baseline persistence layer.
- Integrate spinner & aria-live enhancements.
- Build postbox component + add tests.
- Update README/CHANGELOG.
- Remove absorbed task files.
