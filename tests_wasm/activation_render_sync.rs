#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

// Ensure that editing an activation cell triggers a render (image URL change or history ring growth).
#[wasm_bindgen_test]
fn activation_edit_triggers_render() {
    mount_shell();
    let window = web_sys::window().unwrap();
    let doc = window.document().unwrap();
    // Activate Easel page explicitly.
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap();
        el.click();
    }
    // Capture current history ring length
    let initial_len = pf_synth_preset_editor::history_ring::get_visible_owned(8).len();
    // Find first numeric activation spinbutton cell
    let cell = doc.query_selector("[role='spinbutton']").unwrap();
    let Some(cell_el) = cell else { panic!("no spinbutton cell present") };
    let input: web_sys::HtmlElement = cell_el.dyn_into().unwrap();
    // Simulate a click to focus/select then dispatch input value change via keyboard events (Up arrow to increment)
    input.click();
    let ev_key = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new().key("ArrowUp")
    ).unwrap();
    let _ = input.dispatch_event(&ev_key);
    // Allow orchestrator debounce (250ms) + network fetch simulation; poll up to ~1s
    let mut attempts = 0;
    while attempts < 12 { // 12 * ~100ms ≈ 1.2s cap
        let len_now = pf_synth_preset_editor::history_ring::get_visible_owned(8).len();
        if len_now > initial_len { break; }
        attempts += 1;
        // Sleep using Promise microtask tick (busy-wait with timeout); in wasm32 tests we can use gloo timers.
        let done = std::rc::Rc::new(std::cell::Cell::new(false));
        let done2 = done.clone();
        let handle = gloo::timers::callback::Timeout::new(100, move || { done2.set(true); });
        while !done.get() { /* spin until timer fires */ }
        drop(handle);
    }
    assert!(pf_synth_preset_editor::history_ring::get_visible_owned(8).len() > initial_len, "history ring grew after activation edit (render triggered)");
}
