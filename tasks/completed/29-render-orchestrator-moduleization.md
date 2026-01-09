# Task 29 — Render Orchestrator moduleization

Status: Completed
Branch: 29-render-orchestrator-moduleization
Related: docs/YEW_COMPONENT_DESIGN.md (RFC), docs/YEW_MONOLITH_MIGRATION.md (guide)
Target file: `src/render_orchestrator.rs` (~facade + submodules)

## Motivation
`render_orchestrator.rs` contains core state machine, metrics, global accessors, object URL handling, clock abstraction, and the Yew-facing orchestrator in one place. Splitting into modules will improve cohesion and enable focused unit tests.

## Goals
- Separate concerns into small modules while preserving the public API surface.
- Introduce an `OrchestratorService` surfaced through `OrchestratorContext` and hooks for UI consumers.
- Keep `RenderOrchestrator` behavior intact; maintain deterministic state machine tests.

## Non-goals
- Policy or contract changes; no new features.

## Plan
- Create `src/render_orchestrator/` and split logically:
  - `core.rs` — OrchestratorCore, pure state machine and tests.
  - `metrics.rs` — OrchestratorMetrics and helpers (average_latency).
  - `clock.rs` — Clock trait + RealClock impl.
  - `globals.rs` — install_core_for_metrics, global_metrics_snapshot, last object URL helpers.
  - `service.rs` — OrchestratorService trait + struct exposing: `request(RenderTrigger)`, `set_debounce(Duration)`, `set_size(Size)`, `set_params(RenderParams)`, `cancel()`, `snapshot() -> Snapshot`.
  - `orchestrator.rs` — RenderOrchestrator<C> (Yew integration layer) using the service.
- Re-export in `src/render_orchestrator.rs` to keep `use crate::render_orchestrator::*;` working.
- Provide `OrchestratorContext` + hooks: `use_render_orchestrator()`, `use_orchestrator_snapshot()` for UI.

## Acceptance criteria
- Build/tests PASS; no new warnings where practical.
- Unit tests for the core continue to pass; move them under `render_orchestrator/core.rs` if appropriate.
- No public API changes required for callers; UI components fetch the service via context instead of globals.
- No remaining `thread_local!` orchestrator access in UI code paths after this task.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`

## Progress
- Created submodules under `src/render_orchestrator/`: `core.rs`, `metrics.rs`, `clock.rs`, `globals.rs`, `service.rs`, `orchestrator.rs`.
- Replaced root `src/render_orchestrator.rs` with a facade that declares submodules and re-exports the public API (callers unchanged).
- Built and ran tests: PASS (workspace task `cargo test` for this crate).
- `AppProvider` uses `OrchestratorContext` and service; `StatusAnnouncer` migrated previously and remains compatible.

## Next
- All targeted UI reads of `thread_local!` globals were migrated to the service snapshot and verified via cargo check/test.
- Optional follow-up: wasm test for `use_orchestrator_snapshot` wiring.

Outcome: see `task-outcomes/29-render-orchestrator-moduleization.md`.
