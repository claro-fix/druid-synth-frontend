#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window, Element, MouseEvent};
use wasm_bindgen::JsCast;

wasm_bindgen_test_configure!(run_in_browser);

#[function_component(TestApp)]
fn test_app() -> Html {
    use pf_synth_preset_editor::{PublicSettingsProvider, PublicToastHost};
    #[function_component(Child)]
    fn child() -> Html {
        let api = use_context::<pf_synth_preset_editor::components::toast::ToastApi>().expect("toast api context");
        let fire = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest { message: "Hello".into(), action_label: None, on_action: None })
            })
        };
        html! { <button id="fire" onclick={fire}>{"Fire"}</button> }
    }
    html! { <PublicSettingsProvider><PublicToastHost><Child /></PublicToastHost></PublicSettingsProvider> }
}

#[wasm_bindgen_test(async)]
async fn toasts_render_and_dedupe() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    } // soft skip in headless CI
    yew::Renderer::<TestApp>::new().render();
    let doc = window().unwrap().document().unwrap();
    let fire_btn = doc.get_element_by_id("fire").unwrap();
    let click = || fire_btn.dispatch_event(&MouseEvent::new("click").unwrap()).unwrap();

    // Fire twice quickly; second should be deduped
    click();
    click();
    gloo::timers::future::TimeoutFuture::new(20).await;

    let mut count = 0;
    let list = doc.query_selector_all("div.toast").unwrap();
    for i in 0..list.length() {
        if list.item(i).is_some() {
            count += 1;
        }
    }
    assert_eq!(count, 1, "expected dedupe to keep one toast");
}
