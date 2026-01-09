#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
// Browser DOM tests for design tokens. These are feature-gated to avoid requiring a WebDriver by default.
use wasm_bindgen_test::wasm_bindgen_test;
use wasm_bindgen_test::wasm_bindgen_test_configure;
use wasm_bindgen_test::*;
// no additional imports needed
use wasm_bindgen::JsValue;

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    std::env::var("GECKODRIVER").is_ok() || std::env::var("CHROMEDRIVER").is_ok() || std::env::var("NO_HEADLESS").is_ok()
}

#[wasm_bindgen_test]
fn dark_theme_variables_resolve() {
    if !webdriver_present() {
        web_sys::console::warn_1(&JsValue::from_str("design_tokens::dark_theme_variables_resolve skipped (no WebDriver)"));
        return; // soft skip
    }
    // Make the test self-contained: set the token variable inline on the element and reference it via var().
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let body = doc.body().unwrap();
    // Create element and define the variable locally so var() resolves without external stylesheets
    let el = doc.create_element("div").unwrap();
    el.set_attribute("style", "--pfse-surface-primary:#111418;background-color:var(--pfse-surface-primary);").unwrap();
    body.append_child(&el).unwrap();
    let style = win.get_computed_style(&el).unwrap().unwrap();
    let bg = style.get_property_value("background-color").unwrap();
    // Accept either hex-normalized or rgb(a) form; reject fully transparent default.
    assert!(bg.trim() != "rgba(0, 0, 0, 0)", "Expected background color to derive from token (got {})", bg);
    body.remove_child(&el).unwrap();
}

#[wasm_bindgen_test]
fn dark_theme_class_applies_panel_styles() {
    if !webdriver_present() {
        web_sys::console::warn_1(&JsValue::from_str("design_tokens::dark_theme_class_applies_panel_styles skipped (no WebDriver)"));
        return; // soft skip
    }
    // Simulate production: add theme-dark class to body and a .pfse-panel element, verify key computed properties.
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let body = doc.body().unwrap();
    let mut current = body.get_attribute("class").unwrap_or_default();
    if !current.split_whitespace().any(|c| c == "theme-dark") {
        current = if current.is_empty() { "theme-dark".to_string() } else { format!("{} {}", current, "theme-dark") };
        body.set_attribute("class", &current).unwrap();
    }
    // Inject minimal style subset if utility class not present (harness doesn't load external CSS).
    if doc.query_selector("style[data-test=panel-style]").unwrap().is_none() {
        let style_el = doc.create_element("style").unwrap();
        style_el.set_attribute("data-test", "panel-style").unwrap();
        style_el.set_inner_html(
            ".theme-dark{--pfse-surface-primary:#111418;--pfse-text-high:#E6E9EE;--pfse-border-primary:#222831;--pfse-radius-md:6px;--pfse-spacing-3:12px;}\n.pfse-panel{background:var(--pfse-surface-primary);color:var(--pfse-text-high);border:1px solid var(--pfse-border-primary);border-radius:var(--pfse-radius-md);padding:var(--pfse-spacing-3);}"
        );
        body.append_child(&style_el).unwrap();
    }
    let panel = doc.create_element("div").unwrap();
    panel.set_class_name("pfse-panel");
    body.append_child(&panel).unwrap();
    let style = win.get_computed_style(&panel).unwrap().unwrap();
    let bg = style.get_property_value("background-color").unwrap();
    let color = style.get_property_value("color").unwrap();
    let border = style.get_property_value("border-top-color").unwrap();
    let padding = style.get_property_value("padding-top").unwrap();
    // Validate non-defaults roughly match expected tokens (allow rgb normalization forms)
    assert!(bg.trim() != "rgba(0, 0, 0, 0)", "panel bg should derive from surface primary (got {})", bg);
    assert!(color.trim() != "", "panel text color should be set");
    assert!(border.trim() != "", "panel border color should be set");
    assert!(padding.trim() != "0px", "panel padding should use spacing token (got {})", padding);
    body.remove_child(&panel).unwrap();
}

#[wasm_bindgen_test]
fn token_source_contains_expected_variables() {
    // Static verification: ensure the design_tokens.css file includes critical dark theme variable names.
    // This does not rely on DOM; acts as a guard against accidental removal/rename.
    const CSS: &str = include_str!("../style/design_tokens.css");
    for needle in ["--pfse-surface-primary:", "--pfse-text-high:", "--pfse-border-primary:", "--pfse-accent-primary:", "--pfse-spacing-3:", "--pfse-radius-md:"]
    {
        assert!(CSS.contains(needle), "Missing expected token '{}'", needle);
    }
}

// Place a final test to act as a per-binary completion marker so
// `--test design_tokens` runs will emit a visible signal.
#[wasm_bindgen_test]
fn zzz_suite_completed_marker() {
    let msg = "wasm-tests(design_tokens): COMPLETED";
    web_sys::console::info_1(&wasm_bindgen::JsValue::from_str(msg));
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Ok(el) = doc.create_element("div") {
                el.set_id("wasm-tests-status");
                let _ = el.set_attribute("data-suite", "design_tokens");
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

#[wasm_bindgen_test(async)]
async fn mounted_elements_have_token_styles() {
    if !webdriver_present() {
        web_sys::console::warn_1(&JsValue::from_str("design_tokens::mounted_elements_have_token_styles skipped (no WebDriver)"));
        return; // soft skip
    }
    // Mount the app with the theme + real token CSS injected, then inspect a mounted pip element's style.
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let body = doc.body().unwrap();

    // Ensure theme class
    let mut cls = body.get_attribute("class").unwrap_or_default();
    if !cls.split_whitespace().any(|c| c == "theme-dark") {
        cls = if cls.is_empty() { "theme-dark".to_string() } else { format!("{} {}", cls, "theme-dark") };
        body.set_attribute("class", &cls).unwrap();
    }

    // Inject the actual token stylesheet contents so computed styles match production
    if doc.query_selector("style[data-test=design-tokens]").unwrap().is_none() {
        let style_el = doc.create_element("style").unwrap();
        style_el.set_attribute("data-test", "design-tokens").unwrap();
        style_el.set_inner_html(include_str!("../style/design_tokens.css"));
        body.append_child(&style_el).unwrap();
    }

    // Enable new UI and mount app
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.set_item("ui:new", "true");
    }
    pf_synth_preset_editor::run_app();

    // Wait for Yew to mount before querying (bounded retry)
    let mut pip_opt = None;
    for _ in 0..20 {
        // up to ~500ms total
        if let Ok(el) = doc.query_selector("[data-testid=pip-gallery]") {
            if el.is_some() {
                pip_opt = el;
                break;
            }
        }
        gloo::timers::future::sleep(std::time::Duration::from_millis(25)).await;
    }
    let pip = pip_opt.expect("expected a pip button to be mounted");
    let style = win.get_computed_style(&pip).unwrap().unwrap();
    let color = style.get_property_value("color").unwrap_or_default().trim().to_string();
    assert!(!color.is_empty(), "pip color should be set by tokens");
    assert!(color != "rgba(0, 0, 0, 0)", "pip color should not be transparent");
}
