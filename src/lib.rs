use gloo::net::http::Request;
use pf_synth_shared::{canonical_hash_hex, PfSynthPreset};
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url};
use yew::prelude::*;

#[derive(Clone, PartialEq)]
enum RenderSize {
    Small,
    Medium,
    Large,
}

impl RenderSize {
    fn as_str(&self) -> &'static str {
        match self {
            RenderSize::Small => "small",
            RenderSize::Medium => "medium",
            RenderSize::Large => "large",
        }
    }
}

// Note: simple tuple key used instead of a struct for cache

#[function_component(App)]
fn app() -> Html {
    // Minimal starting preset (matches backend tests)
    let preset = use_state(|| PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });

    let size = use_state(|| RenderSize::Small);
    let include_label = use_state(|| true);

    // Simple in-memory render cache: key -> object URL
    let cache = use_mut_ref(|| std::collections::HashMap::<(String, &'static str, bool), String>::new());
    let object_url = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);

    let refresh = {
        let preset = preset.clone();
        let size = size.clone();
        let include_label = include_label.clone();
        let cache = cache.clone();
        let object_url = object_url.clone();
        let loading = loading.clone();
        let error = error.clone();
        Callback::from(move |_| {
            let preset = (*preset).clone();
            let size_val = (*size).clone();
            let include_label_val = *include_label;
            let cache = cache.clone();
            let object_url = object_url.clone();
            let loading = loading.clone();
            let error = error.clone();
            wasm_bindgen_futures::spawn_local(async move {
                loading.set(true);
                error.set(None);
                // Compute hash key from preset
                let hash = match canonical_hash_hex(&preset) {
                    Ok(h) => h,
                    Err(e) => {
                        error.set(Some(format!("hash error: {}", e)));
                        loading.set(false);
                        return;
                    }
                };
                let key = (hash.clone(), size_val.as_str(), include_label_val);
                if let Some(url) = cache.borrow().get(&key).cloned() {
                    object_url.set(Some(url));
                    loading.set(false);
                    return;
                }

                // POST /api/render
                let body = serde_json::json!({
                    "preset": preset,
                    "size": size_val.as_str(),
                    "include_label": include_label_val,
                });
                let json = serde_json::to_string(&body).unwrap();
                match Request::post("/api/render")
                    .header("Content-Type", "application/json")
                    .body(json)
                    .send()
                    .await
                {
                    Ok(resp) if resp.ok() => {
                        match resp.binary().await {
                            Ok(bytes) => {
                                // Create Blob and Object URL
                                let array = js_sys::Uint8Array::from(bytes.as_slice());
                                let blob_parts = js_sys::Array::new();
                                blob_parts.push(&array);
                                let blob = Blob::new_with_u8_array_sequence(&blob_parts).unwrap();
                                let url = Url::create_object_url_with_blob(&blob).unwrap();
                                cache.borrow_mut().insert(key, url.clone());
                                object_url.set(Some(url));
                            }
                            Err(e) => {
                                error.set(Some(format!("binary decode error: {:?}", e)));
                            }
                        }
                    }
                    Ok(resp) => {
                        error.set(Some(format!("render failed: status {}", resp.status())));
                    }
                    Err(e) => {
                        error.set(Some(format!("request error: {:?}", e)));
                    }
                }
                loading.set(false);
            });
        })
    };

    // Trigger initial render on mount
    {
        let refresh = refresh.clone();
        use_effect_with((), move |_| {
            refresh.emit(());
            || ()
        });
    }

    // Download handler uses cached object URL
    let on_download = {
        let object_url = object_url.clone();
        let preset = preset.clone();
        let size = size.clone();
        Callback::from(move |_| {
            if let Some(url) = (*object_url).clone() {
                let p = (*preset).clone();
                let name = p.label.clone().unwrap_or_else(|| "preset".to_string());
                let hash = canonical_hash_hex(&p).unwrap_or_else(|_| "hash".into());
                let filename = format!("{}-{}-{}.png", name, hash, size.as_str());
                let document = web_sys::window().unwrap().document().unwrap();
                let a = document
                    .create_element("a")
                    .unwrap()
                    .dyn_into::<HtmlAnchorElement>()
                    .unwrap();
                a.set_href(&url);
                a.set_download(&filename);
                a.click();
            }
        })
    };

    let on_size_change = {
        let size = size.clone();
        let refresh = refresh.clone();
        Callback::from(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
            let val = input.value();
            let next = match val.as_str() {
                "small" => RenderSize::Small,
                "medium" => RenderSize::Medium,
                "large" => RenderSize::Large,
                _ => RenderSize::Small,
            };
            size.set(next);
            refresh.emit(());
        })
    };

    let on_label_toggle = {
        let include_label = include_label.clone();
        let refresh = refresh.clone();
        Callback::from(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
            include_label.set(input.checked());
            refresh.emit(());
        })
    };

    // Bridge the unit-callback to MouseEvent for the button
    let on_click_render = {
        let refresh = refresh.clone();
        Callback::from(move |_| refresh.emit(()))
    };

    html! {
        <div>
            <h1>{ "PF Synth Preset Editor" }</h1>
            <div>
                <label for="size">{ "Size: " }</label>
                <select id="size" onchange={on_size_change}>
                    <option value="small" selected={matches!(*size, RenderSize::Small)}>{"512"}</option>
                    <option value="medium" selected={matches!(*size, RenderSize::Medium)}>{"1080"}</option>
                    <option value="large" selected={matches!(*size, RenderSize::Large)}>{"2160"}</option>
                </select>

                <label for="label_toggle" style="margin-left:12px;">{ "Include label" }</label>
                <input id="label_toggle" type="checkbox" checked={*include_label} onchange={on_label_toggle} />

                <button onclick={on_click_render} style="margin-left:12px;">{ if *loading { "Rendering…" } else { "Render" } }</button>
                <button onclick={on_download} disabled={object_url.is_none()} style="margin-left:8px;">{"Download PNG"}</button>
            </div>

            <div style="margin-top:16px; min-height: 520px; display:flex; align-items:center; justify-content:center; background:#111;">
                {
                    if let Some(url) = &*object_url {
                        html! { <img src={url.clone()} alt="render" style="max-width:100%; height:auto;"/> }
                    } else if *loading {
                        html! { <div style="color:#999;">{"Loading preview…"}</div> }
                    } else if let Some(err) = &*error {
                        html! { <div style="color:#d33;">{format!("Error: {}", err)}</div> }
                    } else {
                        html! { <div style="color:#999;">{"No preview yet."}</div> }
                    }
                }
            </div>
        </div>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}
