# n5 — Test runner dogfooding (bash + audio cues)
Status: planned
Milestone: N-series (developer ergonomics)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: Tasks 22 (audio engine), n4 (palettes), n6 (dev console/backend), IMPLEMENTATION.md → 22
Depends on: Task 22 (NotificationApi), optional n6 (dev backend for remote cues)

Branch: n5-test-runner-dogfood
Task file: tasks/n5-test-runner-dogfood.md
Outcome file (on completion): task-outcomes/n5-test-runner-dogfood.md
Next:
- Author bash wrapper and mapping logic
- Integrate progress ticks and final outcome cues
- (If n6 available) send events to backend for browser playback

## Purpose
Wrap `cargo test` with a small bash script that emits deterministic audio cue events for start/progress/completion so we can "hear" build health while multitasking. Progress tones every 15s; completion tones reflect pass/warn/ignored/error counts.

## Scope
- In-scope:
  - Script `scripts/pfse_dev_test.sh` that runs `cargo test` with pass-through args
  - Plays (or posts) events: start, periodic progress (15s), and completion mapping
  - Parse test output to determine: total errors/failures, ignored test count, warnings seen during build
  - If dev backend (n6) present: POST events to `/dev/cues` (SSE/WebSocket picked by backend); otherwise local echo
- Out-of-scope:
  - Cross-platform PowerShell wrapper; non-cargo commands

## Assumptions & constraints
- Assumes `NotificationApi` exists in app (22) to play cues when events arrive via dev console (n6)
- Text parsing is acceptable (unstable JSON for libtest is avoided); use harness summary line and rustc "warning:" lines

## Invariants & contracts
- Determinism: Mapping from parsed counts → cue sequence is fixed
- Performance: Minimal overhead vs `cargo test`; progress tick interval = 15s
- Safety: No destructive commands; script only runs `cargo test` with args

## Deliverables
- Code:
  - `scripts/pfse_dev_test.sh` — bash wrapper; env `PFSE_DEV_BASE` optional to POST events to backend
  - (Optional) `scripts/lib/parse_cargo_test.awk` — helper for robust summary parsing
- Docs: README (Dev workflow: audible tests)

## Completion mapping (deterministic)
- Start: play `start`
- While running: play `progress` every 15s
- On completion, choose the first matching branch below:
  1) All tests pass; warnings=0; ignored=0; errors=0 → `success, success, success`
  2) All tests pass; warnings>0; ignored=0; errors=0 → `success, progress, success`
  3) All tests pass; ignored>0 (warnings any); errors=0 → `success, progress, progress`
  4) errors>=3 → `fail, fail, fail`
  5) errors==2 → `fail, fail, progress`
  6) errors==1 → `fail, progress, progress`

## Acceptance (verifier checklist)
- [ ] Start cue fired immediately on run
- [ ] Progress cue emitted every ~15s while tests execute
- [ ] Completion cues match the mapping above for synthetic outputs (fixtures) and real runs
- [ ] Pass-through args honored (`pfse_dev_test.sh --package pf-synth-shared`)

## Tasks
- [ ] Implement `scripts/pfse_dev_test.sh` with:
  - Start cue event
  - Background timer emitting progress events every 15s until cargo exits
  - Capture and tee cargo output; parse summary: errors, ignored; count "warning:" lines
  - Compute mapping; emit final cue events
  - If `$PFSE_DEV_BASE` set: `curl -sS -X POST "$PFSE_DEV_BASE/dev/cues" -H 'Content-Type: application/json' -d '{"event":"start"}'` etc.
- [ ] Add example outputs under `scripts/fixtures/` and a tiny test harness script to validate parser
- [ ] Update README with usage and env var

## Tests
- Shell tests (optional via `bash`):
  - `maps_ok_no_warn_no_ignored` — fixture with "ok. 58 passed; 0 failed; 0 ignored" → S,S,S
  - `maps_ok_warns` — fixture with warnings>0, ignored=0 → S,P,S
  - `maps_ok_ignored` — fixture with ignored>0 → S,P,P
  - `maps_err_3_plus` — fixture with 4 failed → F,F,F
  - `maps_err_2` — 2 failed → F,F,P
  - `maps_err_1` — 1 failed → F,P,P

## Edge cases
- Very fast tests (<15s): exactly zero or one progress tone depending on run time; acceptable
- Interleaved warnings: count distinct lines beginning with "warning:" (rustc) only

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL (no code changes)
- Tests: script fixtures validated — PASS/FAIL
- Lint: shellcheck — PASS/FAIL (if available)

## Risks & mitigations
- Fragile parsing → Keep fixtures and AWK helper; clamp to default branch if unrecognized
- Backend unavailable → Script just echoes events; users can run dev console separately

## Rollback / roll‑forward
- Rollback: remove script and README section
- Roll‑forward: add Windows .ps1 wrapper or Rust binary runner for portability

## Docs impact
- README.md — Dev: audible cargo test runner

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored