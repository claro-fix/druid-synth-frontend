#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount() { pf_synth_preset_editor::mount_shell_for_tests(); }

fn get_doc() -> web_sys::Document { web_sys::window().unwrap().document().unwrap() }

#[wasm_bindgen_test]
fn current_previous_canvas_labels_present() {
    mount();
    let doc = get_doc();
    // Switch to Easel page (pip id may be stable)
    if let Some(btn) = doc.get_element_by_id("pip-easel") { let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click(); }
    // Push a few snapshots so current/previous exist
    for i in 0..3u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("hash{i}"), "about:blank"); }
    // Query current canvas
    let canvases = doc.query_selector_all(".canvas-slot.current, .canvas-slot.previous").unwrap();
    let mut found_current = false;
    let mut found_previous = false;
    for i in 0..canvases.length() { if let Some(node) = canvases.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); let label = el.get_attribute("aria-label").unwrap_or_default(); if label.starts_with("Current snapshot") { found_current = true; } if label.starts_with("Previous snapshot") { found_previous = true; } } }
    assert!(found_current, "current canvas aria-label not found or malformed");
    assert!(found_previous, "previous canvas aria-label not found or malformed");
}

#[wasm_bindgen_test]
fn history_previous_has_restore_suffix_and_escape_clears_selection() {
    mount();
    let doc = get_doc();
    if let Some(btn) = doc.get_element_by_id("pip-easel") { let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click(); }
    for i in 0..5u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("h{i}"), "about:blank"); }
    // Ensure recent-in-canvas is enabled to expose previous labeling logic
    // Toggle recent if not enabled (button data-testid toggle-recent)
    if let Ok(Some(toggle)) = doc.query_selector("[data-testid='toggle-recent']") { let el: web_sys::HtmlElement = toggle.dyn_into().unwrap(); if el.get_attribute("aria-pressed") != Some("true".into()) { el.click(); } }
    // Find a previous thumbnail label with restore suffix
    let thumbs = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").unwrap();
    let mut found_restore_suffix = false;
    for i in 0..thumbs.length() { if let Some(node) = thumbs.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); let label = el.get_attribute("aria-label").unwrap_or_default(); if label.contains("Restore to Easel") { found_restore_suffix = true; } } }
    assert!(found_restore_suffix, "no previous thumbnail with restore suffix found");
    // Select the newest thumb (right-most)
    if thumbs.length() > 0 { let last = thumbs.item(thumbs.length()-1).unwrap(); let btn: web_sys::HtmlElement = last.dyn_into().unwrap(); btn.click(); }
    // Press Escape (plain) to clear selection
    let esc_ev = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("Escape")).unwrap();
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let _ = body.dispatch_event(&esc_ev);
    // Verify no thumbnail is selected
    let thumbs2 = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").unwrap();
    for i in 0..thumbs2.length() { if let Some(node) = thumbs2.item(i) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); assert_ne!(el.get_attribute("aria-selected"), Some("true".into()), "Escape did not clear selection"); } }
}

#[wasm_bindgen_test]
fn history_prev_next_buttons_focusable() {
    mount();
    let doc = get_doc();
    if let Some(btn) = doc.get_element_by_id("pip-easel") { let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click(); }
    for i in 0..3u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("g{i}"), "about:blank"); }
    let prev_btn = doc.query_selector("[data-testid='history-prev-btn']").ok().flatten();
    let next_btn = doc.query_selector("[data-testid='history-next-btn']").ok().flatten();
    assert!(prev_btn.is_some(), "Prev button missing");
    assert!(next_btn.is_some(), "Next button missing");
    // Focus prev and ensure document.activeElement changes
    if let (Some(p), Some(n)) = (prev_btn, next_btn) {
        let p_el: web_sys::HtmlElement = p.dyn_into().unwrap();
        p_el.focus();
        let active = doc.active_element().unwrap();
        assert_eq!(active.id(), p_el.id(), "Prev button did not receive focus");
        let n_el: web_sys::HtmlElement = n.dyn_into().unwrap();
        n_el.focus();
        let active2 = doc.active_element().unwrap();
        assert_eq!(active2.id(), n_el.id(), "Next button did not receive focus");
    }
}
