#![cfg(all(feature = "persist", target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn round_trip_settings_basic() {
    use pf_synth_preset_editor::persistence as p;
    // Ensure namespace isolation by writing and reading a few keys
    let array_key = "test:f32_array";
    p::set_bool(p::keys::SHOW_RECENT_IN_CANVAS, true);
    p::set_u32(p::keys::RENDER_DEBOUNCE_MS, 450);
    p::set_f32_array(array_key, &[1.0, 2.0, 3.0, 4.0]);
    p::set_string(p::keys::THEME, "Dark");

    assert!(p::get_bool(p::keys::SHOW_RECENT_IN_CANVAS, false));
    assert_eq!(p::get_u32(p::keys::RENDER_DEBOUNCE_MS, 300), 450);
    assert_eq!(p::get_f32_array(array_key, &[1.0, 2.0, 3.0]), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(p::get_string(p::keys::THEME, "Light"), "Dark");
}

#[wasm_bindgen_test]
fn parse_corruption_fallback() {
    use pf_synth_preset_editor::persistence as p;
    // Manually write an invalid JSON for a number and ensure fallback default is used
    let win = web_sys::window().unwrap();
    let storage = win.local_storage().unwrap().unwrap();
    storage.set_item("pfse:render_debounce_ms", "not-a-number").unwrap();
    assert_eq!(p::get_u32(p::keys::RENDER_DEBOUNCE_MS, 300), 300);
}
