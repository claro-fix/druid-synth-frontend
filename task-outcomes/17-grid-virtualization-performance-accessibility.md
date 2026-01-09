# 17 — Grid virtualization, performance & accessibility (Outcome – Delivered)

Status: delivered (tuning & wasm execution deferred until WebDriver/OS upgrade)
Owner: single-agent
Branch: `17-grid-virtualization`

## Delivered
- Virtualization helpers (`virtualization.rs`): `compute_row_window`, `window_indices`, `total_rows`, `page_stride` + unit tests.
- Spacer-based virtualization (top + bottom spacers) in `activations_grid.rs` preserving scroll range deterministically.
- Independent focus model (`focused_pos`) with Arrow, Home/End, PageUp/PageDown (viewport stride), Ctrl+A (visible-only), Esc (clear selection).
- Centered `scroll_into_view` logic when focused cell leaves current window subset (clamped to bounds).
- ARIA: container `role="grid"`, cells `role="button"|"spinbutton"`, `aria-rowindex`/`aria-colindex`, enhanced `aria-label` text.
- Focus ring styling (`.cell--focused`) and selection styling maintained.
- Dev metrics overlay (start/end rows, window size, overscan, stride, focus row index).
- README & IMPLEMENTATION.md updated with design rationale, tuning levers, and performance notes.
- WASM integration tests (`virtualization_wasm.rs`): focus persistence across window changes, Ctrl+A visible subset, Esc clears selection, PageUp/PageDown bounds + completion marker.
- Perf harness example (`examples/virtualization_perf.rs`) logs allocation/apply timings for sizes 200, 800, 1600, 3200 and flags virtualization activation.

## Deferred Follow-ups
- Constant tuning: verify `EST_ROW_HEIGHT_PX=150.0` vs actual row height; adjust overscan if pop-in observed.
- Browser perf measurement (DevTools): scroll frame pacing at 3200 cells (target <16ms steady frames).
- DOM node count vs full render baseline + memory snapshot (confirm spacer efficacy).
- Add rationale & final constants after measurement; consider internal config struct for dynamic tuning.
- Potential O(1) membership (HashSet) for focus visibility if profiling shows `contains` overhead.

## Risks / Notes
- Row height heuristic drift: large CSS changes could invalidate estimate; dynamic measurement enhancement deferred.
- Overscan trade-off: increasing >2 smooths scroll at cost of more nodes; must balance memory and paint time.
- Visible-only Ctrl+A semantics may surprise users expecting global select; document clearly in README.
- Focus persistence assumes stable ordering; future sorting/filtering reorders need mapping update.

## Initial Perf Observations (native alloc timing)
- Allocation + state apply for 3200 cells completes in single-digit ms (excluding browser layout/paint).
- Virtualization engages >800 cells; rendered subset limited to (viewport rows + overscan) * columns rather than full length.

## Planned Browser Measurements
- For each size (200, 800, 1600, 3200): mount time (Performance.now diff), rendered `.cell` count, scroll jank (long frames), memory snapshot.
- Goal: keep steady-scroll main-thread slices under 16ms and avoid layout thrash.

## Coverage Summary
Unit Tests:
- `row_window_basic_bounds`, `window_indices_slicing`, `empty_when_out_of_bounds`, `page_stride_minimum_one`, `total_rows_basic` (virtualization math).

Wasm Tests (implemented; execution deferred):
- `focus_persistence_across_virtual_window_changes`
- `ctrl_a_selects_only_visible_subset`
- `esc_clears_selection`
- `pageup_pagedown_navigation_bounds`
- `zzz_suite_completed_marker_virtualization`

Example Harness:
- `examples/virtualization_perf.rs` logs timing and virtualization activation for multiple sizes.

## Completion Criteria (Met except deferred metrics)
- Virtualization behavior implemented & documented.
- Unit tests green; wasm suite compiles.
- README & IMPLEMENTATION updated.
- Deferred: perf measurements & constant tuning.
