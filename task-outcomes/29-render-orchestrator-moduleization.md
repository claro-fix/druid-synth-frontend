# Task 29 — Render Orchestrator moduleization (Outcome)

Date: 2025-11-18
Branch: 29-render-orchestrator-moduleization

## Summary
- Split the monolithic `src/render_orchestrator.rs` into focused submodules:
  - `render_orchestrator/core.rs` — OrchestratorCore, OrchestratorMetrics, RenderTrigger, should_trigger
  - `render_orchestrator/metrics.rs` — average_latency helper
  - `render_orchestrator/clock.rs` — Clock trait + RealClock
  - `render_orchestrator/globals.rs` — temporary global install + last object URL (kept for internal compat)
  - `render_orchestrator/service.rs` — Snapshot, OrchestratorService, OrchestratorContext, hooks, OrchestratorServiceRc
  - `render_orchestrator/orchestrator.rs` — RenderOrchestrator (Yew integration)
- Replaced the root `src/render_orchestrator.rs` with a facade that declares modules and re-exports the public surface, preserving all existing import paths for callers and tests.
- Removed UI dependencies on thread_local orchestrator globals in favor of the new service snapshot via context.

## User visible changes
- None intended. The module split is internal. UI retains the same behavior, now reading orchestrator state via context.

## Files touched (selected)
- New: `src/render_orchestrator/{core,metrics,clock,globals,service,orchestrator}.rs`
- Updated: `src/render_orchestrator.rs` (facade re-exports)
- UI updated to consume service snapshot:
  - `src/components/status_announcer.rs`
  - `src/components/render_metrics_overlay.rs`
  - `src/components/notification_boundary.rs`
  - `src/components/activations_grid.rs`
  - `src/components/render_controls.rs`
  - `src/components/split_layout.rs`
  - `src/components/settings_panel.rs`

## Acceptance criteria
- Build/tests PASS; no new warnings where practical. Verified via cargo check/test: PASS.
- Core unit tests pass (unchanged behavior). PASS.
- Public API preserved for callers via root re-exports. PASS.
- No remaining thread_local orchestrator access in UI code paths. PASS (UI now reads from service context).

## Notes / Follow-ups
- Internals still set the global last object URL for transitional compatibility; UI no longer reads it. We can retire the globals in a later task once all internal usage is removed.
- Optional: add a wasm test for `use_orchestrator_snapshot` wiring.

## Verification
- Ran cargo check and cargo test for the editor crate; both succeeded.