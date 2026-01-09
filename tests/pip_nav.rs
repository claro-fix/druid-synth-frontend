#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
extern crate pf_synth_preset_editor;

wasm_bindgen_test_configure!(run_in_browser);

fn enable_flag() {
    let win = web_sys::window().unwrap();
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.set_item("ui:new", "true");
    }
}

#[wasm_bindgen_test]
fn pip_nav_switches_active() {
    enable_flag();
    pf_synth_preset_editor::run_app();
    let doc = web_sys::window().unwrap().document().unwrap();
    let pip_gallery = doc.query_selector("[data-testid=pip-gallery]").unwrap().unwrap();
    let pip_easel = doc.query_selector("[data-testid=pip-easel]").unwrap().unwrap();
    let gallery_class = pip_gallery.get_attribute("class").unwrap_or_default();
    let easel_class_initial = pip_easel.get_attribute("class").unwrap_or_default();
    // Initially gallery should be active
    assert!(gallery_class.contains("pip--active"));
    assert!(!easel_class_initial.contains("pip--active"));
    // Click easel
    let evt = web_sys::MouseEvent::new("click").unwrap();
    pip_easel.dyn_ref::<web_sys::HtmlElement>().unwrap().dispatch_event(&evt).unwrap();
    // After click: easel active
    let gallery_class_after = pip_gallery.get_attribute("class").unwrap_or_default();
    let easel_class_after = pip_easel.get_attribute("class").unwrap_or_default();
    assert!(easel_class_after.contains("pip--active"));
    assert!(!gallery_class_after.contains("pip--active"));
}
