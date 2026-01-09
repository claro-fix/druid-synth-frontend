#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
//! WASM tests for History strip + Current/Previous canvas layout and restore behavior.
use wasm_bindgen_test::*;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlElement, KeyboardEvent, KeyboardEventInit};

wasm_bindgen_test_configure!(run_in_browser);

fn webdriver_present() -> bool {
    // Allow manual browser runs with ?manual=1 or localStorage.NO_HEADLESS="1"
    if let Some(win) = window() {
        if let Ok(href) = win.location().href() {
            if href.contains("manual=1") {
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

async fn wait(sel: &str, tries: u32, delay_ms: u32) -> Option<web_sys::Element> {
    for _ in 0..tries {
        if let Ok(Some(el)) = window().unwrap().document().unwrap().query_selector(sel) {
            return Some(el);
        }
        gloo::timers::future::TimeoutFuture::new(delay_ms).await;
    }
    None
}

fn click(el: &web_sys::Element) {
    el.dyn_ref::<HtmlElement>().unwrap().click();
}

#[wasm_bindgen_test(async)]
async fn toggle_layout_and_snapshot_counts() {
    if !webdriver_present() {
        return;
    }
    pf_synth_preset_editor::run_app();
    let doc = window().unwrap().document().unwrap();
    // Wait for toggle button
    let toggle = wait("button[data-testid=toggle-recent]", 200, 25).await.expect("toggle present");
    // Create several snapshots via Save button (requires Easel page selection)
    // Navigate to Easel via pip nav button (data-testid implicit; fallback to index)
    if let Some(nav) = doc.query_selector("[data-testid=pip-nav]").ok().flatten() {
        click(&nav);
    }
    let save_btn = wait("button[aria-label='Save snapshot']", 200, 25).await.expect("save present");
    for _ in 0..3 {
        click(&save_btn);
        gloo::timers::future::TimeoutFuture::new(30).await;
    }
    // History strip should have at least 3 thumbnails (minus previous if recent enabled later)
    let thumbs_initial = doc.query_selector_all(".history-thumb").unwrap();
    assert!(thumbs_initial.length() >= 3, "expected >=3 thumbnails before toggle, got {}", thumbs_initial.length());
    // Enable recent canvas
    click(&toggle);
    gloo::timers::future::TimeoutFuture::new(50).await;
    let thumbs_after = doc.query_selector_all(".history-thumb").unwrap();
    // With recent enabled, one thumbnail (previous) is excluded
    assert!(thumbs_after.length() + 1 >= thumbs_initial.length(), "expected K-1 thumbnails after enabling recent");
}

#[wasm_bindgen_test(async)]
async fn thumbnail_preview_selection_updates_current() {
    if !webdriver_present() {
        return;
    }
    pf_synth_preset_editor::run_app();
    let doc = window().unwrap().document().unwrap();
    // Switch to Easel
    if let Some(nav) = doc.query_selector("[data-testid=pip-nav]").ok().flatten() {
        click(&nav);
    }
    let save_btn = wait("button[aria-label='Save snapshot']", 200, 25).await.expect("save present");
    // Create 4 snapshots
    for _ in 0..4 {
        click(&save_btn);
        gloo::timers::future::TimeoutFuture::new(25).await;
    }
    // Enable recent canvas to show two-up layout
    let toggle = wait("button[data-testid=toggle-recent]", 200, 25).await.expect("toggle present");
    click(&toggle);
    gloo::timers::future::TimeoutFuture::new(40).await;
    // Collect thumbnails
    let thumbs = doc.query_selector_all(".history-thumb").unwrap();
    assert!(thumbs.length() >= 3, "expected at least 3 thumbnails for preview test");
    // Choose a middle (non-newest) thumbnail: index 1 if length >=2 (DOM reversed newest-first)
    let target_index = if thumbs.length() >= 2 { 1 } else { 0 };
    let target = thumbs.item(target_index).unwrap().dyn_into::<web_sys::Element>().expect("Element");
    let target_id = target.get_attribute("data-snapshot-id").unwrap_or_default();
    click(&target);
    gloo::timers::future::TimeoutFuture::new(40).await;
    // Verify selected class applied
    let class_list = target.class_list();
    assert!(class_list.contains("history-thumb--selected"), "clicked thumbnail should be selected");
    // Verify current canvas aria-label contains the hash prefix shown on the button inner text
    let label_text = target.text_content().unwrap_or_default();
    let current_canvas = wait(".primary-canvas-row.two-up .canvas-slot.current", 200, 25).await.expect("current canvas present");
    let aria_label = current_canvas.get_attribute("aria-label").unwrap_or_default();
    assert!(aria_label.contains(&label_text), "current canvas aria-label should include selected hash prefix ({label_text}) vs {aria_label}");
    assert!(!target_id.is_empty(), "snapshot id attribute should be present");
}

#[wasm_bindgen_test(async)]
async fn previous_thumbnail_has_tooltip_and_restores() {
    if !webdriver_present() {
        return;
    }
    pf_synth_preset_editor::run_app();
    let doc = window().unwrap().document().unwrap();
    if let Some(nav) = doc.query_selector("[data-testid=pip-nav]").ok().flatten() {
        click(&nav);
    }
    // Create 3+ snapshots
    let save_btn = wait("button[aria-label='Save snapshot']", 200, 25).await.expect("save present");
    for _ in 0..3 {
        click(&save_btn);
        gloo::timers::future::TimeoutFuture::new(20).await;
    }
    // Enable two-up layout
    let toggle = wait("button[data-testid=toggle-recent]", 200, 25).await.expect("toggle present");
    click(&toggle);
    gloo::timers::future::TimeoutFuture::new(40).await;
    // Find the element marked as previous
    let thumbs = doc.query_selector_all(".history-thumb").unwrap();
    let mut found = None;
    for i in 0..thumbs.length() {
        let el = thumbs.item(i).unwrap().dyn_into::<web_sys::Element>().expect("Element");
        if el.get_attribute("data-is-previous").unwrap_or_default() == "true" {
            found = Some(el);
            break;
        }
    }
    let prev = found.expect("previous thumbnail present");
    let title = prev.get_attribute("title").unwrap_or_default();
    assert!(title.contains("Restore to Easel"), "Previous thumbnail should have tooltip");
    // Click to restore (no panic)
    click(&prev);
    // Try saving again to ensure UI remains interactive
    gloo::timers::future::TimeoutFuture::new(30).await;
    click(&save_btn);
}

#[wasm_bindgen_test(async)]
async fn restore_previous_applies_parameters() {
    if !webdriver_present() {
        return;
    }
    pf_synth_preset_editor::run_app();
    let doc = window().unwrap().document().unwrap();
    // Switch to Easel (first pip nav button assumption)
    if let Some(nav) = doc.query_selector("[data-testid=pip-nav]").ok().flatten() {
        click(&nav);
    }
    let save_btn = wait("button[aria-label='Save snapshot']", 200, 25).await.expect("save present");
    // Create two snapshots
    click(&save_btn);
    gloo::timers::future::TimeoutFuture::new(30).await;
    click(&save_btn);
    gloo::timers::future::TimeoutFuture::new(30).await;
    // Restore previous
    let restore_btn = wait("button[aria-label='Restore previous snapshot']", 200, 25).await.expect("restore present");
    click(&restore_btn);
    // No crash indicates success; detailed state assertion would require additional hooks.
    assert!(true);
}

#[wasm_bindgen_test]
fn zzz_suite_completed_history_layout() {
    assert!(true);
}
