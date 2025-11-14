#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window, Document, Element, MouseEvent};
use wasm_bindgen::JsCast;

wasm_bindgen_test_configure!(run_in_browser);

fn doc() -> Document {
    window().unwrap().document().unwrap()
}
fn click(el: &Element) {
    el.dispatch_event(&MouseEvent::new("click").unwrap()).unwrap();
}

#[function_component(TestApp)]
fn test_app() -> Html {
    use pf_synth_preset_editor::{PublicSettingsProvider, PublicToastHost};
    #[function_component(Child)]
    fn child() -> Html {
        let api = use_context::<pf_synth_preset_editor::components::toast::ToastApi>().expect("toast api context");
        let fire_info = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest {
                    message: "Info".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(pf_synth_preset_editor::components::toast::ToastKind::Info),
                    duration_ms: Some(2000),
                })
            })
        };
        let fire_success = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest {
                    message: "Success".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(pf_synth_preset_editor::components::toast::ToastKind::Success),
                    duration_ms: Some(2000),
                })
            })
        };
        let fire_warn = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest {
                    message: "Warn".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(pf_synth_preset_editor::components::toast::ToastKind::Warn),
                    duration_ms: Some(2000),
                })
            })
        };
        let fire_error = {
            let api = api.clone();
            Callback::from(move |_| {
                api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest {
                    message: "Error".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(pf_synth_preset_editor::components::toast::ToastKind::Error),
                    duration_ms: Some(2000),
                })
            })
        };
        html! {
            <div>
                <button id="info" onclick={fire_info}>{"info"}</button>
                <button id="success" onclick={fire_success}>{"success"}</button>
                <button id="warn" onclick={fire_warn}>{"warn"}</button>
                <button id="error" onclick={fire_error}>{"error"}</button>
            </div>
        }
    }
    html! { <PublicSettingsProvider><PublicToastHost><Child /></PublicToastHost></PublicSettingsProvider> }
}

#[wasm_bindgen_test(async)]
async fn toast_variants_have_classes() {
    if std::env::var("NO_HEADLESS").is_err() {
        return;
    } // soft skip in headless
    yew::Renderer::<TestApp>::new().render();
    let d = doc();
    let info = d.get_element_by_id("info").unwrap();
    let success = d.get_element_by_id("success").unwrap();
    let warn = d.get_element_by_id("warn").unwrap();
    let error = d.get_element_by_id("error").unwrap();
    click(&info);
    click(&success);
    click(&warn);
    click(&error);

    gloo::timers::future::TimeoutFuture::new(20).await;

    let expect_has = |cls: &str| -> bool {
        let list = d.query_selector_all("div.toast").unwrap();
        for i in 0..list.length() {
            if let Some(el) = list.item(i) {
                if el.class_list().contains(cls) {
                    return true;
                }
            }
        }
        false
    };

    assert!(expect_has("toast--info"), "missing toast--info class");
    assert!(expect_has("toast--success"), "missing toast--success class");
    assert!(expect_has("toast--warn"), "missing toast--warn class");
    assert!(expect_has("toast--error"), "missing toast--error class");
}
