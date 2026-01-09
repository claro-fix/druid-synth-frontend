# WASM tests

These tests use `wasm-bindgen-test` and are intended to run in a browser. In this repo we typically:

- Compile only in local dev with:
  - `cargo test --target wasm32-unknown-unknown --no-run`
- For interactive runs, a small static page can load the test harness JS and WASM (see instructions in the main README if present), or run in a headless browser in CI.

We avoid wasm-pack per project constraints.
