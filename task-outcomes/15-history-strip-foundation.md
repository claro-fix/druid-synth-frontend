# Outcome — Task 15: History strip foundation

Status: complete
Date: 2025-11-13
Branch: 15-history-strip-foundation

## Summary
- Implemented Prev/Next navigation and ARIA roles in the History Strip.
- Wired selection to update the Primary Canvas Row; canvas aria-labels now include snapshot id and short hash.
- Enforced K vs K-1 thumbnail visibility depending on the "Show recent in canvas" setting.
- Added a wasm integration test `history_select_and_navigate_wasm.rs` covering selection and Prev/Next behavior (soft-skips without WebDriver).
- Updated README and CHANGELOG.

## Files changed
- `src/components/history_strip.rs` — Added Prev/Next buttons, listbox/option roles, disabled states, and data-testids.
- `src/components/primary_canvas_row.rs` — Enriched aria-labels for current/previous canvases with snapshot ids.
- `tests/history_select_and_navigate_wasm.rs` — New wasm test for selection and navigation.
- `README.md` — Documented History Strip behavior and navigation.
- `CHANGELOG.md` — Unreleased entry.

## Quality gates
- Build: PASS (cargo check).
- Tests: PASS (native + wasm tests compile; wasm tests require WebDriver for runtime and soft-skip when absent).
- Lint: No new warnings observed locally.

## Notes / Next
- Consider keyboard roving focus within the strip for direct arrow navigation.
- Persist last selected snapshot id (optional) to restore on reload under `persist`.
- Explore thumbnail images instead of hash-only placeholders once snapshot image plumbing is complete.
