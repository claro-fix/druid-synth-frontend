# RFC: Render Request Cycle (Frontend → Backend → South North)

Status: Draft for engineering review

Last updated: 2026-03-18

Audience: Technical Product Managers, Principal Engineers, Frontend and Backend owners

Primary intent

1. Provide a standing source of truth for the current render request lifecycle.
2. Document known bottlenecks and failure modes with direct code evidence.
3. Define a prioritized improvement roadmap and operating model for future changes.

Authoritative source policy

This RFC is code-first. Source files are authoritative. Any mismatch between this document and code must be treated as document drift and corrected quickly.

Scope

Included

1. Frontend request creation, dedupe, debounce, orchestration, retries, cache, decode, UI loading behavior.
2. Backend request validation, scheduling, timeout semantics, PNG response behavior.
3. South North canvas rendering path used by backend render_doc.

Excluded

1. Preset CRUD except where it influences render lifecycle.
2. Historic docs except as context.

## Executive Summary

The current system has strong render fidelity and good deterministic conventions (split hashes, stable trace expansion order, decode-before-swap), but it is vulnerable to request amplification and backend overwork under fast UI churn.

The highest-impact status quo findings are:

1. Multiple UI surfaces emit render triggers for overlapping causes, causing bursty request patterns.
2. Frontend latest-wins is mostly a UI acceptance policy, not a compute cancellation policy.
3. Backend processes each request via spawn_blocking without explicit per-route concurrency limits.
4. A critical orchestrator edge path sets loading false and returns without calling core completion bookkeeping.

Net effect: stale or superseded requests can still consume frontend main-thread work, network capacity, backend threadpool resources, and South North render CPU.

## Current End-to-End Flow

### 1) UI mutation emits render intent

Render intents are emitted from multiple paths.

1. SplitLayout composition watcher serializes doc and metas and dispatches composition renders after a 250 ms local timer: [src/components/split_layout.rs](src/components/split_layout.rs#L279), [src/components/split_layout.rs](src/components/split_layout.rs#L280), [src/components/split_layout.rs](src/components/split_layout.rs#L315), [src/components/split_layout.rs](src/components/split_layout.rs#L318).
2. SplitLayout separately emits on activation and mute hash changes: [src/components/split_layout.rs](src/components/split_layout.rs#L350), [src/components/split_layout.rs](src/components/split_layout.rs#L381).
3. AppProvider layer operations dispatch composition renders directly: [src/app_provider.rs](src/app_provider.rs#L172), [src/app_provider.rs](src/app_provider.rs#L406), [src/app_provider.rs](src/app_provider.rs#L429), [src/app_provider.rs](src/app_provider.rs#L450), [src/app_provider.rs](src/app_provider.rs#L465).
4. Grid changes are chatty and emit on multiple interactions including input paths: [src/components/activations_grid.rs](src/components/activations_grid.rs#L122), [src/components/activations_grid.rs](src/components/activations_grid.rs#L621), [src/components/activations_grid.rs](src/components/activations_grid.rs#L638), [src/components/activations_grid.rs](src/components/activations_grid.rs#L666), [src/components/activations_grid.rs](src/components/activations_grid.rs#L693), [src/components/activations_grid.rs](src/components/activations_grid.rs#L718), [src/components/activations_grid.rs](src/components/activations_grid.rs#L732).
5. Additional components apply their own 250 ms timers: [src/components/canvas_settings_section.rs](src/components/canvas_settings_section.rs#L128), [src/components/render_scale_section.rs](src/components/render_scale_section.rs#L33), [src/components/growth_updater.rs](src/components/growth_updater.rs#L31).

### 2) Dispatcher converts intent to trigger and applies policy

1. RenderDispatcher maps RenderRequest kind to RenderTrigger and forwards to orchestrator service: [src/render_dispatcher.rs](src/render_dispatcher.rs#L80), [src/render_dispatcher.rs](src/render_dispatcher.rs#L93), [src/render_dispatcher.rs](src/render_dispatcher.rs#L94), [src/render_dispatcher.rs](src/render_dispatcher.rs#L150).
2. Auto requests are blocked only in Manual policy: [src/render_dispatcher.rs](src/render_dispatcher.rs#L101), [src/render_dispatcher.rs](src/render_dispatcher.rs#L106).
3. Default policy is AutoDebounced: [src/persistence.rs](src/persistence.rs#L111), [src/persistence.rs](src/persistence.rs#L115).

### 3) Payload is assembled from document + layer metadata

1. Trace expansion and activation application occur in payload layer: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L174), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L246).
2. Replicator behavior and ordering are deterministic and explicit: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L158), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L195), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L232), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L240).
3. Style mapping includes stroke width clamping and points fill policy: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L205), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L206), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L208).

