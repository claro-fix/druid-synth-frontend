#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]

use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window, HtmlElement};
use wasm_bindgen::JsCast;
use gloo_timers::future::TimeoutFuture;

wasm_bindgen_test_configure!(run_in_browser);

#[function_component(TestApp)]
fn test_app() -> Html {
    use pf_synth_preset_editor::{PublicSettingsProvider, PublicSplitLayout};
    html! { <PublicSettingsProvider><PublicSplitLayout /></PublicSettingsProvider> }
}

#[wasm_bindgen_test]
fn splitlayout_regions_present() {
    // Render app into document body
    yew::Renderer::<TestApp>::new().render();

    let doc = window().unwrap().document().unwrap();
    let root = doc
        .query_selector("[data-testid=\"splitlayout-root\"]")
        .unwrap()
        .expect("splitlayout-root present");
    assert!(root.has_attribute("data-testid"));

    // Default panel is Gallery; also ensure workspace regions exist
    assert!(doc.query_selector("[data-testid=\"panel-gallery\"]").unwrap().is_some(), "missing gallery panel");
    assert!(doc.query_selector("[data-testid=\"workspace-top\"]").unwrap().is_some(), "missing top workspace");
    assert!(doc.query_selector("[data-testid=\"workspace-bottom\"]").unwrap().is_some(), "missing bottom workspace");
}

#[wasm_bindgen_test(async)]
async fn splitlayout_variant_toggle_and_persist() {
    yew::Renderer::<TestApp>::new().render();
    let doc = window().unwrap().document().unwrap();

    // Capture initial state without assuming a default; then toggle and verify flip.
    let right = doc
        .query_selector(".splitlayout-right")
        .unwrap()
        .expect("right pane present");
    let class_attr_before = right.get_attribute("class").unwrap_or_default();
    let before_with_recent = class_attr_before.contains("right-pane--with-recent");

    // Click the toggle button
    let toggle = doc
        .query_selector("[data-testid=\"toggle-recent\"]")
        .unwrap()
        .expect("toggle present");
    let toggle_el: HtmlElement = toggle.dyn_into().unwrap();
    toggle_el.click();

    // Allow effects to run
    TimeoutFuture::new(10).await;

    let right_after = doc
        .query_selector(".splitlayout-right")
        .unwrap()
        .expect("right pane still present");
    let classes_after = right_after.get_attribute("class").unwrap_or_default();
    let after_with_recent = classes_after.contains("right-pane--with-recent");
    // Ensure the variant flipped state
    assert_ne!(before_with_recent, after_with_recent, "expected layout variant to flip after toggle");

    // Persistence assertions:
    // - When feature 'persist' is enabled, prefer flat key pfse:show_recent_in_canvas (JSON bool string).
    // - Otherwise, do not require persistence; legacy blob may or may not exist.
    let storage = window().unwrap().local_storage().unwrap().unwrap();

    #[cfg(feature = "persist")]
    {
        let item = storage.get_item("pfse:show_recent_in_canvas").unwrap();
        assert!(item.is_some(), "expected flat key present in localStorage");
        let raw = item.unwrap();
        let expected = if after_with_recent { "true" } else { "false" };
        assert_eq!(raw, expected, "flat-key value should match toggled state");
    }

    #[cfg(not(feature = "persist"))]
    {
        // Optional legacy blob check (best-effort, but not required without 'persist').
        let _maybe_blob = storage.get_item("pfse:settings:ui").unwrap();
        // No hard assertion here to keep behavior deterministic across runners.
    }
}
