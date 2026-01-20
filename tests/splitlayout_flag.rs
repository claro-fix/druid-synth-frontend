//! Smoke tests for SplitLayout mounting (post-12b: no runtime flag).

#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use std::time::Duration;
use gloo::timers::future::sleep;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn splitlayout_mounts_by_default() {
    let win = web_sys::window().unwrap();
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.remove_item("ui:new");
    }
    pf_synth_preset_editor::mount_shell_for_tests();
    let doc = win.document().unwrap();
    // Bounded wait for the root to appear to avoid flakiness in headless mode
    for _ in 0..20 {
        if let Ok(Some(el)) = doc.query_selector("[data-testid=splitlayout-root]") {
            assert!(el.is_some(), "SplitLayout root should mount by default");
            return;
        }
        sleep(Duration::from_millis(25)).await;
    }
    panic!("SplitLayout root not found");
}