### 4) Orchestrator computes hashes and schedules execution

1. Pending includes full hash, geometry hash, style hash, and composed cache key: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L132), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L133), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L134), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L135).
2. Cache key composition includes geometry hash, style hash, output size, include_label: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L23), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L24).
3. Explicit requests are set to execute immediately: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L168).
4. Auto requests schedule via timeout callback, which is forgotten and therefore not externally cancelable: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L178), [src/render_orchestrator/clock.rs](src/render_orchestrator/clock.rs#L13).

### 5) Core state machine controls acceptance bookkeeping

1. Core tracks pending_hash, debounce_deadline, in_flight_req_id, last_render_hash: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L48), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L49), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L50).
2. should_execute checks pending plus deadline only: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L70), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L74).
3. mark_executing sets new req_id and marks in_flight true: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L76), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L81), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L84).
4. complete decides accepted vs stale/superseded and updates dropped_stale metrics: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L87), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L90), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L94).

### 6) Frontend cache checks, network call, and retries

1. Decoded cache and URL cache are checked before network call: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L264), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L278), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L336), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L351).
2. Network call is made in spawn_local async path: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L333), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L383).
3. Request endpoint is /api/render_doc: [src/api2/mod.rs](src/api2/mod.rs#L7), [src/api2/mod.rs](src/api2/mod.rs#L36).
4. Retries allow up to 3 attempts total with exponential backoff: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L386), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L389), [src/core.rs](src/core.rs#L505).
5. Payload currently sends square width and height from size.pixels: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L380).

### 7) Backend validation and rendering

1. Route registration: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L57).
2. Validation includes positive dimensions, max size, non-empty document: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L111), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L115), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L119).
3. Every entry activation vector is validated non-empty and not all-zero: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L125), [pf-synth-backend/src/validation.rs](pf-synth-backend/src/validation.rs#L6).
4. Render executes in spawn_blocking and calls South North canvas.render: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L138), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L143), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L148).
5. Timeout wraps join wait: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L166).
6. Runtime uses tokio multi-thread: [pf-synth-backend/Cargo.toml](pf-synth-backend/Cargo.toml#L14).
7. Defaults are render timeout 20s and max render side 5600 px: [pf-synth-backend/src/config.rs](pf-synth-backend/src/config.rs#L25), [pf-synth-backend/src/config.rs](pf-synth-backend/src/config.rs#L26).

### 8) South North underlying render path

1. Canvas render loops entries and composes layers: [south_north/src/canvas.rs](south_north/src/canvas.rs#L287), [south_north/src/canvas.rs](south_north/src/canvas.rs#L305), [south_north/src/canvas.rs](south_north/src/canvas.rs#L338).
2. Autoscaling path samples geometry when r_scale is not preset: [south_north/src/canvas.rs](south_north/src/canvas.rs#L314).
3. Path and points modes branch into separate generation paths: [south_north/src/canvas.rs](south_north/src/canvas.rs#L456), [south_north/src/canvas.rs](south_north/src/canvas.rs#L489), [south_north/src/canvas.rs](south_north/src/canvas.rs#L523).
4. Fill path can perform additional radial raster work: [south_north/src/canvas.rs](south_north/src/canvas.rs#L493), [south_north/src/canvas.rs](south_north/src/canvas.rs#L502), [south_north/src/canvas.rs](south_north/src/canvas.rs#L510).

## Current Concurrency and State Semantics

Frontend

1. Orchestrator loading state presented to UI is derived from metrics.in_flight, not network cancellation state: [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs#L118), [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs#L120).
2. If service borrow_mut fails, a request is dropped and only logged: [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs#L104), [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs#L106).
3. SplitLayout and render/export controls disable actions while loading: [src/components/split_layout.rs](src/components/split_layout.rs#L134), [src/components/split_layout.rs](src/components/split_layout.rs#L1086), [src/components/render_export_cluster.rs](src/components/render_export_cluster.rs#L106).
4. Canvas overlay does not block pointer events, so apparent lock is usually prolonged loading/jank, not intentional modal lock: [style/components/canvas.css](style/components/canvas.css#L4).

Backend

1. Router currently applies trace, trace-id middleware, and cors layers: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L64), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L65), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L66).
2. No explicit per-route render concurrency limiter appears in route layering.

## Confirmed Gotchas and Risks

Severity legend

1. Critical: Can produce lock-like behavior or sustained capacity waste.
2. High: Repeatedly degrades latency and throughput.
3. Medium: Harms predictability, observability, or operator confidence.

### G1 Critical: all-zero early return misses completion bookkeeping

Symptom

Request path returns early when any entry has empty or all-zero activation vectors.

Evidence

1. Guard path exits after loading false: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L369), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L374).
2. No core.complete call in that branch.

Impact

Core in_flight_req_id and acceptance counters can become inconsistent with visible loading state.

### G2 Critical: stale request compute still runs

Symptom

Latest-wins applies to acceptance into UI state, but previously launched backend work still consumes resources.

Evidence

1. New executions can be launched while work has already been launched, because should_execute does not gate on in_flight_req_id: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L70), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L74).
2. mark_executing assigns new req_id: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L81).
3. Backend call is async launched via spawn_local per execute: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L333).
4. Backend computes each accepted request in spawn_blocking: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L138).

