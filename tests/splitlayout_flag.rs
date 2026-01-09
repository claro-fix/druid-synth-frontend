//! Smoke tests for SplitLayout mounting (post-12b: no runtime flag).

#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
extern crate pf_synth_preset_editor;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn splitlayout_mounts_by_default() {
    let win = web_sys::window().unwrap();
    // Clear any legacy flag remnants
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.remove_item("ui:new");
    }
    pf_synth_preset_editor::run_app();
    let doc = win.document().unwrap();
    let el = doc.query_selector("[data-testid=splitlayout-root]").unwrap();
    assert!(el.is_some(), "SplitLayout root should mount by default");
}
