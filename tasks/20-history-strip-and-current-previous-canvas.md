# 20 — History strip & Current/Previous canvas
Status: planned
Milestone: R1 (history & comparison)
Owner: single-agent
Related: PLAN.md → Primary Canvas Row & History strip; settings (history_k, show_recent_in_canvas)
Depends on: SplitLayout (Task 13), orchestrator, snapshot/save pipeline, SettingsProvider (history_k, show_recent_in_canvas)

## Purpose
Implement the right-side experience: side-by-side Current/Previous when enabled, plus a thumbnail strip of recent snapshots with deterministic eviction and windowing.

## Scope
- Primary Canvas Row (SplitLayout right pane):
  - When `show_recent_in_canvas=true`: show Current and Previous side-by-side at equal size.
  - When false: show only Current; History strip shows K thumbnails; when true: show K-1 (PLAN).
- History strip:
  - Window size K from settings; maintain ring buffer with Trim Oldest eviction.
  - Thumbnails clickable: selecting a snapshot previews it; in Easel mode, clicking Previous restores parameters into Easel (non-destructive; new snapshot only on Save).
  - No auto-scroll of strip on restore; keep window anchored to newest after changes.
- Deterministic file naming and in-memory caches; no clock-based names.

## Deliverables
- Components for thumbnail strip and canvas row; props/data shapes defined.
- Wiring to snapshot list and selection.

## Acceptance
- Toggling `show_recent_in_canvas` updates layout immediately.
- Eviction trims oldest; memory usage stable.
- Clicking Previous in Easel restores parameters without side-effects; Save creates new snapshot at head.

## Tasks
- [ ] Implement canvas row component with both variants.
- [ ] Implement history strip with K/K-1 behavior based on setting.
- [ ] Wire restore-on-click for Previous in Easel.
- [ ] Tests: K windowing, eviction, layout variant correctness.

## Tests
- [ ] Unit: ring buffer eviction behavior.
- [ ] Wasm: toggle layout, ensure counts (K vs K-1) reflected.
- [ ] Wasm: restore-on-click applies to Easel without saving.

## Edge Cases
- Deleting the active snapshot; selection clears gracefully.
- Large K values; ensure performance remains acceptable.

## Docs impact
- README: brief section on Current/Previous and thumbnails.
- CHANGELOG: Unreleased.

## Quality gates
- Build/tests PASS.