Impact

CPU, threadpool, and network usage can be consumed by requests no longer valuable to UI.

### G3 High: trigger amplification across layers

Symptom

Single logical user actions can produce multiple render intents.

Evidence

1. AppProvider direct dispatch and SplitLayout composition watcher both fire: [src/app_provider.rs](src/app_provider.rs#L172), [src/components/split_layout.rs](src/components/split_layout.rs#L318).
2. Additional independent emitters from activation/mute watchers and control-local timers: [src/components/split_layout.rs](src/components/split_layout.rs#L350), [src/components/split_layout.rs](src/components/split_layout.rs#L381), [src/components/canvas_settings_section.rs](src/components/canvas_settings_section.rs#L129), [src/components/render_scale_section.rs](src/components/render_scale_section.rs#L34), [src/components/growth_updater.rs](src/components/growth_updater.rs#L32).
3. Grid on_change emit frequency is high: [src/components/activations_grid.rs](src/components/activations_grid.rs#L621), [src/components/activations_grid.rs](src/components/activations_grid.rs#L638), [src/components/activations_grid.rs](src/components/activations_grid.rs#L666).

Impact

Request bursts and avoidable debounced queue churn.

### G4 High: timeout does not imply render work cancellation

Symptom

Timeout returns to client but does not guarantee underlying blocking render work stopped.

Evidence

1. Timeout wraps join wait over spawn_blocking: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L138), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L166).

Impact

Timed-out requests can still consume backend resources and degrade subsequent requests.

### G5 Medium: layered debounce increases perceived latency

Symptom

Component-local 250 ms timers stack with orchestrator debounce default 400 ms.

Evidence

1. Component timers: [src/components/split_layout.rs](src/components/split_layout.rs#L315), [src/components/canvas_settings_section.rs](src/components/canvas_settings_section.rs#L128), [src/components/render_scale_section.rs](src/components/render_scale_section.rs#L33), [src/components/growth_updater.rs](src/components/growth_updater.rs#L31).
2. Orchestrator default debounce: [src/persistence.rs](src/persistence.rs#L144), [src/app_provider.rs](src/app_provider.rs#L138).

Impact

User-perceived latency inflation and harder tuning.

### G6 Medium: frontend main-thread work under rapid edits

Symptom

Frequent serialization and hashing can add jank under continuous edits.

Evidence

1. SplitLayout serializes doc and metas for dependency tracking: [src/components/split_layout.rs](src/components/split_layout.rs#L279), [src/components/split_layout.rs](src/components/split_layout.rs#L280).
2. Hashing pipeline computes multiple hashes per pending payload: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L133), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L134), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L135).

Impact

Main-thread pressure can resemble lockup during heavy change bursts.

## What is Working Well Today

1. Deterministic expansion order and replicator semantics are tested: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L477), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L500), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L701), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L729).
2. Hash separation for geometry versus style supports better cache semantics: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L111), [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs#L135).
3. Decode-before-swap avoids partial image transitions: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L426), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L427).
4. Object URL revocation on eviction is implemented: [src/lib.rs](src/lib.rs#L169), [src/lib.rs](src/lib.rs#L190), [src/lib.rs](src/lib.rs#L263), [src/lib.rs](src/lib.rs#L283).
5. LRU capacities are explicit and configurable in code location for review: [src/app_provider.rs](src/app_provider.rs#L85), [src/app_provider.rs](src/app_provider.rs#L86).

## Approved Delivery Roadmap (Task-File Stubs)

This section replaces the prior generic P0 through P3 list. It defines the concrete task-file stubs that should be created and executed next. This RFC remains the epic-level umbrella.

### Explicit architecture choice for backend concurrency control

Chosen path

Use a backend in-handler semaphore gate plus a small self-hosted queue monitor endpoint.

Why this path over layer-only route limits

1. Current backend does not expose queue depth or active render counts, and route-layer limits alone do not provide easy queue introspection for operators: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L64), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L66).
2. A semaphore held in app state enables both control and observability in one place.
3. This is straightforward, conventional, self-hosted, and does not require external services.

