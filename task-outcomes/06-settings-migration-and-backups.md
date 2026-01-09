# Outcome: 06 — Settings Migration and Backups (Scaffolding)

Date: 2025-11-08
Branch: 06-settings-migration-and-backups
Status: partial (scaffolding in place; no version bump yet)

## Summary
Introduced migration/backups scaffolding for LocalStorage-based settings. This prepares the app to safely evolve persistence schema without data loss. Current version is held at `1`; we will bump to `2` when a concrete migration is implemented.

## Changes
- `src/persistence.rs`
  - Added `CURRENT_VERSION: u32 = 1`.
  - Added `run_migrations()` (wasm + persist):
    - Reads prior version from `pfse:version`.
    - On bump, backs up existing keys to `pfse:backup:v{old}:<key>` and writes the new version.
  - Added `purge_backups_if_ready()` to remove backups after successful launch on current version.
  - Quarantine path in `get_json`: corrupt raw values copied to `pfse:corrupt:<key>` and ignored.
- `src/lib.rs`
  - Runs `persistence::run_migrations()` on startup (wasm + persist).
- Tests (wasm):
  - `tests/persistence_migration.rs` validates version bump backup/purge logic and corrupt-value quarantine behavior.

## Rationale
Provide deterministic, recoverable upgrades for persisted settings and a safe quarantine when invalid data is encountered. Keeping the version at 1 avoids premature migration effects; the logic is in place for the future bump.

## Acceptance
- Build/tests compile for wasm target (compile-only checked).
- No behavior change until version > 1 (backups are no-ops while version remains 1).
- Quarantine applies only when invalid JSON is encountered via typed getters.

## Notes & Next
- When introducing a real schema change, set `CURRENT_VERSION = 2` and, inside `run_migrations`, add any transform rules needed before writing the new version.
- Consider a small dev-only console notice when migrations run (kept deterministic; behind a compile flag).

## Files Touched
- `src/persistence.rs`, `src/lib.rs`, `tests/persistence_migration.rs`
