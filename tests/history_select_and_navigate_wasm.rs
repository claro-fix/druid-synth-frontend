#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]

use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
use web_sys::{window, Document, Element, HtmlElement, MouseEvent};

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    std::env::var("GECKODRIVER").is_ok() || std::env::var("CHROMEDRIVER").is_ok() || std::env::var("NO_HEADLESS").is_ok()
}

fn doc() -> Document {
    window().unwrap().document().unwrap()
}

fn click(el: &Element) {
    let evt = MouseEvent::new("click").unwrap();
    el.dispatch_event(&evt).unwrap();
}

fn q(sel: &str) -> Element {
    doc().query_selector(sel).unwrap().expect(sel)
}

async fn wait_for_selector(sel: &str, tries: u32) -> Option<Element> {
    for _ in 0..tries {
        if let Ok(Some(el)) = doc().query_selector(sel) {
            return Some(el);
        }
        gloo::timers::future::TimeoutFuture::new(20).await;
    }
    None
}

#[wasm_bindgen_test(async)]
async fn history_select_and_navigate() {
    if !webdriver_present() {
        web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str("history_select_and_navigate skipped (no WebDriver)"));
        return;
    }

    // Mount the app shell
    pf_synth_preset_editor::run_app();

    // Switch to Easel page if not already
    // Click Easel tab by data-testid
    if let Ok(Some(pip)) = doc().query_selector("[data-testid=pip-easel]") {
        click(&pip);
    }

    // Ensure history strip is present
    wait_for_selector("[data-testid=history-strip]", 200).await.expect("history strip present");

    // Trigger 3 snapshots via the Save button in the Easel header
    let save_sel = "button[aria-label='Save snapshot']";
    let save_btn = wait_for_selector(save_sel, 200).await.expect("save button present");
    click(&save_btn);
    gloo::timers::future::TimeoutFuture::new(20).await;
    click(&save_btn);
    gloo::timers::future::TimeoutFuture::new(20).await;
    click(&save_btn);
    gloo::timers::future::TimeoutFuture::new(50).await;

    // There should be at least 3 thumbnails. Click the newest (last thumb).
    let strip = q("[data-testid=history-strip]");
    let buttons = strip.query_selector_all(".history-thumb").unwrap();
    assert!(buttons.length() >= 3, "expected at least 3 history thumbs");

    // Click the last thumb (newest)
    let last = buttons.item(buttons.length() - 1).unwrap();
    let last_el: Element = last.dyn_into().expect("Node should be an Element");
    click(&last_el);
    gloo::timers::future::TimeoutFuture::new(30).await;

    // Current canvas aria-label should reflect selected id
    let canvas = q("[data-testid=workspace-canvas]");
    let label = canvas.get_attribute("aria-label").unwrap_or_default();
    assert!(label.contains("Current snapshot #"), "label should include selected snapshot id, got: {}", label);

    // Test Prev/Next buttons disabled/enabled behaviour
    let prev_btn = q("[data-testid=history-prev-btn]");
    let next_btn = q("[data-testid=history-next-btn]");
    // Newest selected => next is disabled; prev may be enabled if >1
    assert_eq!(next_btn.dyn_ref::<HtmlElement>().unwrap().get_attribute("disabled").is_some(), true, "Next should be disabled on newest");

    // Click Prev and verify aria-selected moves
    click(&prev_btn);
    gloo::timers::future::TimeoutFuture::new(30).await;
    let selected_after_prev = strip.query_selector(".history-thumb.history-thumb--selected").unwrap();
    assert!(selected_after_prev.is_some(), "one thumb should be selected after prev");

    // Click Next to move forward (if enabled)
    if next_btn.get_attribute("disabled").is_none() {
        click(&next_btn);
        gloo::timers::future::TimeoutFuture::new(30).await;
        let selected_after_next = strip.query_selector(".history-thumb.history-thumb--selected").unwrap();
        assert!(selected_after_next.is_some(), "one thumb should be selected after next");
    }
}
