#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{window, HtmlElement};
use wasm_bindgen::JsCast;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn render_controls_presence_and_placeholder() {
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
    // Render Now button exists and has correct id
    let btn = doc.get_element_by_id("render-now").expect("render-now button");
    let _btn: HtmlElement = btn.dyn_into().unwrap();
    // Placeholder present before first render
    let post = doc.query_selector("div[aria-label='Render Controls'] div[style*='Render output placeholder']").unwrap();
    assert!(post.is_some(), "expected placeholder before first render");
}
