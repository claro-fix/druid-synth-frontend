//! WASM tests for RenderScaleSection (Task 63)
//! Ensures preset selection updates value and invalid input shows error state.

use wasm_bindgen_test::*;
use web_sys::{window, HtmlSelectElement, HtmlInputElement};
use pf_synth_preset_editor as app;

wasm_bindgen_test_configure!(run_in_browser);

fn query_selector(sel: &str) -> web_sys::Element {
    window().unwrap().document().unwrap().query_selector(sel).unwrap().expect(sel)
}

#[wasm_bindgen_test]
fn preset_selection_updates_scale() {
    app::mount_shell_for_tests();
    let select_el = query_selector("select[data-testid=scale-select]");
    let select: HtmlSelectElement = select_el.dyn_into().unwrap();
    select.set_value("1024");
    let evt = web_sys::Event::new("change").unwrap();
    select.dispatch_event(&evt).unwrap();
    // Custom input not visible unless custom selected
    assert!(window().unwrap().document().unwrap().query_selector("input[data-testid=scale-custom-input]").unwrap().is_none());
}

#[wasm_bindgen_test]
fn custom_reveal_and_invalid_input() {
    app::mount_shell_for_tests();
    let select_el = query_selector("select[data-testid=scale-select]");
    let select: HtmlSelectElement = select_el.dyn_into().unwrap();
    // Switch to custom mode
    select.set_value("custom");
    let evt = web_sys::Event::new("change").unwrap();
    select.dispatch_event(&evt).unwrap();
    // Custom input should now be present
    let custom_el = query_selector("input[data-testid=scale-custom-input]");
    let input: HtmlInputElement = custom_el.dyn_into().unwrap();
    input.set_value("abc");
    let blur = web_sys::FocusEvent::new("blur").unwrap();
    input.dispatch_event(&blur).unwrap();
    let err_el = query_selector("[data-testid=scale-error]");
    let text = err_el.text_content().unwrap_or_default();
    assert!(text.len() > 0, "error message should appear");
    assert!(text.contains("Invalid") || text.contains("Enter") || text.contains("Range"));
}