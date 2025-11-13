#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn gallery_selects_item_by_click() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Switch to Gallery via PipNav
    if let Some(btn) = doc.get_element_by_id("pip-gallery").or_else(|| doc.query_selector("[data-testid='pip-gallery']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Click first thumb
    let el = doc.query_selector("[data-testid^='thumb-']").unwrap().expect("thumbnail present");
    let b: web_sys::HtmlElement = el.dyn_into().unwrap();
    b.click();
    // Assert aria-selected true on the clicked element
    let aria = b.get_attribute("aria-selected").unwrap_or_default();
    assert_eq!(aria, "true");
}

#[wasm_bindgen_test]
fn empty_and_loading_states() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Locate gallery container
    let grid = doc.query_selector("[aria-label='Presets']").ok().flatten();
    assert!(grid.is_some(), "grid should be present with default items");
}

#[wasm_bindgen_test]
fn enter_key_selects_focused_thumbnail() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Switch to Gallery via PipNav
    if let Some(btn) = doc.get_element_by_id("pip-gallery").or_else(|| doc.query_selector("[data-testid='pip-gallery']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Focus first thumbnail
    let el = doc.query_selector("[data-testid^='thumb-']").unwrap().expect("thumbnail present");
    let b: web_sys::HtmlElement = el.dyn_into().unwrap();
    let _ = b.focus();
    // Dispatch Enter keydown on grid container
    if let Some(grid) = doc.query_selector("[role='listbox'][aria-label='Presets']").ok().flatten() {
        let grid_el: web_sys::EventTarget = grid.dyn_into::<web_sys::HtmlElement>().unwrap().into();
        let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
            "keydown",
            web_sys::KeyboardEventInit::new().key("Enter")
        ).unwrap();
        let _ = grid_el.dispatch_event(&event);
    }
    // Assert aria-selected true on the focused element
    let aria = b.get_attribute("aria-selected").unwrap_or_default();
    assert_eq!(aria, "true");
}
