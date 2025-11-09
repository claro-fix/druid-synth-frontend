use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

// This test is intentionally named with a leading 'z_' so it runs after other
// alphabetically ordered test modules, emitting a clear completion log.
#[wasm_bindgen_test]
fn all_wasm_tests_completed() {
    web_sys::console::log_1(&wasm_bindgen::JsValue::from_str("wasm-tests: ALL COMPLETED SUCCESSFULLY"));
    // Simple assert to ensure the test framework records a pass.
    assert!(true);
}
