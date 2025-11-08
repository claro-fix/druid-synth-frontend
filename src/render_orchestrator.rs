//! Debounce + latest-wins render orchestration.
//! Factory function returning a refresh callback using existing state handles.
use yew::{Callback, UseStateHandle};
use web_sys::{Blob, Url, HtmlImageElement};
use wasm_bindgen_futures::JsFuture;
use js_sys::{Uint8Array, Array};

use pf_synth_shared::PfSynthPreset;
use crate::core::{
    next_delay_ms, RenderSize, build_params_from_v, request_params_hash_hex,
    render_request_params_payload,
};
use crate::log;

/// Orchestrator sourcing (theta_min, theta_max) from DomainMode state.
pub fn make_refresh(
    preset: UseStateHandle<PfSynthPreset>,
    size: UseStateHandle<RenderSize>,
    domain_mode_state: UseStateHandle<crate::core::DomainMode>,
    include_label: UseStateHandle<bool>,
    r_bias_px: UseStateHandle<f64>,
    r_scale_px: UseStateHandle<f64>,
    cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
    object_url: UseStateHandle<Option<String>>,
    loading: UseStateHandle<bool>,
    error: UseStateHandle<Option<String>>,
    img_decoding: UseStateHandle<bool>,
    activations: UseStateHandle<Vec<f32>>,
    muted: UseStateHandle<Vec<bool>>,
    next_req_id: std::rc::Rc<std::cell::RefCell<u64>>,
    last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
    debounce_handle: std::rc::Rc<std::cell::RefCell<Option<gloo::timers::callback::Timeout>>>,
) -> Callback<()> {
    Callback::from(move |_| {
        log("orchestrator(domain): refresh requested");
        if let Some(h) = debounce_handle.borrow_mut().take() { h.cancel(); }
        let preset_val = (*preset).clone();
        let size_val = (*size).clone();
        let include_label_val = *include_label;
    let domain_mode_val = (*domain_mode_state).clone();
    let r_bias_val = *r_bias_px;
    let r_scale_val = *r_scale_px;
        let cache = cache.clone();
        let object_url = object_url.clone();
        let loading = loading.clone();
        let error = error.clone();
        let next_req_id = next_req_id.clone();
        let last_completed_id = last_completed_id.clone();
        let img_decode_flag = img_decoding.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let effective_acts: Vec<f32> = {
            let a = (*activations).clone();
            let m = (*muted).clone();
            a.into_iter().zip(m.into_iter()).map(|(x, mm)| if mm { 0.0 } else { x }).collect()
        };
        let handle = gloo::timers::callback::Timeout::new(250, move || {
            let req_id = {
                let id = *next_req_id.borrow();
                *next_req_id.borrow_mut() = id.wrapping_add(1);
                id
            };
            wasm_bindgen_futures::spawn_local(async move {
                loading.set(true);
                error.set(None);
                // Domain-mode window selection (user-driven; no clamping; equality allowed)
                let (theta_min, theta_max) = crate::core::domain_to_window(&domain_mode_val);
                // Build params from the exact V values the user currently has (post mute-zeroing is a user action)
                let params = build_params_from_v(&effective_acts, r_bias_val, r_scale_val);
                // Single canonical request hash key (covers preset structure, v floats, size, label, theta, bias, scale)
                let req_hash = match request_params_hash_hex(&preset_val, size_val, include_label_val, &effective_acts, theta_min, theta_max, params.r_bias_px, params.r_scale_px) {
                    Ok(h) => h,
                    Err(e) => { error.set(Some(format!("hash error: {}", e))); loading.set(false); return; }
                };
                let key = (req_hash, size_val.pixels(), include_label_val);
                if let Some(url) = cache.borrow_mut().get(&key).cloned() {
                    log("Orchestrator(domain): cache hit");
                    if req_id >= *last_completed_id.borrow() { object_url.set(Some(url)); *last_completed_id.borrow_mut() = req_id; }
                    loading.set(false);
                    return;
                }
                let mut attempt = 0u32;
                let bytes = loop {
                    // Reuse params inside retry loop; deterministic for this request
                    let mut payload = render_request_params_payload(&params, size_val.pixels());
                    if let Some(obj) = payload.as_object_mut() {
                        // Insert theta range reflecting the user's selected DomainMode.
                        obj.insert("theta_min".into(), serde_json::json!(theta_min));
                        obj.insert("theta_max".into(), serde_json::json!(theta_max));
                        obj.insert("style".into(), serde_json::json!({
                            "background": "black",
                            "stroke_hex": "#FFFFFF",
                            "stroke_width": 3.0
                        }));
                    }
                    crate::log(&format!(
                        "frontend->server(domain): /api/render req_id={} size_px={} r_scale_px={:.2} θ=[{:.6},{:.6}] v.len={} style={}",
                        req_id,
                        size_val.pixels(),
                        params.r_scale_px,
                        theta_min,
                        theta_max,
                        params.v.len(),
                        payload.get("style").is_some()
                    ));
                    match crate::api::render_png_params(payload.clone()).await {
                        Ok(b) => break Ok(b),
                        Err(e) => {
                            if attempt >= 2 { break Err(e); }
                            let delay = next_delay_ms(attempt); attempt += 1;
                            gloo::timers::future::sleep(std::time::Duration::from_millis(delay as u64)).await;
                        }
                    }
                };
                match bytes {
                    Ok(bytes) => {
                        if req_id < *last_completed_id.borrow() { return; }
                        log(&format!("server->frontend(domain): png bytes {} (req_id={})", bytes.len(), req_id));
                        let array = Uint8Array::from(bytes.as_slice());
                        let blob_parts = Array::new(); blob_parts.push(&array);
                        let blob = Blob::new_with_u8_array_sequence(&blob_parts).unwrap();
                        let url = Url::create_object_url_with_blob(&blob).unwrap();
                        cache.borrow_mut().put(key, url.clone());
                        img_decode_flag.set(true);
                        let object_url = object_url.clone(); let img_decode_flag2 = img_decode_flag.clone();
                        wasm_bindgen_futures::spawn_local(async move {
                            let image = HtmlImageElement::new().unwrap(); image.set_src(&url);
                            let _decoded = JsFuture::from(image.decode()).await.is_ok();
                            log("frontend(domain): image decode completed");
                            object_url.set(Some(url)); img_decode_flag2.set(false);
                        });
                        *last_completed_id.borrow_mut() = req_id;
                    }
                    Err(e) => {
                        if req_id >= *last_completed_id.borrow() { error.set(Some(format!("request error: {}", e))); *last_completed_id.borrow_mut() = req_id; }
                    }
                }
                loading.set(false);
            });
        });
        debounce_handle.borrow_mut().replace(handle);
    })
}
