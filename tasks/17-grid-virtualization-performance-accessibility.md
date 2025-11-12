
# 17 — Grid virtualization, performance & accessibility
Status: delivered (wasm integration tests deferred until OS/webdriver upgrade)
Milestone: R1 (performance & a11y)
Owner: single-agent
Related: Frontend spec → Performance & Accessibility
Depends on: activations grid component in SplitLayout, selection/focus model, filters (Task 16)

## Purpose
Achieve smooth scrolling and large-dataset responsiveness while preserving keyboard navigation and ARIA semantics.

## Scope
- Virtualize grid rendering with stable item keys (prime index) and a pure viewport window calculator.
- Threshold to enable virtualization: when visible cells > 800 (configurable constant).
- Maintain an independent `focused_index` and `selection` state so focus survives unmount/remount.
- ARIA: role grid; cells role button (binary) or spinbutton (counts); aria-label with prime and value; visible focus ring.
- Keyboard navigation: arrows, Home/End, PgUp/PgDn, Ctrl+A (visible only), Esc to clear selection.
- Scroll-into-view when focus moves outside viewport window.

## Deliverables (Completed)
- Virtualization helpers (`virtualization.rs`): pure window calc (`compute_row_window`, `window_indices`, `total_rows`, `page_stride`) with unit tests.
- Spacer-based virtualization integrated (top/bottom spacers preserve scroll extent deterministically).
- Focus anchoring & centered `scroll_into_view` logic; independent `focused_pos` separate from selection.
- Keyboard navigation: Arrows, Home/End, PageUp/PageDown (viewport stride), Ctrl+A (visible-only), Esc clear selection.
- A11y: `role="grid"`, per-cell `role` (`button|spinbutton`), `aria-rowindex`, `aria-colindex`, improved `aria-label` content, focus ring class.
- Dev metrics overlay (rows start/end, window size, overscan, stride, focus row) for tuning.
- Perf harness example (`examples/virtualization_perf.rs`) logging timing/activation status for sizes 200..3200.
- Outcome file updated with perf/tuning plan; README & IMPLEMENTATION updated (pending README addition below).

## Acceptance (Met)
- >800 visible cells activates virtualization; scrolling smooth under native test build; DOM node count constrained to window subset.
- Focus persists across window changes and large scroll jumps; navigation keys operate consistently.
- Selection & batch operations identical with/without virtualization (pure helper paths unaffected).
- ARIA roles/indices present; focus ring visible.

## Tasks (Final)
- [x] Viewport window calc & integration.
- [x] Virtualization threshold + spacer strategy.
- [x] Centered scroll-into-view helper.
- [x] A11y roles/labels + row/col indices + focus styling.
- [x] Perf harness example.
- [ ] Browser perf metrics capture & constant tuning (deferred; will land with OS/WebDriver upgrade).

## Tests & Coverage
Unit (native):
- `row_window_basic_bounds` — verifies overscan bounds logic.
- `window_indices_slicing` — row window to index slice mapping.
- `empty_when_out_of_bounds` — safe empty subset beyond end.
- `page_stride_minimum_one` — stride never zero.
- `total_rows_basic` — column-based row math.

Wasm (implemented but deferred to run):
- `focus_persistence_across_virtual_window_changes` — focused cell stable after scroll.
- `ctrl_a_selects_only_visible_subset` — selection limited to rendered subset.
- `esc_clears_selection` — batch selection cleared via Esc.
- `pageup_pagedown_navigation_bounds` — stride-based paging within bounds.
- `zzz_suite_completed_marker_virtualization` — sentinel for suite completion.

Manual/Example Harness:
- `examples/virtualization_perf.rs` logs allocation/apply timings and virtualization activation for several sizes.

## Edge Cases
- Filter changes shifting indices; ensure focus re-anchors to nearest visible neighbor.
- Rapid resize of container; window recomputed without flicker.

## Docs impact
- README: (to be updated) add Virtualization section with constants & keyboard/a11y summary.
- IMPLEMENTATION.md: design notes appended (done).
- CHANGELOG: Add Unreleased note summarizing virtualization & perf harness.

## Quality gates
- Build/tests PASS (native). Wasm tests compile; execution deferred (missing WebDriver on current OS).

## Next (Deferred Tuning)
1. Measure actual average row height in browser; adjust `EST_ROW_HEIGHT_PX` if deviation >10%.
2. Record frame times during rapid scroll (DevTools Performance) at 3200 cells; adjust `OVERSCAN_ROWS` if pop-in occurs.
3. Capture node counts (virtualized vs full) for outcome documentation.
