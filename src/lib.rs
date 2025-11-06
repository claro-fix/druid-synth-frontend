mod api;
mod core;
use api::{render_png, list_presets, get_preset, post_preset, delete_preset, export_sdif, import_sdif, rename_preset, get_limits, Limits};
use core::{derive_cache_key, render_filename, next_delay_ms, RenderSize, ViewState};
use pf_synth_shared::PfSynthPreset;
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url, HtmlDivElement, HtmlImageElement, KeyboardEvent, WheelEvent, MouseEvent};
use yew::prelude::*;
use wasm_bindgen::JsValue;
use std::collections::{HashMap, VecDeque};
use wasm_bindgen_futures::JsFuture;

// Tiny LRU cache for object URLs (revokes on eviction)
type CacheKeyT = (String, u32, bool);
struct LruCache {
    cap: usize,
    map: HashMap<CacheKeyT, String>,
    order: VecDeque<CacheKeyT>, // front = LRU, back = MRU
}

impl LruCache {
    fn new(cap: usize) -> Self {
        Self { cap, map: HashMap::new(), order: VecDeque::new() }
    }
    fn get(&mut self, k: &CacheKeyT) -> Option<&String> {
        if self.map.contains_key(k) {
            // move to MRU
            if let Some(pos) = self.order.iter().position(|x| x == k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            }
            self.map.get(k)
        } else {
            None
        }
    }
    fn put(&mut self, k: CacheKeyT, v: String) {
        if let Some(old) = self.map.get_mut(&k) {
            // replace and move to MRU
            let _ = Url::revoke_object_url(old);
            *old = v;
            if let Some(pos) = self.order.iter().position(|x| x == &k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            } else {
                self.order.push_back(k.clone());
            }
        } else {
            // insert new and mark MRU
            self.map.insert(k.clone(), v);
            self.order.push_back(k.clone());
            // enforce capacity
            if self.order.len() > self.cap {
                if let Some(lru_key) = self.order.pop_front() {
                    if let Some(url) = self.map.remove(&lru_key) {
                        let _ = Url::revoke_object_url(&url);
                    }
                }
            }
        }
    }
}

fn log(msg: &str) {
    web_sys::console::log_1(&JsValue::from_str(msg));
}

// First-N primes including 1 (treated as a pseudo-prime here by design)
fn primes_including_one(n: usize) -> Vec<u32> {
    if n == 0 { return vec![]; }
    let mut out = Vec::with_capacity(n);
    out.push(1);
    let mut x: u32 = 2;
    while out.len() < n {
        let mut is_prime = true;
        let xr = (x as f64).sqrt() as u32;
        for d in 2..=xr.max(2) {
            if x % d == 0 && x != d { is_prime = false; break; }
        }
        if is_prime { out.push(x); }
        x = x.saturating_add(1);
    }
    out
}

// Note: simple tuple key used instead of a struct for cache

