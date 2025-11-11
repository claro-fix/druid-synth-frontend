#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
// WASM integration test: Counts→Binary shows a toast with Undo; clicking Undo reverts values and dismisses the toast.
use wasm_bindgen_test::*;
use wasm_bindgen::JsValue;
use web_sys::{window, Document, Element, HtmlElement, MouseEvent};
use wasm_bindgen::JsCast; // for dyn_into on Node/HtmlElement/Element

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

fn button_with_text_within(root: &Element, contains_a: &str, contains_b: &str) -> Option<Element> {
    let list = root.query_selector_all("button").ok()?;
    for i in 0..list.length() {
        if let Some(node) = list.item(i) {
            let txt = node.text_content().unwrap_or_default();
            if txt.contains(contains_a) && txt.contains(contains_b) {
                return node.dyn_into::<Element>().ok();
            }
        }
    }
    None
}

fn button_with_exact_text_within(root: &Element, exact: &str) -> Option<Element> {
    let list = root.query_selector_all("button").ok()?;
    for i in 0..list.length() {
        if let Some(node) = list.item(i) {
            if node.text_content().as_deref() == Some(exact) {
                return node.dyn_into::<Element>().ok();
            }
        }
    }
    None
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

fn parse_input_value(selector: &str) -> f64 {
    let el = doc().query_selector(selector).unwrap().unwrap();
    let input = el.dyn_into::<web_sys::HtmlInputElement>().unwrap();
    input.value().parse::<f64>().unwrap_or(0.0)
}

#[wasm_bindgen_test(async)]
async fn counts_to_binary_toast_and_undo() {
    if !webdriver_present() {
        web_sys::console::warn_1(&JsValue::from_str("toast_wasm::counts_to_binary_toast_and_undo skipped (no WebDriver)"));
        return; // soft skip when driver not present
    }

    // Mount app (new UI default); ensure clean body
    pf_synth_preset_editor::run_app();

    // Wait for at least one grid cell to appear
    let cell = wait_for_selector("[role=gridcell]", 200).await.expect("grid cell to appear");

    // Select the first cell
    click(&cell);

    // Click '+' twice within the cell to set value to 2.0
    let plus = button_with_exact_text_within(&cell, "+").expect("plus button in cell");
    click(&plus);
    click(&plus);

    // Read the input value (Activation value 1)
    let v_before = parse_input_value("input[aria-label='Activation value 1']");
    assert!(v_before >= 2.0 - 1e-6, "expected value >= 2.0 before transform, got {}", v_before);

    // Find and click the Counts→Binary toolbar button (search globally for a button containing both words)
    let root = doc().body().unwrap().dyn_into::<Element>().unwrap();
    let counts_btn = button_with_text_within(&root, "Counts", "Binary").expect("Counts→Binary button");
    click(&counts_btn);

    // A toast should appear with class 'toast' and contain an Undo button
    let toast = wait_for_selector("div.toast", 200).await.expect("toast to appear");
    let undo_btn = button_with_exact_text_within(&toast, "Undo").expect("Undo button inside toast");

    // Value should now be 1.0 (binary)
    let v_after = parse_input_value("input[aria-label='Activation value 1']");
    assert!((v_after - 1.0).abs() < 1e-6, "expected 1.0 after Counts→Binary, got {}", v_after);

    // Click Undo in toast; value should revert to previous (≈2.0) and toast should dismiss
    click(&undo_btn);
    // Allow state to settle
    gloo::timers::future::TimeoutFuture::new(50).await;

    let v_restored = parse_input_value("input[aria-label='Activation value 1']");
    assert!(v_restored >= 2.0 - 1e-6, "expected value restored to >= 2.0 after Undo, got {}", v_restored);

    // Toast should be gone
    assert!(doc().query_selector("div.toast").unwrap().is_none(), "toast should be dismissed after Undo click");
}
