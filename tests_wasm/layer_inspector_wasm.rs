#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::window;
use wasm_bindgen::JsCast;
use gloo::timers::future::sleep;
use std::time::Duration;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn layer_inspector_tabs_present() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html {
        html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> }
    }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    sleep(Duration::from_millis(20)).await;
    let panel = doc.query_selector("[data-testid='panel-layer-inspector']").unwrap();
    assert!(panel.is_some(), "layer inspector panel should render");
    let tabs = doc.query_selector_all("[data-testid='layer-inspector-tab']").unwrap();
    assert!(tabs.length() >= 4, "expected four layer inspector tabs");
    let args_section = doc.query_selector("[data-testid='layer-args-section']").unwrap();
    assert!(args_section.is_some(), "args section should render for default layer");
    // ensure tab buttons are focusable
    let first_tab = tabs.item(0).unwrap();
    let btn: web_sys::HtmlElement = first_tab.dyn_into().unwrap();
    btn.focus().unwrap();
}
