#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
// Shell layout & token integration tests (browser DOM). Soft-skip when WebDriver absent.
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, CssStyleDeclaration};

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    // Manual override for in-browser runs: add ?manual=1 to the URL (or set localStorage.NO_HEADLESS="1").
    if let Some(win) = web_sys::window() {
        if let Ok(loc) = win.location().href() {
            if loc.contains("manual=1") {
                return true;
            }
        }
        if let Ok(Some(storage)) = win.local_storage() {
            if storage.get_item("NO_HEADLESS").ok().flatten().as_deref() == Some("1") {
                return true;
            }
        }
    }
    std::env::var("GECKODRIVER").is_ok() || std::env::var("CHROMEDRIVER").is_ok() || std::env::var("NO_HEADLESS").is_ok()
}

fn inject_tokens() {
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let body = doc.body().unwrap();
    if doc.query_selector("style[data-test=design-tokens]").unwrap().is_none() {
        let style_el = doc.create_element("style").unwrap();
        style_el.set_attribute("data-test", "design-tokens").unwrap();
        style_el.set_inner_html(include_str!("../style/design_tokens.css"));
        body.append_child(&style_el).unwrap();
    }
}

fn mount_app() -> (web_sys::Window, web_sys::Document) {
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    // Ensure dark theme default applied if not present
    if let Some(body) = doc.body() {
        if body.get_attribute("class").map(|c| !c.contains("theme-")).unwrap_or(true) {
            body.set_attribute("class", "theme-dark").ok();
        }
    }
    pf_synth_preset_editor::run_app();
    (win, doc)
}

async fn wait_for_selector(doc: &web_sys::Document, selector: &str, attempts: u32, delay_ms: u64) -> Option<web_sys::Element> {
    for _ in 0..attempts {
        if let Ok(el) = doc.query_selector(selector) {
            if el.is_some() {
                return el;
            }
        }
        gloo::timers::future::sleep(std::time::Duration::from_millis(delay_ms)).await;
    }
    None
}

#[wasm_bindgen_test]
async fn shell_layout_tokens_apply() {
    if !webdriver_present() {
        web_sys::console::warn_1(&"shell_layout_tokens_apply skipped (no WebDriver)".into());
        return;
    }
    inject_tokens();
    let (win, doc) = mount_app();
    let root = wait_for_selector(&doc, ".splitlayout-root", 40, 25).await.expect("splitlayout-root mounts");
    let left = wait_for_selector(&doc, ".splitlayout-left", 40, 25).await.expect("left pane present");
    let gutter = wait_for_selector(&doc, ".splitlayout-gutter", 40, 25).await.expect("gutter present");
    // Focus gutter to trigger outline styles.
    gutter.dyn_ref::<HtmlElement>().unwrap().focus().unwrap();

    let style_left: CssStyleDeclaration = win.get_computed_style(&left).unwrap().unwrap();
    let style_gutter: CssStyleDeclaration = win.get_computed_style(&gutter).unwrap().unwrap();

    let bg_left = style_left.get_property_value("background-color").unwrap_or_default();
    assert!(bg_left.trim() != "rgba(0, 0, 0, 0)", "left pane background should derive from token");

    let outline_color = style_gutter.get_property_value("outline-color").unwrap_or_default();
    assert!(outline_color.trim() != "rgba(0, 0, 0, 0)", "gutter outline should use focus ring token");

    let padding_panel = style_left.get_property_value("padding-top").unwrap_or_default(); // may be empty if no direct padding on container
                                                                                          // Presence of tokens (not strictly required here) but sanity check no hard-coded fallback like #111
    assert!(!outline_color.contains("#ff9900"), "legacy hard-coded accent should be gone");

    // Assert no inline style hex usage in subtree for shell-critical patterns
    let descendants = root.query_selector_all("[style]").unwrap();
    for i in 0..descendants.length() {
        if let Some(node) = descendants.item(i) {
            if let Some(el) = node.dyn_ref::<web_sys::Element>() {
                if let Some(style_attr) = el.get_attribute("style") {
                    assert!(!style_attr.contains("grid-template-columns"), "inline grid column style should be removed");
                    assert!(!style_attr.contains("background:#"), "inline hard-coded background hex found: {style_attr}");
                }
            }
        }
    }
}

#[wasm_bindgen_test]
async fn shell_grid_columns_clamp() {
    if !webdriver_present() {
        web_sys::console::warn_1(&"shell_grid_columns_clamp skipped (no WebDriver)".into());
        return;
    }
    inject_tokens();
    let (win, doc) = mount_app();
    let body_el = wait_for_selector(&doc, ".splitlayout-body", 40, 25).await.expect("splitlayout-body present");
    let style = win.get_computed_style(&body_el).unwrap().unwrap();
    let cols = style.get_property_value("grid-template-columns").unwrap_or_default();
    assert!(cols.contains("1fr"), "third track should be flexible 1fr");
    // Parse first track width (expect px before space)
    let first_track = cols.split_whitespace().next().unwrap_or("");
    if first_track.ends_with("px") {
        if let Some(px) = first_track.trim_end_matches("px").parse::<f64>().ok() {
            assert!(px >= 280.0 && px <= 800.0, "left width {:.2} outside expected clamp range", px);
            // 50% of typical 1600 viewport upper bound
        }
    }
    // Default gutter track should be 8px
    assert!(cols.contains("8px"), "gutter track expected 8px (found: {cols})");
}

#[wasm_bindgen_test]
async fn shell_no_inline_styles() {
    if !webdriver_present() {
        web_sys::console::warn_1(&"shell_no_inline_styles skipped (no WebDriver)".into());
        return;
    }
    inject_tokens();
    let (_win, doc) = mount_app();
    let root = wait_for_selector(&doc, ".splitlayout-root", 40, 25).await.expect("splitlayout-root mounts");
    let styled = root.query_selector_all("[style]").unwrap();
    for i in 0..styled.length() {
        if let Some(node) = styled.item(i) {
            if let Some(el) = node.dyn_ref::<web_sys::Element>() {
                if let Some(style_attr) = el.get_attribute("style") {
                    // Allow data-test harness style tags, but block shell layout inline styles.
                    assert!(!style_attr.contains("grid-template-columns"), "Unexpected inline grid style: {style_attr}");
                    assert!(!style_attr.contains("position: relative"), "Unexpected inline position style: {style_attr}");
                }
            }
        }
    }
}

#[wasm_bindgen_test]
async fn shell_theme_switch() {
    if !webdriver_present() {
        web_sys::console::warn_1(&"shell_theme_switch skipped (no WebDriver)".into());
        return;
    }
    inject_tokens();
    let (win, doc) = mount_app();
    let body = doc.body().unwrap();
    let left = wait_for_selector(&doc, ".splitlayout-left", 40, 25).await.expect("left pane present");
    let dark_bg = win.get_computed_style(&left).unwrap().unwrap().get_property_value("background-color").unwrap_or_default();
    // Switch to light theme
    body.set_attribute("class", "theme-light").unwrap();
    gloo::timers::future::sleep(std::time::Duration::from_millis(50)).await; // allow style recompute
    let light_bg = win.get_computed_style(&left).unwrap().unwrap().get_property_value("background-color").unwrap_or_default();
    assert_ne!(dark_bg, light_bg, "background color should change when theme class switches (dark vs light)");
}

// Completion marker
#[wasm_bindgen_test]
fn zzz_shell_layout_suite_completed_marker() {
    web_sys::console::info_1(&"wasm-tests(shell_layout): COMPLETED".into());
    assert!(true);
}
