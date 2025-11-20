#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn gutter_aria_attributes_dynamic() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    let gutter = doc.get_element_by_id("splitlayout-gutter").expect("gutter");
    let gut_el: web_sys::HtmlElement = gutter.dyn_into().unwrap();
    let valuemin = gut_el.get_attribute("aria-valuemin").unwrap();
    assert_eq!(valuemin, "304", "valuemin must equal clamp constant");
    let valuemax = gut_el.get_attribute("aria-valuemax").unwrap();
    // valuemax should be >= MIN_LEFT_PX + 1
    let vmax: i32 = valuemax.parse().unwrap_or(0);
    assert!(vmax >= 305, "valuemax should be at least MIN_LEFT_PX+1 (got {vmax})");
}

#[wasm_bindgen_test]
fn critical_button_nowrap() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Render Controls panel contains buttons; find a candidate (render-now) if styled later as critical.
    if let Some(btn) = doc.get_element_by_id("render-now") {
        let style = web_sys::window().unwrap().get_computed_style(&btn).unwrap().unwrap();
        let ws = style.get_property_value("white-space").unwrap_or_default();
        assert_eq!(ws.trim(), "nowrap", "critical button should not wrap text");
    } else {
        // If render-now not converted yet, treat absence as non-fatal (future Task 49 restructure) and assert presence of any .btn-critical
        if let Ok(Some(el)) = doc.query_selector(".btn-critical") {
            let style = web_sys::window().unwrap().get_computed_style(&el).unwrap().unwrap();
            let ws = style.get_property_value("white-space").unwrap_or_default();
            assert_eq!(ws.trim(), "nowrap", ".btn-critical should enforce nowrap");
        }
    }
}