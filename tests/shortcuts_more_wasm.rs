#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{KeyboardEvent, KeyboardEventInit};
use wasm_bindgen::JsCast;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn dispatch_key(doc: &web_sys::Document, init: &KeyboardEventInit) {
    let evt = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", init).unwrap();
    doc.dispatch_event(&evt).unwrap();
}

#[wasm_bindgen_test]
fn history_prev_next_with_alt_brackets() {
    pf_synth_preset_editor::mount_shell_for_tests();
    let doc = web_sys::window().unwrap().document().unwrap();

    // Precondition: ensure there are at least two history items by simulating two renders.
    // Use Ctrl/Cmd+Enter twice to trigger renders via shortcuts.
    // First: Ctrl+Enter
    let init = KeyboardEventInit::new();
    init.set_ctrl_key(true);
    init.set_key("Enter");
    dispatch_key(&doc, &init);
    // Second: Ctrl+Enter again
    let init2 = KeyboardEventInit::new();
    init2.set_ctrl_key(true);
    init2.set_key("Enter");
    dispatch_key(&doc, &init2);

    // Move back with Alt+[
    let init_prev = KeyboardEventInit::new();
    init_prev.set_alt_key(true);
    init_prev.set_key("[");
    dispatch_key(&doc, &init_prev);

    // Move forward with Alt+]
    let init_next = KeyboardEventInit::new();
    init_next.set_alt_key(true);
    init_next.set_key("]");
    dispatch_key(&doc, &init_next);

    // We can't easily inspect internal selection from DOM; assert no panic and app remains focusable.
    assert!(doc.get_element_by_id("region-history").is_some());
}

#[wasm_bindgen_test]
fn save_shortcut_ctrl_s_on_easel() {
    pf_synth_preset_editor::mount_shell_for_tests();
    let doc = web_sys::window().unwrap().document().unwrap();

    // Focus canvas region to ensure we're not in an input.
    if let Some(el) = doc.get_element_by_id("region-canvas") {
        let _ = el.dyn_into::<web_sys::HtmlElement>().map(|e| e.focus());
    }

    // Trigger save with Ctrl+S
    let init = KeyboardEventInit::new();
    init.set_ctrl_key(true);
    init.set_key("s");
    dispatch_key(&doc, &init);

    // Presence checks; real side-effects verified in native tests.
    assert!(doc.get_element_by_id("region-left").is_some());
}
