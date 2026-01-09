#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use web_sys::{window, HtmlElement};
use wasm_bindgen::JsCast;
use gloo::timers::future::sleep;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn announces_start_and_complete() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    }
    use yew::prelude::*;
    #[function_component(App)]
    fn app() -> Html {
        // Ensure auto policy so a settings change triggers a render
        crate::persistence::set_render_trigger_policy(crate::persistence::RenderTriggerPolicy::AutoDebounced);
        html! { <pf_synth_preset_editor::App /> }
    }
    yew::Renderer::<App>::new().render();
    let doc = window().unwrap().document().unwrap();
    // Change a setting to trigger a render
    let sel = doc
        .query_selector("select[aria-label='Scale preset']")
        .unwrap()
        .expect("scale preset select");
    let sel: web_sys::HtmlSelectElement = sel.dyn_into().unwrap();
    sel.set_value("512");
    sel.dispatch_event(&web_sys::Event::new("change").unwrap()).unwrap();
    // Wait briefly for orchestrator to start render; StatusAnnouncer polls at 300ms
    sleep(std::time::Duration::from_millis(400)).await;
    let live = doc
        .query_selector("div[role='status']")
        .unwrap()
        .expect("status live region");
    let live: HtmlElement = live.dyn_into().unwrap();
    let text1 = live.inner_text();
    assert!(text1.contains("Rendering") || text1.contains("Render complete"), "expected start or completion announcement, got: {}", text1);
    // Wait long enough for completion path (includes network/mock latency); 1.5s is generous for tests
    sleep(std::time::Duration::from_millis(1500)).await;
    let text2 = live.inner_text();
    assert!(text2.contains("Render complete"), "expected completion announcement, got: {}", text2);
}
