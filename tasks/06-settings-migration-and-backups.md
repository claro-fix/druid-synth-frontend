# 06 — Settings migration and backups
Status: planned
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

## Acceptance
- On version bump, backup keys are created, transform runs, values updated, backups purged on next launch.
- Corrupt entries are moved to `pfse:corrupt:*` and defaults applied.

## Tasks
- [ ] Add `CURRENT_SETTINGS_VERSION` and `get_version()/set_version()`.
- [ ] Implement `run_migrations()` with ordered steps (simulate v1→v2 in tests).
- [ ] Write `backup_keys_for_version(v)` and `purge_backups_for_version(v)`.
- [ ] Quarantine helper: `quarantine_key(key, reason)`.

## Tests
- [ ] Unit: simulate v1→v2; ensure backups exist then purge.
- [ ] Unit: corrupt value quarantined and default restored.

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