Conventional implementation strategy

1. Add a render semaphore to app state and acquire permit before spawn_blocking work begins.
2. Track active and queued counters via atomics in app state.
3. Add a lightweight endpoint such as api/render_queue returning max_concurrency, active_jobs, queued_jobs.
4. Keep existing timeout behavior for request response while also reporting queue state.
5. Add structured trace lines for queue transitions and render start/finish.

Relevant code anchors for this work

1. Backend route and app state: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L27), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L47).
2. Render spawn path: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L138).
3. Timeout path: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L166).

### P0 Task Group (3 task files)

Task file stub 1

1. File: tasks/p0-render-core-state-integrity.md
2. Delivery goal: Fix render-core state invariants so all exit paths complete bookkeeping.
3. Scope:
1. Ensure all early-return branches in orchestrator execute completion bookkeeping.
2. Preserve consistent in_flight and request-id transitions.
4. Acceptance:
1. No branch exits execute path without deterministic completion update.
2. Loading and in_flight semantics stay consistent in snapshots.
5. Primary code touchpoints: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L369), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L87), [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs#L118).
6. Delivery status:
1. Completed on 2026-03-18.
2. Implemented deterministic completion on previously uncovered exit paths and added core completion-outcome regression coverage.

Task file stub 2

1. File: tasks/p0-render-test-hardening.md
2. Delivery goal: Add regression tests for the render request lifecycle in approved test environments.
3. Scope:
1. Backend unit and integration coverage for render_doc failure and success transitions.
2. Frontend cargo test coverage for core/orchestrator invariants.
4. Test policy decision:
1. Frontend coverage uses cargo test in this phase.
2. No new wasm test requirement in this phase.
5. Primary code touchpoints: [pf-synth-backend/tests/render_doc_api.rs](pf-synth-backend/tests/render_doc_api.rs), [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs).

Task file stub 3

1. File: tasks/p0-backend-concurrency-gate-and-queue-monitor.md
2. Delivery goal: Enforce bounded backend render concurrency and provide local queue visibility.
3. Scope:
1. Introduce semaphore gate in backend render path.
2. Add queue monitor endpoint with active and queued counts.
3. Add basic structured logging around queue and render lifecycle.
4. Acceptance:
1. Concurrent render jobs do not exceed configured max.
2. Queue monitor endpoint is available and returns stable fields.
3. No external service dependency is introduced.
5. Primary code touchpoints: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L57), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L138), [pf-synth-backend/src/main.rs](pf-synth-backend/src/main.rs#L17).
6. Delivery status:
1. Completed on 2026-03-18.
2. Added semaphore-gated backend render admission, queue monitor endpoint, and deterministic timeout/panic recovery coverage.

### P1 Task Group (2 task files, same vector)

Task file stub 4

1. File: tasks/p1-render-trigger-site-unification.md
2. Delivery goal: Remove duplicate render trigger sites and establish one authority path.
3. Scope:
1. Inventory and consolidate overlapping dispatch points in app provider and split layout.
2. Keep one canonical emission path per cause category.
4. Acceptance:
1. Trigger duplication is reduced and measurable.
2. Equivalent user interactions produce one semantic dispatch sequence.
5. Primary code touchpoints: [src/app_provider.rs](src/app_provider.rs#L172), [src/components/split_layout.rs](src/components/split_layout.rs#L318), [src/render_dispatcher.rs](src/render_dispatcher.rs#L80).

Task file stub 5

1. File: tasks/p1-debounce-ownership-and-dedupe.md
2. Delivery goal: Define a single debounce owner and remove layered local timers that duplicate behavior.
3. Scope:
1. Move to a consistent debounce control model.
2. Retire component-local debounce where redundant.
3. Keep policy visibility in UI status line.
4. Acceptance:
1. Debounce configuration is centrally governed.
2. Render responsiveness is stable without double-debounce drift.
5. Primary code touchpoints: [src/persistence.rs](src/persistence.rs#L143), [src/app_provider.rs](src/app_provider.rs#L138), [src/components/canvas_settings_section.rs](src/components/canvas_settings_section.rs#L128), [src/components/render_scale_section.rs](src/components/render_scale_section.rs#L33), [src/components/growth_updater.rs](src/components/growth_updater.rs#L31).

Execution notes for P1 grouping

1. If delivery bandwidth is tight, stubs 4 and 5 can be merged into one task file for a single unified dedupe-and-unification delivery.
2. Preferred default is two files for cleaner review and rollback boundaries.

## Proposal Roadmap (Deferred or not yet approved)

No new task files are created from this section until explicit approval.

### P2 candidate proposals (no task file yet)

1. Cooperative cancel checks in backend render execution.
2. Layer-progress instrumentation for long-running multi-layer renders.
3. Large-canvas and high-layer-count guardrails, including queue-aware admission behavior.

Design focus from current feedback

1. Prioritize long-running scenarios that correlate with high layer counts or very large render dimensions.
2. Prefer simple, self-hosted mechanisms over complex distributed control systems.
3. Keep cancellation optional until queue control and trigger unification outcomes are measured.

### P3 prior ideas currently not approved

1. Preview/final path separation is deferred.
2. Adaptive scheduling is deferred.
3. Operator dashboards are deferred.

## Validation and Local Monitoring Guidance

Validation gates for approved tasks

1. Backend: cargo test coverage additions for render_doc and queue controls.
2. Frontend: cargo test coverage additions for orchestrator and dispatch invariants.
3. No wasm-test expansion is required for this phase.

Self-hosted monitoring baseline

1. Keep api/limits available for render bounds and timeout visibility: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L56), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L76).
2. Add queue monitor endpoint in P0 stub 3 for active and queued render jobs.
3. Keep UI status line policy and debounce transparency: [src/components/render_export_cluster.rs](src/components/render_export_cluster.rs#L39), [src/components/render_export_cluster.rs](src/components/render_export_cluster.rs#L42).

## RFC Maintenance Protocol

Whenever render lifecycle code changes, update this RFC in the same branch.

Required update checklist

1. Update changed flow steps and impacted gotcha sections.
2. Add or adjust file citations to new line locations.
3. Record new metrics and any retirement of old metrics.
4. Include a short release-note summary in task outcome docs.

Minimum files to review per lifecycle change

1. [src/components/split_layout.rs](src/components/split_layout.rs)
2. [src/app_provider.rs](src/app_provider.rs)
3. [src/render_dispatcher.rs](src/render_dispatcher.rs)
4. [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs)
5. [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs)
6. [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs)
7. [src/api2/mod.rs](src/api2/mod.rs)
8. [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs)
9. [pf-synth-backend/src/config.rs](pf-synth-backend/src/config.rs)
10. [south_north/src/canvas.rs](south_north/src/canvas.rs)

## Appendix A: Canonical Request/Response Contract Snapshot

Frontend request shape for render_doc

1. document field containing full CanvasDocument.
2. size field containing width and height.
3. include_label boolean.

Contract evidence

1. [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L365), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L380).
2. [src/api2/mod.rs](src/api2/mod.rs#L27), [src/api2/mod.rs](src/api2/mod.rs#L36).

Backend response behavior

1. Returns image/png on success: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L185).
2. Adds deterministic label text chunk when include_label true: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L158), [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs#L159).
3. Returns structured errors on invalid input, oversize, timeout, render failure: [pf-synth-backend/src/errors.rs](pf-synth-backend/src/errors.rs#L43), [pf-synth-backend/src/errors.rs](pf-synth-backend/src/errors.rs#L58), [pf-synth-backend/src/errors.rs](pf-synth-backend/src/errors.rs#L66).

## Appendix B: Known Open Questions

1. Should stale render work be cancellable end-to-end, or merely deprioritized?
2. Should we enforce strict single-flight per document scope or allow bounded parallel lanes?
3. Should component-level debounce be eliminated entirely in favor of orchestrator-only policy?
4. Should backend accept rectangular request dimensions from frontend directly where UI already tracks width and height independently?

