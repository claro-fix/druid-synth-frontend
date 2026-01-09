use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;

wasm_bindgen_test_configure!(run_in_browser);

// Regression: recent-in-canvas toggle and chip removed.
#[wasm_bindgen_test]
fn no_recent_toggle_or_chip_present() {
    // Mount app root
    pf_synth_preset_editor::app_init_for_test();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Assert absence of checkbox id formerly used
    assert!(doc.get_element_by_id("show-recent").is_none(), "show-recent checkbox should be removed");
    // Assert no elements with class recent-chip
    let chips = doc.query_selector_all(".recent-chip").unwrap();
    assert_eq!(chips.length(), 0, "recent-chip elements should be removed");
}
