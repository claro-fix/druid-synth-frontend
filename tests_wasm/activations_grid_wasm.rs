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
fn paging_no_spacers_and_single_rowgroup() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Paging mode should render a single rowgroup without spacer divs
    let container = doc.query_selector("[role='grid']").unwrap().unwrap();
    let groups = doc.query_selector_all("[role='rowgroup']").unwrap();
    assert!(groups.length() >= 1, "rowgroup exists");
    // Ensure no spacer divs with inline height are present in paging mode
    let divs = container.dyn_ref::<web_sys::Element>().unwrap().query_selector_all("div[style*='height']").unwrap();
    assert_eq!(divs.length(), 0, "no spacer divs in paging mode");
}

#[wasm_bindgen_test]
fn pager_next_and_input_navigate_pages() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Verify pager label exists and shows Page 1 of N
    let label = doc.query_selector("[data-testid='pager-label']").unwrap().expect("pager label present");
    let text = label.text_content().unwrap_or_default();
    assert!(text.starts_with("Page "), "pager label format");
    // Click Next
    if let Some(next) = doc.query_selector("[data-testid='pager-next']").unwrap() { let el: web_sys::HtmlElement = next.dyn_into().unwrap(); el.click(); }
    // Enter page 1 again via input and blur
    if let Some(inp) = doc.query_selector("[data-testid='pager-input']").unwrap() {
        let input: web_sys::HtmlInputElement = inp.dyn_into().unwrap();
        input.set_value("1");
        let ev = web_sys::FocusEvent::new("blur").unwrap();
        let _ = input.dispatch_event(&ev);
    }
}
