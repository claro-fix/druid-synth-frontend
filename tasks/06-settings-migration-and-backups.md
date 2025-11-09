# 06 — Settings migration and backups
Status: done
Milestone: R1 (settings)
Owner: single-agent
Related: PLAN.md → Persistence & Migration; IMPLEMENTATION.md → 06
Depends on: 05

## Purpose
Add a robust migration layer with deterministic backups and quarantining for corrupt values.

## Scope
- Implement Option A migration policy: transform and write back to flat keys; create one-session backups `pfse:backup:vX:*`; quarantine corrupt entries under `pfse:corrupt:*`; purge backups on next launch after success.

## Deliverables
- Migration runner in `src/persistence.rs` (version check + transform hooks)
- Backup/quarantine helpers

## Closure note (scope decision)
- Scaffolding is implemented and documented in `task-outcomes/06-settings-migration-and-backups.md`.
- Full schema version bump and concrete transforms are deferred to a new follow-up task: `n1 — Deferred migrations and versioning`.
- Rationale: avoid noise from versioning transient/intermediate data while app/data is still evolving. We will introduce versions when adding a new field or changing a data relation.

## Acceptance
- Scaffolding present: migration entrypoint, backups/quarantine helpers, and tests for quarantine and backup lifecycle.
- Final version bump and transforms will be validated under `n1` when schema changes are introduced.

## Tasks
- Tracked in follow-up task `tasks/n1-deferred-migrations-and-versioning.md`.

## Tests
- Existing tests cover quarantine and backup/purge scaffolding.
- Version bump transform tests will be added under `n1`.

## Dependencies
- 05

## Rollback
- Freeze version; no-op `run_migrations()`.

## Notes
- Determinism: No wall-clock in keys or values; use explicit version integers.

## Docs impact
- README.md
	- Extend "Settings & Persistence" with versioning/migration paragraph (backups `pfse:backup:vX:*`, quarantine `pfse:corrupt:*`).
- pf_synth_preset_editor_spec.md
	- Add Migration section detailing Option A policy, backup lifecycle, and quarantine semantics.
- AGENTS.md
	- Under Core invariants / Persistence: mention migration entrypoint and requirement to bump version intentionally.
- CHANGELOG.md
	- Unreleased: "Added settings migration/backups with versioned transforms and corruption quarantine." 
