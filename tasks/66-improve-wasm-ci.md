# 66 — Improve WASM CI and browser harness
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65d-wasm-two-trace-pre-dispatch, 64-render-doc-endpoint, 65a/65b/65c
Depends on: 65d-wasm-two-trace-pre-dispatch

Branch: 66-improve-wasm-ci
Task file: tasks/66-improve-wasm-ci.md
Outcome file (on completion): task-outcomes/66-improve-wasm-ci.md
Next:
- Validate wasm-bindgen-test runner path headless (chromedriver/geckodriver) and keep manual fallback; surface pass/fail in both.
- Generate test artifacts with matching wasm-bindgen-cli and serve via one-stop script.
- Add download/preview for two-trace fixture when runtime present; remove stale runtime log when absent.
- Guarantee the in-browser network call carries the two-trace payload (points + stroke; cyan/magenta; subset of SD ranges) and assert it in the test harness.

## Purpose
Establish a reliable wasm-browser test harness that executes wasm_bindgen_test suites (including the two-trace pre-dispatch fixture) and reports pass/fail in both CI and manual runs. Ensure the harness uses the correct wasm-bindgen-test runner, matching CLI versions, and avoids serving only demo renders.

## Scope
- In-scope: wasm-bindgen-test runner wiring, build/serve script adjustments, harness HTML that runs __wbg_test_runtime, docs for running in CI/manual.
- Out-of-scope: changing app runtime features outside the test harness; backend render semantics.

## Assumptions & constraints
- wasm-bindgen-cli and wasm-bindgen-test versions match Cargo.lock.
- WebDriver/headless browser available in CI or documented as optional.
- Tests remain deterministic and do not depend on audio autoplay.

## Invariants & contracts
- Determinism: wasm tests produce deterministic outputs and pass/fail signals.
- No hidden cache reuse: renders fetched in tests must be freshly requested.
- Public API surface: none (test harness only).

## Deliverables
- Code: updated build/serve scripts for wasm tests; harness HTML that runs __wbg_test_runtime when available.
- Tests: wasm_bindgen_test runs for two-trace pre-dispatch and any existing wasm suites in browser/headless.
- Docs: instructions for local and CI wasm test runs (tooling/timeout/env vars).

## Acceptance (verifier checklist)
- [ ] Headless run via scripts/run_wasm_tests_headless.sh passes using Chrome or Firefox WebDriver (no manual window pop-up).
- [ ] wasm_bindgen_test suites run in-browser and headless with pass/fail visible (console/log).
- [ ] Harness uses matching wasm-bindgen-cli version; no schema mismatch errors.
- [ ] Two-trace pre-dispatch test renders expected cyan/magenta output and reports pass.
- [ ] In-browser network call payload is asserted to contain exactly the two traces (points and stroke) with the specified theta subsets (±SD/8..SD/4) and colors; no extra traces.
- [ ] One-stop script builds, starts backend, serves artifacts, and exits cleanly.

## Tasks
- [ ] Align wasm-bindgen-cli/test-runner versions with Cargo.lock; document override env.
- [ ] Configure Cargo target runner to wasm-bindgen-test-runner for wasm32.
- [ ] Adjust build_wasm_tests.sh to produce artifacts via wasm-bindgen-test-runner (no stale demo-only bundles).
- [ ] Add headless entrypoint (scripts/run_wasm_tests_headless.sh) that picks WebDriver (Chrome/Firefox) and runs wasm32 tests without opening a browser.
- [ ] Update serve_wasm_tests.py to serve runner artifacts and show test status.
- [ ] Document local/CI invocation (headless + manual) and expected outputs.

## Tests
- wasm: two-trace pre-dispatch runs under wasm_bindgen_test and passes.
- wasm: existing wasm suites (accessibility/history/layout as applicable) run and report pass/fail.

## Edge cases
- CLI version mismatch between wasm-bindgen and test-runner.
- Port contention for backend/frontend servers during harness serve.
- Headless browser unavailable: provide manual fallback instructions.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test (workspace) — PASS/FAIL
- Wasm: cargo test --target wasm32-unknown-unknown (with wasm-bindgen-test-runner) — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: wasm-bindgen schema mismatch → pin CLI version and fail fast with clear message.
- Risk: headless browser instability → document manual mode and retries; keep tests short.
- Risk: app boot interfering with harness → isolate harness from app runtime where possible.

## Rollback / roll-forward
- Rollback: revert harness/script changes; retain prior manual-only demo flow.
- Roll-forward: add CI job to call one-stop wasm test entrypoint.

## Docs impact
- Update wasm test run instructions (docs/wasm_tests_manual.md or README) and any new CI note.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Wasm test harness runs and reports pass/fail
- [ ] Docs updated with run instructions
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
