# 102-fix-canvas-bg — Make canvas background white by default and add dark toggle
Status: planned
Milestone: R1
Owner: claro-fix (implementation: principal engineer)
Related: AGENTS.md → UI (canvas), docs/ux/auto_render_policy.md
Depends on: none

Branch: 102-fix-canvas-bg
Task file: tasks/102-fix-canvas-bg.md
Outcome file (on completion): task-outcomes/102-fix-canvas-bg.md
Next:
- Add a UI state + toggle next to the existing canvas shape buttons in `split_layout.rs`.
- Wire `PrimaryCanvasRow` to accept a `bg_dark: bool` prop and apply a `.bg-dark` modifier class.
- Update CSS in `style/components/canvas.css` to use white as the default canvas background and add `.canvas-slot.bg-dark` for the black background.

## Purpose
Make the canvas image display area use a white background by default so alpha/transparency in rendered PNGs shows the true image colors. Add a simple UI toggle (Light / Dark) adjacent to the existing square/circle canvas shape buttons so users can switch the canvas background to black for dark-mode previews.

## Scope
- In-scope: small, local frontend changes only (Yew/WASM): `split_layout.rs`, `primary_canvas_row.rs`, and canvas CSS.
- Out-of-scope: persistence of the choice (do not persist to storage in this change), global theming, or backend changes.

## Assumptions & constraints
- Default behavior: white background for the canvas area.
- The dark option is a UI-only toggle (not persisted) for now.
- Keep behavior deterministic; do not change render payloads or orchestrator semantics.

## Invariants & contracts
- Determinism: renders must remain identical — only the viewer background changes.
- Memory hygiene: do not alter object URL creation/revocation behavior in the orchestrator while changing viewer backgrounds.
- Accessibility: toggle must be keyboard-focusable and have proper `aria-label` and a `data-testid` for tests.

## Deliverables
- Code: small edits to `src/components/split_layout.rs`, `src/components/primary_canvas_row.rs` and `style/components/canvas.css`.
- Tests: a small component test (wasm or unit) that asserts the default background state and that toggle sets `.canvas-slot.bg-dark`.
- Docs: short note in the task-outcome file describing the UX decision and why persistence was deferred.

## Acceptance (verifier checklist)
- [ ] Default canvas background renders white in the app when no toggle is set.
- [ ] A background toggle exists adjacent to the canvas shape control with `data-testid="canvas-bg-toggle"` and `aria-label` set.
- [ ] Toggling to dark adds `bg-dark` class to the `.canvas-slot` element and visual background becomes black.
- [ ] No changes to the orchestrator, object URLs, or render payloads.
- [ ] `cargo check` passes and `cargo test` (relevant UI/unit tests) pass.

## Tasks
1. Add UI state and toggle in `src/components/split_layout.rs`:
	- Add `let canvas_bg_dark = use_state(|| false);` near other UI flags (e.g., `is_rounded`).
	- Render two small icon/text buttons adjacent to the existing `.canvas-shape-toggle` element (use `icon-btn` styling) with `aria-label`s "Light canvas" and "Dark canvas" and `data-testid="canvas-bg-toggle"`.
2. Wire the state into `PrimaryCanvasRow`:
	- Update `PrimaryCanvasRowProps` in `src/components/primary_canvas_row.rs` to add `pub bg_dark: bool`.
	- Update the `PartialEq` impl to include the new prop.
	- In `PrimaryCanvasRow::primary_canvas_row`, add the modifier to the slot: the root `div` should include the `bg-dark` class when `props.bg_dark` is true (e.g. `classes!("canvas-slot", if props.bg_dark { "bg-dark" } else { "" }, ...)`).
3. Update canvas styles in `style/components/canvas.css`:
	- Change the default `.canvas-slot` background to white (e.g. `background: #fff;`).
	- Add `.canvas-slot.bg-dark { background: #000; }` (and consider applying `color: var(--pfse-text-high)` or similar contrast adjustments for overlay text).
	- Ensure `.canvas-image` rendering still allows transparent pixels to show the canvas background (no extra overlay).
4. Add a small test (wasm or unit) that mounts `PrimaryCanvasRow` with `bg_dark=false` and `bg_dark=true` and asserts the DOM class is present/absent as expected (add `data-testid` if needed to locate the slot reliably).
5. Run `cargo check` and `cargo test`, fix any compile issues introduced by `PrimaryCanvasRowProps` change, and update call sites in `split_layout.rs` where `PrimaryCanvasRow` is instantiated.

## Tests
- Unit/WASM: verify `PrimaryCanvasRow` renders default white background and the toggle flips the class.
- Manual QA: visually verify transparent areas of a rendered PNG show white by default and black when toggled.

## Edge cases
- If any external components instantiate `PrimaryCanvasRow` and rely on the old prop signature, update them accordingly.
- Do not revoke or otherwise touch orchestrator `object_url` state in these changes.

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS

## Rollback
- Revert the `bg_dark` additions in `PrimaryCanvasRowProps` and the CSS change; restore previous background var if necessary.

## Definition of Done
- All acceptance items checked, `cargo check`/`cargo test` pass, and `task-outcomes/102-fix-canvas-bg.md` is authored.

