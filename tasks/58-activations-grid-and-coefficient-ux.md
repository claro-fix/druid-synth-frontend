# Task 58 — Activations Grid & Coefficient UX (Macro Group B)
Status: open
Owner: UI/Frontend
Branch: 58-activations-grid-and-coefficient-ux
Depends on: Task 57 (panel consolidation so layout stable)
Next:
- Text refresh & zero button semantics
- Input affordances & accessibility
- Semantic zero button
- Styling differentiation tests

## Purpose
Refine clarity and editability of activation coefficients: improve labeling semantics, differentiate prime vs index visually, encourage click-to-edit, and replace ambiguous emoji affordances with deterministic numeric controls. Enhances discoverability and reduces cognitive friction in composition.

## Scope
- Renaming label "Intensity C (0–1)" → "Angular Intensity".
- Replace "X" emoji zero action with numeric "0" + caption "zero".
- Styling differentiation between `.cell-index` and `.cell-prime`.
- Editable input affordance (hover/focus styles, pointer cursor).
- Tests for styling presence & semantic changes.

## Invariants
- Coefficient editing logic unchanged (no algorithmic recalculation here).
- Hashing unaffected except naming display; zero action still sets value to 0 deterministically.
- Negative value support remains as previously implemented (if active).

## Contracts
1. Zero Action Button:
   - Input: click `button[data-testid="coeff-zero-{prime}"]`.
   - Output: coefficient value set to 0.0; triggers render per policy.
   - Success: DOM updates input value; history entry recorded.
2. Coefficient Input Affordance:
   - Input: hover/focus `.coeff-input`.
   - Output: visual highlight (border/background) indicating editability.
   - Success: focus ring visible; keyboard edits apply value.
3. Prime vs Index Styling:
   - Input: rendered grid.
   - Output: prime cell styled as primary (accent), index as subdued.
   - Success: CSS classes applied; tests verify token usage.

## Files Expected to Change
- `src/components/activations_grid.rs` (add new classes/test ids for prime vs index; remove any footer text if local).
- `src/components/activation_card.rs` (inject zero button and differentiating wrappers around prime/index display; adjust markup for input affordance).
- `src/components/pf_synth_params_panel.rs` (rename label "Intensity C (0–1)" to "Angular Intensity"; confirm current numeric range logic remains).
- `style/components/activations.css` (add differentiation classes `.cell-prime--primary`, `.cell-index--util`, `.coeff-zero-btn`, `.coeff-input--editable`).
- Update docs: `README.md` (Activations/Parameters panel subsection), `AGENTS.md` (styling differentiation note).

## Style Selectors (Existing / New)
Existing: `.activation-cell`, `.coeff-input`, `.cell-index`, `.cell-prime` (in `activations.css`).
New: `.cell-prime--primary` (accent emphasis), `.cell-index--util` (muted), `.coeff-input--editable` (hover/focus), `.coeff-zero-btn` (replacement for emoji X, accessible label), optional `.coeff-zero-caption` for `<small>` styling.

## Detailed Subtasks
1. Rename Angular Intensity label constant in appropriate params panel component.
2. Add zero button (numeric `0`) + `<small class="coeff-zero-caption">zero</small>` caption; accessible name "Set coefficient to zero"; test id `coeff-zero-{prime}`. (Current grid does not use an emoji match; this is additive replacement for any existing clear action.)
3. Add visual differentiation: index uses smaller font + muted token; prime uses accent token + weight.
4. Enhance `.coeff-input` hover/focus states with border/background tokens; add `cursor:text` internally while container hover shows pointer for action buttons.
5. Add new test ids for zero button: `coeff-zero-{prime}`.
6. Remove obsolete footer/debug text (coordinate with Task 67 but ensure grid local removal).
7. Tests creation (unit + WASM).

## Acceptance Criteria
- Label "Angular Intensity" visible.
- Zero button labeled `0` with caption `zero` (no emoji).
- Prime vs index styling visually distinct; tests confirm class presence.
- Input hover/focus shows affordance; pointer cursor on actionable elements.
- All tests PASS.

## Tests Plan
Unit:
- `zero_button_sets_value.rs` (simulate handler sets coefficient 0.0).
WASM:
- `activations_prime_index_styling_wasm.rs` – verify classes applied.
- `coeff_input_affordance_wasm.rs` – hover/focus style tokens present.
- `zero_button_semantics_wasm.rs` – click zero updates value and triggers render.

## Edge Cases
- Already zero: clicking zero does not duplicate history entry (optional idempotent check).
- Negative coefficient: zero button sets to 0 from negative value and records history.

## Risks & Mitigations
- Over-styling might increase visual noise: keep muted tokens for index.

## Rollback
- Revert class additions and label rename; restore previous button.

## Definition of Done
- Outcome file: `task-outcomes/58-activations-grid-and-coefficient-ux.md`.
