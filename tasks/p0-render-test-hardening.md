# P0 - Render Test Hardening
Status: planned
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.3-Codex)
Related: docs/RFC_RENDER_REQUEST.md -> Approved Delivery Roadmap (P0 Stub 2); AGENTS.md -> Quality gates; TASK_OPENING_CLOSING_WORKFLOW.md -> validation requirements
Depends on: p0-render-core-state-integrity.md, p0-backend-concurrency-gate-and-queue-monitor.md

Branch: p0-render-test-hardening
Task file: tasks/p0-render-test-hardening.md
Outcome file (on completion): task-outcomes/p0-render-test-hardening.md
Next:
- Derive a lifecycle risk matrix from RFC gotchas and map each risk to at least one deterministic test case.
- Expand backend `/api/render_doc` tests to include queue-gate and monitor behavior introduced by P0 concurrency task.
- Add frontend `cargo test` coverage for orchestrator state invariants and dispatch policy behavior under bursty inputs.
- Remove duplicate or redundant tests after expansion so the suite remains fast and maintainable.

## Purpose
Increase confidence in render reliability by converting known lifecycle and concurrency failure modes into stable, deterministic regression tests in the currently approved environments. This task institutionalizes guardrails so future changes cannot silently reintroduce stale-state, over-concurrency, or dispatch-policy regressions.

## Scope
- In-scope: Backend integration tests around `pf-synth-backend/tests/render_doc_api.rs` and related helper fixtures.
- In-scope: Frontend Rust tests around `src/render_orchestrator/core.rs`, `src/render_orchestrator/orchestrator.rs`, and `src/render_dispatcher.rs`.
- In-scope: Test updates tied to P0 lifecycle integrity and backend concurrency gate behavior.
- Out-of-scope: New wasm-bindgen tests in this phase.
- Out-of-scope: Browser E2E harness expansion.
- Out-of-scope: Non-render domains unrelated to request lifecycle and queue control.

## Assumptions & constraints
- Assumption: Existing test harnesses remain the authority for CI acceptance (`cargo test`), with wasm tests non-authoritative for this milestone.
- Assumption: Queue monitor endpoint and backend semaphore gate are implemented in sibling P0 task before final gate closure.
- Constraint: Keep tests deterministic and independent of wall-clock jitter where possible.
- Constraint: Avoid introducing long-running tests that materially regress total test runtime.
- Constraint: New tests should fail with clear diagnostics and not rely on external services.

## Invariants & contracts
- Determinism: Repeated test runs produce identical pass/fail outcomes and stable assertions.
- Performance budget: Added tests should preserve practical local execution time for `cargo test`.
- Error handling: Tests must validate both success and failure contracts for render request lifecycle.
- Public API surface: No production API additions required; tests may validate newly approved queue monitor endpoint fields.

## Deliverables
- Code:
	- Extend backend render API tests in `pf-synth-backend/tests/render_doc_api.rs`.
	- Add or strengthen frontend tests in `src/render_orchestrator/core.rs`, `src/render_orchestrator/orchestrator.rs`, and `src/render_dispatcher.rs`.
- Tests:
	- Lifecycle success/failure/stale/superseded coverage for frontend orchestrator state.
	- Backend queue gate behavior and monitor endpoint payload contract.
- Docs:
	- Update `docs/RFC_RENDER_REQUEST.md` test/validation notes if coverage scope changes.
	- Add `CHANGELOG.md` Unreleased line for reliability test hardening.

## Acceptance (verifier checklist)
- [ ] Frontend `cargo test` includes explicit regression tests for lifecycle bookkeeping invariants.
- [ ] Backend tests verify queue gating does not exceed configured concurrency.
- [ ] Backend tests verify queue monitor endpoint shape and field semantics.
- [ ] Negative-path render tests remain covered (invalid payload, oversize, empty document, render failure/timeout).
- [ ] A11y: N/A (no UI interaction surface added).
- [ ] No flaky test behavior observed across multiple local runs.
- [ ] No wasm test expansion is required for this milestone.

## Tasks
- [ ] Create a test inventory table mapping each RFC gotcha to frontend/backend test ownership.
- [ ] Add frontend core tests for accepted/stale/superseded/no-in-flight completion outcomes.
- [ ] Add frontend dispatcher tests for policy blocking, explicit trigger bypass, and event-to-trigger mapping.
- [ ] Add backend tests for semaphore gate saturation behavior and monitor endpoint response.
- [ ] Add backend tests for queue counters under mixed success/timeout/error job outcomes.
- [ ] Ensure all newly added tests use deterministic fixtures and avoid racey timing assumptions.
- [ ] Run `cargo test` for workspace and package-level slices to validate signal quality.
- [ ] Document coverage additions in RFC and changelog.

## Tests
- Unit:
	- `core_completion_outcomes_matrix` - proves all completion outcomes and state transitions.
	- `dispatcher_manual_policy_blocks_auto_but_allows_explicit` - proves policy contract.
	- `orchestrator_does_not_commit_state_for_stale_responses` - proves latest-wins behavior.
- Integration/WASM (if UI/async):
	- No new wasm tests in this phase.
- Backend integration:
	- `render_doc_queue_gate_enforces_max_concurrency` - proves bounded active jobs.
	- `render_queue_endpoint_reports_active_and_queued` - validates monitor contract.
	- `render_doc_queue_metrics_recover_after_failure` - proves counters reconcile on error/timeout.
- Benches (optional, hot paths):
	- None planned.

## Edge cases
- Burst traffic where many requests queue then fail fast - expected: counters reconcile to zero active and zero queued after completion.
- Timeout while queued vs timeout while rendering - expected: deterministic error semantics and counter cleanup.
- Manual render policy enabled with auto event traffic - expected: auto requests blocked, explicit requests pass.
- Stale response arrives after newer accepted request - expected: stale response does not mutate displayed state.

## Quality gates (to be filled before merge)
- Build: `cargo check --quiet` - PENDING
- Examples (only when touched): `cargo check --quiet --examples` - PENDING
- Tests: `cargo test --quiet` - PENDING
- Lint: clippy new warnings? - PENDING (document any allow with TODO)

## Risks & mitigations
- Risk: Flaky async tests due to timing assumptions.
	- Mitigation: Use deterministic synchronization points and bounded waits with clear failure messages.
- Risk: Overly coupled tests to implementation details.
	- Mitigation: Assert contracts (state fields and API payloads), not internal private ordering.
- Risk: Runtime increase from heavy integration tests.
	- Mitigation: Keep fixture size small and isolate high-cost tests to minimal cases.

## Rollback / roll-forward
- Rollback: Revert newly introduced test modules/cases if they prove unstable.
- Roll-forward: Split stress-heavy checks into optional suites while retaining core deterministic contract tests in default CI.

## Docs impact
- README.md - none expected.
- docs/RFC_RENDER_REQUEST.md - update validation section if coverage profile shifts.
- CHANGELOG.md - Unreleased: "Expanded deterministic render lifecycle and backend queue-control regression coverage."

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task Next cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

