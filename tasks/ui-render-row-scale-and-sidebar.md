# UI — Render row, scale control, slider drag, and sidebar scrolling

Owner: claro-fix
Implementation: agentic-llm
Model: auto-detect
Status: Proposed (awaiting approval)

Purpose
- Resolve four UX issues in the Easel left sidebar: (1) slider interaction “hang” and focus loss, (2) Render button appearing on its own line, (3) confusing custom size input, and (4) sidebar content not scrolling independently.
- Keep behavior deterministic, improve perceived smoothness, and preserve accessibility semantics.

Scope (files/components to change)
- `src/components/evolyarn_panel.rs`
  - Component: `EvolYarnPanel`.
  - Handlers: `on_ea_input/on_ea_end/on_ea_blur`, `on_eb_input/on_eb_end/on_eb_blur`, `on_ya_input`, `on_yb_input`.
  - Issue: Y sliders (`#slider-y-a`, `#slider-y-b`) lack `onpointerup`/`onblur` render scheduling parity with E sliders.
- `src/components/pf_synth_params_panel.rs`
  - Component: `PfSynthParamsPanel`.
  - Top row container currently: `<div class="row gap-8 items-center" ...>` holding the Render button and `RenderScaleSection`.
  - Issue: Row can wrap causing the Render button to appear vertically separated.
- `src/components/render_scale_section.rs`
  - Component: `RenderScaleSection`.
  - Currently shows both a numeric input (`#scale-input`) and a preset `<select>` with help text span.
  - Issue: Always-visible number input creates ambiguity; long help text contributes to wrapping.
- CSS: `style/components.css` (new class for no-wrap render row), `style/splitlayout.css` (left scroll container sizing/sticky header).
  - Issue: `.splitlayout-left-scroll` doesn’t explicitly claim remaining height or guard `min-height:0`, risking scroll failure; header could be sticky.

Out of scope
- Deep redesign of panels, orchestrator logic, or history strip.
- Changing render hashing, persistence schema, or export file patterns.

Acceptance criteria
1) Slider drag suppression and focus retention
- During continuous drag on any Evol/Yarn slider, no renders are triggered; exactly one render occurs within the configured debounce window after the final edit interaction ends (pointerup or blur), and only if the value change affects the structural hash (if final edit restores baseline state, do not render).
- Debounce window is the user setting at `pfse:render_debounce_ms` (key `persistence::keys::RENDER_DEBOUNCE_MS`), default 300 ms (clamped [30, 2000]) as surfaced in the Settings panel and applied to the orchestrator.
- Keyboard arrow increments behave as discrete edits (debounced renders as per current policy).
- Touch/pointer parity: pointercancel or lost capture commits once (like pointerup).
- E and Y sliders have identical end-of-interaction behavior.

2) Render row stays inline (nowrap) with responsive fallback
- At left pane width ≥ 360 px, the Render button and Scale select render on one line, vertically centered, without wrapping.
- At narrower widths, they stack into two rows with consistent spacing (no mid-row wrap).
- Tab order remains left-to-right, top-to-bottom.

3) Scale control simplification
- The numeric “custom px” input is removed (or gated behind an explicit “Custom” option—if implemented, the default for this task is removal to reduce confusion).
- Only the preset select is visible and authoritative; selecting a preset updates `scale_px` state and triggers a policy-respecting render.
- No legacy or out-of-range persisted value exists and handling is not required.

4) Sidebar independent scrolling
- Left pane content scrolls independently of the right workspace when content exceeds viewport height.
- `.splitlayout-left-scroll` fills remaining height (flex:1) and sets `min-height:0` to avoid overflow traps; the header can be made sticky (optional) without overlapping content.
- Keyboard and screen reader navigation remains intact; no nested scroll trap appears.

Implementation plan (no code here — pointers only)
- `src/components/evolyarn_panel.rs`
  - Add `onpointerup` and `onblur` handlers for `#slider-y-a` and `#slider-y-b` mirroring E sliders. Ensure a single shared trailing debounce uses the configured value (see `RENDER_DEBOUNCE_MS`) OR, preferably, emit `SettingsChanged` immediately on release and rely solely on the orchestrator’s configured debounce to coalesce.
  - Keep `oninput` updating local/preset state; do not emit render mid-drag.
  - Guard against out-of-range edits via existing rejection + toast; unchanged.
- `src/components/pf_synth_params_panel.rs`
  - Replace the top row class with a dedicated utility (e.g., `.render-top-row`) or augment the existing row with `flex-wrap:nowrap`.
  - Move long help text out of the inline row (belongs under scale controls) to reduce wrap pressure.
- `src/components/render_scale_section.rs`
  - Remove the numeric input and help span (or hide behind a “Custom” option if we later choose Option A). Keep only the preset `<select>`.
  - On change, set `scale_px` and schedule a settings-changed render (existing code path suffices).
