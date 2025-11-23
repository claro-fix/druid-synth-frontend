# Outcome: Task 61 – Evol/Yarn Slider Granularity & Manual Override

Date: 2025-11-22
Branch: 61-evolyarn-granularity-and-manual-override
Related Task File: tasks/61-evolyarn-granularity-and-manual-override.md

## Summary
Implemented configurable slider granularity and manual inline numeric override for Evolution & Yarn parameters (Eα, Eβ, Yα, Yβ) within [0,1]. Added presets (2,3,5,6,7,11,15,35,77) plus Custom N with persisted selection, snapping logic on pointerup/blur, and inline override editors with validation & accessibility attributes.

## Changes
- Added `src/granularity.rs` with:
  - `GranularityUnits` enum (Preset/Custom) and `to_value`, `clamp` helpers.
  - `GRANULARITY_PRESETS`, `GRANULARITY_MAX_CUSTOM` constants.
  - `compute_breakpoints(n)` and `snap(value, breakpoints)` (ties round up).
  - Unit tests for breakpoint generation, snapping, clamp.
- Updated `src/lib.rs` to export `granularity` module.
- Added persistence key `GRANULARITY_UNITS` in `persistence::keys` for feature-gated storage.
- Extended `evolyarn_panel.rs`:
  - Granularity dropdown + Custom input reveal logic.
  - Breakpoints memoization and snapping on slider end (pointerup / blur).
  - Manual override inline editors (click value cell to edit; Enter commit, Esc cancel) with numeric parsing and error toasts.
  - Accessibility: `aria-label` on dropdown and `aria-invalid`/`data-invalid` on override inputs when invalid.
- Added formatting usage via existing `format_compact_f32` for consistent value display.
- Added new unit test file `tests/granularity_snap_tests.rs` for edge snapping cases.
- Documented feature in README (new section) and updated CHANGELOG Unreleased with Task 61 entry.

## Validation
- `cargo check` passes (no new errors).
- `cargo test -q` passes; new granularity tests included.
- README and CHANGELOG updated.
- Accessibility attributes verified in code (override inputs reflect validity).

## Determinism & Performance
- Breakpoint vectors precomputed and memoized per granularity selection; linear snap search acceptable for preset sizes. Large custom N capped at 5000 to avoid excessive allocation and search cost.
- No wall-clock based logic introduced; persistence values deterministic.

## Follow-ups / Deferred
- WASM interaction tests for dropdown, custom input, snapping, and override commit (placeholder file added; full tests pending).
- Pair lock toggles scheduled under Task 62.
- Potential optimization: use binary search for snap when N > ~256.
- Tooltip/help text for granularity explaining snap behavior and tie rule.

## Acceptance Checklist Mapping
- Dropdown options implemented and labeled.
- Preset selection updates breakpoints (len N+1) and snaps on end events.
- Custom input reveals; persists valid positive N (clamped).
- Manual override inline editor with Enter/Esc and validation implemented.
- Snap logic ties round up; midpoints behave correctly (tested).
- ARIA attributes added.

## Risks
- Very large custom N still allocates N+1 f32s; clamp mitigates extreme cases.
- User confusion about tie rounding; planned doc/tooltip follow-up.

## Recommendation
Mark Task 61 complete; proceed to Task 62 (Pair Lock Toggles) leveraging granularity infrastructure.

---
Outcome authored by automated agent.
