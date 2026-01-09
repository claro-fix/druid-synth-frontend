# 31 — AppProvider & OrchestratorService — Outcome

Status: completed

Summary
- Introduced Provider/Service pattern for render orchestration and wired a minimal consumer.
- Added `AppProvider` composing `SettingsProvider` and `OrchestratorContext` (gated to wasm32).
- Defined `OrchestratorService` trait, `Snapshot` read model, and hooks (`use_render_orchestrator`, `use_orchestrator_snapshot`).
- Implemented `OrchestratorServiceRc` delegating to existing `RenderOrchestrator` with no behavior change.
- Migrated `StatusAnnouncer` to prefer the service snapshot with a deterministic fallback to global metrics.

Changes (high level)
- `src/render_orchestrator.rs`: Service trait, Snapshot, Context, hooks, Rc adapter; PartialEq fixes.
- `src/app_provider.rs`: New component providing settings + orchestrator context.
- `src/lib.rs`: Wrapped shell in `<AppProvider>`.
- `src/components/status_announcer.rs`: Consumer migration to service snapshot.
- `tasks/31-app-provider-and-orchestrator-service.md`: Strategy for approval section.

Tests
- Followed mandatory test-until-green loop after each substantive change.
- cargo check — PASS
- cargo test (workspace) — PASS

Quality gates at completion
- Build: PASS
- Tests: PASS
- Lint: no new warnings in edited files (backend emitted an unrelated dead_code warning; unchanged in this task).

Risks / mitigations
- Hook misuse in interval closures fixed by acquiring service at component top level.
- wasm32-only provider to avoid native timing/JS deps during tests.

Follow-ups
- Task 29: module-ize orchestrator into submodules and remove remaining thread_local UI access.
- Task 27: consume the context in SplitLayout after Task 29 solidifies the surface.
