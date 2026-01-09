#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

// Placeholder test to ensure the wasm harness runs; full keybinding automation would require WebDriver.
#[wasm_bindgen_test]
fn wasm_harness_runs() {
    assert!(web_sys::window().is_some());
}
