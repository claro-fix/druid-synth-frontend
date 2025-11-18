# Task 29 — Render Orchestrator moduleization

Status: Proposed
Branch: 29-render-orchestrator-moduleization
Related: docs/YEW_COMPONENT_DESIGN.md (RFC), docs/YEW_MONOLITH_MIGRATION.md (guide)
Target file: `src/render_orchestrator.rs` (~783 LOC)

## Motivation
`render_orchestrator.rs` contains core state machine, metrics, global accessors, object URL handling, clock abstraction, and the Yew-facing orchestrator in one place. Splitting into modules will improve cohesion and enable focused unit tests.

## Goals
- Separate concerns into small modules while preserving the public API surface.
- Keep `RenderOrchestrator` behavior intact; maintain deterministic state machine tests.

## Non-goals
- Policy or contract changes; no new features.

## Plan
- Create `src/render_orchestrator/` and split logically:
  - `core.rs` — OrchestratorCore, pure state machine and tests.
  - `metrics.rs` — OrchestratorMetrics and helpers (average_latency).
  - `clock.rs` — Clock trait + RealClock impl.
  - `globals.rs` — install_core_for_metrics, global_metrics_snapshot, last object URL helpers.
  - `orchestrator.rs` — RenderOrchestrator<C> (Yew integration layer).
- Re-export in `src/render_orchestrator.rs` to keep `use crate::render_orchestrator::*;` working.

## Acceptance criteria
- Build/tests PASS; no new warnings where practical.
- Unit tests for the core continue to pass; move them under `render_orchestrator/core.rs` if appropriate.
- No public API changes required for callers.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`

## Next steps (after approval)
- Create branch; carve modules with re-exports; run targeted tests; ensure no behavior drift.
