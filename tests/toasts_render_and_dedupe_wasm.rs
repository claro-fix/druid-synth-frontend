#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window, MouseEvent};

wasm_bindgen_test_configure!(run_in_browser);

#[function_component(TestApp)]
fn test_app() -> Html {
    use pf_synth_preset_editor::{PublicSettingsProvider, PublicToastHost, PublicToastApi, PublicToastRequest, PublicToastKind};
    #[function_component(Child)]
    fn child() -> Html {
        let api = use_context::<PublicToastApi>().expect("toast api context");
        let fire = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(PublicToastRequest {
                    message: "Hello".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(PublicToastKind::Info),
                    duration_ms: Some(2000),
                })
            })
        };
        html! { <button id="fire" onclick={fire}>{"Fire"}</button> }
    }
    html! { <PublicSettingsProvider><PublicToastHost><Child /></PublicToastHost></PublicSettingsProvider> }
}

#[wasm_bindgen_test(async)]
async fn toasts_render_and_dedupe() {
    // Allow manual run via NO_HEADLESS or ?manual=1
    let manual = std::env::var("NO_HEADLESS").is_ok() || window().unwrap().location().href().ok().map(|h| h.contains("manual=1")).unwrap_or(false);
    if !manual {
        return;
    }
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
