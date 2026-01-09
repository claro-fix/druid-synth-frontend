#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn renders_k_items_and_navigates() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Go to Easel
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Ensure 'Show Recent in Canvas' is off to avoid K-1 behavior
    if let Some(toggle) = doc.query_selector("[data-testid='toggle-recent']").ok().flatten() {
        let btn: web_sys::HtmlElement = toggle.dyn_into().unwrap();
        // If currently pressed (true), click to disable
        if btn.get_attribute("aria-pressed").unwrap_or_default() == "true" { btn.click(); }
    }
    // Seed >= K entries in ring (default K=8)
    for i in 0..12u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("h{i}"), &"about:blank".to_string()); }
    // Count thumbs (should be exactly K=8 when len >= K and recent disabled)
    let thumbs = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").unwrap();
    let len = thumbs.length();
    assert_eq!(len, 8, "expected exactly K=8 thumbs rendered; got {}", len);
    // Select last (newest) and navigate left (Alt+[)
    if len > 0 { let last = thumbs.item(len-1).unwrap(); let el: web_sys::HtmlElement = last.dyn_into().unwrap(); el.click(); }
    let ev_prev = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("[").alt_key(true)
    ).unwrap();
    let _ = doc.body().unwrap().dispatch_event(&ev_prev);
    // Ensure exactly one selected and still within the strip
    let thumbs2 = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").unwrap();
    let mut selected_count = 0;
    for i in 0..thumbs2.length() { if let Some(node) = thumbs2.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); if el.get_attribute("aria-selected").unwrap_or_default() == "true" { selected_count += 1; } } }
    assert_eq!(selected_count, 1);
}
