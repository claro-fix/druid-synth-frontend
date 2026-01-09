#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn thumb_active_outline_and_size_variable_applied() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Navigate to Easel page (history strip lives there)
    if let Some(btn) = doc.get_element_by_id("pip-easel").or_else(|| doc.query_selector("[data-testid='pip-easel']").ok().flatten()) {
        let el: web_sys::HtmlElement = btn.dyn_into().unwrap(); el.click();
    }
    // Seed snapshots
    for i in 0..3u32 { pf_synth_preset_editor::history_ring::push_snapshot(&format!("sty{i}"), &"about:blank".to_string()); }
    // Select last snapshot to activate
    if let Some(list) = doc.query_selector_all("[data-testid='history-strip'] .history-thumb").ok() {
        let len = list.length();
        if len > 0 { let el = list.item(len-1).unwrap(); let btn: web_sys::HtmlElement = el.dyn_into().unwrap(); btn.click(); }
    }
    // Ensure .thumb-active applied and outline width >=2px
    if let Ok(Some(active)) = doc.query_selector("[data-testid='history-strip'] .history-thumb.thumb-active") {
        let style = web_sys::window().unwrap().get_computed_style(&active).unwrap().unwrap();
        let outline_width = style.get_property_value("outline-width").unwrap_or_default();
        assert!(outline_width.contains("2px"), "Expected 2px outline, got: {outline_width}");
    } else { panic!("Active thumbnail not found"); }
    // Check the size variable is reflected in width style after changing slider
    // Focus history region (Alt+4)
    let body: web_sys::EventTarget = doc.body().unwrap().into();
    let ev_focus = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("4").alt_key(true)).unwrap();
    let _ = body.dispatch_event(&ev_focus);
    // Increase size with ArrowRight on slider twice
    if let Ok(Some(slider)) = doc.query_selector("[data-testid='thumb-size-slider']") {
        let slider_el: web_sys::HtmlElement = slider.dyn_into().unwrap();
        for _ in 0..2 { let ev_inc = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("ArrowRight")).unwrap(); let _ = slider_el.dispatch_event(&ev_inc); }
    }
    // Recompute first thumb width
    if let Ok(Some(first)) = doc.query_selector("[data-testid='history-strip'] .history-thumb") {
        let style = web_sys::window().unwrap().get_computed_style(&first).unwrap().unwrap();
        let width = style.get_property_value("width").unwrap_or_default();
        // Expect width to be > 72px (default) after increments
        let numeric = width.replace("px", "").parse::<f32>().unwrap_or(0.0);
        assert!(numeric > 72.0, "Expected width > 72px after slider increments, got {numeric}");
    }
}
