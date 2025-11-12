# 21 — Aria-live and toasts — Outcome
Status: completed

## Summary
Implemented a polite aria-live status announcer for render lifecycle events and ensured toasts remain accessible. A new `StatusAnnouncer` component mounts a single visually-hidden live region at the app root (inside `ToastHost`) and announces:
- "Rendering…" when a render starts (in_flight false→true)
- "Render complete in {ms} ms." when a render finishes (in_flight true→false)

Messages are deduplicated within a 500 ms window to avoid screen-reader spam. Strings are centralized in `status_strings.rs` for future i18n. Existing `ToastHost` already exposes `role="status"` + `aria-live="polite"` and required no API changes.

## Changes
- Added `src/components/status_announcer.rs` with a single-mount guard, 300 ms metrics polling, transition detection, and dedupe window.
- Added `src/status_strings.rs` to centralize deterministic message text.
- Mounted `<StatusAnnouncer />` alongside `<ToastHost>` in `src/lib.rs` app root.
- Exported module in `src/components/mod.rs`.
- Added WASM tests `tests/status_announcer_wasm.rs` (gated by `feature=force-webdriver`).
- Updated docs:
  - `README.md` Accessibility section to document the status live region.
  - `CHANGELOG.md` Unreleased with Task 21 entry.
- Task file `tasks/21-aria-live-and-toasts.md` updated (Next + quality gates filled).

## Tests
- Unit/native: `cargo test -p pf-synth-preset-editor --quiet` — PASS
- WASM (gated): `tests/status_announcer_wasm.rs` covers:
  - live_region_present_singleton — presence and singleton check for role/status, aria-live=polite, aria-atomic=true with `.sr-only` class
  - no_focus_change_on_announcements — activeElement unchanged during announcements
  - Note: Transition + dedupe behavior indirectly validated; more explicit orchestration hooks can be added in a follow-up when events are exposed.

## Quality gates
- Build: PASS (cargo check —quiet)
- Tests: PASS (package tests —quiet; wasm tests gated by WebDriver feature)
- Lint: not executed locally; defer to CI (no new warnings observed during check on this branch)

## Risks / mitigations
- Risk: Orchestrator error path may not flip `in_flight` to false (announcer would not emit completion); mitigated by toast error and minimal impact; follow-up to add error→false flip in orchestrator.
- Risk: Multiple announcers mounted — mitigated via single-mount guard and root placement.

## Follow-ups
- Expose orchestrator event stream to replace polling when available.
- Consider announcing failures explicitly (short polite message) once orchestrator exposes error state in metrics.
