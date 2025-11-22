use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use yew::Renderer;
use pf_synth_preset_editor::render_orchestrator::{RenderTrigger};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn valid_theta_triggers_render() {
    use std::rc::Rc;
    use std::cell::RefCell;
    let calls = Rc::new(RefCell::new(0u32));
    let calls_clone = calls.clone();
    let on_rt = yew::Callback::from(move |rt: RenderTrigger| {
        if matches!(rt, RenderTrigger::SettingsChanged) {
            *calls_clone.borrow_mut() += 1;
        }
    });
    let onchange = yew::Callback::from(|_| {});
    let root = web_sys::window().unwrap().document().unwrap().create_element("div").unwrap();
    web_sys::window().unwrap().document().unwrap().body().unwrap().append_child(&root).unwrap();
    yew::Renderer::<pf_synth_preset_editor::components::theta_window_section::ThetaWindowSection>::with_root(root.clone())
        .render_with_props(pf_synth_preset_editor::components::theta_window_section::ThetaWindowSectionProps { render_trigger: on_rt.clone(), on_change: onchange.clone() });

    let mode_select = root.query_selector("select#theta-mode").unwrap().unwrap();
    let sel_el: web_sys::HtmlSelectElement = mode_select.dyn_into().unwrap();
    sel_el.set_value("Custom");
    sel_el.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();

    // Valid values: min < max
    let min_input = root.query_selector("input#theta-min").unwrap().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
    let max_input = root.query_selector("input#theta-max").unwrap().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
    min_input.set_value("-1.000");
    max_input.set_value("1.000");
    min_input.dispatch_event(&web_sys::Event::new("input").unwrap()).unwrap();
    max_input.dispatch_event(&web_sys::Event::new("input").unwrap()).unwrap();
    min_input.dispatch_event(&web_sys::Event::new("blur").unwrap()).unwrap();
    assert_eq!(*calls.borrow(), 1, "Render trigger should fire for valid domain");
}
