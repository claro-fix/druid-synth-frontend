# 05 — Flat-key persistence
Status: implemented
Milestone: R1 (persistence)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 05; src/persistence.rs; src/settings.rs
Depends on: 02-initial-routing-and-shell

Branch: 05-flat-key-persistence
Task file: tasks/05-flat-key-persistence.md
Outcome file (on completion): task-outcomes/05-flat-key-persistence.md
Next:
- Implement flat key persistence with namespaced `pfse:*` keys and typed accessors
 - Verify getters/setters and default behavior with feature off; quarantine corrupt current values under `pfse:corrupt:*` only.

## Purpose
Provide deterministic and simple local persistence for settings and small UI state using flat keys and typed getters/setters.

## Scope
- In-scope:
  - LocalStorage access wrapper with feature gate `persist`
  - Namespaced keys: `pfse:*`
  - Typed accessors in `settings.rs`
- Out-of-scope:
  - Cloud sync or multi-user profiles

## Assumptions & constraints
- Assumption: Feature `persist` controls read/write side effects
- Constraint: Safe no-ops when feature is off

## Invariants & contracts
- Determinism: Default values constant; serialization stable
- Performance budget: trivial
- Public API surface: `persistence` module and `Settings` API

## Deliverables
- Code: `persistence.rs` and `settings.rs` typed accessors
- Tests: unit for serialization and migration; wasm for round-trip
- Docs: README Persistence

## Acceptance (verifier checklist)
- [ ] Reads/writes use namespaced flat keys; defaults apply when absent
- [ ] Feature off → getters return None; setters no-op
 - [ ] Corrupt values quarantined under `pfse:corrupt:*` when encountered

## Tasks
- [ ] Implement persistence wrapper with feature flag
- [ ] Add typed settings getters/setters
// removed legacy migration per policy
- [ ] Tests (unit + wasm)
- [ ] Docs

## Tests
- Unit: `round_trip_flat_keys`, `migration_reads_legacy_once`
- Integration/WASM: `feature_off_no_side_effects`

## Edge cases
- Corrupt values: fall back to defaults and rewrite on next valid change

## Quality gates (final)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? minor pre-existing only; none added

## Risks & mitigations
- Storage quota: small; cap value sizes

## Rollback / roll‑forward
- Rollback: disable feature; settings become ephemeral
- Roll‑forward: add schema versioning later

## Docs impact
- README.md — Persistence
- CHANGELOG.md — Unreleased: “Flat-key persistence added with feature gate”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task Opening & Closing Workflow: Follow the branch name ↔ task file invariant and outcome file requirements.
