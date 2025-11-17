#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn grid_renders_and_has_basic_aria() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Ensure Easel page active (default in SplitLayout, but be explicit)
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Find grid container
    let grid = doc.query_selector("[role='grid']").unwrap().expect("grid present");
    let el: web_sys::Element = grid;
    // aria-rowcount should be numeric and > 0 for default 128
    let rc = el.get_attribute("aria-rowcount").unwrap_or_default();
    let rc_num: usize = rc.parse().unwrap();
    assert!(rc_num > 0, "rowcount > 0");
    // At least one cell exists with row/col indices = 1
    let first = doc.query_selector("[aria-rowindex='1'][aria-colindex='1']").ok().flatten();
    assert!(first.is_some(), "first cell aria indices present");
}

#[wasm_bindgen_test]
fn esc_clears_selection_and_ctrl_a_selects_visible() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Click several cells to create a selection
    let cells = doc.query_selector_all("[role='checkbox'],[role='spinbutton']").unwrap();
    let len = cells.length();
    let mut clicked = 0;
    for i in 0..len { if clicked >= 3 { break; } if let Some(node) = cells.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); el.click(); clicked += 1; } }
    // Press Esc to clear
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let ev_esc = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("Escape")
    ).unwrap();
    let _ = body.dispatch_event(&ev_esc);
    // No cell should have aria-selected=true
    let sel = doc.query_selector_all("[aria-selected='true']").unwrap();
    assert_eq!(sel.length(), 0, "no selected after Esc");
    // Ctrl+A selects visible
    let ev_ca = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("a").ctrl_key(true)
    ).unwrap();
    let _ = body.dispatch_event(&ev_ca);
    let visible_sel = doc.query_selector_all("[role='checkbox'][aria-selected='true'],[role='spinbutton'][aria-selected='true']").unwrap();
    assert!(visible_sel.length() > 0, "some cells selected after Ctrl+A");
}

#[wasm_bindgen_test]
fn virtualization_spacers_present_for_large_grid() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Expect spacer divs when virtualization active
    // Heuristic: look for a child of grid container with inline style height > 0 before rowgroup
    let container = doc.query_selector("[role='grid']").unwrap().unwrap();
    // Count rowgroup elements
    let groups = doc.query_selector_all("[role='rowgroup']").unwrap();
    assert!(groups.length() >= 1, "rowgroup exists");
    // Find spacer divs by inline style height
    let divs = container.dyn_ref::<web_sys::Element>().unwrap().query_selector_all("div[style*='height']").unwrap();
    assert!(divs.length() >= 1, "spacer present (top or bottom)");
}
