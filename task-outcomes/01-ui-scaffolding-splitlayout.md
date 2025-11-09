# Outcome: 01 UI Scaffolding (SplitLayout)

Date: 2025-11-08
Branch: 01-ui-scaffolding-splitlayout
Status: complete

## Summary
Introduced a gated next-generation shell (`SplitLayout`) providing structural layout for upcoming Gallery, Easel, and Info pages. The layout enforces 30% left controls column and 70% right workspace, with the right workspace split evenly (50%/50%) between a future Primary Canvas Row (top) and History Strip (bottom). This was done behind a runtime flag (`localStorage['ui:new']='true'`) to avoid disrupting the legacy interface prior to milestone R3.

## Changes
- Added `src/components/split_layout.rs` with placeholder regions and temporary navigation buttons.
- Added page stubs: `src/pages/{gallery,easel,info}.rs` and module registry `src/pages/mod.rs`.
- Updated `src/components/mod.rs` to export `split_layout`.
- Updated `src/lib.rs` to gate mounting of the new shell based on the LocalStorage flag.
- Added smoke tests (`tests/splitlayout_flag.rs`) verifying presence/absence of the SplitLayout root by flag state (using `wasm-bindgen-test`).
- Adjusted `Cargo.toml` for `wasm-bindgen-test` and added `rlib` crate-type to enable tests.
- Documentation updates: README (New UI preview section), AGENTS.md (workflow gating note), frontend spec (Shell structure note), CHANGELOG (Unreleased entry).

## Rationale
Early structural scaffolding enables parallel development of navigation (PipNav), panels, and future history/canvas interactions without repeatedly refactoring legacy code. Flag gating preserves stability and allows opt-in review.

## Acceptance Criteria Met
- New shell mounts only when flag is set; legacy UI remains unchanged otherwise.
- Layout splits match specification (30/70 and 50/50 placeholders).
- Build and tests pass (smoke tests green).
- Determinism preserved (no runtime randomness introduced).

## Files Touched
- Source: `src/components/split_layout.rs`, `src/pages/*`, `src/lib.rs`, `src/components/mod.rs`.
- Tests: `tests/splitlayout_flag.rs`.
- Config/Spec: `Cargo.toml`, `README.md`, `AGENTS.md`, `pf_synth_preset_editor_frontend_spec.md`, `CHANGELOG.md`.

## Notes & Follow-ups
- Temporary nav buttons will be replaced by `PipNav` (Task 02).
- Placeholder content to be replaced by real panels across tasks 09+.
- Flag remains opt-in until task 30 flips default and task 31 removes legacy UI.
- No performance hotspots introduced; components are minimal.

## Next Task
Proceed to Task 02 (`pipnav-shell-pages`) to implement persistent pip navigation and replace temporary buttons.
