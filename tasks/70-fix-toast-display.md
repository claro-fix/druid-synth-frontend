# 70 — Fix toast display dedupe
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → UI polish; AGENTS.md → toast/UX
Depends on: none

Branch: 70-fix-toast-display
Task file: tasks/70-fix-toast-display.md
Outcome file (on completion): task-outcomes/70-fix-toast-display.md
Next:
- Add one-per-message dedupe (toast host or helper) so “Render complete” cannot stack
- Update render completion flow to replace prior render toasts and keep request toast balanced
- Add unit coverage for dedupe path (message-based) and quick manual check via Render cluster
- Run cargo test -p pf-synth-preset-editor

Roadmap (epic slice, deliver in order)
1) Dedupe scope uplift: replace-on-message (or message+kind) instead of cooldown-only; wire render complete/request to new helper.
2) Queue discipline: cap visible toasts and trim timers when exceeding cap; optional oldest-drop policy.
3) API ergonomics: add `add_unique`/`add_replace` (safe additive), consider dynamic action labels (String), keep existing API intact.
4) Close-all affordance: expose `clear` in UI (single “Dismiss all” control) and ensure Escape behaviour coexists.
5) Viewport guard: max-height/scroll or overflow handling for toast host to avoid sidebar blocking; ensure focus-visible on buttons.

## Purpose
Prevent toast spam: render lifecycle should not stack multiple “Render complete” toasts; only one per message/kind should be visible, replacing prior instances.

## Scope
- In-scope: toast host dedupe logic; render/export toast usage (request + completion)
- Out-of-scope: unrelated notifications, persistence, or new toast UI skinning

## Assumptions & constraints
- Single ToastHost wraps the app; message string is a stable dedupe key
- Keep public ToastApi backwards compatible (no breaking signature changes)
- Auto-dismiss timings remain unchanged unless dedupe requires otherwise

## Invariants & contracts
- Determinism: toast ordering remains deterministic for identical sequences
- Performance budget: trivial (small vector/hash per toast)
- Error handling: safe no-ops when deduping; no panics on empty queues
- Public API surface: prefer additive helper (e.g., add_unique) or pre-dismiss by message

## Deliverables
- Code: `src/components/toast.rs`, `src/components/render_export_cluster.rs` (usage)
- Tests: toast dedupe unit test(s)
- Docs: none expected

## Acceptance (verifier checklist)
- [ ] Trigger multiple renders rapidly: at most one “Render complete” toast visible (older replaced)
- [ ] “Render requested” toast dismissed or replaced on completion; no stacking
- [ ] Existing other toast types still show; escape-dismiss continues to work
- [ ] No new console errors; behavior deterministic across runs

## Tasks
- [ ] Add one-per-message dedupe (dismiss existing matching message before add, or add_unique helper)
- [ ] Update render completion flow to use the dedupe path
- [ ] Add unit test for dedupe logic
- [ ] Manual sanity check via RenderExportCluster (request → complete)

## Tests
- Unit:
	- toast_dedupe_replaces_message — add twice with same message yields one visible
- Integration/WASM: manual render round-trip (not automated)
- Benches: none

## Edge cases
- Rapid alternating request/complete messages — completion toast replaces earlier instances
- Different message texts still appear concurrently; cooldown respected

## Quality gates (to be filled before merge)
- Build: cargo check — _
- Examples (only when touched): cargo check --examples — _
- Tests: cargo test — _
- Lint: clippy new warnings? — _

## Risks & mitigations
- Breaking existing toast flows if dedupe too aggressive → limit dedupe to same message key
- Missing dismissal causes lingering toasts → add unit test and manual check

## Rollback / roll-forward
- Rollback: revert toast host and render_export_cluster changes; restore prior toast behavior
- Roll-forward: widen dedupe to per-kind or add telemetry if stacking persists

## Docs impact
- README.md — none
- CHANGELOG.md — Unreleased: “Toast host dedupes render notifications”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or follow-ups filed
- [ ] `cargo test` completes within 3 minutes and <2 ignored tests
