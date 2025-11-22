#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn mute_button_disabled_when_zero() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Ensure Easel active
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) { let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click(); }
    // Find a coefficient zero button and click to force zero
    if let Some(zb) = doc.query_selector("[data-testid^='coeff-zero-']").unwrap() { let zb_el: web_sys::HtmlElement = zb.dyn_into().unwrap(); zb_el.click(); }
    // After zeroing, locate corresponding mute buttons and assert at least one disabled
    let mute_buttons = doc.query_selector_all("[data-testid^='cell-mute-']").unwrap();
    let mut found_disabled = false;
    for i in 0..mute_buttons.length() { if let Some(node) = mute_buttons.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); if el.get_attribute("disabled").is_some() { found_disabled = true; break; } } }
    assert!(found_disabled, "at least one mute button disabled after zeroing a coefficient");
}

#[wasm_bindgen_test]
fn mute_button_enabled_when_nonzero() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Increase first inc button to ensure nonzero value
    if let Some(inc) = doc.query_selector("[data-testid^='cell-inc-']").unwrap() { let inc_el: web_sys::HtmlElement = inc.dyn_into().unwrap(); inc_el.click(); }
    // Find a mute button; ensure it's not disabled
    if let Some(mute) = doc.query_selector("[data-testid^='cell-mute-']").unwrap() { let mute_el: web_sys::HtmlElement = mute.dyn_into().unwrap(); assert!(mute_el.get_attribute("disabled").is_none(), "mute button enabled for nonzero coefficient"); }
}
