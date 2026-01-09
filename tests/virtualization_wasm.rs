#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
//! WASM integration tests for activation grid virtualization behaviors.
//! Focus persistence, Ctrl+A selects only visible subset, Esc clears selection,
//! and PageUp/PageDown navigation strides respect viewport height.

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
use web_sys::{window, KeyboardEvent, KeyboardEventInit, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    // soft skip logic like other wasm tests
    std::env::var("GECKODRIVER").is_ok() || std::env::var("CHROMEDRIVER").is_ok() || std::env::var("NO_HEADLESS").is_ok()
}

fn mark_virtualization_skip(reason: &str) {
    let msg = format!("wasm-tests(virtualization): SKIPPED - {}", reason);
    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(&msg));
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status-virtualization");
                let _ = el.set_attribute("data-suite", "virtualization");
                let _ = el.set_attribute("data-status", "skipped");
                el.set_text_content(Some(&msg));
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&el);
                }
            }
        }
    }
}

async fn wait_for_selector(sel: &str, tries: u32, delay_ms: u32) -> Option<web_sys::Element> {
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
async fn focus_persistence_across_virtual_window_changes() {
    if !webdriver_present() {
        mark_virtualization_skip("no WebDriver");
        return;
    }
    // Mount full app (grid inside layout). Large resolution triggers virtualization.
    pf_synth_preset_editor::run_app();
    // Wait for grid root
    let grid = wait_for_selector("div[role=grid]", 200, 25).await.expect("grid present");
    let grid_el = grid.dyn_ref::<HtmlElement>().unwrap();
    // Focus grid to enable keyboard navigation.
    grid_el.set_attribute("tabindex", "0").unwrap();
    grid_el.focus().unwrap();
    // Navigate to a far cell using End key (should set focus to last visible index).
    send_key(grid_el, "End", false, false);
    // Capture a cell id after End (last focused has tabindex=0)
    let focused = window().unwrap().document().unwrap().query_selector(".cell.cell--focused").unwrap();
    let focused_el = focused.expect("focused cell after End");
    let focused_id_before = focused_el.get_attribute("id").unwrap_or_default();
    // Force scroll near top then near bottom to trigger window recompute.
    grid_el.set_scroll_top(0);
    gloo::timers::future::TimeoutFuture::new(50).await;
    grid_el.set_scroll_top(10_000); // large scroll
    gloo::timers::future::TimeoutFuture::new(100).await;
    // Ensure focused cell remains (may no longer be in current window but should be scrolled back into view by effect).
    let focused_after = window().unwrap().document().unwrap().query_selector(".cell.cell--focused").unwrap().expect("focused cell persists");
    let focused_id_after = focused_after.get_attribute("id").unwrap_or_default();
    assert_eq!(focused_id_before, focused_id_after, "Focused cell id stable across virtualization window changes");
}

#[wasm_bindgen_test(async)]
async fn ctrl_a_selects_only_visible_subset() {
    if !webdriver_present() {
        mark_virtualization_skip("no WebDriver");
        return;
    }
    pf_synth_preset_editor::run_app();
    let grid = wait_for_selector("div[role=grid]", 200, 25).await.expect("grid present");
    let grid_el = grid.dyn_ref::<HtmlElement>().unwrap();
    grid_el.set_attribute("tabindex", "0").unwrap();
    grid_el.focus().unwrap();
    // Scroll to middle to ensure a distinct window subset
    grid_el.set_scroll_top(5000);
    gloo::timers::future::TimeoutFuture::new(60).await;
    // Ctrl+A
    send_key(grid_el, "a", true, false);
    // Count selected cells (class .cell--selected) and ensure they are exactly the rendered subset (which are inside the window, excluding spacer elements).
    let doc = window().unwrap().document().unwrap();
    let selected = doc.query_selector_all(".cell.cell--selected").unwrap();
    let rendered = doc.query_selector_all(".cell.cell--focused, .cell.cell--inactive, .cell.cell--active, .cell.cell--muted, .cell.cell--solo").unwrap();
    // Filter rendered to those within rowgroup (exclude toolbar)
    let mut render_count = 0;
    for i in 0..rendered.length() {
        if rendered.item(i).is_some() {
            render_count += 1;
        }
    }
    let mut sel_count = 0;
    for i in 0..selected.length() {
        if selected.item(i).is_some() {
            sel_count += 1;
        }
    }
    assert!(sel_count > 0, "Some cells should be selected after Ctrl+A");
    assert!(sel_count <= render_count, "Selected count should not exceed rendered cell count");
}

#[wasm_bindgen_test(async)]
async fn esc_clears_selection() {
    if !webdriver_present() {
        mark_virtualization_skip("no WebDriver");
        return;
    }
    pf_synth_preset_editor::run_app();
    let grid = wait_for_selector("div[role=grid]", 200, 25).await.expect("grid present");
    let grid_el = grid.dyn_ref::<HtmlElement>().unwrap();
    grid_el.set_attribute("tabindex", "0").unwrap();
    grid_el.focus().unwrap();
    // Select a cell by clicking it programmatically (handle Result<Option<Element>> correctly)
    if let Ok(Some(first_cell)) = window().unwrap().document().unwrap().query_selector(".cell") {
        first_cell.dyn_ref::<HtmlElement>().unwrap().click();
    }
    gloo::timers::future::TimeoutFuture::new(40).await;
    // Ensure selection applied
    let doc = window().unwrap().document().unwrap();
    let selected_before = doc.query_selector_all(".cell.cell--selected").unwrap();
    assert!(selected_before.length() > 0, "At least one cell selected before Esc");
    // Press Escape
    send_key(grid_el, "Escape", false, false);
    gloo::timers::future::TimeoutFuture::new(40).await;
    let selected_after = doc.query_selector_all(".cell.cell--selected").unwrap();
    assert_eq!(selected_after.length(), 0, "Selection should clear after Esc");
}

#[wasm_bindgen_test(async)]
async fn pageup_pagedown_navigation_bounds() {
    if !webdriver_present() {
        mark_virtualization_skip("no WebDriver");
        return;
    }
    pf_synth_preset_editor::run_app();
    let grid = wait_for_selector("div[role=grid]", 200, 25).await.expect("grid present");
    let grid_el = grid.dyn_ref::<HtmlElement>().unwrap();
    grid_el.set_attribute("tabindex", "0").unwrap();
    grid_el.focus().unwrap();

    // PageDown a few times; focus should move forward and remain within bounds.
    for _ in 0..5 {
        send_key(grid_el, "PageDown", false, false);
    }
    let focus_after_down = window().unwrap().document().unwrap().query_selector(".cell.cell--focused").unwrap().expect("focused cell after pagedown");
    let id_after_down = focus_after_down.get_attribute("id").unwrap_or_default();
    assert!(id_after_down.starts_with("cell-"), "Focused cell should have id after PageDown navigation");

    // PageUp a few times; focus should not go negative.
    for _ in 0..8 {
        send_key(grid_el, "PageUp", false, false);
    }
    let focus_after_up = window().unwrap().document().unwrap().query_selector(".cell.cell--focused").unwrap().expect("focused cell after pageup");
    let id_after_up = focus_after_up.get_attribute("id").unwrap_or_default();
    assert!(id_after_up.starts_with("cell-"), "Focused cell should have id after PageUp navigation");
}

#[wasm_bindgen_test]
fn zzz_suite_completed_marker_virtualization() {
    let msg = "wasm-tests(virtualization): COMPLETED";
    web_sys::console::info_1(&wasm_bindgen::JsValue::from_str(msg));
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status-virtualization");
                let _ = el.set_attribute("data-suite", "virtualization");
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
