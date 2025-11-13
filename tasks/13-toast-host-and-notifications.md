# 13 — Toast host and notifications
Status: completed
Milestone: R1 (feedback & a11y)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 13; src/components/toast.rs; src/lib.rs
See also (completed): tasks/completed/21-aria-live-and-toasts.md — ARIA patterns and ToastHost usage across app
Depends on: 12-split-layout-shell

Branch: 13-toast-host-and-notifications
Task file: tasks/13-toast-host-and-notifications.md
Outcome file (on completion): task-outcomes/13-toast-host-and-notifications.md
Next:
- Follow-up: Add variants (success/warn/error) and per-toast timeouts via props; optional action button label localization.

## Purpose
Introduce a centralized toast system to surface transient messages consistently and accessibly.

## Scope
- In-scope:
  - ToastHost with queue and timeouts
  - Roles and aria-live attributes for accessibility
  - Public API for components to push toasts
- Out-of-scope:
  - Persistent notification center

## Assumptions & constraints
- Assumption: Yew components can access a context provider for toasts
- Constraint: Only one ToastHost instance; dedupe identical messages within 1s

## Invariants & contracts
- Determinism: Display order by enqueue time; IDs monotonic
- Performance budget: Small queue; O(1) enqueue
- Public API surface: `ToastApi` context with `push(toast)`

## Deliverables
- Code: `toast.rs` and root mount
- Tests: wasm enqueue/dequeue and aria attributes
- Docs: README a11y section

## Acceptance (verifier checklist)
- [x] Single ToastHost instance; toasts carry role=status and aria-live=polite
- [x] Deduplication within 1s prevents spam
- [x] API accessible from child components

## Tasks
- [ ] Implement ToastHost
- [ ] Add provider/context and mount in `lib.rs`
- [ ] Tests (wasm) for aria and dedupe
- [ ] Docs: README, CHANGELOG

## Tests
- Integration/WASM: `toasts_render_and_dedupe`

## Edge cases
- Rapid enqueue bursts: queue caps and drops oldest deterministically

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Multiple mounts: guard via provider singleton

## Rollback / roll‑forward
- Rollback: remove provider; callers no-op
- Roll‑forward: action buttons and variants

## Docs impact
- README.md — Toasts
- CHANGELOG.md — Unreleased: “Toast host added”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 21 — Aria‑live and toasts: ARIA semantics and announcement patterns that the toast system must align with.
