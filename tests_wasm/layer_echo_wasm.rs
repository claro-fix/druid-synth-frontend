#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::HtmlButtonElement;
use yew::prelude::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn echo_button_adds_three_layers() {
    #[function_component(App)]
    fn app() -> Html {
        html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> }
    }
    yew::Renderer::<App>::new().render();
    gloo::timers::future::TimeoutFuture::new(20).await;
    let doc = web_sys::window().unwrap().document().unwrap();

    let initial = doc.query_selector_all(".layer-list li").unwrap();
    assert_eq!(initial.length(), 1, "expected single default layer");

    let echo_btn = doc
        .query_selector("button[data-testid='echo-layers']")
        .unwrap()
        .expect("echo button present");
    echo_btn.dyn_ref::<HtmlButtonElement>().unwrap().click();

    gloo::timers::future::TimeoutFuture::new(30).await;

    let after = doc.query_selector_all(".layer-list li").unwrap();
    assert_eq!(after.length(), 4, "echo helper should add three layers");

    let labels = doc.query_selector_all(".layer-row > button.link").unwrap();
    let last = labels
        .item(labels.length() - 1)
        .expect("last layer label present")
        .dyn_into::<web_sys::HtmlElement>()
        .unwrap()
        .inner_text();
    assert!(last.contains("echo 3"), "last label should reflect third echo copy");
}
