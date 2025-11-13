#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]

use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window};

wasm_bindgen_test_configure!(run_in_browser);

#[function_component(TestApp)]
fn test_app() -> Html {
    use pf_synth_preset_editor::{PublicSettingsProvider, PublicSplitLayout};
    html! { <PublicSettingsProvider><PublicSplitLayout /></PublicSettingsProvider> }
}

#[wasm_bindgen_test]
fn splitlayout_gutter_present_and_accessible() {
    yew::Renderer::<TestApp>::new().render();

    let doc = window().unwrap().document().unwrap();
    let gutter = doc.query_selector("[data-testid=\"splitlayout-gutter\"]").unwrap().expect("gutter present");
    let role = gutter.get_attribute("role").unwrap_or_default();
    assert_eq!(role, "separator");
    let orientation = gutter.get_attribute("aria-orientation").unwrap_or_default();
    assert_eq!(orientation, "vertical");
    assert!(gutter.has_attribute("tabindex"), "gutter should be focusable for keyboard resize");
}
