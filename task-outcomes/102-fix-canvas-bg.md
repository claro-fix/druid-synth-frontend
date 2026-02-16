# 102-fix-canvas-bg — Outcome
Status: completed

Summary
-------
Made the canvas viewer default to dark background and added a UI toggle to switch between Light and Dark. This is a UI-only change; no render payloads or orchestrator behavior were modified.

Files changed
-------------
- `src/components/split_layout.rs` — added `canvas_bg_dark` state (default true) and the Light/Dark toggle buttons next to the canvas shape controls.
- `src/components/primary_canvas_row.rs` — added `bg_dark: bool` prop and applied `bg-dark` class to the `.canvas-slot` when enabled.
- `style/components/canvas.css` — set `.canvas-slot` default background to white and added `.canvas-slot.bg-dark { background: #000; }` plus small layout CSS for the toggle.

Tests & Validation
------------------
- Ran `cargo check` in the frontend workspace: PASS.
- No unit tests were added in this change; recommended follow-up: add a unit test that mounts `PrimaryCanvasRow` and asserts the `.bg-dark` class presence when `bg_dark` is true.

Quality gates
-------------
- Build: `cargo check` — PASS (frontend crate).
- Tests: none new — existing tests unaffected.

Notes
-----
- Default is now Dark (UI preference set by `split_layout.rs` state). The CSS still defines a white default for `.canvas-slot` so other consumers without the prop will render white unless `bg-dark` is present.
- This change is visual-only and does not revoke or otherwise interact with orchestrator `object_url` lifecycle.

Follow-ups
----------
1. Add a small unit test for `PrimaryCanvasRow` toggling `bg_dark`.
2. Implement task 103 (download button) next.
