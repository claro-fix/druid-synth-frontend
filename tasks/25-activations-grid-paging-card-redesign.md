# Task 25 – Activations Grid Paging & Card Redesign

Status: OPEN
Owner: claro-fix; agentic-llm
Created: 2025-11-17
Related previous tasks: n7-activations-grid-accessible-and-virtualized, 16-activations-filters-binary-counts-mode, 19-accessibility-and-keyboard-navigation

## Goal
Transform the Activations Grid from a virtualization + interstitial control column layout into a simple, accessible paging model with per‑cell cards. Improve clarity, spacing rhythm, keyboard & a11y semantics, and provide stable test hooks. Preserve existing undo/history semantics.

## Scope
IN: `src/components/activations_grid.rs`, new CSS (`style/activations_grid.css`), a11y docs (`docs/a11y/*.md`), UI layout spec & README adjustments, WASM tests.
OUT: Backend persistence changes, resolution scaling logic, performance benchmarking.

## Motivation / Problems
- Interstitial control stack breaks card scan pattern.
- Virtualization complexity unnecessary in narrow sidebar.
- Mixed hierarchy: filters, paging, mode toggle tangled.
- Dense micro-buttons reduce usability and a11y hit targets.
- Debug/status lines exposed to end-user.
- Lacks `aria-colcount`; paging not announced.

## Design Summary
### IA Blocks (top → bottom)
1. Filters (Value/Prime min/max grid)
2. Mode & Paging (segmented Counts/Binary + Prev / Page X of Y / Next / input)
3. Selection & Batch Actions (Select Visible, Activate, Deactivate, Toggle, Counts→Binary, Undo/Redo)
4. Activation Grid (cards 2 rows × 6 columns per page)
5. Status (visible summary + optional Filtered badge + dev metrics collapsible)
6. Live Regions (render status + paging announcements)

### ActivationCard Structure
Classes: `activation-card`, `activation-card__header`, `__value-row`, `__actions`, `__state-badge`, `__selection-overlay`
States: `--selected`, `--focused`, `--muted`, `--active`, `--inactive`
Test IDs: `activation-card`, `activation-input-<n>`, `activation-inc-<n>`, `activation-dec-<n>`, `activation-mute-<n>`, `activation-clear-<n>`
Value formatting: ≤2 decimals, trim trailing zeros; edit mode input on Enter/click.

### Paging Model
- Fixed rows/page: 2 (12 cells) – initial constant.
- Controls testids: `pager-prev`, `pager-next`, `pager-input`, `pager-label`.
- Live announce on page change: “Page X of Y”.
- Filter badge when subset < total: “Filtered N / T”.

### Accessibility Updates
- Add `aria-colcount="6"`.
- Card wrapper optional `role="group"`; value element retains `role="spinbutton"` or `role="checkbox"`.
- Paging & filter announcements via polite live region.
- Selection count exposed via hidden span referenced by batch action buttons (aria-describedby).
- Edit mode: value element `aria-hidden="true"` while input focused; Escape reverts.

### Keyboard
- Arrow keys: cell navigation within page.
- PageUp/PageDown: previous/next page; focus first cell of page.
- Ctrl+Home / Ctrl+End: jump first/last page.
- Ctrl+A: select page subset only.
- Enter (Counts mode): toggle edit input.
- Escape (during edit): cancel/revert.

### Tokens & Spacing (Style Guide alignment)
- Card padding: 16px (spacing-4)
- Internal gaps: 8px / 12px (spacing-2 / spacing-3)
- Button heights: 32px (control-height-sm)
- Colors: surfaces secondary, border secondary, text muted/high, accent for selection ring.

### Testing Plan (WASM)
1. ARIA baseline: grid has `aria-colcount=6`, `aria-rowcount` correct.
2. Paging navigation: Next → Page label increments; live region text updated.
3. Card edit mode: Enter focuses input; commit on Enter.
4. Mute button toggles state badge and aria-label.
5. Ctrl+A selects only visible page; count matches page size.
6. Filter application updates badge & announces filtered count.
7. Page clamp after filter reducing pages.

### Docs to Update
- `README.md` (already switched to Paging section).
- `docs/UI_LAYOUT_SPEC.md` (replace virtualization references, add new testids).
- `docs/a11y/checklist.md` (remove virtualization spacers requirement; add paging, aria-colcount, edit mode semantics).
- `docs/a11y/inventory.md` & `docs/a11y/norm.md` (paging, live region changes, card editing).

## Patch Plan (Phased)
Phase 1: Structural
- Introduce ActivationCard sub-render
- Toolbar segmentation & classes
- Add `aria-colcount`, filter badge placeholder
- No functional changes beyond markup + classes

Phase 2: Interactivity
- Edit mode logic (toggle input, commit/revert)
- Live region page announcements
- Selection count aria-describedby

Phase 3: Cleanup & Tests
- Remove legacy cell classes
- Add WASM tests
- Update a11y inventory & checklist
- Collapsible dev metrics

## Risks & Mitigation
- State history regression (mitigate: no changes to undo data structure Phase 1/2)
- Larger DOM may affect perf (mitigate: constant page size; measure after Phase 2)
- Test flakiness on live regions (mitigate: deterministic messaging; debounce duplicates)

## Success Criteria
- Build/tests PASS after each phase
- WASM tests cover paging, editing, selection
- No viewport/virtualization references remain
- A11y checklist updated & passing manual review
- Visual scan (cards) aligns with Style Guide (spacing, tokens, focus states)

## Next Steps
- Implement Phase 1 (structural) → run cargo check + existing tests.
- Add style sheet & minimal card CSS.
- Proceed to Phase 2 edits with incremental commits.

## Open Questions
- Adjustable rows per page? (Future feature flag)
- Binary mode dedicated toggle styling (icon vs text)?

---
Notes: This task supersedes `17-grid-virtualization-performance-accessibility` for grid layout concerns; virtualization docs retained historically only.
