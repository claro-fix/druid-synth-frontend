
# Task 101 — Color picker modal (sidebar)
Status: planned (update for TraceList/TraceRow wiring)

Summary
-------
Create a full-width, full-height color picker modal that overlays the sidebar when invoked from trace/shaded-region controls. The modal occupies the exact width and height of the sidebar (absolutely positioned over it), fades in/out with a short animation, provides the same feature set as the existing inline color picker (plus color-harmony controls exposed in the larger surface), traps focus while open, and returns the sidebar to normal interaction when closed.

Why
---
- The sidebar's inline color controls are constrained by width; presenting the color picker in the full sidebar area yields a richer, more usable palette and harmony controls without changing page layout.
- A modal overlay reduces context switching and preserves the underlying UI state while giving the user an immersive color selection surface.

Acceptance criteria
-------------------
- The color picker opens as a modal overlay sized to the sidebar's content area (matches the sidebar width & height exactly) and visually sits above the sidebar (sidebar remains underneath and becomes interactive again once the modal closes).
- Opening/closing uses a CSS opacity/transform transition (suggested timing: 180–240ms ease-in/out).
- Modal semantics: `role="dialog"`, `aria-modal="true"`, labelled and described via `aria-labelledby`/`aria-describedby`.
- Focus management: opening the modal moves focus into the modal (first focusable control), tab navigation is trapped inside the modal, and closing returns focus to the originating control (the color toggle button).
- Keyboard behaviour: `Esc` closes the modal; `Enter`/`Space` on action buttons apply/confirm where relevant; all controls are reachable via keyboard.
- Colour features: full parity with existing colour picker controls (hex/RGB/HSL inputs, hue/sat/light sliders, saved swatches, contrast indicator) plus an expanded Color Harmony section (Complementary, Analogous, Triadic, Tetradic, Monochrome) surfaced in the modal.
- Optional: an `EyeDropper` tool is available when supported by the runtime; otherwise the feature is disabled with an informative hint.
- Closing the modal via Cancel reverts any uncommitted changes; Confirm/Apply writes the selected color to the same store/field the inline control previously wrote and triggers the same render/update paths.
- No network calls or backend side-effects are introduced by opening/closing the modal itself.

Implementation steps (updated for current structure)
1. Locate the trace color triggers and picker host:
	- Triggers live in `TraceRow` (stroke/fill color chips) rendered via `TraceList`.
	- The actual `ColorPicker` instances render once, below the `TraceList`, gated by `trace_stroke_picker_open` / `trace_fill_picker_open` and the currently selected trace in [src/components/layer_inspector.rs](src/components/layer_inspector.rs).
2. Add `ColorPickerModal` in `src/components/color_picker_modal.rs` (props: `initial_color`, `on_apply`, `on_cancel`, optional `harmonies_enabled`), composing the existing `ColorPicker`.
3. Wrap the trace/shading rail-card (`Tracing & Shading` section) with an overlay host class and replace the inline `ColorPicker` blocks for stroke/fill (rendered after `TraceList`) with the modal overlay. Ensure `on_apply` updates the selected trace via `update_trace_at_idx` and closes the corresponding picker flag; `on_cancel` just closes the flag.
4. Add modal styles in `style/components/color_picker_modal.css` (absolute inset, fade/slide transition) and ensure the host card uses `position: relative`.
5. Focus and keyboard: trap focus inside the modal, `Esc` closes, and restoring focus returns to the triggering chip. Keep `role="dialog"` and `aria-modal="true"`, with `aria-labelledby` pointing to a modal title.
6. EyeDropper: gate on `window.EyeDropper`; show a disabled/hint state when unavailable.
7. Tests: add unit tests for any new colour helpers (parsing/harmony); UI remains manual QA.
8. Run `cargo check`, `cargo fmt`, `cargo test`.

