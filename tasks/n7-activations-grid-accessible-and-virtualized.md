# N7 — Activations Grid Accessible & Virtualized

Status: planned
Owner: claro-fix
Branch: n7-activations-grid-accessible-and-virtualized
Related: Tasks 17 (virtualization), 19/21 (a11y), n2 (a11y norm), evol-yarn-quantization-dropdown

## Goal
Finish and integrate an accessible, virtualized Activations Grid component rendering activation values with proper ARIA semantics, keyboard navigation, undo/redo, and virtualization spacers. Mount it deterministically beneath existing PF Synth settings in the Easel left sidebar.

## Why now
The file `activations_grid.rs` contains logic (selection, undo/redo, virtualization math, per-cell histories), but lacks a container render block and UI for mode switching. A11y and virtualization guarantees referenced in the README and norm docs are partially unfulfilled in the actual UI.

## Scope
In-scope:
- Complete `ActivationsGrid` rendering (container + cells + spacers).
- Add Binary/Counts mode toggle control.
- Expose live regions (render + navigation announcements) as visually-hidden polite regions.
- Integrate component beneath PF Synth Parameters panel in Easel layout.
- Add WASM tests for grid a11y + virtualization + keyboard behavior (Esc, Ctrl+A, PageUp/PageDown).
- Update a11y norm docs with grid patterns.
Out-of-scope:
- Deep styling overhaul (keep existing class scheme).
- Advanced filtering UI or new batch operations.
- Persisting activation mode (follow-up optional).

## Deliverables
- Updated `src/components/activations_grid.rs` with final `html! {}` return.
- Integration snippet in `split_layout.rs` (Easel branch, left pane below Settings or Parameters panel).
- Mode toggle UI (e.g., segmented buttons or select) with `role="radiogroup"`.
- WASM test: `tests_wasm/activations_grid_wasm.rs` asserting:
  - Container `role="grid"`, `aria-rowcount` correct.
  - One cell has expected `aria-rowindex/aria-colindex` = 1.
  - Esc clears selection (`aria-selected` false on all).
  - Ctrl+A selects all visible cells.
  - Virtualization spacers appear when mocked visible count > threshold.
- Docs: Add grid section to `docs/a11y/norm.md` + checklist update if needed.

## Acceptance Criteria
- ActivationsGrid renders deterministically with role="grid" and correct per-cell ARIA attributes.
- Virtualization active when visible count > VIRTUALIZE_THRESHOLD with top/bottom spacer divs.
- Mode toggle switches roles & aria-values live (checkbox ↔ spinbutton) without page reload.
- Esc clears selection; Ctrl/Cmd+A selects only rendered subset.
- WASM tests for container + selection + virtualization pass.
- No new clippy warnings; cargo check/test PASS.
- Norm & checklist reflect grid semantics.

## Implementation Strategy
1. Rendering container: build final `html!` at end of component: compute spacers (top_px, bottom_px) from row window.
2. Live regions: mount two `<div class="sr-only" aria-live="polite">` for `render_live` and `zoom_live`.
3. Mode toggle: simple buttons (Binary / Counts) or a small radiogroup; updates `activation_mode`.
4. Integration: add `<ActivationsGrid ... />` below PF Synth Parameters in `split_layout.rs` (Easel path only).
5. WASM tests: seed activations (push values via props or global state), simulate keys, assert DOM attributes.
6. Docs: extend norm with grid container + cell label pattern; checklist mention virtualization & mode toggle.
7. Outcome file documenting changes and tests.

## Data & ARIA Patterns
- Container attributes: `role="grid"` `aria-rowcount`=`total_rows_all` `aria-colcount="6"` `aria-busy` from `grid_busy`.
- Spacers: `<div style="height:{top_px}px"></div>` above, `<div style="height:{bottom_px}px"></div>` below.
- Cell `aria-label`: "Prime {prime} index {idx1} value {val}[, muted][, selected]".
- Mode toggle: `role="radiogroup"` + children `role="radio"` with `aria-checked`.

## Tests & Edge Cases
Tests cover:
- Empty grid (rowcount=0 → no cells; virtualization disabled).
- Virtualization threshold crossing (simulate >800 visible).
- Counts mode numeric aria values; Binary mode uses checked semantics.
- Undo/redo unaffected by container presence.
Edge cases:
- All values identical (min/max logic fallback).
- Large resolution causing virtualization active.
- Focus movement at boundaries (Arrow keys at first/last row).

## Risks & Mitigations
- Performance regression from rendering too many cells: virtualization ensures subset; test large counts.
- A11y chatter: live regions deduped by existing interval logic.
- Toggle semantics mismatch: keep activation_mode state single source-of-truth; rerender cells only.

## Next (initial)
- [ ] Add container return block with spacers & live regions.
- [ ] Implement mode toggle UI.
- [ ] Integrate component in SplitLayout.
- [ ] Add WASM tests.
- [ ] Update norm & checklist.
- [ ] Author outcome file.

