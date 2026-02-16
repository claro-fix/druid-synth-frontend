# 98 — Fix Canvas UI (single canvas, native scroll/pan)
Status: in-progress
Milestone: R1
Owner: claro-fix
Branch: 98-fix-canvas-ui
Next: finalize PR requirements → implementation → tests → manual validation → ship

Purpose
Replace the existing "two-up / interactive canvas" behavior with a single, deterministic canvas surface that uses native browser scrolling for panning when the rendered image is larger than the available viewport, and centers the image only when it fully fits.

Background / rationale
- We do not support side-by-side (two-up) canvases in the product. The existing two-up logic and measurement code is legacy and should be removed to simplify the component and reduce edge cases.

Top-level constraints (non-negotiable)
- No inline styles: all visual/layout changes must be implemented in stylesheet files under `style/` (no `style=` attributes or inline style strings in markup).
- NO KEYBINDINGS on the image viewer: remove all keyboard handlers attached to the image/canvas viewing element. Do not gate them; they must be removed from this component.
- The visual slot must expose native browser scrollbars when content overflows; panning must be the browser's native scroll behaviour.

Desired behavior (explicit)
- Single canvas/image slot only (no two-up). Only one visual surface is shown in the primary workspace area.
- When the rendered image's intrinsic pixel dimensions (`content_width`, `content_height`) both fit inside the measured host container, the image is centered horizontally and vertically via CSS.
- When the image is larger in either axis, the image is anchored top-left and the slot element exposes native scrollbars (`overflow:auto`) for panning. The child image/canvas should render at intrinsic pixel size so scrollbars map 1:1 to pixels.
- Loading overlay (spinner + label) remains visible during render and must not intercept pointer events (`pointer-events: none`). The overlay is strictly visual and must not block scrolling or pointer gestures.

Implementation: prescriptive checklist (PM-written; principal engineer implements)

A — Component changes: `src/components/primary_canvas_row.rs`
1) Remove legacy/two-up artifacts
   - Delete `const TWO_UP_THRESHOLD_PX` and remove the `two_up_threshold_boundary` unit test.
   - Remove `container_ref`, `container_width`, `recompute_width`, and the window-level resize listener previously used to decide two-up. The component must no longer attempt to switch to a two-up layout.
   - Do not render a second, visible `previous` canvas inside this component.

2) Measurement & boolean contract
   - Retain the element-measure effect that sets `view_box` (useful for fit detection). Add a deterministic computed boolean: `content_fits := content_width <= view_box.width && content_height <= view_box.height`.
   - Recompute `content_fits` when `view_box`, `content_width`, or `content_height` change.

3) Markup & CSS class contract (no inline styles)
   - Outer container: preserve `data-testid="primary-canvas-row-single"` and `aria-busy` binding while loading.
   - The scroll host MUST be the inner slot element (`.canvas-slot`). The slot gets one of two modifier classes at render time:
     - `canvas-slot fit` — when `content_fits == true`. The CSS for this modifier centers the child using `display:grid; place-items:center;`.
     - `canvas-slot overflow` — when `content_fits == false`. The CSS for this modifier sets `overflow:auto` (native scrollbars) and top-left alignment.
   - Preserve `role="img"`, `aria-label`, and `data-testid="workspace-canvas"` on the slot element for accessibility and tests.

4) Intrinsic size for child image/canvas
   - Always render `<img>` or `<canvas>` with explicit intrinsic dimensions based on `content_width`/`content_height` (i.e., set `width`/`height` attributes or equivalent via properties — not inline style). This ensures the browser lays out the element at pixel size, enabling native scrolling to correspond to image pixels.
   - Ensure stylesheet rules include: `.canvas-slot > img, .canvas-slot > canvas { display:block; max-width:none; max-height:none; }`.

5) Pointer & keyboard event policy (NO KEYBINDINGS)
   - Remove mouse-drag panning handlers from the slot (`onmousedown`, `onmousemove`, `onmouseup`, `onmouseleave`). Native scrollbars and pointer gestures are the UX for panning.
   - Remove double-click toggles and any local `onkeydown`/keyboard bindings attached to the slot. This component must not implement keyboard shortcuts.
   - Keep `onwheel` for Ctrl+wheel cursor-centered zoom only if product wants zoom; however: the handler MUST call `preventDefault()` only when `e.ctrlKey()` is true. For normal wheel events, do NOT `preventDefault()` so the browser can scroll.

6) Loading overlay
   - Preserve `.canvas-loading-overlay` as an absolutely-positioned visual element with `pointer-events: none` and `z-index` above the slot. It must not block scrolling or input.

B — Shell wiring & call-site changes: `src/components/split_layout.rs`
1) Remove the `previous` prop at the `PrimaryCanvasRow` call site(s)
   - Exact touchpoint(s): search for `PrimaryCanvasRow` instantiations and remove `previous={...}` from the JSX/markup. In this repo the canonical call site is `src/components/split_layout.rs` where `PrimaryCanvasRow` is instantiated inside the right pane; remove `previous` and any `preview_previous` plumbing that becomes unused.

