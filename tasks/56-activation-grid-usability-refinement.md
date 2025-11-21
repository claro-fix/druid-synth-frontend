# Task 56 – Activation Grid Usability Refinement

## Goal
Transform the Activation Grid into a compact, scannable, accessible control surface that supports rapid per-cell editing and clear state differentiation. Implement a 3 rows × 2 columns paged layout (6 cells/page) with cohesive card styling, proper hierarchy, and feedback mechanisms (clamp, destructive actions), without introducing new functional complexity.

## Background / Problems
Current grid renders a long horizontal strip and lacks pagination feel, visual state distinction, consistent card styling, and accessible structure. Users struggle to scan values, identify muted/positive/negative states, and trust pagination/navigation. Buttons are inconsistent with the design system; destructive conversions lack warning context; clamping is silent.

## Design Objectives
1. Spatial Efficiency: Replace horizontal sprawl with vertical, matrix layout (3×2) anchored by clear page boundaries.
2. Cognitive Clarity: Visual hierarchy for headers, modes (Counts/Binary), and per-cell actions with reduced micro-control noise.
3. State Legibility: Positive / Negative / Muted cells visually distinct using tokenized border/background treatments.
4. Interaction Feedback: Surface clamp events and destructive actions via toast + accessible announcement.
5. Accessibility: Proper grid semantics (`role="grid"`) and distinct roles for cells (`gridcell`) and interactive controls (inputs, buttons) with reachable focus order.
6. Consistency: Adopt style guide tokens (spacing rhythm, card radii, control heights, color roles). Use standardized `.btn` variants and data-testid hooks.

## In-Scope Changes
1. Layout & Pagination
   - Enforce exactly 3 rows × 2 columns per page (6 cells). Use a grid container: `div.activation-grid.grid.grid-cols-2` with vertical flow.
   - Page change updates live region (e.g., `aria-live="polite"`) announcing "Page X of Y".
   - Focus management: first cell on page gains focus when page changes; optional preserved focus when cell index remains in new subset.

2. Card Component Redesign
   - Introduce `.activation-card` class applying surface-secondary background, border-primary, radius-md, padding (spacing-2 vertical/horizontal), vertical stack layout.
   - Header row: `#index` + `Prime N` styled with muted text and spaced using token gaps (spacing-1 or -2). Replace `prime=1` with "Prime 1".
   - Reduce decimals to at most 2 (format `{: .2}`) unless internal editing active (three decimals MAY appear during edit; display collapses to two on blur).
   - Cell value hierarchy: the editable weight (activation coefficient) is the primary datum and MUST be visually dominant (larger font size, full width input). Index (i) and prime (p) are secondary metadata and SHOULD appear side-by-side in a compact line above or beside the value (muted text, smaller size). They MAY swap order (Index | Prime or Prime | Index) as long as both remain 1-based and clearly labeled. Do not reduce weight prominence when muted—use opacity/border change only.

3. State Styling
   - Define classes:
     - `.cell--pos`: subtle accent border (`accent-primary`) + faint accent background overlay (e.g., alpha 0.05).
     - `.cell--neg`: danger border + faint danger background overlay.
     - `.cell--muted`: border-secondary; 55% opacity for internal content; disable inc/dec buttons visually (ghost variant) without removing focusability.
   - Provide contrast checks: ensure text remains ≥4.5:1.

4. Action Controls Consolidation
   - Per-card actions: collapse inc/dec into a single compact vertical button stack using `.btn-sm` tokens (new variant) or reuse `.btn` with size compression.
   - Mute toggle as a single stateful button (switch label between Mute/Unmute) with pressed state styling (`aria-pressed`).
   - Clear action retains label but uses ghost style.
   - Consider grouping actions into a footer row if vertical space improves scan (optional; acceptance requires evaluation of final spacing).

5. Global Actions & Mode Switch
   - Split global activation actions into two groups:
     - Mode toggle group: Counts | Binary (distinct toggle buttons with selected state styling).
     - Batch/scope actions: Activate / Deactivate / Toggle / Counts→Binary / Undo / Redo.
   - Counts→Binary: apply warning styling (e.g., `btn-warning`), trigger toast "Converted counts to binary (original counts lost)" with Undo.
   - Add clamp toast: On any per-cell or batch set outside [-12,12], clamp value and emit toast "Value clamped to ±12" (aggregate multiple clamps into one toast per operation).

