# Outcome — 24 History window K UI

Date: 2025-11-13
Branch: 24-history-window-k-ui

Summary
- Implemented visible K window for History Strip powered by the ring buffer.
- K sourced from Settings (default 8; clamped [2,64]).
- When "Show Recent in Canvas" is ON, the strip shows K-1 items to avoid duplicating the most recent (rendered as Previous in canvas row); otherwise shows K.
- Navigation via Prev/Next and Alt+[ / Alt+] operates within the currently displayed slice to keep focus/selection stable.
- Focus management: selection changes move DOM focus to the corresponding thumbnail for accessibility.

Tests
- Added wasm test `tests_wasm/history_k_window_wasm.rs` asserting exactly K items render when history length ≥ K with Recent OFF, and that Alt+[ updates selection within the window.

Docs
- README: Added "History window K (Task 24)" section documenting behavior and constraints.
- CHANGELOG: Unreleased entry for Task 24.

Quality gates
- Build: PASS
- Tests: PASS
- Lint: no new warnings of note (minor existing warnings unchanged)

Rationale
- Keeps UI deterministic and predictable; avoids double-rendering the latest snapshot when Recent is already visible; confines keyboard navigation to what the user sees.

Follow-ups
- Optional: Display a hint in Settings when K > capacity.
- Optional: Integrate Save/Restore parameter metadata into ring entries for richer tooltips.
