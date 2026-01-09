# n1 — Deferred migrations and versioning
Status: planned
Milestone: Post-core feature stabilization
Owner: single-agent
Related: tasks/06, IMPLEMENTATION.md (persistence section), PLAN.md
Depends on: Completion of primary data model tasks (render controls, timeline, activations enhancements)

## Purpose
Defer active schema versioning and concrete migration transforms until the data model stabilizes (new fields or relation changes). Avoid churn from versioning transient or intermediary state while features are still landing.

## Trigger Conditions (When to execute)
- Adding a new persisted field to preset/settings structs.
- Changing semantics or type of an existing persisted field.
- Introducing relational links (e.g., timeline entries referencing activations).
- Need to retire obsolete keys safely.

## Scope (initial execution)
- Bump `CURRENT_VERSION` from 1 to 2.
- Implement first transform step (v1 → v2): add/rename field or normalize structure deterministically.
- Backup all pre-bump keys under `pfse:backup:v1:*` before transform.
- Purge backups after one successful launch under version 2.
- Extend tests: simulate upgrade; verify transform, backups, purge, quarantine unaffected.

## Non-Goals (for first bump)
- Compression of backups.
- Multi-step chained migrations beyond v1 → v2.
- Cross-tab coordination for migration timing (assume single active tab/deterministic).

## Deliverables
- Updated `src/persistence.rs` with transform closure inside `run_migrations()` for v1 → v2.
- Expanded unit tests for transform logic (native) + wasm integration test verifying post-upgrade state.
- Outcome file: `task-outcomes/n1-deferred-migrations-and-versioning.md`.
- Docs updates:
  - README: Add versioning paragraph (activated) with example of v1 → v2 change.
  - Spec: detail migration contract (idempotence, determinism, backup lifecycle).
  - CHANGELOG: entry under Unreleased for version bump and transform.

## Acceptance
- Launch with version bump creates backups, applies transform, sets new version.
- Second launch purges backups (after successful integrity check).
- Corrupt values still routed to quarantine; unaffected by transform.
- Tests green (transform correctness + lifecycle).

## Risks & Mitigations
- Risk: Partial transform if exception thrown mid-loop. Mitigation: use temp transformed map then commit atomically per key.
- Risk: Stale backups accumulate. Mitigation: purge after integrity confirmation on next startup.
- Risk: Non-deterministic order. Mitigation: sort keys lexically before transform.

## Next Steps (when triggered)
1. Enumerate schema changes required.
2. Implement transform function(s) and bump version.
3. Add tests for old vs new shape.
4. Update docs and changelog.
5. Author outcome file and mark task complete.

## Notes
- Maintain deterministic naming: `pfse:backup:v{old}:<key>`.
- Keep migration pure; no wall-clock timestamps added.
