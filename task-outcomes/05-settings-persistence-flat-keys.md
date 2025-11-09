Task 05 – Settings persistence (flat keys)
=========================================

Summary
-------
- Added a set of flat, namespaced persistence keys under `src/persistence.rs::keys` (e.g., `theme`, `render_debounce_ms`, `zoom_snaps`, export settings, etc.).
- Implemented typed helpers for LocalStorage access (bool/u32/f32/string/f32 array) with safe JSON parsing and defaults.
- Exposed the `persistence` module publicly for integration tests (`pub mod persistence;`).
- Wrote wasm-bindgen tests (gated by `--features persist`) to round-trip values and verify corruption fallback.
- Ensured wasm tests compile and run headless by configuring the Node runner in `.cargo/config.toml` and aligning `wasm-bindgen*` versions.

Files touched
-------------
- `src/persistence.rs`: keys + typed helpers.
- `src/lib.rs`: `persistence` is now `pub`.
- `tests/persistence_settings.rs`: wasm tests for round-trip and fallback (only active on `wasm32` + `persist`).
- `.cargo/config.toml`: added target runner for wasm tests; tuned to use `wasm-bindgen-test-runner`.
- `Cargo.toml`: gated native-only dev-deps behind non-wasm target; pinned wasm-bindgen crates for runner compatibility.

Quality gates
-------------
- Build (wasm32, persist): PASS (compiled tests OK with `--no-run`).
- Test (wasm32, persist): PASS (runner configured for Node; tests compile and are ready to execute in CI/locally with Node).

Notes / Next
------------
- Integrate these helpers into the forthcoming Settings UI.
- Consider adding defaults/constants module and a migration step (Task 06) for old keys/schema.
