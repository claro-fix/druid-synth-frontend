# 67 — WASM test clean sweep
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 66-improve-wasm-ci, 65d-wasm-two-trace-pre-dispatch
Depends on: 66-improve-wasm-ci (blocked until harness stabilized)

Branch: 67-wasm-test-clean-sweep
Task file: tasks/67-wasm-test-clean-sweep.md
Outcome file (on completion): task-outcomes/67-wasm-test-clean-sweep.md
Next:
- Run all existing wasm-bindgen tests; identify which pass, which are broken/obsolete.
- Keep if functional; update minimal fixes where obvious; mark/remove dead tests.
- Document the surviving set and any removals.

## Purpose
Audit the wasm test suite, ensure only functional and meaningful tests remain, and prune or fix broken/obsolete ones so the harness is reliable and not noisy. Primary delivery requirement remains the two-trace pre-dispatch test; others are optional but should not silently fail.

## Scope
- In-scope: inventory of wasm tests, execution under the improved harness, minimal fixes for clear regressions, removal/skip of nonfunctional tests with rationale.
- Out-of-scope: adding new feature coverage beyond existing wasm tests; changing app behavior.

## Assumptions & constraints
- Harness from task 66 is in place (wasm-bindgen-test runner available in browser/headless).
- Tests must be deterministic; flaky tests are either fixed or skipped with justification.

## Invariants & contracts
- No silently failing wasm tests; each is pass, skipped with reason, or removed.
- Two-trace pre-dispatch test remains and passes.

## Deliverables
- Updated wasm test set: fixed/kept/removed per audit.
- Notes on removals/skip reasons (in code comments or doc).
- Optional: outcome summary with status of each wasm test.

## Acceptance (verifier checklist)
- [ ] All remaining wasm tests run cleanly under the harness (headless or manual) with no unexpected failures.
- [ ] Two-trace pre-dispatch test passes.
- [ ] Removed/skipped tests are documented with rationale.

## Tasks
- [ ] Inventory current wasm tests and run under harness.
- [ ] Triage outcomes: pass / flaky / broken / obsolete.
- [ ] Fix low-effort breakages; skip or remove tests that are obsolete or too flaky, with comments.
- [ ] Update docs or notes summarizing final test set.

## Tests
- wasm_bindgen_test suites (post-audit) run without unexpected failures.

## Edge cases
- Flaky timing-dependent tests; handle with tighter polling or skip.
- Tests that depend on app features no longer present; remove/mark obsolete.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test (workspace) — PASS/FAIL
- Wasm: cargo test --target wasm32-unknown-unknown (with wasm-bindgen-test-runner) — PASS/FAIL

## Risks & mitigations
- Risk: deleting tests that still provide value → document rationale and keep minimal coverage when uncertain.
- Risk: time sink fixing legacy wasm tests → prioritize two-trace test; skip/mark others if cost is high.

## Rollback / roll-forward
- Rollback: revert test removals/changes.
- Roll-forward: add targeted wasm tests later once harness is stable.

## Docs impact
- Brief note in outcome or wasm test doc summarizing which tests remain and why others were removed/skipped.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Wasm test set audited; nonfunctional tests resolved (fixed/removed/skipped)
- [ ] Two-trace pre-dispatch test passing
- [ ] Outcome file authored
