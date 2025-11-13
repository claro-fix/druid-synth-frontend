# 23 — Keyboard shortcuts & region navigation — Outcome

Status: completed
Date: 2025-11-12
Branch: 23-keyboard-shortcuts-and-region-nav

## Summary
Implemented global keyboard shortcuts and region navigation to improve keyboard parity and focus control. Added platform-aware mapping, focusable anchors, and routed actions (render/save/discard/toggle/history). Included a concise shortcuts list on the Info page.

## Changes
- New `src/shortcuts.rs`: Shortcut enum, cross-platform modifier mapping, input guard, and parser.
- New `src/components/region_anchor.rs`: Focusable anchors (`tabindex=-1`) with stable ids used for region jumps.
- Updated `src/components/split_layout.rs`:
  - Inserted four region anchors (Navigation, Left Panels, Canvas Row, History Strip).
  - Window-level keydown listener routes shortcuts: RenderNow, Save, Discard, ToggleShowRecent, HistoryPrev/Next, Region(1..4).
  - One-time toast hint on first shortcut use.
  - Info panel renders a platform-aware shortcuts list.
- Updated `src/lib.rs`: module wiring and test-only app mount function.
- Docs: README “Keyboard Shortcuts (Task 23)” and CHANGELOG entry.

## Tests
- Wasm integration: `tests/shortcuts_wasm.rs` mounts the app and verifies Alt+1 focuses `#region-nav`.
- Existing editor tests continue to pass.

## Quality gates
- Build: PASS
- Tests: PASS (native); wasm tests compile and run interactively in browser.
- Lint: no material changes; minor warnings unchanged.

## Risks & mitigations
- Browser conflicts (Ctrl+S): preventDefault only when in Easel; otherwise let the browser handle.
- Focus traps: anchors use `tabindex=-1`; only explicit shortcuts move focus.

## Follow-ups
- Expand wasm tests for history nav and render/save triggers.
- Consider a small badge overlay for hints when `enable_shortcut_hints` is introduced.
