# 21 — Aria‑live and toasts
Status: planned
Milestone: R1 (a11y & status)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 21; components/toast.rs; components/render_metrics_overlay.rs; render_orchestrator.rs
See also (completed): tasks/completed/21-aria-live-and-toasts.md — completed implementation details for live region and toasts
Depends on: ToastHost mounted at app root; RenderOrchestrator metrics; SettingsProvider

Branch: 21-aria-live-and-toasts
Task file: tasks/21-aria-live-and-toasts.md
Outcome file (on completion): task-outcomes/21-aria-live-and-toasts.md
Next:
- Fill outcome summary and finalize quality gates after review

## Purpose
Expose render progress and completion as accessible, non-intrusive announcements via a live region and leverage the existing ToastHost for transient messages (undo prompts, warnings) with consistent ARIA.

## Scope
- In-scope:
  - Add a dedicated aria-live="polite" region (status) co-located with ToastHost
  - Announce: "Rendering…" when a render starts, and "Render complete in {ms} ms." on completion
  - Dedupe messages (suppress duplicates within a short window, 500–800 ms) and emit only on state transitions
  - Keep toast API unchanged; ensure toasts carry role=status and aria-live=polite
  - Live region details: enforce exactly one instance; set aria-atomic=true; use a visually-hidden technique (not display:none)
- Out-of-scope:
  - Persistent logs or history of announcements
  - Error diagnostics beyond a single toast on failure (existing path)

## Assumptions & constraints
- Assumption: RenderOrchestrator exposes `metrics_snapshot()` with `in_flight` and `last_latency_ms`
- Constraint: No additional global timers beyond a 300 ms poll already used by metrics overlay; reuse if possible
 - Announcements are driven by in_flight transitions only: false→true (start), true→false (complete or fail)

## Invariants & contracts
- Determinism: Message content is deterministic strings; throttling uses fixed window (500 ms)
- Performance budget: negligible; no new allocations in hot path
- Error handling: If orchestrator unavailable, live messages no-op
- Public API surface: none (internal wiring only)
- A11y guarantees:
  - role=status + aria-live=polite + aria-atomic=true on a single mounted region
  - No focus or scroll changes as a result of announcements (document.activeElement remains unchanged)
  - Strings centralized for later i18n; exact punctuation and format are stable

## Deliverables
- Code:
  - `src/components/toast.rs` (ensure aria attributes)
  - New `src/components/status_announcer.rs` live region with single-mount guard
  - Optional `src/status_strings.rs` centralizing message text
  - CSS: add/reuse a `.sr-only` visually-hidden class (not display:none)
- Tests: wasm role/aria-live/aria-atomic assertions; single-mount; transition-gated emission; dedupe window
- Docs: README (Accessibility) and CHANGELOG; link to a11y norm (Task N2) if present

## Acceptance (verifier checklist)
- [ ] A single live region exists (exactly one) with role=status, aria-live=polite, aria-atomic=true; element uses a visually-hidden class (not display:none)
- [ ] Announcements are driven by in_flight transitions only: start on false→true, complete on true→false with duration
- [ ] Duplicate messages within the 500–800 ms window are suppressed
- [ ] No focus changes occur during announcements (activeElement unchanged)
- [ ] No console errors; existing toasts retain role=status and aria-live=polite

## Tasks
- [ ] Add `StatusAnnouncer` component that polls orchestrator metrics (300 ms) and emits announcements via a visually-hidden live region
- [ ] Set `role="status"`, `aria-live="polite"`, and `aria-atomic="true"` on the live region
- [ ] Mount `StatusAnnouncer` alongside `ToastHost` in app root (e.g., `lib.rs`); add a single-mount guard (warn once on duplicate)
- [ ] Implement transition detector on `in_flight` to gate messages; include failure path string if available
- [ ] Add dedupe/throttle buffer (last_message + last_at) with 500–800 ms window
- [ ] Centralize strings in `status_strings.rs` for stable formats and future i18n
- [ ] Add/reuse `.sr-only` CSS helper; ensure element is perceivable to screen readers
- [ ] Update docs and CHANGELOG
- [ ] Add wasm tests for presence, atomicity, single mount, transition-gated announcements, dedupe, and no-focus-change

## Tests
- Integration/WASM:
  - `live_region_present_singleton` — asserts exactly one `role=status[aria-live=polite][aria-atomic=true]` exists
  - `announce_render_start_finish_once` — simulate in_flight false→true→false; assert exactly two announcements
  - `throttle_duplicates` — rapid toggles produce max one message per 500–800 ms window
  - `no_focus_change` — activeElement unchanged during announcements

## Edge cases
- Multiple rapid renders back-to-back: announcements sequence should be start→finish→start→finish without duplicates
- Overlay hidden: announcer still runs (non-visual)
 - SSR/hydration duplicate mounts: second mount detected and ignored with a single console.warn

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Examples (only when touched): cargo check --examples — N/A
- Tests: cargo test — PASS (package tests; wasm tests gated by WebDriver)
- Lint: clippy new warnings? TBD

## Risks & mitigations
- Risk: Screen-reader spam on rapid renders → Mitigate with dedupe window and concise messages
- Risk: Multiple announcers mounted → Enforce single mount via location in App root

## Rollback / roll‑forward
- Rollback: remove `StatusAnnouncer` mount; keep ToastHost as-is
- Roll‑forward: convert polling to subscription once orchestrator exposes events

## Docs impact
- README.md — Accessibility: live regions for render status
- CHANGELOG.md — Unreleased: “Add polite aria-live status announcements for renders”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 21 — Aria‑live and toasts (completed): Implementation details for live region announcements and toast semantics.
