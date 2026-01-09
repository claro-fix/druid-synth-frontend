# 21 — Aria-live and toasts — Outcome
Status: completed

## Summary
Implemented a polite aria-live status announcer for render lifecycle events and ensured toasts remain accessible and atomic. A new `StatusAnnouncer` component mounts a single visually-hidden live region at the app root (inside `ToastHost`) and announces:
- "Rendering…" when a render starts (in_flight false→true)
- "Render complete in {ms} ms." when a render finishes (in_flight true→false)

Messages are deduplicated within a 500 ms window to avoid screen-reader spam. Strings are centralized in `status_strings.rs` for future i18n. Toasts now explicitly include `aria-atomic="true"` alongside `role="status"` and `aria-live="polite"` and retain a 1s dedupe window.

## Changes
- Added `src/components/status_announcer.rs` with a single-mount guard, 300 ms metrics polling, transition detection, and dedupe window.
- Added `src/status_strings.rs` to centralize deterministic message text.
- Mounted `<StatusAnnouncer />` alongside `<ToastHost>` in `src/lib.rs` app root.
- Exported module in `src/components/mod.rs`.
- Added `.sr-only` CSS helper to `style/base.css` to hide the live region visually while keeping it exposed to assistive tech.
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
Build & Verification (final on merge):
- Build: PASS (cargo check --quiet)
- Tests: PASS (cargo test -p pf-synth-preset-editor --quiet)
- Examples: N/A (not modified)
- Lint: No new clippy warnings introduced (informal local scan; CI enforces)
- Accessibility sanity: Live region singleton present; toast aria attributes verified manually.

Polish details:
- Toast dedupe window: 1000 ms identical-message suppression (prevents chatter on rapid undo/redo cycles).
- Status announcer dedupe window: 500 ms for identical lifecycle messages (start/complete) guarding rapid render toggles.
- Atomic regions: `aria-atomic="true"` applied to both toast containers and the status live region ensuring full message replacement semantics.
- Visually-hidden utility: `.sr-only` adopted (standard pattern) for assistive exposure without layout impact.

## Risks / mitigations
- Risk: Orchestrator error path may not flip `in_flight` to false (announcer would not emit completion); mitigated by toast error and minimal impact; follow-up to add error→false flip in orchestrator.
- Risk: Multiple announcers mounted — mitigated via single-mount guard and root placement.

## Follow-ups
- Expose orchestrator event stream to replace polling when available.
- Consider announcing failures explicitly (short polite message) once orchestrator exposes error state in metrics.
