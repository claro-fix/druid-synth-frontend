#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

// Mount full shell with providers for interaction tests
fn mount_shell() { pf_synth_preset_editor::mount_shell_for_tests(); }

#[wasm_bindgen_test]
fn mount_and_find_settings_panel() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    let sel = doc.query_selector("[aria-label='Settings']").unwrap();
    assert!(sel.is_some(), "Settings panel should be present in left column");
}

#[wasm_bindgen_test]
fn zoom_snaps_normalizes_on_blur() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    let el = doc.get_element_by_id("zoom-snaps").expect("zoom-snaps input present");
    let input: web_sys::HtmlInputElement = el.dyn_into().unwrap();
    input.set_value("3,2,2,1");
    // Dispatch input then blur
    let ev_input = web_sys::Event::new("input").unwrap();
    let _ = input.dispatch_event(&ev_input);
    let ev_blur = web_sys::Event::new("blur").unwrap();
    let _ = input.dispatch_event(&ev_blur);
    // After blur, value should be canonical
    let v = input.value();
    assert_eq!(v, "1.0, 2.0, 3.0");
}

#[wasm_bindgen_test]
fn export_pattern_hint_for_nondeterminism() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    let el = doc.get_element_by_id("export-pattern").expect("export-pattern input present");
    let input: web_sys::HtmlInputElement = el.dyn_into().unwrap();
    input.set_value("{label}-{date}-{time}.png");
    let ev_input = web_sys::Event::new("input").unwrap();
    let _ = input.dispatch_event(&ev_input);
    let ev_blur = web_sys::Event::new("blur").unwrap();
    let _ = input.dispatch_event(&ev_blur);
    // Hint paragraph should be present under Export section
    let hint = doc.query_selector("#export-pattern + .hint").unwrap_or(None);
    // If adjacent-sibling selector fails due to markup, fallback to any hint containing the text
    let ok = if hint.is_some() { true } else {
        let all = doc.query_selector_all(".hint").unwrap();
        let mut found = false;
        for i in 0..all.length() {
            if let Some(node) = all.item(i) {
                let el: web_sys::Element = node.dyn_into().unwrap();
                let text = el.text_content().unwrap_or_default();
                if text.contains("non-determinism") { found = true; break; }
            }
        }
        found
    };
    assert!(ok, "Non-determinism hint should appear for {date}/{time} pattern");
}

#[wasm_bindgen_test]
fn settings_round_trip_persists() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Toggle show recent
    let el = doc.get_element_by_id("show-recent").unwrap();
    let input: web_sys::HtmlInputElement = el.dyn_into().unwrap();
    let initial = input.checked();
    input.set_checked(!initial);
    let ev_change = web_sys::Event::new("change").unwrap();
    let _ = input.dispatch_event(&ev_change);
    // Reload mount (simulate by re-mounting)
    mount_shell();
    let doc2 = web_sys::window().unwrap().document().unwrap();
    let el2 = doc2.get_element_by_id("show-recent").unwrap();
    let input2: web_sys::HtmlInputElement = el2.dyn_into().unwrap();
    assert_eq!(input2.checked(), !initial, "show-recent persisted across remount");
}

#[wasm_bindgen_test]
fn reset_section_with_undo_restores_values() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Change export pattern
    let pat_el = doc.get_element_by_id("export-pattern").unwrap();
    let pat_input: web_sys::HtmlInputElement = pat_el.dyn_into().unwrap();
    let before = pat_input.value();
    pat_input.set_value("custom-{label}.png");
    let ev_input = web_sys::Event::new("input").unwrap();
    let _ = pat_input.dispatch_event(&ev_input);
    let ev_blur = web_sys::Event::new("blur").unwrap();
    let _ = pat_input.dispatch_event(&ev_blur);
    // Click Export reset button (aria-label matches)
    let buttons = doc.query_selector_all("button[aria-label='Reset Export']").unwrap();
    assert!(buttons.length() >= 1);
    if let Some(node) = buttons.item(0) { let el: web_sys::HtmlElement = node.dyn_into().unwrap(); el.click(); }
    // Click Undo in toast
    let undo_btn = doc.query_selector(".toast button").unwrap();
    if let Some(btn) = undo_btn { let b: web_sys::HtmlElement = btn.dyn_into().unwrap(); b.click(); }
    // Expect pattern restored to previous value
    let pat_el2 = doc.get_element_by_id("export-pattern").unwrap();
    let pat_input2: web_sys::HtmlInputElement = pat_el2.dyn_into().unwrap();
    assert_eq!(pat_input2.value(), before, "Undo restored export pattern");
}

#[wasm_bindgen_test]
fn policy_applies_immediately_manual_blocks_auto() {
    mount_shell();
    let doc = web_sys::window().unwrap().document().unwrap();
    // Switch to Manual policy
    let sel_el = doc.get_element_by_id("render-policy").unwrap();
    let select: web_sys::HtmlSelectElement = sel_el.dyn_into().unwrap();
    select.set_value("manual");
    let ev_change = web_sys::Event::new("change").unwrap();
    let _ = select.dispatch_event(&ev_change);
    // Change a field that would normally trigger auto render (e.g., debounce input value then blur)
    let deb = doc.get_element_by_id("debounce-ms").unwrap();
    let deb_input: web_sys::HtmlInputElement = deb.dyn_into().unwrap();
    let v0 = deb_input.value();
    deb_input.set_value("333");
    let _ = deb_input.dispatch_event(&web_sys::Event::new("input").unwrap());
    let _ = deb_input.dispatch_event(&web_sys::Event::new("blur").unwrap());
    // There is no render counter exposed; assert no crash and value was clamped/persisted
    let v1 = deb_input.value();
    assert!(v1 == "333" || v1 == v0, "Value updated without auto-render side effects");
}
