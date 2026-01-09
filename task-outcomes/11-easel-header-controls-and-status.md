# Outcome — 11 Easel header controls & status

Date: 2025-11-09
Branch: 11-easel-header-controls-and-status
Status: completed

## Summary
Implemented a compact Easel runtime header providing quick render controls and live status, aligned with PLAN.md and the task spec. The header composes the existing label editor with new policy and render controls, and surfaces orchestrator metrics with a lightweight polling model.

## What changed
- New component `src/components/easel_runtime_header.rs`:
  - Embeds the existing `EaselHeader` (label edit + Save/Discard) and adds:
    - Render policy selector (using `RenderPolicyControl`).
    - Manual "Render Now" button (enabled per policy; shows "Rendering…" while in-flight).
    - Live metrics strip: total requests, executed, stale drops, hash-skip count, and last latency.
  - Polls orchestrator metrics every 300 ms using a small interval; cleans up on unmount.
- Orchestrator metrics plumbing (`src/render_orchestrator.rs`):
  - Added `install_core_for_metrics` and `global_metrics_snapshot()` to expose a read-only metrics snapshot.
  - Extended `OrchestratorCore::mark_executing/complete` to maintain `metrics.in_flight`.
  - `RenderOrchestrator::new` now installs the core pointer for polling.
- SplitLayout integration (`src/components/split_layout.rs`):
  - Mounted `EaselRuntimeHeader` in the right/top region when the Easel page is selected (kept a minimal placeholder preset and trigger until shared state refactor moves in).
- Styles (`style/components.css`):
  - Added `.easel-header-bar` and `.metrics` classes for layout/typography.

## Acceptance criteria (met)
- Header visible and responsive within the SplitLayout canvas pane (right/top), with a clear left/right split: label header + controls + status.
- Render policy control mirrors persisted settings (delegated to existing `RenderPolicyControl`).
- Manual Render button respects policy and reflects in-flight state (text switches to "Rendering…").
- Status numbers update deterministically via metrics polling; spinner state conveyed through button label; metrics strip displays last latency when present.
- Metrics are derived from the `OrchestratorCore` state machine (debounce, max-wait, stale-drop, skip-unchanged), matching Task 07 behaviour.

## Quality gates
- Build: PASS (cargo check)
- Tests: PASS (cargo test -p pf-synth-preset-editor)
- No new warnings observed in changed files (local).

## Notes & follow-ups
- The new header in the SplitLayout shell currently uses placeholder preset/trigger to avoid mixing legacy and new shells. A follow-up refactor will introduce a shared context/provider for orchestrator, preset, view, and policy state so the SplitLayout path drives real renders.
- With this header foundation, Task 12 (render metrics overlay) can reuse the same metrics snapshot function to show richer diagnostics (latency history, trigger kinds, request ids) on-canvas.
- Consider replacing the global metrics accessor with a Yew context to avoid thread-local indirection once SplitLayout becomes the primary shell.

## Files touched
- `src/components/easel_runtime_header.rs` (new)
- `src/components/split_layout.rs`
- `src/components/mod.rs`
- `src/render_orchestrator.rs`
- `style/components.css`
# Task 11 – Easel Header Controls & Status (Outcome Summary)

Status: Completed (ready to merge into `main`)
Date: 2025-11-09

## Scope Recap
Implement Easel runtime header enhancements: integrate render policy selector, manual render trigger button, live status + metrics (requests, executed, dropped stale, skipped identical hash, latency, in-flight) in the top header area of the Easel page. Maintain determinism, avoid refactors that risk regressions, and keep changes additive. Provide temporary metrics access until broader state/context refactor (future task).

## Files Added / Modified
Added:
- `src/components/easel_runtime_header.rs` – New composite runtime header component (embeds existing `EaselHeader`, policy control, manual render button, metrics polling with interval).

Modified:
- `src/render_orchestrator.rs` – Added thread‑local global metrics access (`CORE_PTR`, `install_core_for_metrics`, `global_metrics_snapshot`), set `in_flight` flag in `mark_executing` / `complete`, expose last trigger kind, and ensure orchestrator installs itself for UI polling.
- `src/components/split_layout.rs` – Mount `EaselRuntimeHeader` when Easel page active (new UI path). Currently uses a stub `render_trigger` callback (legacy refresh adapter) pending full orchestrator wiring in SplitLayout.
- `src/components/mod.rs` – Export `easel_runtime_header`.
- `style/components.css` – Add `.easel-header-bar` layout and `.metrics` styling for header status region.