6. Accessibility Enhancements
   - Container: `role="grid"`, `aria-rowcount`, `aria-colcount`.
   - Each card: `role="gridcell"`; internal input retains `role="spinbutton"` in Counts mode.
   - Live regions: page announcements + clamp/destructive toasts (`aria-live="assertive"` for destructive, `polite` for clamps).
   - Ensure sequential tab order: pager → mode toggles → first cell → remainder in reading order.

7. Styling Tokens & Variants
   - Introduce `.btn-sm` (height: control-height-sm; padding spacing-1 horizontal, font-size body minus 1px if necessary) per style guide extension.
   - Add `.activation-grid` spacing tokens: gap spacing-2.
   - Provide CSS for new state classes; no magic hex values—use existing token colors with alpha overlays.

8. Decimal & Value Presentation
   - Display values with 2 decimals when not focused; on focus editing may show 3 for precision, revert on blur.
   - Muted cells show value but dimmed; clarify with `aria-description="Muted"` if needed.

9. Test Hooks & Determinism
   - Add `data-testid` attributes: `activation-card-{prime}`, `inc-{prime}`, `dec-{prime}`, `mute-{prime}`, `clear-{prime}`, `input-{prime}`; pager: `pager-prev`, `pager-next`, `pager-label`.
   - Add unit tests for: subset length enforcement (<=6), state class assignment (pos/neg/muted), clamp toast invocation, mode toggle state persistence.

10. Non-Functional Requirements
    - Performance: No additional allocations beyond replacing layout container and state class derivation.
    - Determinism: Value formatting consistent; clamp toasts grouped by operation with stable message.
    - No introduction of new global state beyond existing hooks.

## Out-of-Scope
- Multi-select batch editing reinstatement.
- Prime filtering or search.
- Responsive/mobile layout.
- Advanced visualization (sparkline/histograms).

## Acceptance Criteria
- Layout displays exactly 6 cells per page (3 rows × 2 columns) with stable pagination.
- State classes `.cell--pos`, `.cell--neg`, `.cell--muted` visually distinct and token-compliant.
- Clamp and counts→binary actions produce appropriate toasts and ARIA announcements.
- Values show max 2 decimals when blurred; editing supports up to 3.
- Card styling matches design tokens (surface-secondary background, border-primary, radius-md, spacing rhythm 8px).
- Weight input visually larger and higher emphasis than index/prime metadata; index and prime presented together in a compact line (muted, smaller type). Three-value hierarchy (weight > index ≈ prime) honored.
- All per-cell controls adopt `.btn` or `.btn-sm` styling with visible focus rings.
- Accessibility checks: logical tab order, roles (`grid`, `gridcell`, `spinbutton`), live announcements on page change.
- Undo/Redo buttons visually grouped; destructive Counts→Binary styled as warning.
- Tests added and passing for layout slice size, state class assignment, clamp detection, mode toggle.
- No lingering 6-column assumptions or unused selection logic.

## Risks & Mitigations
- Accessibility regression: mitigate via role audit and keyboard test plan.
- Visual noise increase with new backgrounds: keep overlays subtle (≤5% accent/danger tint).
- Toast spam: aggregate clamps per operation.

## Implementation Phases
1. Layout & pagination realignment (columns=2, rows_per_page=3, container grid semantics).
2. Card styling & state classes introduction.
3. Action controls consolidation & `.btn-sm` variant creation.
4. Feedback layer (clamp + destructive toasts + ARIA live regions).
5. Accessibility pass (roles, tab order, focus management).
6. Decimal formatting & muted semantics.
7. Test hooks + unit tests.
8. Documentation updates (README / Style Guide note) and outcome summary.

## Test Plan (High-Level)
- Unit: `page_subset_size()`, `state_class_assignment()`, `clamp_triggers_toast()`, `decimal_formatting_blur()`, `mode_toggle_persistence()`.
- Integration (wasm): pagination navigation focus, toast emission on clamp, visual class presence, Undo after counts→binary.
- Accessibility audit: keyboard traversal script verifying order and focus ring presence.

## Next Checklist
- [ ] Confirm orientation (3 rows × 2 cols) solidified.
- [ ] Add grid container & enforce subset slicing.
- [ ] Create card CSS + state classes.
- [ ] Consolidate controls, add `.btn-sm`.
- [ ] Implement clamp & conversion toasts.
- [ ] Add ARIA roles & live regions.
- [ ] Decimal formatting logic.
- [ ] Add test hooks + tests.
- [ ] Update docs & outcome file.
