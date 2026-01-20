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
async fn pip_nav_switches_active() {
    pf_synth_preset_editor::mount_pip_nav_for_tests();
    let doc = web_sys::window().unwrap().document().unwrap();
    let pip_gallery = wait_for(&doc, "[data-testid=pip-gallery]").await;
    let pip_creator = wait_for(&doc, "[data-testid=pip-creator]").await;

    let gallery_class = pip_gallery.get_attribute("class").unwrap_or_default();
    let creator_class_initial = pip_creator.get_attribute("class").unwrap_or_default();
    assert!(gallery_class.contains("pip--active"));
    assert!(!creator_class_initial.contains("pip--active"));

    pip_creator
        .dyn_ref::<web_sys::HtmlElement>()
        .expect("pip creator is an element")
        .click();
    sleep(Duration::from_millis(10)).await;

    let gallery_class_after = pip_gallery.get_attribute("class").unwrap_or_default();
    let creator_class_after = pip_creator.get_attribute("class").unwrap_or_default();
    assert!(creator_class_after.contains("pip--active"));
    assert!(!gallery_class_after.contains("pip--active"));
}
