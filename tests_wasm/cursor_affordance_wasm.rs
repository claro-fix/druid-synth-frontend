#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{window, HtmlElement};
use wasm_bindgen::JsCast;
use gloo::timers::future::sleep;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn cursor_affordances_present() {
    if std::env::var("NO_HEADLESS").is_err() { return; }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html { html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> } }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    // Activation zero button
    // Wait a tick for layout
    sleep(std::time::Duration::from_millis(50)).await;
    let zero_btn = doc.query_selector("button[data-testid^='coeff-zero-']").unwrap().expect("zero button");
    let zero_el: HtmlElement = zero_btn.dyn_into().unwrap();
    let style = window().unwrap().get_computed_style(&zero_el).unwrap().unwrap();
    let cursor = style.get_property_value("cursor").unwrap();
    assert!(cursor.contains("pointer"), "zero button should have pointer cursor, got {cursor}");
    // Pip nav button
    let pip_btn = doc.get_element_by_id("pip-easel");
    // Some pips use data-testid; fallback query by data-testid
    let pip = pip_btn.or_else(|| doc.query_selector("[data-testid='pip-easel']").unwrap()).expect("pip easel button");
    let pip_el: HtmlElement = pip.dyn_into().unwrap();
    let style2 = window().unwrap().get_computed_style(&pip_el).unwrap().unwrap();
    let cursor2 = style2.get_property_value("cursor").unwrap();
    assert!(cursor2.contains("pointer"), "pip button should have pointer cursor, got {cursor2}");
    // Coefficient input retains text cursor
    let coeff_input = doc.query_selector("input.coeff-input--editable").unwrap().expect("coeff input editable");
    let coeff_el: HtmlElement = coeff_input.dyn_into().unwrap();
    let style3 = window().unwrap().get_computed_style(&coeff_el).unwrap().unwrap();
    let cursor3 = style3.get_property_value("cursor").unwrap();
    assert!(cursor3.contains("text"), "coeff input should have text cursor, got {cursor3}");
}