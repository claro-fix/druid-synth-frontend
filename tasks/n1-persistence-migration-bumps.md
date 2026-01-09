```markdown
# n1 — Persistence migration bumps
Status: planned
Milestone: R1 (stabilization)
Owner: single-agent
Related: tasks/n1-deferred-migrations-and-versioning.md, README (persistence), LLM_CONTEXT.md (persistence), AGENTS.md
Depends on: none (can prepare ahead of concrete schema changes)

Branch: n1-persistence-migration-bumps
Task file: tasks/n1-persistence-migration-bumps.md
Outcome file (on completion): task-outcomes/n1-persistence-migration-bumps.md
Next:
- [ ] Inventory persisted keys and shapes (current v1) and document under docs/persistence/
- [ ] Draft v1 → v2 transform spec (no-op if pending features slip) with deterministic rules
- [ ] Implement version bump path in `src/persistence.rs` (run_migrations / purge_backups_if_ready)
- [ ] Add unit + wasm tests for upgrade, backups, and purge lifecycle
- [ ] Update README + CHANGELOG; prepare outcome file

## Purpose
Establish a concrete, repeatable procedure to perform persistence version bumps (e.g., v1 → v2) using the existing scaffolding. The goal is to make schema evolution deterministic and low-risk: backup first, transform atomically, set the new version, and safely purge backups after a successful launch on the new version.

## Scope
- Implement the first actionable migration bump (v1 → v2) once a concrete schema change is identified (settings or session keys under `pfse:*`).
- Extend `run_migrations()` to include a deterministic v1 → v2 transform step; ensure `purge_backups_if_ready()` runs on the subsequent successful launch.
- Document the catalog of persisted keys and their shapes to support future bumps.

Out-of-scope:
- Multi-hop migrations (v1 → v3 directly); we always step one version at a time.
- Cross-tab coordination; assume single active tab during migration.

## Assumptions & constraints
- CURRENT_VERSION is 1 today; version values are stored under `pfse:version`.
- All persisted values use flat keys with `pfse:` prefix; corrupted JSON is quarantined under `pfse:corrupt:<key>`.
- Determinism: no wall-clock or system-dependent ordering; keys processed in lexical order.

## Invariants & contracts
- Determinism: Transform is pure and repeatable; order by sorted keys; no timestamps.
- Performance: Migration runs once at startup; O(n keys) with small constant factors.
- Error handling: If a transform step fails for one key, it does not commit partial writes; either the transformed value replaces the old atomically per key or is skipped with a logged warning; backups remain intact.
- Public API surface: Internal to persistence; no user-facing API changes in this task.

## Deliverables
- Code:
  - `src/persistence.rs`: implement v1 → v2 transform inside `run_migrations()`; ensure `purge_backups_if_ready()` logic executes on second launch.
  - `docs/persistence/catalog.md`: enumerates current keys and shapes.
- Tests:
  - Unit tests for transform helper(s) and lifecycle (backup → transform → set version).
  - WASM integration test verifying upgrade effects and that backups purge on the next successful startup.
- Docs:
  - README: short section on active versioning and example bump.
  - CHANGELOG: Unreleased entry noting v2 bump and transform.

## Acceptance (verifier checklist)
- [ ] First launch after bump: `pfse:backup:v1:*` keys created; transformed values written; `pfse:version` set to 2.
- [ ] Second launch: backups under `pfse:backup:v1:*` are purged via `purge_backups_if_ready()`.
- [ ] Corrupt values are still quarantined under `pfse:corrupt:*` and not transformed.
- [ ] Deterministic: Key processing order is lexical; outputs are stable across runs.
- [ ] Tests pass: unit + wasm (if wasm tests are enabled locally).

## Tasks
- [ ] Add `docs/persistence/catalog.md` (v1 inventory) listing: key, type (bool/u32/f32/string/array), default, notes.
- [ ] Implement version bump gate in `run_migrations()` and add a v1 → v2 transform function (placeholder if no fields change yet).
- [ ] Ensure backups: copy all `pfse:*` (excluding `pfse:backup:*` and `pfse:corrupt:*`) to `pfse:backup:v1:*` before writing transforms.
- [ ] Write transformed values atomically per key; retain old values until success per key.
- [ ] Set `pfse:version = 2` only after all transformed writes succeed.
- [ ] On next startup, run `purge_backups_if_ready()` to remove `pfse:backup:v1:*`.
- [ ] Add tests: simulate pre-bump store, run migrations, assert post-state and purges.
- [ ] Update README and CHANGELOG.

## Tests
- Unit
  - `migration_v1_to_v2_transforms_values` — proves deterministic transform and no-op on unknown keys.
  - `migration_sets_version_after_success` — version updated only after all keys processed successfully.
- WASM (integration)
  - `wasm_migration_creates_and_purges_backups` — verifies backups are created on first load and purged on second.

## Edge cases
- Corrupted JSON value: skip transform; move/copy to `pfse:corrupt:<key>` if not already quarantined.
- Missing `pfse:version`: treat as v1 (bootstrap) and proceed with backups + transform.
- Large arrays (e.g., zoom snaps): transform must preserve ordering and numeric precision (use raw bits when needed).

## Quality gates
- Build: cargo check — PASS
- Tests: cargo test (workspace) — PASS
- Lint: no new clippy warnings (or justified with TODO for removal)

## Risks & mitigations
- Partial writes leading to mixed state → write per-key atomically and set version only at the end.
- Backup growth if purge skipped → ensure `purge_backups_if_ready()` runs on the next healthy startup and is idempotent.
- Non-deterministic transform → sort keys; avoid hashing runtime maps without ordering.

## Rollback / roll-forward
- Rollback: set `pfse:version` back to 1; restore keys from `pfse:backup:v1:*`; redeploy v1 code path.
- Roll-forward: ship a small follow-up v2.a transform if issues arise; backups remain until a clean second launch.

## Docs impact
- README.md — add “Persistence versioning (active)” section.
- docs/persistence/catalog.md — new file listing keys.
- CHANGELOG.md — Unreleased: “Persistence: bump to v2 with deterministic transform; backups and purge lifecycle.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] “Next” section updated or converted to follow-ups
```
