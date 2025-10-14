mod api;
mod core;
use api::{render_png, list_presets, get_preset, post_preset, delete_preset, export_sdif, import_sdif};
use core::{derive_cache_key, render_filename, RenderSize};
use pf_synth_shared::PfSynthPreset;
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url};
use yew::prelude::*;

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
    let preset_list = use_state(|| Vec::<(String, String)>::new()); // (name, hash)
    let selected_hash = use_state(|| None::<String>);
    let save_name = use_state(|| String::from(""));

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
                // Compute cache key
                let key = match derive_cache_key(&preset, size_val, include_label_val) {
                    Ok(k) => (k.hash, k.size, k.include_label),
                    Err(e) => {
                        error.set(Some(format!("hash error: {}", e)));
                        loading.set(false);
                        return;
                    }
                };
                if let Some(url) = cache.borrow().get(&key).cloned() {
                    object_url.set(Some(url));
                    loading.set(false);
                    return;
                }

                // Call API
                match render_png(&preset, size_val, include_label_val).await
                {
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
                        error.set(Some(format!("request error: {}", e)));
                    }
                }
                loading.set(false);
            });
        })
    };

    // Trigger initial render on mount
    {
        let refresh = refresh.clone();
        let preset_list_set = preset_list.clone();
        use_effect_with((), move |_| {
            // Load preset list
            wasm_bindgen_futures::spawn_local(async move {
                match list_presets().await {
                    Ok(list) => {
                        let mut entries: Vec<(String, String)> = list.entries.into_iter().map(|e| (e.name, e.hash)).collect();
                        entries.sort_by(|a,b| a.0.cmp(&b.0));
                        preset_list_set.set(entries);
                    }
                    Err(_e) => {}
                }
            });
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
                let hash = pf_synth_shared::canonical_hash_hex(&p).unwrap_or_else(|_| "hash".into());
                let filename = render_filename(&name, &hash, *size);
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
                <div style="margin-bottom:8px;">
                    <label>{"Presets: "}</label>
                    <select onchange={
                        {
                            let preset = preset.clone();
                            let refresh = refresh.clone();
                            let selected_hash = selected_hash.clone();
                            Callback::from(move |e: Event| {
                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                let hash = input.value();
                                let preset = preset.clone();
                                let refresh = refresh.clone();
                                let selected_hash = selected_hash.clone();
                                wasm_bindgen_futures::spawn_local(async move {
                                    if hash.is_empty() { return; }
                                    match get_preset(&hash).await {
                                        Ok(p) => {
                                            preset.set(p);
                                            selected_hash.set(Some(hash));
                                            refresh.emit(());
                                        }
                                        Err(_) => {}
                                    }
                                });
                            })
                        }
                    }>
                        <option value="">{"--select--"}</option>
                        { for (*preset_list).iter().map(|(name, hash)| html!{<option value={hash.clone()}>{format!("{}", name)}</option>}) }
                    </select>
                    <button onclick={
                        {
                            let selected_hash = selected_hash.clone();
                            let preset_list = preset_list.clone();
                            Callback::from(move |_| {
                                if let Some(h) = (*selected_hash).clone() {
                                    let selected_hash = selected_hash.clone();
                                    let preset_list = preset_list.clone();
                                    wasm_bindgen_futures::spawn_local(async move {
                                        if delete_preset(&h).await.is_ok() {
                                            // remove from list
                                            preset_list.set((*preset_list).iter().filter(|(_, hh)| hh != &h).cloned().collect());
                                            selected_hash.set(None);
                                        }
                                    });
                                }
                            })
                        }
                    } style="margin-left:8px;">{"Delete"}</button>
                </div>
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
                <span style="margin-left:16px;">
                    <input placeholder="Save name" value={(*save_name).clone()} oninput={{
                        let save_name = save_name.clone();
                        Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            save_name.set(input.value());
                        })
                    }} />
                    <button onclick={{
                        let preset = preset.clone();
                        let save_name = save_name.clone();
                        let preset_list = preset_list.clone();
                        Callback::from(move |_| {
                            let p = (*preset).clone();
                            let name = (*save_name).clone();
                            if name.is_empty() { return; }
                            let preset_list = preset_list.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                if let Ok(resp) = post_preset(&p, &name).await {
                                    // append or update list
                                    let mut list = (*preset_list).clone();
                                    if !list.iter().any(|(_, h)| h == &resp.hash) {
                                        list.push((resp.name.clone(), resp.hash.clone()));
                                        list.sort_by(|a,b| a.0.cmp(&b.0));
                                    }
                                    preset_list.set(list);
                                }
                            });
                        })
                    }}> {"Save"} </button>
                </span>
                <span style="margin-left:16px;">
                    <button onclick={{
                        let selected_hash = selected_hash.clone();
                        Callback::from(move |_| {
                            if let Some(h) = (*selected_hash).clone() {
                                wasm_bindgen_futures::spawn_local(async move {
                                    if let Ok(bytes) = export_sdif(&h).await {
                                        let array = js_sys::Uint8Array::from(bytes.as_slice());
                                        let parts = js_sys::Array::new();
                                        parts.push(&array);
                                        let blob = Blob::new_with_u8_array_sequence(&parts).unwrap();
                                        let url = Url::create_object_url_with_blob(&blob).unwrap();
                                        let document = web_sys::window().unwrap().document().unwrap();
                                        let a = document.create_element("a").unwrap().dyn_into::<HtmlAnchorElement>().unwrap();
                                        a.set_href(&url);
                                        a.set_download(&format!("{}.sdif", h));
                                        a.click();
                                        Url::revoke_object_url(&url).ok();
                                    }
                                });
                            }
                        })
                    }}>{"Export SDIF"}</button>
                    <input type="file" accept=".sdif" onchange={{
                        let preset = preset.clone();
                        Callback::from(move |e: Event| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            if let Some(files) = input.files() {
                                if let Some(file) = files.item(0) {
                                    let preset = preset.clone();
                                    wasm_bindgen_futures::spawn_local(async move {
                                        let blob = gloo_file::Blob::from(web_sys::File::from(file));
                                        let bytes = gloo_file::futures::read_as_bytes(&blob).await.unwrap_or_default();
                                        if let Ok(new_p) = import_sdif(bytes).await {
                                            preset.set(new_p);
                                        }
                                    });
                                }
                            }
                        })
                    }} />
                </span>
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