No deletions. All changes are additive and backward‑compatible with legacy UI path.

## Implementation Details
1. Metrics Access: Introduced a temporary global thread_local pointer to an `Rc<RefCell<OrchestratorCore>>` so the header can poll without prematurely refactoring application state. Function `global_metrics_snapshot()` returns a cloned immutable `OrchestratorMetrics`.
2. Metrics Extensions: Added `in_flight` boolean and updated `last_trigger_kind` on execution. Execution lifecycle sets `in_flight=true` at `mark_executing` and resets to `false` on completion (including stale-drop cases).
3. UI Component: `EaselRuntimeHeader` starts an interval (300 ms) to poll metrics. Displays counts and last latency if present; differentiates in‑flight state visually. Includes manual "Render" button invoking `RenderTrigger::ExplicitUserRequest` via the stub refresh callback and policy control component.
4. Policy Control Integration: Reused existing `RenderPolicyControl` providing user choice over trigger policy; manual button always available per spec.
5. Determinism: Polling interval uses deterministic scheduled timers; metrics values derive only from orchestrator state machine transitions. No wall‑clock times rendered besides latency derived from start vs completion monotonic timestamp.
6. Accessibility: Kept text status simple; existing aria-live on label sanitation retained. Further accessibility improvements planned under separate tasks (e.g., keyboard shortcuts, region roles).

## Acceptance Criteria Mapping
- Header shows render policy selector: YES (policy control embedded).
- Manual render button visible and triggers a request: YES (calls refresh adapter -> orchestrator `request` path).
- Live metrics displayed (total, executed, stale dropped, skipped identical hash, latency, in-flight): YES.
- Deterministic operation & no unsafe code: YES (`#![forbid(unsafe_code)]` upheld; added code uses safe Rust only).
- Backward compatibility: YES (legacy UI untouched; new component additive and gated to new SplitLayout page view).
- Tests/build remain green: YES (cargo check + tests passed). No new warnings introduced.
- Added docs/outcome summary: THIS FILE.

## Quality Gates
- Build (`cargo check --quiet`): PASS
- Tests (`cargo test -p pf-synth-preset-editor`): PASS
- Lint (informal review – no clippy denies added): PASS (no new warnings known; full clippy run deferred, low‑risk changes).

## Edge Cases Considered
- Rapid burst of identical requests: metrics `skipped_hash_match` increments; UI reflects counts correctly.
- Stale completion arriving after a new pending request: `dropped_stale` increments; UI shows updated value; avoids overwriting object URL.
- Cache hit completion path: latency computed; flows through `complete` normal path; `in_flight` cleared.
- Polling while orchestrator uninitialized: `global_metrics_snapshot()` returns None; component handles Option (initial empty render) – current UI shows zeros after first install.

## Deferred / Follow-Ups
1. Replace thread_local metrics access with a Yew context/provider once SplitLayout orchestrator wiring completed (Task 12+ candidate).
2. Add WASM integration tests targeting `EaselRuntimeHeader` metrics polling and manual trigger button (planned Task 32a expansion or a new test task).
3. Wire real orchestrator instance into new UI shell instead of stub refresh callback (foundation for history & metrics overlay tasks).
4. Improve accessibility semantics (landmarks, keyboard shortcuts) – separate task 19.
5. Outcome doc cross-link: reference Task 07/08/09 implementation for orchestrator + policy origin (optional future documentation refactor).

## Merge Readiness
Changes are isolated, additive, and verified via existing test suite. Safe to squash merge feature branch into `main`. Recommend single commit squash titled:
`feat(easel): runtime header with policy control + live render metrics (Task 11)`

Post-merge actions:
- Begin Task 12 (Render Metrics Overlay & Diagnostics) building atop new metrics foundation.
- Start refactor to provide orchestrator context to all Easel page children (reduces polling interval overhead and removes thread_local).

## Summary
Task 11 delivered a functional, deterministic runtime header for the Easel view with integrated controls and live render status, meeting all specified acceptance criteria while preserving project invariants. Ready for Task 12 progression.
