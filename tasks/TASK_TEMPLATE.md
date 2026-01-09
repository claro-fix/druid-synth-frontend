# NN — Short, action‑oriented task title
Status: planned | in‑progress | implemented | delivered | ready‑to‑close
Milestone: R0 | R1 | R2
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → <section>; IMPLEMENTATION.md → <section>; AGENTS.md → <area>
Depends on: <task ids or “none”>g

Branch: <kebab-case-branch-name-matching-this-file>
Task file: tasks/<kebab-case-branch-name>.md
Outcome file (on completion): task-outcomes/<kebab-case-branch-name>.md
Next: <3–5 bullet “next” steps kept current while branch is active>

## Purpose
One concise paragraph describing the problem and intended outcome.

## Scope
- In-scope: …
- Out-of-scope: …

## Assumptions & constraints
- Assumption: …
- Constraint: …

## Invariants & contracts
- Determinism: …
- Performance budget: …
- Error handling: …
- Public API surface: … (or “none”)

## Deliverables
- Code: `src/...`, `examples/...` (new/updated)
- Tests: unit / integration (wasm) / benches (optional)
- Docs: README/spec/AGENTS/CHANGELOG updates

## Acceptance (verifier checklist)
- [ ] Behavior A observable at <UI/CLI>; data-testid: `<id>`
- [ ] A11y: role/aria-label present; keyboard flow: <keys>
- [ ] Deterministic outputs (hash/ids/paths) unchanged except as specified
- [ ] No new console errors/warnings in happy path

## Tasks
- [ ] Implement <component/module> in `src/...`
- [ ] Wire into <parent> (state/callback/context)
- [ ] Add data‑testids: `<ids>` and ARIA attributes (if UI)
- [ ] Persist/restore (if settings) via `pfse:*`
- [ ] Update docs (README/spec/CHANGELOG)
- [ ] Add tests (unit + wasm if UI)

## Tests
- Unit:
  - <name> — proves <contract/edge>
- Integration/WASM (if UI/async):
  - <name> — verifies <keyboard/aria/render count>
- Benches (optional, hot paths):
  - <name> — measures <critical function>

## Edge cases
- <case> — expected behavior
- <case> — expected behavior

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- <risk> → mitigate by <strategy>
- <risk> → mitigate by <strategy>

## Rollback / roll‑forward
- Rollback: revert files X,Y; restore behavior Z
- Roll‑forward: <small, safe follow‑up> if issues found

## Docs impact
- README.md — <note>
- <spec file> — <section>
- CHANGELOG.md — Unreleased: “<concise line>”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored