# Task 31 — AppProvider & OrchestratorService

Status: Proposed
Branch: 31-app-provider-and-orchestrator-service
Related: docs/YEW_COMPONENT_DESIGN.md (RFC: Providers/Services), docs/YEW_MONOLITH_MIGRATION.md
Targets: `src/lib.rs` (root app), `src/render_orchestrator.rs` (context), `src/components/*` (call sites)

## Motivation
Establish a first-class Provider/Service pattern for app-wide orchestration. Replace ad-hoc globals (`thread_local!`) with typed contexts and hooks. This enables safer composition, easier testing, and deterministic render orchestration.

## Goals
- Introduce `AppProvider` that composes Settings and Orchestrator contexts.
- Define `OrchestratorService` with a minimal API and a `Snapshot` read model.
- Provide hooks: `use_render_orchestrator()` and `use_orchestrator_snapshot()`.
- Migrate select call sites off globals without behavior drift.

## Non-goals
- No visual or UX changes. No policy changes to debounce/retry.

## Plan (phased; green-between-steps)
1) Service contract
   - Add `render_orchestrator::service` module with `OrchestratorService` trait and impl.
   - Define `Snapshot` (copy/clone of read-only state used by UI) and conversions from core state.

2) Context & hooks
   - Add `OrchestratorContext` provider and hooks in `render_orchestrator` mod:
     - `use_render_orchestrator() -> Rc<OrchestratorService>`
     - `use_orchestrator_snapshot() -> UseStateHandle<Snapshot>` (subscribe with minimal updates).

3) AppProvider
   - Create `AppProvider` component in `src/lib.rs` (or `src/app_provider.rs`) composing:
     - existing `SettingsProvider`
     - new `OrchestratorProvider`
   - Export a single `<AppProvider>{ children }</AppProvider>` shell for the app root.

4) Migration pilot
   - Replace one or two UI call sites (e.g., SplitLayout init path) to retrieve orchestrator via context.
   - Leave existing globals in place for now; mark deprecated with TODO and link to this task file.

## Acceptance criteria
- Build/tests PASS; no behavior drift observed in existing tests.
- `OrchestratorService` and `Snapshot` documented in RFC with pointers from code.
- `AppProvider` exists and wraps the app root; minimal consumers use `use_render_orchestrator()`.
- No new `thread_local!` usages introduced; existing ones annotated with TODO for removal in Task 29/27 follow-ups.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md` (Providers & Services)
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`

## Next steps (after approval)
- Create branch; implement service/context/provider; update minimal call sites; run tests.

---

## Strategy for approval (required by governance)

Minimal contract
- Inputs:
   - Render triggers (enum), debounce/max-wait settings, current preset/size/params, include_label, activations/muted vectors.
   - UI consumers only call OrchestratorService methods; no internal core access.
- Outputs:
   - `Snapshot` (immutable, cloneable): fields needed by UI (loading, object_url, metrics totals, last error, in_flight, average latency computed helper).
   - Optional callback for `on_execute(RenderArgs)` preserved.
- Errors:
   - Service surfaces request errors via snapshot.last_error_message and sets loading=false; no panics.
- Success criteria:
   - Existing UI continues to work (SplitLayout, StatusAnnouncer) with context injection; tests green; no thread_local growth.

Files to change/add
- `src/render_orchestrator.rs`: add `service` module section (trait + impl + Snapshot struct) and context/hook definitions.
- `src/lib.rs`: add `OrchestratorProvider` usage inside app shell (wrapped by new `AppProvider`), behind minimal compile guards if needed.
- Optional new file: `src/app_provider.rs` if `lib.rs` gets too large; re-export `<AppProvider>`.

Tests first
- Unit: snapshot average latency helper; context/hook round-trip (native test with dummy provider); service API happy path (mock core).
- Edge: no-orchestrator-in-context returns None or panics with clear message (decide deterministic behavior; prefer assert on missing provider in debug).

Risks
- Hook re-renders if snapshot updates too frequently; mitigate by minimal field set + memoized subscription.
- WASM vs native timing differences; use trait Clock abstraction where needed; keep tests on pure parts.
- Incremental migration: globals still exist; ensure no double-driving state.

Rollback
- If context wiring causes regressions, flip consumers back to old global access by feature gate; keep service code behind non-breaking export.

Edge cases to verify
- Persistence off (no storage side effects)
- Zero-length activations (or all muted) still renders determinstically
- Debounce changes recompute max-wait; snapshot reflects metrics correctly

