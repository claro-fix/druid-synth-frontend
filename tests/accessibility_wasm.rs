#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
//! WASM integration tests for accessibility and keyboard announcements.
//! Verifies ARIA attributes, live regions updates, and editing flow triggers.

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
use web_sys::{window, KeyboardEvent, KeyboardEventInit, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    std::env::var("GECKODRIVER").is_ok() || std::env::var("CHROMEDRIVER").is_ok() || std::env::var("NO_HEADLESS").is_ok()
}

fn skip(reason: &str) {
    let msg = format!("wasm-tests(accessibility): SKIPPED - {}", reason);
    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(&msg));
    if let Some(win) = window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status-accessibility");
                let _ = el.set_attribute("data-suite", "accessibility");
                let _ = el.set_attribute("data-status", "skipped");
                el.set_text_content(Some(&msg));
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&el);
                }
            }
        }
    }
}

async fn wait(sel: &str, tries: u32, delay_ms: u32) -> Option<web_sys::Element> {
    for _ in 0..tries {
        if let Ok(Some(el)) = window().unwrap().document().unwrap().query_selector(sel) {
            return Some(el);
        }
        gloo::timers::future::TimeoutFuture::new(delay_ms).await;
    }
    None
}

fn send_key(target: &HtmlElement, key: &str, ctrl: bool, shift: bool) {
    let init = KeyboardEventInit::new();
    init.set_key(key);
    init.set_ctrl_key(ctrl);
    init.set_shift_key(shift);
    let ev = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&ev).unwrap();
}

#[wasm_bindgen_test(async)]
async fn aria_attributes_present_on_cells() {
    if !webdriver_present() {
        skip("no WebDriver");
        return;
    }
    pf_synth_preset_editor::run_app();
    let grid = wait("div[role=grid]", 200, 25).await.expect("grid present");
    let doc = window().unwrap().document().unwrap();
    // Wait for at least one cell
    let cell = wait(".cell", 200, 25).await.expect("cell present");
    // Validate core ARIA attributes
    let attrs = ["aria-rowindex", "aria-colindex", "aria-selected", "aria-label"]; // dynamic others depend on mode
    for a in attrs.iter() {
        assert!(cell.get_attribute(a).is_some(), "{} should be set", a);
    }
}

#[wasm_bindgen_test(async)]
async fn live_region_updates_on_navigation() {
    if !webdriver_present() {
        skip("no WebDriver");
        return;
    }
    pf_synth_preset_editor::run_app();
    let grid = wait("div[role=grid]", 200, 25).await.expect("grid present");
    let grid_el = grid.dyn_ref::<HtmlElement>().unwrap();
    grid_el.set_attribute("tabindex", "0").unwrap();
    grid_el.focus().unwrap();
    send_key(grid_el, "End", false, false);
    gloo::timers::future::TimeoutFuture::new(80).await;
    let zoom_live = window().unwrap().document().unwrap().query_selector("#aria-status-zoom").unwrap().expect("zoom live region");
    let txt = zoom_live.text_content().unwrap_or_default();
    assert!(txt.contains("Last cell") || txt.contains("row"), "zoom live region should contain navigation announcement, got '{}'", txt);
}

#[wasm_bindgen_test]
fn zzz_suite_completed_marker_accessibility() {
    let msg = "wasm-tests(accessibility): COMPLETED";
    web_sys::console::info_1(&wasm_bindgen::JsValue::from_str(msg));
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status-accessibility");
                let _ = el.set_attribute("data-suite", "accessibility");
                let _ = el.set_attribute("data-status", "completed");
                el.set_text_content(Some(msg));
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&el);
                }
            }
        }
    }
    assert!(true);
}
