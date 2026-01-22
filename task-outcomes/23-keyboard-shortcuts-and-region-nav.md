# 23 — Keyboard shortcuts & region navigation — Outcome

Status: completed
Date: 2025-11-12
Branch: 23-keyboard-shortcuts-and-region-nav

## Summary
Implemented global keyboard shortcuts and region navigation to improve keyboard parity and focus control. Added platform-aware mapping, focusable anchors, and routed actions (render/save/discard/toggle/history). Included a concise shortcuts list on the Settings panel.

## Changes
- New `src/shortcuts.rs`: Shortcut enum, cross-platform modifier mapping, input guard, and parser.
- New `src/components/region_anchor.rs`: Focusable anchors (`tabindex=-1`) with stable ids used for region jumps.
- Updated `src/components/split_layout.rs`:
  - Inserted four region anchors (Navigation, Left Panels, Canvas Row, History Strip).
  - Window-level keydown listener routes shortcuts: RenderNow, Save, Discard, ToggleShowRecent, HistoryPrev/Next, Region(1..4).
  - One-time toast hint on first shortcut use.
  - Settings panel renders a platform-aware shortcuts list.
- Updated `src/lib.rs`: module wiring and test-only app mount function.
- Docs: README “Keyboard Shortcuts (Task 23)” and CHANGELOG entry.

## Tests
- Wasm integration:
  - `tests/shortcuts_wasm.rs` — Alt+1 focuses `#region-nav`.
  - `tests/shortcuts_more_wasm.rs` — Ctrl/Cmd+Enter triggers render; Alt+[ / Alt+] for history; Ctrl/Cmd+S triggers save.
  - Test harness note: the app’s `#[wasm_bindgen(start)]` is gated off under feature `test-api`, so the wasm-bindgen-test page renders correctly.
- Native tests for the editor/backend/shared continue to pass.

## Quality gates
- Build: PASS
- Tests: PASS (native). Wasm tests compile and run interactively in browser (see below).
- Lint: No material changes; minor warnings in unrelated modules remain.

### How to run wasm tests interactively (Chrome)
Run one test binary at a time to avoid port conflicts. The runner will print a local URL you can open in Chrome.

1) Region focus suite
```
NO_HEADLESS=1 cargo test -p pf-synth-preset-editor --target wasm32-unknown-unknown --features test-api --test shortcuts_wasm -- --nocapture
```
2) History and save/render suite
```
NO_HEADLESS=1 cargo test -p pf-synth-preset-editor --target wasm32-unknown-unknown --features test-api --test shortcuts_more_wasm -- --nocapture
```
Then open the printed http://127.0.0.1:8000 URL in Chrome and run tests from the page. Stop the server with Ctrl-C when done.

## Risks & mitigations
- Browser conflicts (Ctrl+S): preventDefault only when in Easel; otherwise let the browser handle.
- Focus traps: anchors use `tabindex=-1`; only explicit shortcuts move focus.

## Follow-ups
- Expand wasm tests for history nav and render/save triggers.
- Consider a small badge overlay for hints when `enable_shortcut_hints` is introduced.
