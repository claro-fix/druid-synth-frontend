#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{window, HtmlElement, HtmlInputElement};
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

fn set_input_value(input: &HtmlInputElement, val: &str) {
    input.set_value(val);
    let evt = web_sys::Event::new("input").unwrap();
    input.dispatch_event(&evt).unwrap();
}

#[wasm_bindgen_test(async)]
async fn style_color_panels_update_colors() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    pf_synth_preset_editor::mount_shell_for_tests();
    let doc = window().unwrap().document().unwrap();
    sleep(Duration::from_millis(25)).await;
    let tabs = doc.query_selector_all("[data-testid='layer-inspector-tab']").unwrap();
    let style_tab = tabs.item(2).expect("style tab present");
    let btn: HtmlElement = style_tab.dyn_into().unwrap();
    btn.click();
    sleep(Duration::from_millis(10)).await;

    let stroke_panel = doc.query_selector("[data-testid='stroke-color-panel']").unwrap().expect("stroke panel");
    let hsl_controls = stroke_panel.query_selector("[data-testid='color-hsl-controls']").unwrap().expect("hsl controls");
    let hsl_inputs = hsl_controls.query_selector_all("input").unwrap();
    let hue: HtmlInputElement = hsl_inputs.item(0).unwrap().dyn_into().unwrap();
    let sat: HtmlInputElement = hsl_inputs.item(1).unwrap().dyn_into().unwrap();
    let light: HtmlInputElement = hsl_inputs.item(2).unwrap().dyn_into().unwrap();
    let alpha: HtmlInputElement = hsl_inputs.item(3).unwrap().dyn_into().unwrap();

    set_input_value(&hue, "0");
    set_input_value(&sat, "1");
    set_input_value(&light, "0.5");
    set_input_value(&alpha, "1");
    sleep(Duration::from_millis(10)).await;
    let stroke_hex_el = doc.query_selector("[data-testid='stroke-color-panel-hex']").unwrap().expect("stroke hex");
    let stroke_hex = stroke_hex_el.text_content().unwrap_or_default();
    assert_eq!(stroke_hex, "#FF0000FF", "stroke should become red");

    if let Some(range_el) = stroke_panel.query_selector("[data-testid='hue-rotate'] input[type='range']").unwrap() {
        let range: HtmlInputElement = range_el.dyn_into().unwrap();
        set_input_value(&range, "180");
    }
    if let Some(apply_el) = stroke_panel.query_selector("[data-testid='apply-hue-rotate']").unwrap() {
        let apply_btn: HtmlElement = apply_el.dyn_into().unwrap();
        apply_btn.click();
    }
    sleep(Duration::from_millis(10)).await;
    let stroke_hex_after = doc.query_selector("[data-testid='stroke-color-panel-hex']").unwrap().unwrap().text_content().unwrap_or_default();
    assert_eq!(stroke_hex_after, "#00FFFFFF", "hue rotate should update stroke hex");

    let fill_toggle = doc.query_selector("[data-testid='toggle-fill']").unwrap().expect("fill toggle");
    let toggle_btn: HtmlElement = fill_toggle.dyn_into().unwrap();
    let fill_hex_before = doc.query_selector("[data-testid='fill-color-panel-hex']").unwrap().unwrap().text_content().unwrap_or_default();
    toggle_btn.click();
    let fill_panel = doc.query_selector("[data-testid='fill-color-panel']").unwrap().expect("fill panel");
    let fill_hsl_controls = fill_panel.query_selector("[data-testid='color-hsl-controls']").unwrap().expect("fill hsl controls");
    let fill_inputs = fill_hsl_controls.query_selector_all("input").unwrap();
    let fill_hue: HtmlInputElement = fill_inputs.item(0).unwrap().dyn_into().unwrap();
    let fill_sat: HtmlInputElement = fill_inputs.item(1).unwrap().dyn_into().unwrap();
    let fill_light: HtmlInputElement = fill_inputs.item(2).unwrap().dyn_into().unwrap();
    let fill_alpha: HtmlInputElement = fill_inputs.item(3).unwrap().dyn_into().unwrap();
    set_input_value(&fill_hue, "200");
    set_input_value(&fill_sat, "1");
    set_input_value(&fill_light, "0.5");
    set_input_value(&fill_alpha, "1");
    sleep(Duration::from_millis(10)).await;
    let fill_hex_after = doc.query_selector("[data-testid='fill-color-panel-hex']").unwrap().unwrap().text_content().unwrap_or_default();
    assert_ne!(fill_hex_before, fill_hex_after, "fill hex should change after edits");
}
