#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{window, HtmlElement};
use wasm_bindgen::JsCast;
use gloo::timers::future::sleep;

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

#[wasm_bindgen_test(async)]
async fn debounce_coalesces_settings_changes_into_one_execution() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html {
        // Ensure auto policy so SettingsChanged will schedule
        crate::persistence::set_render_trigger_policy(crate::persistence::RenderTriggerPolicy::AutoDebounced);
        html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> }
    }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    // Change scale preset quickly 3x within UI debounce window (250ms)
    let sel = doc
        .query_selector("select[aria-label='Scale preset']")
        .unwrap()
        .expect("scale preset select");
    let sel: web_sys::HtmlSelectElement = sel.dyn_into().unwrap();
    sel.set_value("512");
    sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
    sleep(std::time::Duration::from_millis(50)).await;
    sel.set_value("768");
    sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
    sleep(std::time::Duration::from_millis(50)).await;
    sel.set_value("1024");
    sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
    // Wait long enough for: UI debounce (250ms) + orchestrator debounce (250ms) + scheduling overhead
    sleep(std::time::Duration::from_millis(900)).await;
    // Count args log entries; should be exactly 1 due to coalescing
    let list = doc
        .query_selector_all(".postbox .args-entry")
        .unwrap();
    assert_eq!(list.length(), 1, "debounce should coalesce to a single execution");
}

#[wasm_bindgen_test(async)]
async fn manual_policy_blocks_auto_and_allows_explicit() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html {
        crate::persistence::set_render_trigger_policy(crate::persistence::RenderTriggerPolicy::Manual);
        html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> }
    }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    // Change a setting (scale) — should NOT auto-execute under Manual
    let sel = doc
        .query_selector("select[aria-label='Scale preset']")
        .unwrap()
        .expect("scale preset select");
    let sel: web_sys::HtmlSelectElement = sel.dyn_into().unwrap();
    sel.set_value("512");
    sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
    // Wait generously (> orchestrator debounce) — still expect zero executions
    sleep(std::time::Duration::from_millis(600)).await;
    let list = doc.query_selector_all(".postbox .args-entry").unwrap();
    assert_eq!(list.length(), 0, "no auto-execution expected under Manual policy");
    // Now click Render Now — should execute immediately
    let btn = doc.get_element_by_id("render-now").expect("render-now button");
    let btn: web_sys::HtmlButtonElement = btn.dyn_into().unwrap();
    btn.click();
    sleep(std::time::Duration::from_millis(50)).await;
    let list2 = doc.query_selector_all(".postbox .args-entry").unwrap();
    assert_eq!(list2.length(), 1, "explicit render should execute under Manual policy");
}

#[wasm_bindgen_test(async)]
async fn postbox_caps_at_20_entries() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html {
        crate::persistence::set_render_trigger_policy(crate::persistence::RenderTriggerPolicy::Manual);
        html! { <pf_synth_preset_editor::components::split_layout::SplitLayout /> }
    }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    let sel = doc
        .query_selector("select[aria-label='Scale preset']")
        .unwrap()
        .expect("scale preset select");
    let sel: web_sys::HtmlSelectElement = sel.dyn_into().unwrap();
    let btn = doc.get_element_by_id("render-now").expect("render-now button");
    let btn: web_sys::HtmlButtonElement = btn.dyn_into().unwrap();
    // Alternate two preset values to ensure each request hash differs from the last
    for i in 0..25u32 {
        let v = if i % 2 == 0 { "512" } else { "768" };
        sel.set_value(v);
        sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
        // Manual policy requires explicit click to execute
        btn.click();
        // Small yield to allow on_execute to append to args log
        sleep(std::time::Duration::from_millis(20)).await;
    }
    // Allow any final UI updates to settle
    sleep(std::time::Duration::from_millis(100)).await;
    let list = doc.query_selector_all(".postbox .args-entry").unwrap();
    assert_eq!(list.length(), 20, "postbox should cap at 20 newest entries");
}