- `style/components.css`
  - Add `.render-top-row { display:flex; flex-direction:row; align-items:center; gap:8px; flex-wrap:nowrap; }`.
  - Ensure `.toolbar` doesn’t force wrapping inside this row.
- `style/splitlayout.css`
  - Update `.splitlayout-left-scroll` to `flex:1 1 auto; min-height:0; overflow-y:auto;` (retain padding/box-sizing).
  - Optional: make `.splitlayout-left-header { position:sticky; top:0; z-index:...; background:var(--pfse-surface-secondary); }`.

Settings alignment (cross-cutting)
- Debounce: Settings panel already persists `RENDER_DEBOUNCE_MS` and calls `render_orchestrator::set_global_debounce_ms(v)` on blur; panels should not hardcode 120/250 ms—delegate entirely to the orchestrator.
- History window: `history_k` and `max_history` are provided by `AppSettings` (persisted under `HISTORY_K`/`MAX_HISTORY` and clamped in `settings.rs`). Consider syncing the global history ring capacity with `history_k` via `history_ring::set_global_capacity(history_k)` on settings change for consistency between storage and in-memory ring (optional but recommended).

Files likely touched
- `src/components/evolyarn_panel.rs`
- `src/components/pf_synth_params_panel.rs`
- `src/components/render_scale_section.rs`
- `style/components.css`
- `style/splitlayout.css`
- Docs: `README.md` (remove custom size mention under Render Controls & Live Update), `PROJECT_SUMMARY.md` (note behavior), `docs/UI_LAYOUT_SPEC.md` (if references exist).

Tests to add/adjust
- New wasm test: `tests_wasm/slider_drag_wasm.rs`
  - Simulate `pointerdown` → `input` moves → assert no render; `pointerup` → assert exactly one render (can observe status live region or orchestrator counter via exposed hooks).
  - Ensure focused slider retains focus through drag.
- New wasm test: `tests_wasm/render_row_layout_wasm.rs`
  - Set container widths (~320, 360, 480 px) and assert Render button + select are on one line at ≥360 px; stacked otherwise. Verify tab order.
- New wasm test: `tests_wasm/sidebar_scroll_wasm.rs`
  - Populate left pane with tall content (mount existing panels) and assert `.splitlayout-left-scroll` has `scrollHeight > clientHeight` and responds to `scrollTop` changes.
- Adjust existing tests referring to scale input field (if any) to use the preset select only.
- Unit: keep `render_controls::format_status_line` test; no changes needed.

Edge cases
- User drags E slider then Y slider quickly: verify renders coalesce per policy (debounce), or produce two discrete renders on two releases (acceptable per policy).
- Persisted `scale_px` not in presets: display the nearest preset bucket or default 1400 px; document mapping.
- Very narrow left pane: ensure two-row stack is predictable and doesn’t truncate controls.

Risks & mitigation
- Removing the numeric input could impact workflows needing arbitrary sizes → mitigation: document presets list; consider reintroducing “Custom” behind a select option in a follow-up.
- Sticky header might overlap content in some themes → ensure background is set and z-index aligns with tokens.
- Drag suppression must not drop final renders → keep a release-time scheduled render with short debounce and unit test for click (no drag) path.

Docs & CHANGELOG
- Update `README.md` Render Controls section (remove numeric size input mention; clarify preset-only control and nowrap layout).
- Add a short note in Unreleased CHANGELOG (if present).

Definition of Done (DoD)
- All Acceptance criteria satisfied.
- Quality gates green:
  - Build: cargo check — PASS
  - Tests: cargo test (workspace), wasm tests (gated) — PASS
  - Lint: no new warnings where practical.
- README and relevant docs updated.

Next (branch + steps)
- Create branch: `ui-render-row-scale-and-sidebar` (must match this file basename).
- Implement CSS and component changes in the order:
  1) Sidebar scroll container (`splitlayout.css`).
  2) Render row nowrap class + move help text (`components.css` + `pf_synth_params_panel.rs`).
  3) Scale control simplification (`render_scale_section.rs`).
  4) Slider parity + end-of-interaction render (`evolyarn_panel.rs`).
  5) Tests and docs.
- On completion, author outcome file: `task-outcomes/ui-render-row-scale-and-sidebar.md` summarizing changes and quality-gate results.

Links to code (for review convenience)
- Sliders: `src/components/evolyarn_panel.rs` (ids: `#slider-e-a`, `#slider-e-b`, `#slider-y-a`, `#slider-y-b`).
- Render row container: `src/components/pf_synth_params_panel.rs` (top `<div class="row gap-8 items-center">`).
- Scale control: `src/components/render_scale_section.rs` (numeric `#scale-input`, select presets list, help span).
- Sidebar containers/CSS: `src/components/split_layout.rs` (classes `splitlayout-left`, `splitlayout-left-scroll`, header), `style/splitlayout.css`.
