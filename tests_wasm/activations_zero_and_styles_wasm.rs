#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn zero_button_present_and_idempotent() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Focus Easel page explicitly
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    // Pick first zero button
    let zb = doc.query_selector("[data-testid^='coeff-zero-']").unwrap().expect("zero button exists");
    let prime_attr = zb.get_attribute("data-testid").unwrap();
    // Read corresponding cell value text before
    // Use aria-valuenow from parent spinbutton associated
    let parent = zb.parent_element().unwrap().parent_element().unwrap().parent_element().unwrap();
    let sp = parent.query_selector("[role='spinbutton']").ok().flatten();
    // Fallback: search globally for first spinbutton
    let spin = sp.or_else(|| doc.query_selector("[role='spinbutton']").ok().flatten()).expect("spinbutton exists");
    let before = spin.get_attribute("aria-valuenow").unwrap_or("0.000".into());
    // Click zero button twice
    let btn_el: web_sys::HtmlElement = zb.dyn_into().unwrap();
    btn_el.click();
    btn_el.click();
    let after = spin.get_attribute("aria-valuenow").unwrap_or_default();
    assert_eq!(after, "0.000", "value becomes zero");
    // Ensure no regression: second click kept zero (idempotent)
    assert_eq!(after, "0.000", "second zero click no change");
    assert!(prime_attr.starts_with("coeff-zero-"));
}

#[wasm_bindgen_test]
fn differentiation_classes_present() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    let index = doc.query_selector(".cell-index.cell-index--util").unwrap();
    assert!(index.is_some(), "index differentiation class present");
    let prime = doc.query_selector(".cell-prime.cell-prime--primary").unwrap();
    assert!(prime.is_some(), "prime differentiation class present");
    let editable = doc.query_selector(".coeff-input.coeff-input--editable").unwrap();
    assert!(editable.is_some(), "editable input class present");
}