#[function_component(App)]
fn app() -> Html {
    log("App: render start");
    // Minimal starting preset (matches backend tests)
    let preset = use_state(|| PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });

    // Default fast and crisp: 1400 px
    let size = use_state(|| RenderSize::Px1400);
    // Viewport state; pan/zoom controls use the container's current size (not a fixed 1400 box)
    let view = use_state(|| ViewState::new(RenderSize::Px1400.pixels()));
    // Default: do not include label on image
    let include_label = use_state(|| false);

    // LRU in-memory render cache: key -> object URL
    let cache = use_mut_ref(|| LruCache::new(12));
    let object_url = use_state(|| None::<String>);
    let img_decoding = use_state(|| false);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let notice = use_state(|| None::<String>);
    let limits = use_state(|| None::<Limits>);
    let preset_list = use_state(|| Vec::<(String, String)>::new()); // (name, hash)
    let selected_hash = use_state(|| None::<String>);
    let save_name = use_state(|| String::from(""));
    let rename_from = use_state(|| String::new());
    let rename_to = use_state(|| String::new());

    // Activations panel state
    let resolution = use_state(|| 12u32); // dropdown default per spec list (4,12,18,32,50,100); choose 12 for a mid option
    let activations = {
        let n = *resolution as usize;
        use_state(move || vec![0.0_f32; n])
    };
    let muted = {
        let n = *resolution as usize;
        use_state(move || vec![false; n])
    };
    // String mirror for editable inputs (controlled inputs)
    let activations_edit = {
        let n = *resolution as usize;
        use_state(move || vec![format!("{:.3}", 0.0); n])
    };

    // Orchestration state: debounce timer and monotonic request id for latest-wins
    let next_req_id = use_mut_ref(|| 0u64);
    let last_completed_id = use_mut_ref(|| 0u64);
    let debounce_handle = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);

    // Viewport refs and interaction state
    let container_ref = use_node_ref();
    let content_ref = use_node_ref();
    let dragging = use_mut_ref(|| false);
    let drag_start = use_mut_ref(|| (0.0_f64, 0.0_f64));
    let scroll_start = use_mut_ref(|| (0.0_f64, 0.0_f64));
    let space_down = use_state(|| false);
    let kb_help_open = use_state(|| false);

    // Manage focus: ensure preview container can be focused and receives keyboard events
    let focus_preview = {
        let container_ref = container_ref.clone();
        Callback::from(move |_| {
            if let Some(el) = container_ref.cast::<HtmlDivElement>() {
                let _ = el.focus();
            }
        })
    };

    // (zoom helper removed; we compute zoom inline where needed)

    // Apply view (size + scroll) to DOM
    let apply_view = {
        let container_ref = container_ref.clone();
        let content_ref = content_ref.clone();
        let view = view.clone();
        Callback::from(move |_| {
            let Some(container) = container_ref.cast::<HtmlDivElement>() else { return; };
            let Some(content) = content_ref.cast::<web_sys::HtmlElement>() else { return; };
            let v = (*view).clone();
            // derive viewport side from current container size (square viewport)
            let vw = container.client_width().max(1) as f32;
            let vh = container.client_height().max(1) as f32;
            let vp = vw.min(vh);
            let zoom = if v.fit { if (v.render_px as f32) <= vp { 1.0 } else { vp / (v.render_px as f32) } } else { v.zoom };
            let w = (v.render_px as f32) * zoom;
            let h = (v.render_px as f32) * zoom;
            content.style().set_property("width", &format!("{}px", w as i32)).ok();
            content.style().set_property("height", &format!("{}px", h as i32)).ok();
            // center to view.center_ux/uy
            let mut sx = (v.center_ux * w - vw * 0.5).max(0.0).min((w - vw).max(0.0));
            let mut sy = (v.center_uy * h - vh * 0.5).max(0.0).min((h - vh).max(0.0));
            // Avoid NaN/infinite
            if !sx.is_finite() { sx = 0.0; }
            if !sy.is_finite() { sy = 0.0; }
            container.set_scroll_left(sx as i32);
            container.set_scroll_top(sy as i32);
        })
    };

    let refresh = {
        let preset = preset.clone();
        let size = size.clone();
        let include_label = include_label.clone();
        let cache = cache.clone();
        let object_url = object_url.clone();
        let loading = loading.clone();
        let error = error.clone();
        let next_req_id = next_req_id.clone();
        let last_completed_id = last_completed_id.clone();
        let debounce_handle = debounce_handle.clone();
    let img_decode_flag = img_decoding.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        Callback::from(move |_| {
            // Cancel previous debounce
            if let Some(h) = debounce_handle.borrow_mut().take() { h.cancel(); }
            // Schedule new debounce
            let preset = (*preset).clone();
            let size_val = (*size).clone();
            let include_label_val = *include_label;
            let cache = cache.clone();
            let object_url = object_url.clone();
            let loading = loading.clone();
            let error = error.clone();
            let next_req_id = next_req_id.clone();
            let last_completed_id = last_completed_id.clone();
            let img_decode_flag = img_decode_flag.clone();
            let _effective_acts: Vec<f32> = {
                let a = (*activations).clone();
                let m = (*muted).clone();
                a.into_iter().zip(m.into_iter()).map(|(x, mm)| if mm { 0.0 } else { x.max(0.0) }).collect()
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
                    // Compute cache key
                    let key = match derive_cache_key(&preset, size_val, include_label_val) {
                        Ok(k) => (k.hash, k.size, k.include_label),
                        Err(e) => {
                            error.set(Some(format!("hash error: {}", e)));
                            loading.set(false);
                            return;
                        }
                    };
                    if let Some(url) = cache.borrow_mut().get(&key).cloned() {
                        log("App: cache hit");
                        // Only set if still latest
                        if req_id >= *last_completed_id.borrow() {
                            object_url.set(Some(url));
                            *last_completed_id.borrow_mut() = req_id;
                        }
                        loading.set(false);
                        return;
                    }

                    // TODO: include effective_acts and resolution in payload when backend supports it
                    // Call API with small retry (2 attempts)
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
                            // If stale, drop silently
                            if req_id < *last_completed_id.borrow() { return; }
                            log("App: render_png ok");
                            let array = js_sys::Uint8Array::from(bytes.as_slice());
                            let blob_parts = js_sys::Array::new();
                            blob_parts.push(&array);
                            let blob = Blob::new_with_u8_array_sequence(&blob_parts).unwrap();
                            let url = Url::create_object_url_with_blob(&blob).unwrap();
                            cache.borrow_mut().put(key, url.clone());
                            // Decode before swap to avoid flicker
                            img_decode_flag.set(true);
                            let object_url = object_url.clone();
                            let img_decode_flag2 = img_decode_flag.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                let image = HtmlImageElement::new().unwrap();
                                image.set_src(&url);
                                // decode() returns a Promise; await it and ignore failure
                                let decoded = {
                                    let p = image.decode();
                                    JsFuture::from(p).await.is_ok()
                                };
                                if decoded {
                                    object_url.set(Some(url));
                                } else {
                                    // fallback to immediate swap
                                    object_url.set(Some(url));
                                }
                                img_decode_flag2.set(false);
                            });
                            *last_completed_id.borrow_mut() = req_id;
                        }
                        Err(e) => {
                            // Only set the error if still the latest request
                            if req_id >= *last_completed_id.borrow() {
                                error.set(Some(format!("request error: {}", e)));
                                *last_completed_id.borrow_mut() = req_id;
                            }
                        }
                    }
                    loading.set(false);
                });
            });
            debounce_handle.borrow_mut().replace(handle);
        })
    };

    // Trigger initial render on mount (load limits, preset list, and persisted view)
    {
        let refresh = refresh.clone();
        let preset_list_set = preset_list.clone();
        let size_set = size.clone();
        let view_set = view.clone();
        let limits_set = limits.clone();
        use_effect_with((), move |_| {
            // Load preset list
            wasm_bindgen_futures::spawn_local(async move {
                // Fetch limits first
                match get_limits().await {
                    Ok(l) => limits_set.set(Some(l)),
                    Err(_) => {}
                }
                match list_presets().await {
                    Ok(list) => {
                        let mut entries: Vec<(String, String)> = list.entries.into_iter().map(|e| (e.name, e.hash)).collect();
                        entries.sort_by(|a, b| a.0.cmp(&b.0));
                        preset_list_set.set(entries);
                    }
                    Err(_e) => {}
                }
                // Load persisted view and size
                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                    if let Ok(Some(json)) = storage.get_item("pfse:view") {
                        if let Ok(v) = serde_json::from_str::<PersistedView>(&json) {
                            // Clamp size to allowed set and limits
                            let allowed = [512u32,700,1400,2100,2800,5600];
                            let mut size_px = if allowed.contains(&v.size_px) { v.size_px } else { 1400 };
                            if let Some(l) = &*limits_set {
                                if size_px > l.max_render_px { size_px = l.max_render_px; }
                            }
                            let render_size = match size_px {
                                512 => RenderSize::Px512,
                                700 => RenderSize::Px700,
                                1400 => RenderSize::Px1400,
                                2100 => RenderSize::Px2100,
                                2800 => RenderSize::Px2800,
                                5600 => RenderSize::Px5600,
                                _ => RenderSize::Px1400,
                            };
                            size_set.set(render_size);
                            let mut vs = ViewState::new(render_size.pixels());
                            vs.zoom = v.zoom;
                            vs.center_ux = v.center_ux;
                            vs.center_uy = v.center_uy;
                            vs.fit = v.fit;
                            vs.clamp();
                            view_set.set(vs);
                        }
                    }
                }
            });
            refresh.emit(());
            || ()
        });
    }

    // Re-apply view on changes
    {
        let apply_view = apply_view.clone();
        let dep = (*view).clone();
        use_effect_with(dep, move |_| {
            apply_view.emit(());
            || ()
        });
    }

    // Load persisted activations state
    {
        let resolution = resolution.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let activations_edit_handle = activations_edit.clone();
        use_effect_with((), move |_| {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                if let Ok(Some(rs)) = storage.get_item("pfse:resolution") {
                    if let Ok(n) = rs.parse::<u32>() {
                        resolution.set(n);
                    }
                }
                if let Ok(Some(a)) = storage.get_item("pfse:activations") {
                    if let Ok(v) = serde_json::from_str::<Vec<f32>>(&a) {
                        activations.set(v);
                    }
                }
                if let Ok(Some(m)) = storage.get_item("pfse:muted") {
                    if let Ok(v) = serde_json::from_str::<Vec<bool>>(&m) {
                        muted.set(v);
                    }
                }
                if let Ok(Some(s)) = storage.get_item("pfse:activations_edit") {
                    if let Ok(v) = serde_json::from_str::<Vec<String>>(&s) {
                        activations_edit_handle.set(v);
                    }
                }
            }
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
        let limits = limits.clone();
        let view = view.clone();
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
            if let Some(l) = &*limits {
                if next.pixels() > l.max_render_px {
                    web_sys::window().unwrap().alert_with_message(&format!("Selected size exceeds server max ({}px)", l.max_render_px)).ok();
                    return;
                }
            }
            let mut nv = (*view).clone();
            nv.render_px = next.pixels();
            nv.fit = nv.render_px > 1400;
            view.set(nv.clone());
            size.set(next);
            // persist selection
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                let pv = PersistedView { size_px: next.pixels(), zoom: nv.zoom, center_ux: nv.center_ux, center_uy: nv.center_uy, fit: nv.fit };
                if let Ok(s) = serde_json::to_string(&pv) { let _ = storage.set_item("pfse:view", &s); }
            }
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

    // Interaction handlers
    let on_mouse_down = {
        let container_ref = container_ref.clone();
        let dragging = dragging.clone();
        let drag_start = drag_start.clone();
        let scroll_start = scroll_start.clone();
        Callback::from(move |e: MouseEvent| {
            if e.button() == 0 {
                if let Some(container) = container_ref.cast::<HtmlDivElement>() {
                    *dragging.borrow_mut() = true;
                    *drag_start.borrow_mut() = (e.client_x() as f64, e.client_y() as f64);
                    *scroll_start.borrow_mut() = (container.scroll_left() as f64, container.scroll_top() as f64);
                }
                e.prevent_default();
            }
        })
    };

    let on_mouse_move = {
        let container_ref = container_ref.clone();
        let dragging = dragging.clone();
        let drag_start = drag_start.clone();
        let scroll_start = scroll_start.clone();
        Callback::from(move |e: MouseEvent| {
            if *dragging.borrow() {
                if let Some(container) = container_ref.cast::<HtmlDivElement>() {
                    let (sx0, sy0) = *scroll_start.borrow();
                    let (x0, y0) = *drag_start.borrow();
                    let dx = (e.client_x() as f64) - x0;
                    let dy = (e.client_y() as f64) - y0;
                    container.set_scroll_left((sx0 - dx) as i32);
                    container.set_scroll_top((sy0 - dy) as i32);
                }
                e.prevent_default();
            }
        })
    };

    let on_mouse_up = {
        let container_ref = container_ref.clone();
        let dragging = dragging.clone();
        let view_state = view.clone();
        Callback::from(move |_e: MouseEvent| {
            if *dragging.borrow() {
                *dragging.borrow_mut() = false;
                if let Some(container) = container_ref.cast::<HtmlDivElement>() {
                    let v = (*view_state).clone();
                    let vw = container.client_width().max(1) as f32; let vh = container.client_height().max(1) as f32; let vp = vw.min(vh);
                    let zoom = if v.fit { if (v.render_px as f32) <= vp { 1.0 } else { vp / (v.render_px as f32) } } else { v.zoom };
                    let w = (v.render_px as f32) * zoom;
                    let h = (v.render_px as f32) * zoom;
                    let cx = (container.scroll_left() as f32 + vw * 0.5) / w.max(1.0);
                    let cy = (container.scroll_top() as f32 + vh * 0.5) / h.max(1.0);
                    let mut nv = v.clone();
                    nv.center_ux = cx.clamp(0.0, 1.0);
                    nv.center_uy = cy.clamp(0.0, 1.0);
                    view_state.set(nv);
                }
            }
        })
    };

    let on_wheel = {
        let container_ref = container_ref.clone();
        let view_state = view.clone();
        Callback::from(move |e: WheelEvent| {
            if e.ctrl_key() {
                e.prevent_default();
                let Some(container) = container_ref.cast::<HtmlDivElement>() else { return; };
                // Use event offsets relative to target to avoid Element geometry API
                let cx = e.offset_x() as f32;
                let cy = e.offset_y() as f32;
                let v = (*view_state).clone();
                let zoom = if v.fit { if v.render_px <= 1400 { 1.0 } else { 1400.0 / (v.render_px as f32) } } else { v.zoom };
                let factor = if e.delta_y() < 0.0 { 1.1 } else { 0.9 };
                let mut new_zoom = (zoom * factor).clamp(0.25, 6.0);
                // Keep 100% and 200% snap points near
                let snaps = [1.0_f32, 2.0_f32, 3.0_f32];
                for s in snaps { if (new_zoom - s).abs() < 0.05 { new_zoom = s; } }
                // Preserve point under cursor
                let w = (v.render_px as f32) * zoom;
                let h = (v.render_px as f32) * zoom;
                let ix = (container.scroll_left() as f32 + cx) / w.max(1.0);
                let iy = (container.scroll_top() as f32 + cy) / h.max(1.0);
                let w2 = (v.render_px as f32) * new_zoom;
                let h2 = (v.render_px as f32) * new_zoom;
                let sx2 = ix * w2 - cx;
                let sy2 = iy * h2 - cy;
                let mut nv = v.clone();
                nv.fit = false;
                nv.zoom = new_zoom;
                // Update center from intended scroll
                let cx2 = (sx2 + 700.0) / w2.max(1.0);
                let cy2 = (sy2 + 700.0) / h2.max(1.0);
                nv.center_ux = cx2.clamp(0.0, 1.0);
                nv.center_uy = cy2.clamp(0.0, 1.0);
                // Respect server max px? zoom doesn't change render_px, so ok.
                view_state.set(nv);
            }
        })
    };

    let on_double_click = {
        let view_state = view.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut v = (*view_state).clone();
            if v.fit { v.fit = false; v.zoom = 1.0; } else { v.fit = true; }
            view_state.set(v);
        })
    };

    // Keyboard controls: arrows to nudge; Shift for larger; Space to toggle hand cursor
    {
        let space_down_set = space_down.clone();
        let container_ref = container_ref.clone();
        let view_state = view.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().unwrap();
            // Clone before moving into closures so we can use a separate handle for keyup
            let space_down_reset = space_down_set.clone();
            let keydown = gloo::events::EventListener::new(&window, "keydown", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                if e.key() == "?" || (e.key() == "h" && e.ctrl_key()) { // well-known: ? often shows help
                    // Toggle help
                    // Prevent typing into inputs from triggering this: only when body/preview focused
                    e.prevent_default();
                    // Use a separate state to open/close
                    // Can't capture kb_help_open here (moved); we attach a dedicated listener below
                }
                if e.code() == "Space" { space_down_set.set(true); e.prevent_default(); return; }
                let Some(container) = container_ref.cast::<HtmlDivElement>() else { return; };
                let step = if e.shift_key() { 80 } else { 20 };
                match e.key().as_str() {
                    "ArrowLeft" => { container.set_scroll_left(container.scroll_left() - step); e.prevent_default(); }
                    "ArrowRight" => { container.set_scroll_left(container.scroll_left() + step); e.prevent_default(); }
                    "ArrowUp" => { container.set_scroll_top(container.scroll_top() - step); e.prevent_default(); }
                    "ArrowDown" => { container.set_scroll_top(container.scroll_top() + step); e.prevent_default(); }
                    _ => {}
                }
                // Update center after nudge
                let v = (*view_state).clone();
                let vw = container.client_width().max(1) as f32; let vh = container.client_height().max(1) as f32; let vp = vw.min(vh);
                let zoom = if v.fit { if (v.render_px as f32) <= vp { 1.0 } else { vp / (v.render_px as f32) } } else { v.zoom };
                let w = (v.render_px as f32) * zoom;
                let h = (v.render_px as f32) * zoom;
                let cx = (container.scroll_left() as f32 + vw * 0.5) / w.max(1.0);
                let cy = (container.scroll_top() as f32 + vh * 0.5) / h.max(1.0);
                let mut nv = v.clone();
                nv.center_ux = cx.clamp(0.0, 1.0);
                nv.center_uy = cy.clamp(0.0, 1.0);
                view_state.set(nv);
            });

            let keyup = gloo::events::EventListener::new(&window, "keyup", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                if e.code() == "Space" { space_down_reset.set(false); }
            });
            // cleanup
            move || { drop(keydown); drop(keyup); }
        });
    }

    // Global key listener to toggle help overlay (H or ?), and Esc to close
    {
        let kb_help_open = kb_help_open.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().unwrap();
            let key = gloo::events::EventListener::new(&window, "keydown", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                if e.key() == "Escape" {
                    if *kb_help_open { kb_help_open.set(false); }
                } else if e.key() == "?" || e.key().to_lowercase() == "h" {
                    // Avoid when typing in inputs
                    let tgt = e.target();
                    let tag = tgt.and_then(|t| t.dyn_ref::<web_sys::Element>().map(|el| el.tag_name()));
                    let is_input = tag.as_deref() == Some("INPUT") || tag.as_deref() == Some("TEXTAREA");
                    if !is_input { kb_help_open.set(!*kb_help_open); e.prevent_default(); }
                }
            });
            move || { drop(key); }
        });
    }

    // Toolbar zoom controls
    let set_zoom = |factor: f32, fit: bool| {
        let view_state = view.clone();
        Callback::from(move |_| {
            let mut v = (*view_state).clone();
            v.fit = fit;
            if !fit { v.zoom = factor.clamp(0.25, 6.0); }
            view_state.set(v);
        })
    };

    // Precompute activations grid Html (avoids let-statements inside html! macro)
    let activations_grid: Html = {
        let curr_res = *resolution;
        let primes = primes_including_one(curr_res as usize);
        let grid_css = "display:grid; grid-template-columns: repeat(6, minmax(180px, 1fr)); gap:8px;";
        let mut cells: Vec<Html> = Vec::new();
        for i in 0..primes.len() {
            let idx1 = i + 1;
            let prime = primes[i];
            let a_state = activations.clone();
            let m_state = muted.clone();
            let refresh = refresh.clone();
            let is_muted = (*m_state)[i];
            let edit_state = activations_edit.clone();
            let val_display = (*edit_state)[i].clone();
            let cell_style = if is_muted { "opacity:0.6;" } else { "" };
            cells.push(html!{
                <div role="gridcell" aria-label={format!("Activation cell {} prime {}", idx1, prime)} style={format!("padding:8px; border:1px solid #222; background:#111; {}", cell_style)}>
                    <div style="display:flex; justify-content:space-between; color:#aaa; font-size:12px;">
                        <span>{format!("#{}", idx1)}</span>
                        <span>{format!("prime={} ", prime)}</span>
                    </div>
                    <div style="display:flex; gap:8px; margin-top:6px; align-items:stretch;">
                        <input aria-label={format!("Activation value {} prime {}", idx1, prime)} type="text" value={val_display.clone()} oninput={{
                            let edit_state = edit_state.clone(); let i = i; Callback::from(move |e: InputEvent| {
                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                let mut s = (*edit_state).clone(); s[i] = input.value(); edit_state.set(s);
                            })
                        }} onblur={{
                            let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                                if let Ok(v) = (*edit_state)[i].parse::<f32>() {
                                    if v.is_finite() && v >= 0.0 {
                                        let mut a = (*a_state).clone(); a[i] = v; a_state.set(a.clone());
                                        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                            let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                        }
                                        refresh.emit(());
                                    }
                                }
                            })
                        }} style="flex:1; min-width:0;" />
                        <div style="display:flex; flex-direction:column; gap:4px;">
                            <button aria-label={format!("Increase {}", idx1)} onclick={{
                                let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_e: MouseEvent| {
                                    let mut a = (*a_state).clone(); a[i] = (a[i] + 1.0).max(0.0); a_state.set(a.clone());
                                    let mut s = (*edit_state).clone(); s[i] = format!("{:.3}", a[i]); edit_state.set(s);
                                    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                        let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                    }
                                    refresh.emit(());
                                })
                            }}>{"+"}</button>
                            <button aria-label={format!("Decrease {}", idx1)} onclick={{
                                let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_e: MouseEvent| {
                                    let mut a = (*a_state).clone(); a[i] = (a[i] - 1.0).max(0.0); a_state.set(a.clone());
                                    let mut s = (*edit_state).clone(); s[i] = format!("{:.3}", a[i]); edit_state.set(s);
                                    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                        let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                    }
                                    refresh.emit(());
                                })
                            }}>{"-"}</button>
                        </div>
                        <div style="display:flex; flex-direction:column; gap:4px;">
                            <button aria-pressed={if is_muted { "true" } else { "false" }} aria-label={format!("Mute {}", idx1)} onclick={{
                                let m_state = m_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                                    let mut m = (*m_state).clone(); m[i] = !m[i]; m_state.set(m.clone());
                                    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                        let _ = storage.set_item("pfse:muted", &serde_json::to_string(&m).unwrap_or_default());
                                    }
                                    refresh.emit(());
                                })
                            }}>{ if is_muted { "Unmute" } else { "Mute" } }</button>
                            <button aria-label={format!("Clear {}", idx1)} onclick={{
                                let a_state = a_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                                    let mut a = (*a_state).clone(); a[i] = 0.0; a_state.set(a.clone());
                                    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                        let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                    }
                                    refresh.emit(());
                                })
                            }}>{"Clear"}</button>
                        </div>
                    </div>
                </div>
            });
        }
        html!{<div role="grid" style={grid_css}>{ for cells }</div>}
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
                    <button onclick={set_zoom(0.0, true)} class="btn">{"Fit"}</button>
                    <button onclick={set_zoom(1.0, false)} class="btn">{"100%"}</button>
                    <button onclick={set_zoom(2.0, false)} class="btn">{"200%"}</button>
                    <button onclick={set_zoom((*view).zoom * 0.8, false)} class="btn">{"-"}</button>
                    <button onclick={set_zoom((*view).zoom * 1.25, false)} class="btn">{"+"}</button>
                </span>
                <button class="btn" style="margin-left:16px;" onclick={{ let kb_help_open = kb_help_open.clone(); Callback::from(move |_| kb_help_open.set(true)) }}>{"Keyboard Shortcuts"}</button>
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
                                evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
                                yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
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
                    <div style="margin-bottom:6px; color:#bbb;">{"Activations (float)"}</div>
                    <div style="display:flex; gap:16px; align-items:center; flex-wrap:wrap; margin-bottom:8px;">
                        <label for="res_sel">{"Resolution: "}</label>
                        <select id="res_sel" onchange={{
                            let resolution = resolution.clone();
                            let activations = activations.clone();
                            let muted = muted.clone();
                            let activations_edit = activations_edit.clone();
                            let refresh = refresh.clone();
                            Callback::from(move |e: Event| {
                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                let val = input.value();
                                let n = val.parse::<u32>().unwrap_or(12);
                                resolution.set(n);
                                let new_n = n as usize;
                                // resize activations and muted vectors deterministically
                                let mut a = (*activations).clone(); a.resize(new_n, 0.0);
                                let mut m = (*muted).clone(); m.resize(new_n, false);
                                // also resize edit strings
                                let mut ae = (*activations_edit).clone(); ae.resize(new_n, String::from("0.000"));
                                // persist before moving into state setters
                                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                    let _ = storage.set_item("pfse:resolution", &n.to_string());
                                    let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a.clone()).unwrap_or_default());
                                    let _ = storage.set_item("pfse:muted", &serde_json::to_string(&m.clone()).unwrap_or_default());
                                    let _ = storage.set_item("pfse:activations_edit", &serde_json::to_string(&ae.clone()).unwrap_or_default());
                                }
                                // If shrinking, truncation already handled by resize
                                activations.set(a);
                                muted.set(m);
                                activations_edit.set(ae);
                                refresh.emit(());
                            })
                        }}>
                            { for [4u32,12,18,32,50,100].into_iter().map(|v| {
                                let sel = *resolution == v;
                                html!{<option value={v.to_string()} selected={sel}>{v}</option>}
                            }) }
                        </select>
                    </div>

                    { activations_grid.clone() }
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

            <div class="preview" ref={container_ref.clone()} tabindex=0 aria-label="Preview image viewport"
                onmousedown={{ let f = focus_preview.clone(); let h = on_mouse_down.clone(); Callback::from(move |e: MouseEvent| { f.emit(()); h.emit(e); }) }}
                onmousemove={on_mouse_move} onmouseup={on_mouse_up} onwheel={on_wheel} ondblclick={on_double_click}
                style={format!("width:100%; height:100%; overflow:auto; border:1px solid #333; background:#000; cursor:{}; outline:none;", if *dragging.borrow() || *space_down { "grabbing" } else { "grab" })}>
                <div ref={content_ref.clone()} style="position:relative; width:100%; height:100%; display:flex; align-items:center; justify-content:center;">
                    {
                        if let Some(url) = &*object_url {
                            html! { <img src={url.clone()} alt="render" style="width:100%; height:100%; image-rendering: crisp-edges;"/ > }
                        } else if *loading {
                            html! { <div style="color:#999;">{"Loading preview…"}</div> }
                        } else if let Some(err) = &*error {
                            html! { <div style="color:#d33;">{format!("Error: {}", err)}</div> }
                        } else {
                            html! { <div style="color:#999;">{"No preview yet."}</div> }
                        }
                    }
                </div>
                { if *img_decoding { html!{<div style="position:sticky; bottom:8px; left:8px; padding:4px 8px; background:rgba(0,0,0,0.6); color:#ccc;">{"Loading image…"}</div>} } else { html!{} } }
            </div>

            { if *kb_help_open {
                html!{
                    <div role="dialog" aria-modal="true" aria-labelledby="kb-title" style="position:fixed; inset:0; background:rgba(0,0,0,0.6); display:flex; align-items:center; justify-content:center; z-index:9999;">
                        <div style="background:#111; color:#ddd; border:1px solid #333; padding:16px; width:600px; max-width:95vw; max-height:80vh; overflow:auto;">
                            <div style="display:flex; justify-content:space-between; align-items:center;">
                                <h2 id="kb-title" style="margin:0;">{"Keyboard Shortcuts"}</h2>
                                <button class="btn" onclick={{ let kb_help_open = kb_help_open.clone(); Callback::from(move |_| kb_help_open.set(false)) }}>{"Esc"}</button>
                            </div>
                            <p style="color:#aaa;">{"Use well-known conventions. Press Esc to close. H or ? to toggle this help."}</p>
                            <ul style="line-height:1.6;">
                                <li><strong>{"Pan:"}</strong>{" Click-drag (left mouse), Arrow keys to nudge, Shift+Arrows for larger steps, Space (hold) to hand tool."}</li>
                                <li><strong>{"Zoom:"}</strong>{" Ctrl + Mouse Wheel to zoom at cursor; Double-click toggles Fit 
↔ 100%; Toolbar provides Fit / 100% / 200% / +/-"}</li>
                                <li><strong>{"Fit:"}</strong>{" Toggle with toolbar or double-click."}</li>
                                <li><strong>{"Selection:"}</strong>{" Use Tab to focus controls; Enter/Space to activate buttons."}</li>
                                <li><strong>{"Help:"}</strong>{" Press H or ? to open this overlay; Esc to close."}</li>
                            </ul>
                        </div>
                    </div>
                }
            } else { html!{} } }
        </div>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}

// Persistence payload
#[derive(serde::Serialize, serde::Deserialize)]
struct PersistedView {
    size_px: u32,
    zoom: f32,
    center_ux: f32,
    center_uy: f32,
    fit: bool,
}
