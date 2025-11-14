#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn history_nav_alt_brackets_moves_selection() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Ensure we are on Easel page
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Seed the ring with a few entries via orchestrator global URL + hash push helper.
    // In this harness we don't render; we simulate by pushing directly.
    for i in 0..5u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("h{i}"), &format!("about:blank")); }
    // Focus the history region (Alt+4)
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("4").alt_key(true)
    ).unwrap();
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let _ = body.dispatch_event(&event);
    // Click the newest element to select (right-most)
    if let Some(last) = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").ok() {
        let len = last.length();
        if len > 0 { let el = last.item(len-1).unwrap(); let btn: web_sys::HtmlElement = el.dyn_into().unwrap(); btn.click(); }
    }
    // Press Alt+[ to move to previous (left)
    let ev_prev = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("[").alt_key(true)
    ).unwrap();
    let _ = body.dispatch_event(&ev_prev);
    // Now one of the thumbs should have aria-selected=true (and not the last one)
    let thumbs = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").unwrap();
    let mut selected_count = 0;
    let mut last_selected_is_last = false;
    let len = thumbs.length();
    for i in 0..len { if let Some(node) = thumbs.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); if el.get_attribute("aria-selected").unwrap_or_default() == "true" { selected_count += 1; if i == len-1 { last_selected_is_last = true; } } } }
    assert_eq!(selected_count, 1, "exactly one selected");
    assert!(!last_selected_is_last, "selection moved left from newest after Alt+[");
}
