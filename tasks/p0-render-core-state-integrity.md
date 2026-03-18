# P0 - Render Core State Integrity
Status: planned
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.3-Codex)
Related: docs/RFC_RENDER_REQUEST.md -> Approved Delivery Roadmap (P0 Stub 1); AGENTS.md -> Render orchestration contract; TASK_OPENING_CLOSING_WORKFLOW.md -> execution protocol
Depends on: none

Branch: p0-render-core-state-integrity
Task file: tasks/p0-render-core-state-integrity.md
Outcome file (on completion): task-outcomes/p0-render-core-state-integrity.md
Next:
- Trace and list all orchestrator request completion paths and classify each as accepted, stale, superseded, or error.
- Patch lifecycle handling so every branch that exits a request path performs deterministic completion bookkeeping exactly once.
- Add regression tests covering early-return and stale/superseded scenarios in orchestrator state transitions.
- Validate no regression in render acceptance semantics and no stuck in-flight or loading state under rapid interaction bursts.

## Purpose
Eliminate lifecycle integrity gaps in frontend render orchestration so request state cannot become internally inconsistent under fast, overlapping, or failing render flows. The intended outcome is deterministic and auditable request bookkeeping across success, cache-hit, stale-response, validation-short-circuit, and backend-error branches.

## Scope
- In-scope: `src/render_orchestrator/orchestrator.rs`, `src/render_orchestrator/core.rs`, `src/render_orchestrator/service.rs`, and closely related orchestrator tests.
- In-scope: Completion semantics for `in_flight_req_id`, request-id monotonicity, `metrics.in_flight`, and last accepted render hash behavior.
- In-scope: Refactors that extract pure completion helpers if required for correctness and testability.
- Out-of-scope: Backend route-level concurrency changes (covered by separate P0 task).
- Out-of-scope: Trigger-site dedupe and debounce ownership consolidation (covered by P1 task).
- Out-of-scope: New wasm-bindgen test requirements in this phase.

## Assumptions & constraints
- Assumption: The orchestrator contract remains latest-wins, with stale responses ignored and metrics preserving diagnostics.
- Assumption: Existing UI integration expects stable `Snapshot.loading` semantics derived from orchestrator metrics.
- Constraint: No endpoint contract or JSON payload shape changes.
- Constraint: Keep deterministic behavior; no wall-clock dependent branching in acceptance logic.
- Constraint: Changes should be narrowly scoped to render lifecycle integrity, not broad architecture rewrites.

## Invariants & contracts
- Determinism: For identical request sequences, completion outcomes and final state must be identical across runs.
- Performance budget: No meaningful increase in per-request allocation pressure; lifecycle checks should remain constant-time per event.
- Error handling: Every exit path records a terminal lifecycle outcome (`Accepted`, `SupersededByPending`, `StaleRequestId`, or `NoInFlight`) without silent drops.
- Public API surface: No external API changes; internal helper extraction is allowed.

## Deliverables
- Code:
	- Update lifecycle and completion handling in `src/render_orchestrator/orchestrator.rs`.
	- Strengthen state transition correctness in `src/render_orchestrator/core.rs`.
	- Ensure `Snapshot` loading/error projections remain coherent in `src/render_orchestrator/service.rs`.
- Tests:
	- Add unit tests for every terminal path in core/orchestrator lifecycle.
	- Add targeted regression tests for previous failure modes (early return, stale completion, superseded in-flight).
- Docs:
	- Update `docs/RFC_RENDER_REQUEST.md` if behavior-level lifecycle semantics become sharper or renamed.
	- Add release note line in `CHANGELOG.md` under Unreleased.

## Acceptance (verifier checklist)
- [ ] Every request execution path triggers exactly one completion bookkeeping call before returning.
- [ ] `metrics.in_flight` and `Snapshot.loading` cannot remain stuck true after terminal paths.
- [ ] `last_render_hash` only updates on accepted completions and never on stale/superseded paths.
- [ ] Request id progression remains monotonic and stale id handling increments stale/drop diagnostics correctly.
- [ ] A11y: N/A (no direct UI surface change).
- [ ] Deterministic outputs unchanged except intended lifecycle correctness.
- [ ] No new console warnings/errors during normal render interaction flow.

## Tasks
- [ ] Build a lifecycle matrix for all `request -> schedule -> execute -> complete` branches in orchestrator.
- [ ] Normalize completion handling through one internal helper path to eliminate branch-local divergence.
- [ ] Enforce single terminal bookkeeping event per execution attempt.
- [ ] Guard stale/superseded branches from mutating accepted-render state (`last_render_hash`, displayed image).
- [ ] Preserve decode-before-swap and cache-hit behavior while fixing bookkeeping order.
- [ ] Add targeted unit tests for edge exits and metrics transitions.
- [ ] Run full frontend and workspace tests and record gate results.
- [ ] Update RFC and CHANGELOG notes for lifecycle integrity behavior.

## Tests
- Unit:
	- `complete_returns_superseded_when_pending_exists` - proves superseded path clears in-flight and avoids accepted-state mutation.
	- `stale_request_id_does_not_mutate_last_render_hash` - proves stale completion cannot commit final state.
	- `early_return_paths_clear_loading_semantics` - proves no branch leaks in-flight/loading.
	- `accepted_completion_updates_latency_window_only_on_accept` - proves metrics integrity.
- Integration/WASM (if UI/async):
	- Not required in this phase by approved test policy.
- Benches (optional, hot paths):
	- Optional microbench for `complete()` if branch complexity increases measurably.

## Edge cases
- Cache hit completes before backend path starts - expected: accepted completion with no in-flight leak.
- Validation short-circuit (empty/all-zero activation vector) - expected: deterministic terminal bookkeeping and cleared loading.
- Backend error after retries - expected: error captured, completion recorded, no accepted hash mutation.
- Rapid burst where request N+1 supersedes N - expected: N completes as superseded, N+1 can still commit accepted state.

## Quality gates (to be filled before merge)
- Build: `cargo check --quiet` - PENDING
- Examples (only when touched): `cargo check --quiet --examples` - PENDING
- Tests: `cargo test --quiet` - PENDING
- Lint: clippy new warnings? - PENDING (document any allow with TODO)

## Risks & mitigations
- Risk: Over-correction could suppress legitimate accepted completion updates.
	- Mitigation: Add explicit accepted-path assertions and stale/superseded negative assertions.
- Risk: Hidden coupling to UI loading indicator semantics.
	- Mitigation: Validate `Snapshot` projection behavior in service-level tests.
- Risk: Multiple async exits still race.
	- Mitigation: Centralize completion helper and assert id ownership before accepted-state mutation.

## Rollback / roll-forward
- Rollback: Revert orchestrator/core lifecycle edits and restore prior completion flow.
- Roll-forward: Add finer-grained lifecycle tracing or a lightweight debug metric if post-merge anomalies appear.

## Docs impact
- README.md - none expected.
- docs/RFC_RENDER_REQUEST.md - update lifecycle semantics and references if control flow changes materially.
- CHANGELOG.md - Unreleased: "Hardened render orchestrator lifecycle bookkeeping to prevent stuck in-flight/loading states."

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task Next cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

