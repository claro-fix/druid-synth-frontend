# Task 49 — Sidebar restructure: Interactive, Config, Export

Status: Open
Owner: UI/Frontend
Depends on: Task 48 (spacing + card rules)

## Scope
Replace ambiguous Baseline section with three clear panels:
- Interactive Panel: Activations grid (always visible), Label input (undo/commit), Size selector (presets + free numeric), optional Zoom controls (feature `zoom_controls`).
- Config Panel: Render policy mode selector (Auto Debounced / Auto Immediate / Manual Only), filename preview (label + pattern <label>_<width>x<height>.png), placeholder stub for export pattern editing (deferred), any include label toggle only if still needed (else omit).
- Export Panel: Render button (active when Manual or force), Download button, future batch stub (commented/TODO).

## Requirements
- Remove Baseline panel & obsolete header controls migrated here.
- Label undo semantics: store last committed; blur OR Enter commits; provide Undo button.
- Size selector: preset buttons (e.g., 512, 768, 1024, 2048) + free numeric input; clamp >12000 to 12000 with console.log('size capped; open task if larger required').
- Zoom controls: gated behind Cargo feature `zoom_controls`; absent otherwise.
- Filename preview updates live on label or size change.
- Render policy selector updates orchestrator behavior:
  - Auto Debounced: existing debounce path.
  - Auto Immediate: immediate render on change (no debounce) for supported inputs.
  - Manual Only: no auto renders; only Render button triggers.
- Accessibility: buttons/input have aria-labels; undo announces change.
- Styling: use Task 48 tokens; one border per panel card; spacing A4/A5 compliance.

## Non-Goals
- Iconography changes (Task 52).
- Export pattern editing beyond stub.
- Domain mode UI (Task 51).

## Acceptance Criteria
- Sidebar shows three distinct cards with headers: Interactive, Config, Export.
- Baseline panel and overlapping legacy controls removed.
- Label input: typing then blur triggers commit; Undo reverts to last committed; Enter commits.
- Size input clamps >12000; log emitted once per clamp event.
- Policy mode switching reflected in render behavior (Manual suppresses auto renders).
- Filename preview correct format and updates.
- Zoom controls only visible with feature enabled.
- All spacing & borders conform to Task 48.
- Tests: label commit/undo, size clamp, policy mode behavior toggling, zoom feature gating.

## Test Plan (Initial)
- Unit: label state machine (draft, commit, undo).
- WASM: switch policy modes; assert render events count differences.
- WASM: size >12000 input clamps and logs.
- Feature gating: build without `zoom_controls` ensures absence.

## Risks
- Render mode race conditions; mitigate by single orchestrator update channel.
- Size clamp silent confusion; mitigate with visible hint (title attr) + console log.

## Next
- Proceed to Task 50 after layout stable.
- Add Domain mode (Task 51).
