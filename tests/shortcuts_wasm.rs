#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::KeyboardEvent;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn region_focus_alt_1() {
    // Mount shell for tests (providers + shell)
    pf_synth_preset_editor::mount_shell_for_tests();
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    // Dispatch Alt+1
    let init = web_sys::KeyboardEventInit::new();
    init.set_alt_key(true);
    init.set_key("1");
    let evt = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    doc.dispatch_event(&evt).unwrap();
    // Assert focus moved to region-nav
    let active = doc.active_element().unwrap();
    assert_eq!(active.id(), "region-nav");
}
