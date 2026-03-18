# P0 - Backend Concurrency Gate And Queue Monitor
Status: planned
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.3-Codex)
Related: docs/RFC_RENDER_REQUEST.md -> Approved Delivery Roadmap (P0 Stub 3); AGENTS.md -> API stability + determinism; TASK_OPENING_CLOSING_WORKFLOW.md -> task delivery protocol
Depends on: none

Branch: p0-backend-concurrency-gate-and-queue-monitor
Task file: tasks/p0-backend-concurrency-gate-and-queue-monitor.md
Outcome file (on completion): task-outcomes/p0-backend-concurrency-gate-and-queue-monitor.md
Next:
- Add backend app-state concurrency controls (semaphore + atomic counters) and wire them into `/api/render_doc` execution path.
- Add a small self-hosted monitor route exposing queue and active-job state.
- Add structured tracing for queue enter, permit acquire, render start, render complete, and terminal error paths.
- Add deterministic tests that validate max concurrency enforcement and queue counter reconciliation.

## Purpose
Introduce bounded, observable backend render concurrency to prevent unbounded `spawn_blocking` pressure under burst traffic and to provide operational clarity when users perceive render stalls. The intended outcome is a simple, conventional, self-hosted control plane that enforces max concurrent jobs and reports active/queued state without external dependencies.

## Scope
- In-scope: `pf-synth-backend/src/lib.rs` state model, route setup, and `/api/render_doc` handler flow.
- In-scope: `pf-synth-backend/src/config.rs` configuration additions for max render concurrency with safe defaults and validation.
- In-scope: New monitor endpoint payload and route registration (for example `/api/render_queue`).
- In-scope: Backend integration tests proving concurrency cap and queue counter correctness.
- Out-of-scope: Distributed queueing, external telemetry services, or cross-process schedulers.
- Out-of-scope: Request cancellation protocol changes to South North render internals in this phase.

## Assumptions & constraints
- Assumption: Existing timeout behavior remains part of contract and must continue to function under queued execution.
- Assumption: The service remains single-process for this phase, so process-local counters are sufficient.
- Constraint: No breaking changes to existing `/api/render_doc` request/response shape.
- Constraint: New monitor endpoint must be low overhead and read-only.
- Constraint: Implementation must be deterministic and avoid deadlocks, permit leaks, or counter drift.

## Invariants & contracts
- Determinism: Admission behavior is deterministic for a given concurrency limit and request arrival pattern.
- Performance budget: Semaphore and atomic accounting overhead must remain negligible relative to render cost.
- Error handling: Counter updates and permit release must occur on all terminal paths (success, timeout, panic, join error, validation failure after queue entry).
- Public API surface: Existing endpoints unchanged; one additive monitor endpoint allowed.

## Deliverables
- Code:
	- Extend backend app state with render semaphore and queue metrics atomics in `pf-synth-backend/src/lib.rs`.
	- Add config knob (for example `MAX_RENDER_CONCURRENCY`) and validation in `pf-synth-backend/src/config.rs`.
	- Add monitor route and payload struct in `pf-synth-backend/src/lib.rs`.
- Tests:
	- Backend integration tests in `pf-synth-backend/tests/render_doc_api.rs` or dedicated queue-monitor test module.
	- Counter reconciliation tests across success and failure paths.
- Docs:
	- Update backend README/config docs if environment variable contract is expanded.
	- Update `docs/RFC_RENDER_REQUEST.md` operational monitoring guidance and acceptance references.
	- Add changelog entry for concurrency control and queue visibility.

## Acceptance (verifier checklist)
- [ ] Active render jobs never exceed configured max concurrency under synthetic concurrent load.
- [ ] Queue monitor endpoint responds with stable fields: `max_concurrency`, `active_jobs`, `queued_jobs`.
- [ ] Queue and active counters return to zero after workload drain (including error/timeout paths).
- [ ] Existing `/api/render_doc` success and error responses remain API-compatible.
- [ ] No external service dependency introduced.
- [ ] Structured trace logs include queue transitions and render lifecycle markers.
- [ ] A11y: N/A (backend-only delivery).

## Tasks
- [ ] Add `max_render_concurrency` config parameter with default and validation.
- [ ] Introduce shared semaphore in app state and acquire permit before entering `spawn_blocking` work.
- [ ] Add atomic counters for queued and active jobs with strict increment/decrement guards.
- [ ] Ensure counter and permit cleanup across all terminal outcomes.
- [ ] Add queue monitor route and JSON body schema.
- [ ] Add trace lines for queued, permit-acquired, render-start, render-finish, timeout, and failure events.
- [ ] Add integration tests for max-concurrency enforcement and monitor payload correctness.
- [ ] Validate behavior under forced timeout and forced panic paths.
- [ ] Update RFC/changelog docs.

## Tests
- Unit:
	- `config_rejects_zero_max_render_concurrency` - validates config guardrails.
	- `queue_metrics_struct_serializes_stable_fields` - validates endpoint payload schema.
- Integration/WASM (if UI/async):
	- N/A.
- Backend integration:
	- `render_doc_respects_max_render_concurrency` - concurrent requests cannot exceed cap.
	- `render_queue_monitor_reports_active_and_queued_during_burst` - monitor fields update in-flight.
	- `render_queue_monitor_recovers_after_timeout_or_panic` - no counter leakage after error paths.
	- `render_doc_contract_unchanged_with_gate_enabled` - existing API behavior remains compatible.
- Benches (optional, hot paths):
	- Optional microbench for queue metric read endpoint overhead.

## Edge cases
- Concurrency set to 1 with high request burst - expected: strictly serialized rendering and growing then draining queue.
- Timeout occurs while active permit held - expected: permit and counters are released correctly.
- Panic in blocking render path - expected: `render_failed` contract preserved and counters reconcile.
- Oversize/invalid payload before queue admission - expected: request rejected without touching queue counters.

## Quality gates (to be filled before merge)
- Build: `cargo check --quiet` - PENDING
- Examples (only when touched): `cargo check --quiet --examples` - PENDING
- Tests: `cargo test --quiet` - PENDING
- Lint: clippy new warnings? - PENDING (document any allow with TODO)

## Risks & mitigations
- Risk: Permit leak or counter mismatch on rare join-error branch.
	- Mitigation: Use scoped guards/RAII for permit and explicit finally-style counter cleanup patterns.
- Risk: Queue endpoint read path adds lock contention.
	- Mitigation: Use atomics for counters and avoid coarse mutexes in read path.
- Risk: Misconfigured concurrency setting harms throughput.
	- Mitigation: Ship safe default and document tuning guidance.

## Rollback / roll-forward
- Rollback: Remove semaphore/counter wiring and monitor route; restore prior direct spawn path.
- Roll-forward: Add optional per-request queue wait metrics or percentile summaries if operator needs increase.

## Docs impact
- README.md - document backend concurrency environment variable and queue monitor endpoint.
- docs/RFC_RENDER_REQUEST.md - mark concurrency strategy delivered and update monitoring guidance.
- CHANGELOG.md - Unreleased: "Added backend render concurrency gate and queue monitor endpoint for local operational visibility."

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task Next cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

