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

#[wasm_bindgen_test]
fn history_size_slider_updates_aria() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Navigate to Easel
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    // Seed snapshots
    for i in 0..3u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("s{i}"), &"about:blank".to_string()); }
    // Focus history (Alt+4)
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let ev_focus = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("4").alt_key(true)).unwrap();
    let _ = body.dispatch_event(&ev_focus);
    // Slider element (data-testid)
    let slider = doc.query_selector("[data-testid='thumb-size-slider']").unwrap().unwrap();
    let slider_el: web_sys::HtmlElement = slider.dyn_into().unwrap();
    let initial = slider_el.get_attribute("aria-valuenow").unwrap_or_default();
    // Simulate increment (keyboard ArrowRight)
    let ev_inc = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("ArrowRight")).unwrap();
    let _ = slider_el.dispatch_event(&ev_inc);
    let after = slider_el.get_attribute("aria-valuenow").unwrap_or_default();
    assert_ne!(initial, after, "aria-valuenow should change after ArrowRight");
}

#[wasm_bindgen_test]
fn history_nav_buttons_disable_at_bounds() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    for i in 0..2u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("b{i}"), &"about:blank".to_string()); }
    // Focus history
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let ev_focus = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("4").alt_key(true)).unwrap();
    let _ = body.dispatch_event(&ev_focus);
    // Select newest (right-most)
    if let Some(list) = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").ok() {
        let len = list.length();
        if len > 0 { let last = list.item(len-1).unwrap(); let btn: web_sys::HtmlElement = last.dyn_into().unwrap(); btn.click(); }
    }
    // Next button should be disabled
    if let Some(next_btn) = doc.query_selector("[data-testid='history-nav-next']").ok().flatten() {
        let el: web_sys::HtmlElement = next_btn.dyn_into().unwrap();
        assert_eq!(el.get_attribute("disabled").unwrap_or_default(), "true", "Next disabled at newest bound");
    }
}

#[wasm_bindgen_test]
fn history_focus_moves_to_selected_button() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    for i in 0..4u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("f{i}"), &"about:blank".to_string()); }
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let ev_focus = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("4").alt_key(true)).unwrap();
    let _ = body.dispatch_event(&ev_focus);
    // Select second element
    if let Some(list) = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").ok() {
        if list.length() > 1 { let el = list.item(1).unwrap(); let btn: web_sys::HtmlElement = el.dyn_into().unwrap(); btn.click(); }
    }
    // After selection, that element should be focused (active element check)
    let active = doc.active_element().unwrap();
    assert_eq!(active.get_attribute("data-snapshot-id").is_some(), true, "Active element carries snapshot id");
    assert_eq!(active.get_attribute("aria-selected").unwrap_or_default(), "true", "Active selected after click");
}
