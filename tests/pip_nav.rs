#![cfg(all(target_arch = "wasm32", feature = "force-webdriver", feature = "test-api"))]
use std::time::Duration;
use gloo::timers::future::sleep;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

async fn wait_for(doc: &web_sys::Document, selector: &str) -> web_sys::Element {
    for _ in 0..20 {
        if let Ok(Some(el)) = doc.query_selector(selector) {
            return el;
        }
        sleep(Duration::from_millis(25)).await;
    }
    panic!("element not found: {selector}");
}

#[wasm_bindgen_test(async)]
async fn creator_top_controls_are_present_and_interactive() {
    pf_synth_preset_editor::mount_pip_nav_for_tests();
    let doc = web_sys::window().unwrap().document().unwrap();
    let hide_btn = wait_for(&doc, ".splitlayout-hide-btn").await;
    let theme_toggle = wait_for(&doc, "[data-testid=ui-theme-toggle]").await;
    let shape_toggle = wait_for(&doc, "[data-testid=canvas-shape-toggle]").await;
    let bg_toggle = wait_for(&doc, "[data-testid=canvas-bg-toggle]").await;

    assert!(hide_btn.is_connected());
    assert!(theme_toggle.is_connected());
    assert!(shape_toggle.is_connected());
    assert!(bg_toggle.is_connected());

    let dark_opt = wait_for(&doc, "#splitlayout-theme-select option[value=Dark]").await;
    dark_opt.dyn_ref::<web_sys::HtmlElement>().expect("theme option is clickable").click();
    sleep(Duration::from_millis(10)).await;
}
