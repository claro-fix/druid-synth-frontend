mod api;
mod core;
use api::{render_png, list_presets, get_preset, post_preset, delete_preset, export_sdif, import_sdif, rename_preset};
use core::{derive_cache_key, render_filename, next_delay_ms, RenderSize, ViewState};
use pf_synth_shared::PfSynthPreset;
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url};
use yew::prelude::*;
use wasm_bindgen::JsValue;

fn log(msg: &str) {
    web_sys::console::log_1(&JsValue::from_str(msg));
}

// Note: simple tuple key used instead of a struct for cache

#[function_component(App)]
fn app() -> Html {
    log("App: render start");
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

    // Default fast and crisp: 1400 px
    let size = use_state(|| RenderSize::Px1400);
    // Viewport state (1400x1400 window); pan/zoom controls wired in follow-up
    let view = use_state(|| ViewState::new(RenderSize::Px1400.pixels()));
    let include_label = use_state(|| true);

    // Simple in-memory render cache: key -> object URL
    let cache = use_mut_ref(|| std::collections::HashMap::<(String, u32, bool), String>::new());
    let object_url = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let notice = use_state(|| None::<String>);
    let preset_list = use_state(|| Vec::<(String, String)>::new()); // (name, hash)
    let selected_hash = use_state(|| None::<String>);
    let save_name = use_state(|| String::from(""));
    let rename_from = use_state(|| String::new());
    let rename_to = use_state(|| String::new());

    let refresh = {
        let preset = preset.clone();
        let size = size.clone();
        let include_label = include_label.clone();
        let cache = cache.clone();
        let object_url = object_url.clone();
        let loading = loading.clone();
        let error = error.clone();
        Callback::from(move |_| {
            log("App: refresh invoked");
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
                    log("App: cache hit");
                    object_url.set(Some(url));
                    loading.set(false);
                    return;
                }

                // Call API
                // Minimal retry (up to 2 retries) with backoff
                let mut attempt = 0u32;
                let bytes = loop {
                    match render_png(&preset, size_val, include_label_val).await {
                        Ok(b) => break Ok(b),
                        Err(e) => {
                            if attempt >= 2 {
                                break Err(e);
                            }
                            let delay = next_delay_ms(attempt);
                            attempt += 1;
                            gloo::timers::future::sleep(std::time::Duration::from_millis(delay as u64)).await;
                        }
                    }
                };
                match bytes {
                    Ok(bytes) => {
                        log("App: render_png ok");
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
                        entries.sort_by(|a, b| a.0.cmp(&b.0));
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
                let a = document.create_element("a").unwrap().dyn_into::<HtmlAnchorElement>().unwrap();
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
                "512" => RenderSize::Px512,
                "700" => RenderSize::Px700,
                "1400" => RenderSize::Px1400,
                "2100" => RenderSize::Px2100,
                "2800" => RenderSize::Px2800,
                "5600" => RenderSize::Px5600,
                _ => RenderSize::Px1400,
            };
            let mut nv = (*view).clone();
            nv.render_px = next.pixels();
            nv.fit = nv.render_px > 1400;
            view.set(nv);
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
        <div class="app">
            <h1 class="h1">{ "PF Synth Preset Editor" }</h1>
            <div class="toolbar" role="toolbar" aria-label="Main actions">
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
                            let notice = notice.clone();
                            Callback::from(move |_| {
                                if let Some(h) = (*selected_hash).clone() {
                                    let selected_hash = selected_hash.clone();
                                    let preset_list = preset_list.clone();
                                    let notice2 = notice.clone();
                                    wasm_bindgen_futures::spawn_local(async move {
                                        if delete_preset(&h).await.is_ok() {
                                            // remove from list
                                            preset_list.set((*preset_list).iter().filter(|(_, hh)| hh != &h).cloned().collect());
                                            selected_hash.set(None);
                                            notice2.set(Some("Deleted preset".into()));
                                        } else {
                                            notice2.set(Some("Failed to delete".into()));
                                        }
                                    });
                                }
                            })
                        }
                    } style="margin-left:8px;" disabled={selected_hash.is_none()}> {"Delete"} </button>
                </div>
                <label for="size">{ "Size: " }</label>
                <select id="size" onchange={on_size_change}>
                    { for [RenderSize::Px512, RenderSize::Px700, RenderSize::Px1400, RenderSize::Px2100, RenderSize::Px2800, RenderSize::Px5600].into_iter().map(|s| {
                        let sel = *size == s;
                        html!{<option value={s.pixels().to_string()} selected={sel}>{s.label()}</option>}
                    })}
                </select>

                <label for="label_toggle" class="label" style="margin-left:12px;">{ "Include label" }</label>
                <input id="label_toggle" class="checkbox" type="checkbox" checked={*include_label} onchange={on_label_toggle} />

                <button onclick={on_click_render} class="btn btn-primary" style="margin-left:12px;">{ if *loading { "Rendering…" } else { "Render" } }</button>
                <button onclick={on_download} class="btn" disabled={object_url.is_none()} style="margin-left:8px;">{"Download PNG"}</button>
                <span style="margin-left:16px;">
                    <label for="label_text">{"Label: "}</label>
                    <input id="label_text" value={preset.label.clone().unwrap_or_default()} oninput={{
                        let preset = preset.clone();
                        let refresh = refresh.clone();
                        Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            let mut p = (*preset).clone();
                            let val = input.value();
                            p.label = if val.is_empty() { None } else { Some(val) };
                            preset.set(p);
                            refresh.emit(());
                        })
                    }} />
                </span>
                <span style="margin-left:16px;">
                    <button onclick={{
                        let preset = preset.clone();
                        let refresh = refresh.clone();
                        let notice = notice.clone();
                        let selected_hash = selected_hash.clone();
                        Callback::from(move |_| {
                            log("App: New clicked");
                            // Minimal default preset
                            preset.set(PfSynthPreset {
                                label: Some("Untitled".into()),
                                activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
                                evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
                                yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
                                resolution: std::num::NonZeroU32::new(1).unwrap(),
                                expected_l_len: 8,
                                version: 1,
                            });
                            // Clear any selection (unsaved new preset)
                            selected_hash.set(None);
                            refresh.emit(());
                            // Toast + auto-clear
                            notice.set(Some("New preset loaded".into()));
                            let notice2 = notice.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                gloo::timers::future::sleep(std::time::Duration::from_millis(2500)).await;
                                notice2.set(None);
                            });
                        })
                    }}>{"New"}</button>

                    <button onclick={{
                        let selected_hash = selected_hash.clone();
                        let preset = preset.clone();
                        let refresh = refresh.clone();
                        let notice = notice.clone();
                        Callback::from(move |_| {
                            if let Some(h) = (*selected_hash).clone() {
                                let preset = preset.clone();
                                let refresh = refresh.clone();
                                let notice2 = notice.clone();
                                wasm_bindgen_futures::spawn_local(async move {
                                    if let Ok(p) = get_preset(&h).await {
                                        preset.set(p);
                                        refresh.emit(());
                                        notice2.set(Some("Reset changes".into()));
                                    } else {
                                        notice2.set(Some("Failed to reset".into()));
                                    }
                                });
                            }
                        })
                    }} disabled={selected_hash.is_none()}> {"Reset"} </button>
                </span>

                <div style="margin-top:12px; padding:8px; border:1px solid #222; background:#0a0a0a;">
                    <div style="margin-bottom:6px; color:#bbb;">{"Activation (edit)"}</div>
                    {
                        match &*preset {
                            p if matches!(p.activation, pf_synth_shared::Activation::Binary { .. }) => {
                                let preset_clone = preset.clone();
                                let refresh_len = refresh.clone();
                                let current_len = (*preset_clone).expected_l_len;
                                let length_input = html!{
                                    <span>
                                        <label for="act_len">{"Length: "}</label>
                                        <input id="act_len" type="number" min="1" value={current_len.to_string()} oninput={{
                                            let preset = preset.clone();
                                            let refresh = refresh_len.clone();
                                            Callback::from(move |e: InputEvent| {
                                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                if let Ok(mut n) = input.value().parse::<usize>() {
                                                    if n < 1 { n = 1; }
                                                    let mut p = (*preset).clone();
                                                    if let pf_synth_shared::Activation::Binary { ref mut v } = p.activation {
                                                        if v.len() < n { v.resize(n, false); }
                                                        else if v.len() > n { v.truncate(n); }
                                                    }
                                                    p.expected_l_len = n;
                                                    preset.set(p);
                                                    refresh.emit(());
                                                }
                                            })
                                        }} />
                                    </span>
                                };
                                let toggles = {
                                    let mut items: Vec<Html> = Vec::new();
                                    if let pf_synth_shared::Activation::Binary { v } = &(*preset_clone).activation {
                                        for (i, &on) in v.iter().enumerate() {
                                            let preset = preset.clone();
                                            let refresh = refresh.clone();
                                            let idx = i;
                                            items.push(html!{
                                                <label style="display:inline-block; margin-right:8px;">
                                                    <input type="checkbox" checked={on}
                                                        onchange={Callback::from(move |e: Event| {
                                                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                            let mut p = (*preset).clone();
                                                            if let pf_synth_shared::Activation::Binary { ref mut v } = p.activation {
                                                                if idx < v.len() { v[idx] = input.checked(); }
                                                            }
                                                            preset.set(p);
                                                            refresh.emit(());
                                                        })}
                                                    />
                                                    {format!(" {}", idx+1)}
                                                </label>
                                            });
                                        }
                                    }
                                    html!{<div style="margin-top:6px; display:flex; flex-wrap:wrap; gap:6px;">{ for items }</div>}
                                };
                                html!{<div>{length_input}{toggles}</div>}
                            }
                            p if matches!(p.activation, pf_synth_shared::Activation::Counts { .. }) => {
                                let preset_clone = preset.clone();
                                let refresh_len = refresh.clone();
                                let current_len = (*preset_clone).expected_l_len;
                                let length_input = html!{
                                    <span>
                                        <label for="act_len_c">{"Length: "}</label>
                                        <input id="act_len_c" type="number" min="1" value={current_len.to_string()} oninput={{
                                            let preset = preset.clone();
                                            let refresh = refresh_len.clone();
                                            Callback::from(move |e: InputEvent| {
                                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                if let Ok(mut n) = input.value().parse::<usize>() {
                                                    if n < 1 { n = 1; }
                                                    let mut p = (*preset).clone();
                                                    if let pf_synth_shared::Activation::Counts { ref mut v } = p.activation {
                                                        if v.len() < n { v.resize(n, 0); }
                                                        else if v.len() > n { v.truncate(n); }
                                                    }
                                                    p.expected_l_len = n;
                                                    preset.set(p);
                                                    refresh.emit(());
                                                }
                                            })
                                        }} />
                                    </span>
                                };
                                let inputs = {
                                    let mut items: Vec<Html> = Vec::new();
                                    if let pf_synth_shared::Activation::Counts { v } = &(*preset_clone).activation {
                                        for (i, &count) in v.iter().enumerate() {
                                            let preset = preset.clone();
                                            let refresh = refresh.clone();
                                            let idx = i;
                                            items.push(html!{
                                                <span style="display:inline-block; margin-right:8px;">
                                                    <label>{format!("{}:", idx+1)}</label>
                                                    <input type="number" min="0" value={count.to_string()} oninput={Callback::from(move |e: InputEvent| {
                                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                        if let Ok(val) = input.value().parse::<u32>() {
                                                            let mut p = (*preset).clone();
                                                            if let pf_synth_shared::Activation::Counts { ref mut v } = p.activation {
                                                                if idx < v.len() { v[idx] = val; }
                                                            }
                                                            preset.set(p);
                                                            refresh.emit(());
                                                        }
                                                    })} />
                                                </span>
                                            });
                                        }
                                    }
                                    html!{<div style="margin-top:6px; display:flex; flex-wrap:wrap; gap:8px;">{ for items }</div>}
                                };
                                html!{<div>{length_input}{inputs}</div>}
                            }
                            _ => html!{}
                        }
                    }
                </div>

                <div style="margin-top:12px; padding:8px; border:1px solid #222; background:#0a0a0a;">
                    <div style="margin-bottom:6px; color:#bbb;">{"Evolution / Yarn"}</div>
                    <div style="display:flex; gap:16px; flex-wrap:wrap;">
                        <label>{"Eα: "}
                            <input type="range" min="0" max="1" step="0.001"
                                value={format!("{:.3}", (*preset).evolution.alpha)}
                                oninput={{
                                    let preset = preset.clone();
                                    let refresh = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.evolution.alpha = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            refresh.emit(());
                                        }
                                    })
                                }} />
                        </label>
                        <label>{"Eβ: "}
                            <input type="range" min="0" max="1" step="0.001"
                                value={format!("{:.3}", (*preset).evolution.beta)}
                                oninput={{
                                    let preset = preset.clone();
                                    let refresh = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.evolution.beta = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            refresh.emit(());
                                        }
                                    })
                                }} />
                        </label>
                        <label>{"Yα: "}
                            <input type="range" min="0" max="1" step="0.001"
                                value={format!("{:.3}", (*preset).yarn.alpha)}
                                oninput={{
                                    let preset = preset.clone();
                                    let refresh = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.yarn.alpha = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            refresh.emit(());
                                        }
                                    })
                                }} />
                        </label>
                        <label>{"Yβ: "}
                            <input type="range" min="0" max="1" step="0.001"
                                value={format!("{:.3}", (*preset).yarn.beta)}
                                oninput={{
                                    let preset = preset.clone();
                                    let refresh = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.yarn.beta = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            refresh.emit(());
                                        }
                                    })
                                }} />
                        </label>
                    </div>
                </div>

                <span style="margin-left:16px;">
                    <input placeholder="Rename from" value={(*rename_from).clone()} oninput={{
                        let rename_from = rename_from.clone();
                        Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            rename_from.set(input.value());
                        })
                    }} />
                    <input placeholder="Rename to" value={(*rename_to).clone()} oninput={{
                        let rename_to = rename_to.clone();
                        Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            rename_to.set(input.value());
                        })
                    }} />
                    <button onclick={{
                        let rename_from = rename_from.clone();
                        let rename_to = rename_to.clone();
                        let preset_list = preset_list.clone();
                        let notice = notice.clone();
                        Callback::from(move |_| {
                            let from = (*rename_from).clone();
                            let to = (*rename_to).clone();
                            if from.is_empty() || to.is_empty() { return; }
                            let preset_list = preset_list.clone();
                            let notice2 = notice.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                if rename_preset(&from, &to, false).await.is_ok() {
                                    // optimistic update: rename matching entry in list
                                    let mut list = (*preset_list).clone();
                                    for (n, _) in list.iter_mut() { if *n == from { *n = to.clone(); } }
                                    list.sort_by(|a,b| a.0.cmp(&b.0));
                                    preset_list.set(list);
                                    notice2.set(Some("Renamed".into()));
                                } else {
                                    notice2.set(Some("Rename failed".into()));
                                }
                            });
                        })
                    }}> {"Rename"} </button>
                </span>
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
                        let notice = notice.clone();
                        Callback::from(move |_| {
                            let p = (*preset).clone();
                            let name = (*save_name).clone();
                            if name.is_empty() { return; }
                            let preset_list = preset_list.clone();
                            let notice2 = notice.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                if let Ok(resp) = post_preset(&p, &name).await {
                                    // append or update list
                                    let mut list = (*preset_list).clone();
                                    if !list.iter().any(|(_, h)| h == &resp.hash) {
                                        list.push((resp.name.clone(), resp.hash.clone()));
                                        list.sort_by(|a,b| a.0.cmp(&b.0));
                                    }
                                    preset_list.set(list);
                                    notice2.set(Some("Saved".into()));
                                } else {
                                    notice2.set(Some("Save failed".into()));
                                }
                            });
                        })
                    }} class="btn btn-primary"> { "Save" } </button>
                </span>
                <span style="margin-left:16px;">
                    <button onclick={{
                        let selected_hash = selected_hash.clone();
                        let notice = notice.clone();
                        Callback::from(move |_| {
                            if let Some(h) = (*selected_hash).clone() {
                                let notice2 = notice.clone();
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
                                    } else {
                                        notice2.set(Some("Export failed".into()));
                                    }
                                });
                            }
                        })
                    }} class="btn" disabled={selected_hash.is_none()}> {"Export SDIF"} </button>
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

            <div aria-live="polite" class="sr-only">{ if let Some(msg) = &*notice { msg.clone() } else { "".into() } }</div>
            { if let Some(msg) = &*notice { html!{<div class="toast">{msg.clone()}</div>} } else { html!{} } }

            <div class="preview" style="width:1400px; height:1400px; overflow:auto; border:1px solid #333; background:#000; display:flex; align-items:center; justify-content:center;">
                {
                    if let Some(url) = &*object_url {
                        // For now: basic display. Pan/zoom will apply CSS transforms next.
                        let img_style = if (*view).render_px as i32 <= 1400 { "max-width:100%; height:auto;" } else { "width:auto; height:auto;" };
                        html! { <img src={url.clone()} alt="render" style={img_style}/ > }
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
