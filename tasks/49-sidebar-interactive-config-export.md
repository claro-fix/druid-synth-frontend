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

## Test Plan 
- Unit: label state machine (draft, commit, undo).
- WASM: switch policy modes; assert render events count differences.
- WASM: size >12000 input clamps and logs.
- Feature gating: build without `zoom_controls` ensures absence.
 - WASM: after switching from Auto Debounced to Manual Only, pending debounced render does not execute (render count unchanged).
 - WASM: filename preview updates live on label commit and size change.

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

## Implementation Strategy (Concrete Plan)

File / enum / component changes mapped to requirements for deterministic execution:

1. Remove legacy Baseline panel
  - Edit `src/components/split_layout.rs`:
    - Locate Easel left_content match arm: remove the `<div class="panel" aria-label="Settings">` that currently mounts `SettingsPanel` twice (keep only Config panel placement later).
    - Replace existing three panels under Easel with new ordering: Interactive, Config, Export.
    - Insert new wrapper divs with test IDs: `data-testid="panel-interactive"`, `data-testid="panel-config"`, `data-testid="panel-export"`.
    - Migrate render button & download logic out of `RenderControls` if tightly coupled; otherwise wrap existing `RenderControls` inside Export panel and move Demo button below (flagged TODO to reconsider placement).

2. Introduce `LabelState` + editor component
  - Add file: `src/components/label_editor.rs` exporting `#[function_component(LabelEditor)]`.
  - Internal struct `LabelState` (pub) in `src/components/label_editor.rs` with methods: `new(committed: String)`, `set_draft(&mut self, s: String)`, `commit(&mut self)`, `undo(&mut self)`, `is_dirty(&self)`.
  - Provide props: `label: UseStateHandle<Option<String>>`, `on_commit: Callback<String>`, test IDs: root `label-editor`, input `label-input`, undo button `label-undo-btn`.
  - Behavior: draft updates on input; Enter or blur commits; Undo resets draft to committed if dirty; ARIA: `aria-label="Preset label editor"`; Undo button `aria-label="Undo label change"`.

3. Size selector component
  - Add file: `src/components/size_selector.rs` with `#[function_component(SizeSelector)]`.
  - Props: `scale_px_state: UseStateHandle<u32>`, `on_change: Callback<u32>`.
  - Preset buttons (IDs): 512, 700, 1400, 2100, 2800, 5600 (IDs `size-btn-512` etc.). Free input `size-input` numeric.
  - Helper fn inside file: `fn normalize_size(raw: &str) -> Result<(u32, bool), SizeErr>` (define `enum SizeErr { Empty, NonNumeric, TooLarge }`). Clamp > 12000 to 12000 returning flag true; log once per offending value via `web_sys::console::log_1(&"pfse:size:clamped".into())` (extend to include numeric value: `pfse:size:clamped <value>`).
  - Title attribute on input when clamped: `title="Value capped at 12000"`.

4. Render policy expansion & Hybrid removal
  - Edit `src/persistence.rs`: update `RenderTriggerPolicy` enum: remove `Hybrid`; add `AutoImmediate` variant; serialization mapping: value string `"auto_immediate"`.
  - Edit `src/render_orchestrator/core.rs`: adapt match arms; `AutoImmediate` triggers render on `SettingsChanged` and `ViewChanged` without debounce; ensure queue flush logic executed on policy switch (expose `flush_pending()` or similar accessor on orchestrator service if not present; else implement simple clear + cancel timers).
  - Update `src/components/render_policy_control.rs` and `src/components/settings/render_policy_section.rs` option lists, replacing Hybrid with Auto Immediate (value attribute `auto_immediate`, test ID `policy-auto-immediate`).
  - Update `tests/policy.rs` to remove Hybrid references; add AutoImmediate tests (immediate triggers on both settings and view changes).

5. Filename preview logic
  - Add small pure function to new file `src/components/filename_preview.rs` or embed inside Config panel component: `fn compose_filename(label: Option<&str>, size: u32) -> String` using pattern `"{label?}_{size}x{size}.png"` (if label present; else `"untitled_{size}x{size}.png"`). Insert TODO referencing Task 51 for domain tags. Test ID `filename-preview` on element.

