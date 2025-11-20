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

### Implementation checklist (for execution agent)
Frontend modules to touch (no implementation here—scoped guidance only):
- Panels composition: `src/components/split_layout.rs` (replace Baseline panel usage with new panel mounts).
- New curated component: `src/components/label_editor.rs` (draft/committed/undo state machine; docblock; exported via `components/mod.rs`).
- Size selector logic: `src/components/render_controls.rs` or new `size_selector.rs` (preset buttons + free input; clamp helper).
- Policy selector: `src/components/render_policy_control.rs` (extend to support Auto Immediate, flush queued debounced renders on mode change).
- Export panel actions: may reuse existing render/download wiring (`EaselRuntimeHeader`, `render_controls.rs`), migrated into dedicated Export panel component.
- Utility classes added in Task 48 used for layout: `.stack-12`, `.row-1fr-auto`, `.nowrap`, `.truncate`, `.btn-critical`.

Helper abstractions to add:
- `LabelState { draft: String, committed: String }` with methods: `set_draft`, `commit`, `undo`, `is_dirty`.
- `fn normalize_size(input: &str) -> Result<(u32, bool /*clamped*/), SizeErr>` returning sanitized size (log once per clamp event; prefix `pfse:`).
- `RenderPolicy` enum update: remove Hybrid variant; new variant `AutoImmediate`; orchestrator adapter `set_policy()` flushes queue.

Test hook IDs (add to elements):
- Panels: `panel-interactive`, `panel-config`, `panel-export`.
- Label editor: `label-editor`, undo button: `label-undo-btn`, input: `label-input`.
- Size selector: buttons `size-btn-512` etc., free input `size-input`.
- Policy mode selector: root `policy-mode-select`, options `policy-auto-debounced`, `policy-auto-immediate`, `policy-manual-only`.
- Filename preview: `filename-preview`.
- Zoom controls (feature gated): `zoom-in`, `zoom-out`, `zoom-reset`, `zoom-fit-toggle`.

Console logging rules:
- Prefix all size clamp messages with `pfse:size:` and render policy changes with `pfse:policy:`.
- Single log per offending size value until input changes.

Domain tagging: explicitly deferred (no changes to filename preview). Insert TODO comment near filename preview logic referencing Task 51.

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
 - Test hooks present and stable (IDs listed in Implementation checklist).
 - Render policy transition flushes any queued debounced render (verified by snapshot of orchestrator pending count = 0 after switch).

## Test Plan (Initial)
- Unit: label state machine (draft, commit, undo).
- WASM: switch policy modes; assert render events count differences.
- WASM: size >12000 input clamps and logs.
- Feature gating: build without `zoom_controls` ensures absence.
 - WASM: after switching from Auto Debounced to Manual Only, pending debounced render does not execute (render count unchanged).
 - WASM: filename preview updates live on label commit and size change.

### Expanded test plan (added)
Unit:
- `normalize_size` parsing: valid numeric, leading/trailing spaces, non-numeric (Err), >12000 (clamped flag true), large near u32::MAX (error or reject gracefully).
- RenderPolicy transition: flush pending debounce queue (simulate queued trigger; after set_policy Manual → pending count 0).
- LabelState edge: undo when clean (no change), commit empty string, commit same value (no spurious dirty flag).

WASM:
- Policy mode rapid toggling Auto Immediate ↔ Auto Debounced during activation edits: render counts differ (immediate increments per change; debounced coalesces).
- Size clamp dedup logging: enter 13000 twice without changing value → only one `pfse:size:` log.
- Zoom controls gating: ensure absence of test hooks when feature off; presence and functioning (click triggers zoom state change) when feature on (future gating test).
- Filename preview unaffected by draft label until commit; after Enter/blur commit updates preview.
- Manual Only mode: make multiple edits → zero auto renders; click Render button triggers exactly one render.
- Accessible name retention: truncated long label still announces full name via `aria-label`.

Edge cases:
- Size input cleared then blurred (empty) → decide behavior (reject or default). Test chosen behavior (document in code). 
- Undo after size change (size has no undo) ensures no misleading UI state.

Accessibility:
- Aria-live announcement for undo action (toast or polite region) exists once; no duplicates.
- Focus retention after policy switch (focus remains on selector or returns deterministically).

Regression guard:
- Ensure removal of Baseline panel artifacts (query by old test id if existed → none).

## Risks
- Render mode race conditions; mitigate by single orchestrator update channel.
- Size clamp silent confusion; mitigate with visible hint (title attr) + console log.

## Next
- Proceed to Task 50 after layout stable.
- Add Domain mode (Task 51).
