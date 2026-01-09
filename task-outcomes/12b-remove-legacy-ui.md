# Outcome – Task 12b Remove Legacy UI

## Summary
Legacy (pre-SplitLayout) UI paths, gating flag (`localStorage['ui:new']`), transitional refresh helper, and duplicated monolithic toolbar logic were removed. The application now boots directly into the unified `SplitLayout` shell featuring the runtime header and metrics overlay. A minimal `log` wrapper and tiny `LruCache` were reintroduced (previously in legacy `lib.rs`) to satisfy orchestrator dependencies after cleanup.

## Key Changes
- Replaced large legacy `src/lib.rs` with minimal `<SplitLayout />` mount in `App`.
- Removed conditional early return based on `ui:new` flag.
- Deleted legacy toolbar block, keyboard listeners, and refresh variables (duplicate content fully excised).
- Eliminated transitional adapter ("legacy refresh adapter") previously present in `render_orchestrator.rs`.
- Added small internal `log` and `LruCache` definitions to restore orchestrator functionality without resurrecting legacy file bloat.
- Ensured metrics polling continues via thread-local core pointer.

## Validation
- `cargo test` passes: 38 unit tests + integration tests green (0 failures).
- No hits for `make_refresh` (function removed) or `ui:new` in source paths.
- App launches with new layout only.
- Orchestrator cache & metrics unaffected (latency window tests still green).

## Remaining Warnings (to be cleaned)
- Unused page exports in `src/pages/mod.rs` (GalleryPage/EaselPage/InfoPage) now redundant.
- Inner test warnings in `components/activations_grid.rs` due to nested `#[test]` functions.
- Minor unused variable warnings (`preset_val`, eviction `url`, backend debug vars) – safe to underscore or remove.

## Follow-ups Suggested
1. Remove or relocate inner tests from component modules → separate `tests/` files.
2. Trim unused page exports or refactor pages module if obsolete with singular shell.
3. Update `AGENTS.md` + `README.md` to drop legacy gating references.
4. Consider context/provider replacing thread-local metrics access (Task 12c potential).
5. Evaluate consolidation of `easel_header.rs` into `easel_runtime_header.rs` to reduce surface duplication.

## Determinism & Invariants
- No wall-clock dependent branching added; orchestrator still deterministic except for latency measurement (expected runtime metric).
- Cache eviction revokes object URLs under wasm to prevent leaks.
- Public API stability preserved for test helpers (sanitize label + batch apply functions).

## Risk Review
- Preset CRUD functionality was part of legacy toolbar; currently deferred (no regression in existing tests). Schedule dedicated task for CRUD re-exposure in new layout if user-facing need emerges.

## Next Steps
Proceed with warning cleanup tasks and documentation updates; then plan Task 12c (metrics context) if prioritized.
