# 66b — MVP wasm test in browser
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: TASK_OPENING_CLOSING_WORKFLOW.md → browser wasm tests
Depends on: 66-improve-wasm-ci

Branch: 66b-mvp-wasm-test
Task file: tasks/66b-mvp-wasm-test.md
Outcome file (on completion): task-outcomes/66b-mvp-wasm-test.md
Next:
- Prototype minimal wasm-bindgen-test browser runner page that loads generated test bundle
- Add a trivial wasm-bindgen browser test (e.g., numeric sanity) to confirm harness wiring
- Document run instructions (trunk/serve_wasm_tests.py) and expected on-page/console output

## Purpose
Provide a minimal, conventional wasm-bindgen browser test that proves the harness runs in Chrome and reports results (pass/fail) using the standard wasm-bindgen-test format. This de-risks the more complex pre-dispatch test by first validating the test runtime setup and HTML runner plumbing.

## Scope
- In-scope: add one simple wasm-bindgen browser test; wire HTML runner to show standard test output; brief doc note.
- Out-of-scope: complex PF synth flows, orchestrator hooks, persistence, backend calls.

## Assumptions & constraints
- Assumption: trunk/serve_wasm_tests.py can serve the generated pkg and HTML runner locally.
- Constraint: use wasm-bindgen-test with browser target; no custom test harness logic beyond minimal DOM hook.

## Invariants & contracts
- Determinism: test uses fixed inputs/outputs; no wall-clock or randomness.
- Performance budget: negligible; single trivial test.
- Error handling: failures surface via wasm-bindgen-test reporter in console and optional DOM status element.
- Public API surface: none (test-only).

## Deliverables
- Code: tests_wasm/<new_test>.rs (e.g., math sanity) and optional HTML runner tweak under tests_wasm/.
- Tests: wasm-bindgen browser test executes in Chrome and reports via wasm-bindgen-test harness.
- Docs: short note in tasks/66b-mvp-wasm-test.md or README/tests_wasm runner instructions.

## Acceptance (verifier checklist)
- [ ] Running the browser test page shows wasm-bindgen-test output with at least one passing test in Chrome.
- [ ] No custom UI required; console output or minimal status element reflects pass/fail.
- [ ] Deterministic outputs (no timing/random sources).
- [ ] No new console errors/warnings on happy path.

## Tasks
- [ ] Add trivial wasm-bindgen browser test (e.g., adds two numbers; asserts exact result)
- [ ] Ensure test is picked up by wasm-bindgen-test build and emitted to pkg
- [ ] Provide simple HTML runner that loads pkg and triggers tests; optional DOM status element for pass/fail
- [ ] Document how to run (serve, open URL) and expected output

## Tests
- Unit:
  - n/a (test-only change)
- Integration/WASM (UI/async):
  - mvp_wasm_math_pass — wasm-bindgen browser test asserts deterministic math result and reports via standard harness
- Benches (optional, hot paths):
  - n/a

## Edge cases
- Test should fail deterministically if arithmetic is wrong (visible in console/DOM)
- Loading errors (e.g., missing pkg) should surface as harness failure

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Miswired HTML runner → use vanilla wasm-bindgen-test example pattern and verify script tags
- Browser-specific issues → test against Chrome first; keep logic trivial

## Rollback / roll-forward
- Rollback: remove added wasm test and runner tweaks
- Roll-forward: extend with richer PF synth wasm tests once harness proven

## Docs impact
- README.md — note optional: pointer to wasm browser test runner (if added)
- CHANGELOG.md — Unreleased: “Add minimal wasm-bindgen browser test harness (task 66b)”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-up task(s)
- [ ] cargo test completes within 3 minutes and fewer than two tests are ignored
