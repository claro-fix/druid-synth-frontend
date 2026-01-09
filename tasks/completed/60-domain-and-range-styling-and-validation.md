# Task 60 — Domain & Range Styling & Validation (Macro Group D)
Status: open
Owner: UI/Frontend
Branch: 60-domain-and-range-styling-and-validation
Depends on: Task 57 (theta/domain migrated into Easel), Task 59 (cleanup not blocking)
Next:
- Style integration tokens
- Validation logic & tests
- Render trigger correctness

## Purpose
Ensure theta/domain controls embedded in Easel have coherent styling with existing PF Synth Controls, robust validation (min < max, numeric bounds), and deterministic render triggers on valid changes only. Reinforces compositional confidence for range adjustments.

## Scope
- Styling of theta/domain inputs (sliders or numeric fields) under Easel.
- Validation feedback and error state styling.
- Debounced render triggers contingent on valid ranges.

## Invariants
- No change to render math; only gating triggers on validation.
- Persistence semantics unchanged.

## Contracts
1. Validation:
   - Input: user edits theta/domain min/max fields.
   - Output: validated values; error state if invalid.
   - Success: min < max; values within documented domain (e.g., theta in [-π, π] if specified—verify existing constraints or adopt assumptions documented here).
2. Render Trigger:
   - Input: valid change event.
   - Output: debounced orchestrator request according to current policy.
   - Success: invalid state does not trigger render.
3. Styling Integration:
   - Input: component mount.
   - Output: consistent `.form-section`, `.field-group`, `.field-error` styles.
   - Success: tokens and no raw hex usage.

## Files Expected to Change
- Source migration file: `src/components/settings/theta_section.rs` (logic moved; file deleted or stubbed).
- Destination integration: renamed panel file (`interactive_panel.rs` -> `pf_synth_controls_panel.rs`) adding theta/domain section.
- Validation helper: add to `src/validation.rs` (new function `validate_theta_range`).
- Orchestrator gating: `src/render_orchestrator/orchestrator.rs` (ensure render trigger invoked only when valid — may add a pre-check hook or integrate within panel event logic).
- CSS: extend existing form styles (`style/components/buttons.css` or `activations.css`) with `.field-error`, `.input-invalid` if absent; prefer updating a single existing stylesheet (record choice in outcome).
- Docs: `README.md` panel description; `CHANGELOG.md` entry.

## Style Selectors
Existing reused: `.form-section`, `.field-group`, `.field-label`.
New (if not present): `.field-error` (error text, token color `var(--pfse-text-danger)`), `.input-invalid` (border color `var(--pfse-border-danger)`).

## Detailed Subtasks
1. Implement pure helper `validate_theta_domain(theta_min, theta_max) -> Result<(), ValidationError>`.
2. Add state tracking `is_valid` & `error_message` inside controls component.
3. Gate render trigger: only schedule when transitioning from valid to new valid values.
4. Add styling classes on invalid: `.input-invalid` + inline error `<div class="field-error">`.
5. Update documentation for acceptable ranges (derive from existing spec or set default [-6.283, 6.283] if unspecified; note assumption).
6. Tests: unit for validation; WASM for UI behavior & render trigger gating.

## Acceptance Criteria
- Invalid range shows error and suppresses render trigger.
- Valid changes trigger expected debounced render.
- Styling matches rest of PF Synth Controls.
- Tests PASS; build PASS.

## Tests Plan
Unit:
- `theta_domain_validation_min_ge_max.rs` (error case).
- `theta_domain_validation_valid_range.rs` (ok case).
WASM:
- `theta_domain_invalid_no_render_wasm.rs` – ensure no PNG request.
- `theta_domain_valid_triggers_render_wasm.rs` – ensure request fired.

## Edge Cases
- Equal min/max values.
- Non-numeric input (temporary parse error) – treat as invalid until corrected.
- Rapid edits causing multiple invalid states; ensure no queued stale renders.

## Risks & Mitigations
- Overly strict assumed bounds; document assumptions clearly to revisit.

## Rollback
- Remove validation gating; revert to previous simple triggers.

## Definition of Done
- Outcome file: `task-outcomes/60-domain-and-range-styling-and-validation.md`.
