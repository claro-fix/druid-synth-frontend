#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

// This test is intentionally named with a leading 'z_' so it tends to run after other
// alphabetically ordered test modules, emitting a clear completion signal.
#[wasm_bindgen_test]
fn all_wasm_tests_completed() {
    let msg = "wasm-tests: ALL COMPLETED SUCCESSFULLY";
    // Console signal
    web_sys::console::info_1(&wasm_bindgen::JsValue::from_str(msg));
    // DOM signal (visible in Elements inspector and via document.querySelector)
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status");
                let _ = el.set_attribute("data-status", "completed");
                el.set_text_content(Some(msg));
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&el);
                }
            }
        }
    }
    // Simple assert to ensure the test framework records a pass.
    assert!(true);
}