6. Config panel assembly
  - New file `src/components/config_panel.rs`: mounts Policy selector (existing control component), filename preview, Include Label toggle (only if persistence key still in use; else omit), placeholder comment for export pattern editing (`// TODO Task 52: pattern editing UI`). Test ID `panel-config` handled at panel wrapper in `split_layout.rs` (no need inside component).

7. Export panel assembly
  - New file `src/components/export_panel.rs`: render trigger button (existing orchestrator callback), download button (calls existing on_download), maintain args log snippet if needed. Consider moving Demo button here gated behind feature flag `demo_windows` (optional). Test ID provided at wrapper.

8. Interactive panel assembly
  - New file `src/components/interactive_panel.rs`: mounts `PfSynthParamsPanel`, `ActivationsGrid`, `LabelEditor`, `SizeSelector`, optionally zoom controls if Cargo feature `zoom_controls` active (use `cfg!(feature = "zoom_controls")` at runtime or `#[cfg(feature = "zoom_controls")]` compile gating). Provide guidance note in code comment about gating strategy.

9. Feature gating zoom controls
  - Wrap zoom buttons currently in `EaselRuntimeHeader` or relocate simplified zoom controls into `InteractivePanel` under compile flag. New test IDs: `zoom-in`, `zoom-out`, `zoom-reset`, `zoom-fit-toggle` only compiled when feature is set.

10. Remove legacy `.panel` duplication
  - Delete old `.panel` rule from `style.css` (retain canonical version in `style/components.css`). Add comment near deletion referencing Task 48 DRY consolidation. Confirm no regress by visually ensuring `.panel` style still applied (import order maintained in HTML `<link>` or bundler).

11. Testing additions
  - New unit test file: `tests/label_state.rs` for LabelState transitions.
  - Extend `tests/policy.rs` replacing Hybrid tests with AutoImmediate behavior assertions.
  - New unit test: `tests/normalize_size.rs` (covers parsing & clamp cases).
  - New WASM test: `tests_wasm/panels_interactive_config_export.rs` verifying presence/absence of panel test IDs; policy mode triggers; size clamp logging dedup.
  - New WASM test: `tests_wasm/zoom_gating.rs` (compile twice? For simplicity, feature gating test deferred if multi-profile builds not set—insert TODO and minimal negative assertion when feature disabled).

12. Orchestrator API adjustments
  - If pending debounce queue not externally flushable, add method in `render_orchestrator` module: `pub fn flush_pending(&self)` clearing internal timer / queue; call on policy change to Manual or AutoImmediate.
  - Add console log prefix `pfse:policy:` when switching modes.

13. Accessibility enhancements
  - Add `aria-live="polite"` span inside LabelEditor for undo announcements (emit via setting innerText on commit/undo events).
  - Add `role="status"` on filename preview element.

14. Edge behavior decisions (document in code comments)
  - Empty label commit → treat as `None` (preview uses `untitled`).
  - Size input empty or invalid on blur → revert to last valid size (no change), show ephemeral console log `pfse:size:invalid`.

15. Documentation
  - Append summary of new components and behaviors to `CHANGELOG.md` and `README.md` brief UI section (Deferred if out-of-scope—list as follow-up TODO comment in Task 49 outcome file).

Execution order suggestion:
  a. Enum + orchestrator changes (policy) → update tests/policy.rs (keep build passing early).
  b. New helper components (LabelEditor, SizeSelector) with unit tests.
  c. Panel components assembly (Interactive, Config, Export) + integrate into `split_layout.rs`.
  d. Remove legacy `.panel` duplication.
  e. WASM tests for panel presence & interactions.
  f. Final polish (accessibility, logging prefixes).

Quality Gates Pre-check: After each major step run `cargo check` (quick task) then targeted tests (policy, label_state, normalize_size). Conclude with full suite.

Assumptions (explicit):
 - Orchestrator pending debounce queue is managed by a timer handle accessible for flush; if not, will extend service.
 - Existing `RenderControls` component can be nested without side-effects; if side-effects found (e.g., global listener duplication) then refactor for idempotent embedding.
 - Panel CSS imports unaffected by removing legacy `.panel` rule (single source of truth already added in Task 48).

Deferred (recorded for clarity):
 - Domain tags in filename (Task 51).
 - Pattern editing UI (Task 52).
 - Multi-profile build to test zoom feature gating both states automatically.