2) Yank `update_canvas_data_attrs` from `split_layout.rs`
   - Trace: find the `update_canvas_data_attrs` helper in `split_layout.rs` (it writes `data-center-x`, `data-center-y`, `data-zoom` onto a referenced element) and remove its declaration and all invocations.
   - Rationale: `PrimaryCanvasRow` should be the single source of truth for those attributes (it already writes these attributes in its markup). Keeping both creates duplicate DOM writes and extra coupling. Before removing, run a repo-wide search to confirm no external code depends on the helper. If tests reference the helper by name, update them to read attributes from `PrimaryCanvasRow` DOM instead.

3) Container scroll contract
   - Ensure `.splitlayout-right-top` (and parent containers) keep `min-height: 0` and do not swallow the slot's scroll. The slot should be the scroll host, not the splitlayout container.

C — Stylesheet changes (no inline styles)
Implement changes only in `style/` files. Do NOT add inline `style=` attributes.
1) `style/components/canvas.css` (primary)
   - Remove unconditional centering rules from `.canvas-slot` (no `display:flex; align-items:center; justify-content:center;`).
   - Add modifiers:
     - `.canvas-slot.fit { display:grid; place-items:center; }`
     - `.canvas-slot.overflow { display:block; overflow:auto; }`
   - Ensure child selectors force intrinsic pixel rendering:
     - `.canvas-slot > img, .canvas-slot > canvas { display:block; max-width:none; max-height:none; }`
   - Keep `.canvas-loading-overlay` style but ensure `pointer-events:none` and a high `z-index`.

2) `style/splitlayout.css`
   - Verify `min-height: 0` on `.splitlayout-right`/`.splitlayout-right-top` to allow child scroll. Adjust if necessary (do not make splitlayout the scroll host).

D — Tests & Manual QA
1) Unit tests
   - Remove `two_up_threshold_boundary` unit test in `src/components/primary_canvas_row.rs` (deprecated constant assertion).
   - Add tests asserting class selection based on `view_box` vs `content_*`:
     - When `view_box.width/height >= content_width/content_height` assert the slot has `fit` modifier.
     - When either dimension is smaller, assert the slot has `overflow` modifier.
   - Remove or adapt tests that asserted keyboard-based navigation or keybinding behaviors on the canvas.

2) Integration / Manual QA
   - Manual (must pass): render a 5600×5600 image and verify native scrollbars appear and allow scrolling to corners.
   - Manual: render a 512×512 image and verify it is centered in the slot.
   - If any existing tests relied on `update_canvas_data_attrs`, update those tests to read `data-center-x`, `data-center-y`, and `data-zoom` from the `PrimaryCanvasRow` DOM node.

E — Accessibility
- Maintain `role="img"` and `aria-label` for the visual slot.
- Keep `aria-busy` on the outer container while render is loading.
- Keep test attributes `data-center-x`, `data-center-y`, `data-zoom` on the `PrimaryCanvasRow` DOM node so tests can observe view state. Do not set these values from `split_layout.rs` after removal of the helper.

Exact code touchpoints to edit (trace list)
- `src/components/primary_canvas_row.rs`
  - Remove: `const TWO_UP_THRESHOLD_PX`, `container_ref`, `container_width`, `recompute_width` resize listener, `two_up_threshold_boundary` test, and any code that renders a second visible canvas.
  - Update: slot element markup — remove `onkeydown`, `ondblclick`, `onmousedown`, `onmousemove`, `onmouseup`, `onmouseleave`; compute `content_fits` and apply `canvas-slot fit` or `canvas-slot overflow` CSS class; set intrinsic `width` and `height` on `<img>`/`<canvas>` elements.

- `src/components/split_layout.rs`
  - Remove: the `previous` prop from `PrimaryCanvasRow` call site(s) and associated `preview_previous` plumbing.
  - Remove: `update_canvas_data_attrs` helper and all invocations.

- `style/components/canvas.css`
  - Add `.canvas-slot.fit` and `.canvas-slot.overflow` modifiers; remove unconditional centering on `.canvas-slot`.

- `style/splitlayout.css`
  - Verify `min-height: 0` and the splitlayout scroll contract.

- Tests to edit: `src/components/primary_canvas_row.rs` test module, any tests that depended on update helper.

Edge cases & mitigations
- Nested scrollbars: ensure only `.canvas-slot.overflow` has `overflow:auto` to avoid double scrollbars on ancestors.
- Layout performance: use explicit width/height attributes on images/canvases to reduce reflow; avoid layout thrashing in effects.

Rollback plan
- Revert the commits touching `primary_canvas_row.rs` and `canvas.css` if issues arise. Keep each change small and atomic for easy rollback.

PR checklist (must pass before merge)
- [ ] `cargo fmt` — code formatted
- [ ] `cargo check` — builds without errors
- [ ] `cargo test` — unit tests pass; updated tests included
- [ ] Manual visual checks: large-image scroll + small-image centered
- [ ] No console errors during typical use
- [ ] `task-outcomes/98-fix-canvas-ui.md` created with final validation notes and screenshots

Notes for the principal engineer
- Keep commits small and focused: (1) component code changes, (2) CSS changes, (3) tests.
- Before removing `update_canvas_data_attrs`, run a repo-wide search: if it is only used in `split_layout.rs`, remove it and update tests; if not, escalate.
- No inline styles — audit files for `style=` and remove any occurrences as part of this task.