UX details
----------
- Modal header: title (e.g., "Choose color"), an accessible close button, and a compact description line about live preview vs Apply/Cancel semantics.
- Layout: two-column modal interior — left: main color selector (large hue/sv area + sliders), right: controls (hex/RGB/HSL, saved swatches, harmony presets and generated swatches, contrast metrics, actions).
- Harmony controls: a simple selector toggling harmony mode with an inline preview strip of generated palette variants.
- Live preview: apply changes to a non-persistent preview surface (or orchestrator preview) while editing; final commit on `Apply`.
- Animation: fade/slide-in 180–240ms; modal should not resize during animation.

Accessibility
-------------
- `role="dialog"`, `aria-modal="true"`, `aria-labelledby` points to the modal title.
- Focus trap and return focus on close.
- All interactive controls reachable via keyboard and labelled properly (hex input labelled, sliders have `aria-valuemin`, `aria-valuemax`, `aria-valuenow`).

Files to modify (suggested)
--------------------------
- `src/components/color_picker_modal.rs` (new modal component)
- `src/components/color_picker.rs` (reuse/update existing picker internals)
- `src/components/layer_inspector.rs` (swap trace stroke/fill picker blocks after `TraceList` for modal usage; overlay host class on the trace/shading card)
- `style/components/color_picker_modal.css` (new styles + animation)
- `src/components/color_helpers.rs` (shared parsing/harmony helpers, unit tests)

Concrete touchpoints (aligned to current trace/shading card)
----------------------------------------------------------
- Trace color pickers now render once per selected trace after the `TraceList` block in [src/components/layer_inspector.rs](src/components/layer_inspector.rs). Replace those two `ColorPicker` conditionals (stroke and fill) with `ColorPickerModal`, keeping the existing state flags (`trace_stroke_picker_open`, `trace_fill_picker_open`) as the open/close source.
- Add `rail-card--overlay-host` to the `Tracing & Shading` rail-card so the modal can absolutely overlay the card bounds. Modal should update the selected trace via `update_trace_at_idx` in its `on_apply` handler.
- The triggers in `TraceRow` remain unchanged; they should set the corresponding open flag and selected trace before opening the modal.

Change rationale
----------------
- Using an in-tree absolute overlay keeps layout simple and deterministic: the overlay matches the rail-card bounds via `position: relative` on the card and `position: absolute; inset: 0` on the modal.
- Reusing `ColorPicker` inside the modal avoids duplicating color logic and tests.


Manual QA checklist
-------------------
1. Build: `cargo check && cargo test` and ensure unit helpers pass.
2. Open app and navigate to a trace/shaded-region control.
3. Click the color toggle to open the modal.
4. Confirm the modal overlays the sidebar exactly (width & height match) and the sidebar beneath remains present but is overlaid.
5. Observe fade-in animation (~200ms) and that the first interactive control receives focus.
6. Tab through controls — focus should not escape the modal.
7. Press `Esc` — modal closes and focus returns to the color toggle.
8. Try `Apply` — selected color is written to the same store and a render/update occurs.
9. Try `Cancel` — no change is committed and the modal closes.
10. If EyeDropper is present, use it and confirm the picked color is reflected in the modal preview.

Risks & mitigations
-------------------
- EyeDropper API availability: gate feature behind runtime check; document polyfill/disabled state.
- Focus-trap edge-cases: implement robust tab-cycling and test with keyboard-only flows.
- Layout regressions: prefer in-tree absolute overlay over full-portal approach to reduce layout mismatch risk.

Estimate
--------
- 4–8 hours (component + CSS + wiring + unit tests + manual QA).

Related tasks
-------------
- `tasks/99-compact-trace-panels-layout.md` — header/title rows and grid layout for panels.
- `tasks/100-trace-panel-discrete-slider.md` — pixel width slider placement depends on panel grid layout.

Notes
-----
- Keep the modal strictly UI-level: opening it should not cause network requests. Commit to store only on explicit `Apply` (or document if Preview is live).
- If the project already has a shared `Modal` or `Dialog` primitive, prefer to compose on top of it to keep behaviour consistent.

