//! Smoke tests for new UI scaffolding behind runtime flag `ui:new=true`.

#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
extern crate pf_synth_preset_editor;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn legacy_renders_without_flag() {
    // Ensure no flag set
    let win = web_sys::window().unwrap();
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.remove_item("ui:new");
    }
    pf_synth_preset_editor::run_app();
    let doc = win.document().unwrap();
    // Legacy UI does not produce splitlayout-root element
    let el = doc.query_selector("[data-testid=splitlayout-root]").unwrap();
    assert!(el.is_none(), "SplitLayout should not mount without flag");
}

#[wasm_bindgen_test]
fn new_ui_renders_with_flag() {
    let win = web_sys::window().unwrap();
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.set_item("ui:new", "true");
    }
    pf_synth_preset_editor::run_app();
    let doc = win.document().unwrap();
    let el = doc.query_selector("[data-testid=splitlayout-root]").unwrap();
    assert!(el.is_some(), "SplitLayout root should mount when flag enabled");
}
