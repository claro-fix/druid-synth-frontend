# n6 — Internal dev console and backend (whitelisted commands)
Status: planned
Milestone: N-series (developer ergonomics)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: 22 (audio cues), n4 (palettes), n5 (test runner), pf-synth-backend (service)
Depends on: Backend service available in workspace; feature-gated UI route

Branch: n6-dev-console-and-backend
Task file: tasks/n6-dev-console-and-backend.md
Outcome file (on completion): task-outcomes/n6-dev-console-and-backend.md
Next:
- Define backend endpoint shape and whitelist
- Build minimal UI route with paste/run + stream view
- Wire cue events from backend output

## Purpose
Provide an internal, feature-gated developer console that accepts whitelisted cargo/rust commands, executes them server-side, and streams output to the browser so the app can play progress and completion cues during long runs.

## Scope
- In-scope:
  - Backend: add `/dev/exec` endpoint (SSE or WebSocket) to run whitelisted commands and stream stdout/stderr + lifecycle events (start/progress/complete)
  - Whitelist: `cargo test`, `cargo check`, `cargo build` (workspace or -p flags), `rustup show`, `rustc --version`
  - Frontend: internal route `/dev` (feature `dev_console`) with a textarea for command input, run/stop buttons, stream viewer, and cue playback via NotificationApi
  - Security: feature-gate route and endpoints; local network only (bind 127.0.0.1); command validation against whitelist and argument schemas
- Out-of-scope:
  - Arbitrary shell; file mutations beyond build/test outputs

## Assumptions & constraints
- Single active session; new run cancels previous
- SSE preferred for simplicity; WS acceptable if convenient in backend

## Invariants & contracts
- Determinism: Output relaying preserves order; events have a stable shape
- Safety: No non-whitelisted commands; args validated (package names, flags set)

## Deliverables
- Backend (pf-synth-backend):
  - New module `dev_exec`: command parser/validator; runner that emits events: `{kind:"start"|"progress"|"line"|"done", at_ms, payload}`
  - Endpoint `/dev/exec` (SSE) and `/dev/cues` (POST) for external cue triggers (from scripts)
  - Tests: unit for whitelist/arg validation; integration for SSE stream
- Frontend (editor):
  - New route `/dev` behind `dev_console` feature
  - Component `DevConsole` with textarea, Run/Stop, live stream area, and cue playback mapping aligned with Task n5
  - Tests: wasm smoke for route/features; mapping from events → cues
- Docs: README (dev features), CHANGELOG

## Acceptance (verifier checklist)
- [ ] Invalid commands rejected with helpful error; nothing executed
- [ ] Running `cargo test -p pf-synth-shared` streams lines and plays start/progress/complete cues
- [ ] Stop cancels the process; backend emits done with cancelled=true; no orphan process remains
- [ ] SSE reconnect resumes streaming within the same run (without starting a new process)

## Tasks
- [ ] Backend: implement whitelist parser + validator (structopt-like schema)
- [ ] Backend: implement runner + SSE endpoint; progress ticks every 15s; `/dev/cues` POST handler
- [ ] Frontend: `DevConsole` route + UI; SSE client; cue playback mapping; feature gate
- [ ] Tests and docs

## Edge cases
- Huge output: truncate UI buffer (last N KB); keep full log on server temp file (optional)
- Reconnect mid-run: client should reattach and continue without replaying cues excessively

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL (workspace)
- Tests: cargo test (backend + editor) — PASS/FAIL
- Lint: clippy — PASS/FAIL (new allows justified)

## Risks & mitigations
- Command injection → strict whitelist and arg schema; no shell expansion
- Resource leaks → ensure child kill on drop; timeouts for idle

## Rollback / roll‑forward
- Rollback: remove route and backend feature modules
- Roll‑forward: add templates for frequent commands; multi-run tabs

## Docs impact
- README.md — Internal dev console usage
- CHANGELOG.md — Unreleased: “Add feature-gated dev console and backend exec with audio cues”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored