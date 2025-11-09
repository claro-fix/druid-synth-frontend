mod api;
mod components;
mod pages; // new pages: gallery, easel, info
mod core;
mod events;
pub mod persistence;
mod primes;
pub mod render_orchestrator;
mod view;
// Test-friendly re-export: keep components internal but expose specific helpers as part of public API for tests.
pub use crate::components::easel_header::sanitize_label_public;
pub use crate::components::activations_grid::{apply_batch_values, BatchOp};
use api::{list_presets, get_preset, post_preset, delete_preset, export_sdif, import_sdif, rename_preset, get_limits, Limits};
use core::{render_filename, RenderSize, ViewState};
use pf_synth_shared::PfSynthPreset;
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url, HtmlDivElement, KeyboardEvent, WheelEvent, MouseEvent};
use yew::prelude::*;
use wasm_bindgen::JsValue;
use std::collections::{HashMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use crate::events::web::{wheel_payload, mouse_payload, key_payload};
#[cfg(not(target_arch = "wasm32"))]
mod event_shims {
    use web_sys::{KeyboardEvent, MouseEvent, WheelEvent};
    pub fn wheel_payload(e: &WheelEvent) -> crate::events::WheelPayload {
        crate::events::WheelPayload { delta_y: e.delta_y(), ctrl: e.ctrl_key(), shift: e.shift_key(), alt: e.alt_key() }
    }
    pub fn mouse_payload(e: &MouseEvent) -> crate::events::MousePayload {
        crate::events::MousePayload {
            x: e.client_x() as f64,
            y: e.client_y() as f64,
            button: e.button(),
            ctrl: e.ctrl_key(),
            shift: e.shift_key(),
            alt: e.alt_key(),
        }
    }
    pub fn key_payload(e: &KeyboardEvent) -> crate::events::KeyPayload {
        let mut ch = '\0';
        if let Some(c) = e.key().chars().next() {
            ch = c;
        }
        crate::events::KeyPayload { key: ch, ctrl: e.ctrl_key(), shift: e.shift_key(), alt: e.alt_key() }
    }
}
#[cfg(not(target_arch = "wasm32"))]
use event_shims::{wheel_payload, mouse_payload, key_payload};
use crate::view::{ViewBox, ViewState as VState, clamp as clamp_helper};
use crate::persistence::{get_render_trigger_policy, RenderTriggerPolicy};

// Tiny LRU cache for object URLs (revokes on eviction)
type CacheKeyT = (String, u32, bool);
pub(crate) struct LruCache {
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
// primes functionality moved to src/primes.rs

// Note: simple tuple key used instead of a struct for cache

#[function_component(App)]
fn app() -> Html {
    log("App: render start");
    // Runtime flag gating new UI (R0 scaffolding): localStorage key ui:new=true
    let new_ui_enabled = {
        let win = web_sys::window();
        let v_opt = win.and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item("ui:new").ok()).flatten();
        matches!(v_opt.as_deref(), Some("true"))
    };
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
    // Theta domain half-width in radians (range is [-val, val]); default to SD
    let _theta_domain = use_state(|| crate::core::SD);
    // Explicit theta window selection mode (initially Full half-SD)
    let domain_mode = use_state(|| crate::core::DomainMode::HalfSdFull);
    // Viewport state; pan/zoom controls use the container's current size (not a fixed 1400 box)
    let view = use_state(|| ViewState::new(RenderSize::Px1400.pixels()));
    // View configuration (snaps + fit restore)
    let view_cfg = use_state(|| crate::view::ViewConfig::from_persistence());
    // Default: do not include label on image
    let include_label = use_state(|| false);

    // LRU in-memory render cache: key -> object URL
    let cache = use_mut_ref(|| LruCache::new(12));
    let object_url = use_state(|| None::<String>);
    let img_decoding = use_state(|| false);
    let _loading = use_state(|| false);
    let _error = use_state(|| None::<String>);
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
        use_state(move || {
            let mut v = vec![0.0_f32; n];
            if n >= 3 {
                v[1] = 1.0;
                v[2] = 1.0;
            }
            v
        })
    };
    let muted = {
        let n = *resolution as usize;
        use_state(move || vec![false; n])
    };
    // String mirror for editable inputs (controlled inputs)
    let activations_edit = {
        let n = *resolution as usize;
        use_state(move || {
            let mut s = vec![format!("{:.3}", 0.0); n];
            if n >= 3 {
                s[1] = format!("{:.3}", 1.0);
                s[2] = format!("{:.3}", 1.0);
            }
            s
        })
    };

    // Render orchestration state
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let next_req_id = use_mut_ref(|| 0u64);
    let last_completed_id = use_mut_ref(|| 0u64);
    let debounce_handle = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    // Explicit view parameters (user-controlled); no implicit defaults
    let r_bias_px = use_state(|| 1.0_f64);
    let r_scale_px = use_state(|| 100.0_f64);
    let refresh = crate::render_orchestrator::make_refresh(
        preset.clone(),
        size.clone(),
        domain_mode.clone(),
        include_label.clone(),
        r_bias_px.clone(),
        r_scale_px.clone(),
        cache.clone(),
        object_url.clone(),
        loading.clone(),
        error.clone(),
        img_decoding.clone(),
        activations.clone(),
        muted.clone(),
        next_req_id.clone(),
        last_completed_id.clone(),
        debounce_handle.clone(),
    );

    // Cloneable gate callback: apply policy and trigger refresh when allowed
    let render_trigger_cb: Callback<crate::render_orchestrator::RenderTrigger> = {
        let refresh_cb = refresh.clone();
        Callback::from(move |trigger: crate::render_orchestrator::RenderTrigger| {
            let policy = get_render_trigger_policy();
            if crate::render_orchestrator::should_trigger(&policy, &trigger)
                || (matches!(policy, RenderTriggerPolicy::Manual)
                    && matches!(trigger, crate::render_orchestrator::RenderTrigger::ExplicitUserRequest))
            {
                refresh_cb.emit(());
            }
        })
    };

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
        let view_state = view.clone();
        Callback::from(move |_| {
            let Some(container) = container_ref.cast::<HtmlDivElement>() else {
                return;
            };
            let Some(content) = content_ref.cast::<web_sys::HtmlElement>() else {
                return;
            };
            let v = (*view_state).clone();
            let vw = container.client_width().max(1) as f32;
            let vh = container.client_height().max(1) as f32;
            let vp = vw.min(vh);
            let zoom = if v.fit {
                if (v.render_px as f32) <= vp {
                    1.0
                } else {
                    vp / (v.render_px as f32)
                }
            } else {
                v.zoom
            };
            let side = (v.render_px as f32) * zoom;
            content.style().set_property("width", &format!("{}px", side as i32)).ok();
            content.style().set_property("height", &format!("{}px", side as i32)).ok();
            // Use clamping helpers to ensure center bounds, then translate to scroll
            let vs = VState::new((v.center_ux * v.render_px as f32) as f64, (v.center_uy * v.render_px as f32) as f64, zoom as f64);
            let clamped = clamp_helper(vs, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
            let cx_px = clamped.center_x as f32; // world pixels
            let cy_px = clamped.center_y as f32;
            let mut sx = (cx_px * zoom - vw * 0.5).max(0.0).min((side - vw).max(0.0));
            let mut sy = (cy_px * zoom - vh * 0.5).max(0.0).min((side - vh).max(0.0));
            if !sx.is_finite() {
                sx = 0.0;
            }
            if !sy.is_finite() {
                sy = 0.0;
            }
            container.set_scroll_left(sx as i32);
            container.set_scroll_top(sy as i32);
        })
    };

    // Trigger initial render on mount (load limits, preset list, and persisted view)
    {
    // Clone for closure capture (used in callbacks below)
    let refresh_len = refresh.clone();
        let preset_list_set = preset_list.clone();
        let size_set = size.clone();
        let view_set = view.clone();
        let limits_set = limits.clone();
    let trigger_on_mount = render_trigger_cb.clone();
    use_effect_with((), move |_| {
            // Run migrations/backups on startup (wasm + persist only)
            #[cfg(all(feature = "persist", target_arch = "wasm32"))]
            {
                crate::persistence::run_migrations();
            }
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
                if let Some(json) = crate::persistence::get_str(crate::persistence::keys::VIEW_STATE) {
                    if let Ok(v) = serde_json::from_str::<PersistedView>(&json) {
                        // Clamp size to allowed set and limits
                        let allowed = [512u32, 700, 1400, 2100, 2800, 5600];
                        let mut size_px = if allowed.contains(&v.size_px) { v.size_px } else { 1400 };
                        if let Some(l) = &*limits_set {
                            if size_px > l.max_render_px {
                                size_px = l.max_render_px;
                            }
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
            });
            trigger_on_mount.emit(crate::render_orchestrator::RenderTrigger::ViewChanged);
            || ()
        });
    }

    // Re-apply view on changes
    {
        let apply_view = apply_view.clone();
        let dep = (*view).clone();
        use_effect_with(dep, move |v_now| {
            apply_view.emit(());
            // Save view state snapshot (use the dependency value, not the handles)
            let v = v_now.clone();
            let pv = PersistedView { size_px: v.render_px, zoom: v.zoom, center_ux: v.center_ux, center_uy: v.center_uy, fit: v.fit };
            crate::persistence::set_json(crate::persistence::keys::VIEW_STATE, &pv);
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
            if let Some(rs) = crate::persistence::get_str(crate::persistence::keys::ACTIVATIONS_RES) {
                if let Ok(n) = rs.parse::<u32>() {
                    resolution.set(n);
                }
            }
            if let Some(a) = crate::persistence::get_str(crate::persistence::keys::ACTIVATIONS_VALUES) {
                if let Ok(v) = serde_json::from_str::<Vec<f32>>(&a) {
                    activations.set(v);
                }
            }
            if let Some(m) = crate::persistence::get_str(crate::persistence::keys::ACTIVATIONS_MUTED) {
                if let Ok(v) = serde_json::from_str::<Vec<bool>>(&m) {
                    muted.set(v);
                }
            }
            if let Some(s) = crate::persistence::get_str(crate::persistence::keys::ACTIVATIONS_EDIT) {
                if let Ok(v) = serde_json::from_str::<Vec<String>>(&s) {
                    activations_edit_handle.set(v);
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
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Ok(el) = doc.create_element("a") {
                        if let Ok(a) = el.dyn_into::<HtmlAnchorElement>() {
                            a.set_href(&url);
                            a.set_download(&filename);
                            a.click();
                        }
                    }
                }
            }
        })
    };

    let on_size_change = {
        let size = size.clone();
    let refresh_bias = refresh.clone();
        let limits = limits.clone();
        let view = view.clone();
        let notice = notice.clone();
    let gate_cb = render_trigger_cb.clone();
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
                    // Non-blocking toast instead of alert; keep previous selection unchanged
                    notice.set(Some(format!("Size {}px exceeds server max {}; selection unchanged", next.pixels(), l.max_render_px)));
                    let notice2 = notice.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        gloo::timers::future::sleep(std::time::Duration::from_millis(2500)).await;
                        notice2.set(None);
                    });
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
                if let Ok(s) = serde_json::to_string(&pv) {
                    let _ = storage.set_item("pfse:view", &s);
                }
            }
            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
        })
    };

    let on_label_toggle = {
        let include_label = include_label.clone();
    let refresh_scale = refresh.clone();
        let gate_cb = render_trigger_cb.clone();
        Callback::from(move |e: Event| {
            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
            include_label.set(input.checked());
            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
        })
    };

    // Bridge the unit-callback to MouseEvent for the button
    let on_click_render = {
    let refresh_domain = refresh.clone();
        Callback::from(move |_| {
            // Manual explicit user request always allowed
            refresh_domain.emit(());
        })
    };

    // Interaction handlers
    let on_mouse_down = {
        let container_ref = container_ref.clone();
        let dragging = dragging.clone();
        let drag_start = drag_start.clone();
        let scroll_start = scroll_start.clone();
        Callback::from(move |e: MouseEvent| {
            let mp = mouse_payload(&e);
            if mp.button == 0 {
                if let Some(container) = container_ref.cast::<HtmlDivElement>() {
                    *dragging.borrow_mut() = true;
                    *drag_start.borrow_mut() = (mp.x, mp.y);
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
                    let mp = mouse_payload(&e);
                    let dx = mp.x - x0;
                    let dy = mp.y - y0;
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
                    let vw = container.client_width().max(1) as f32;
                    let vh = container.client_height().max(1) as f32;
                    let vp = vw.min(vh);
                    let zoom = if v.fit {
                        if (v.render_px as f32) <= vp {
                            1.0
                        } else {
                            vp / (v.render_px as f32)
                        }
                    } else {
                        v.zoom
                    };
                    let _w = (v.render_px as f32) * zoom;
                    let _h = (v.render_px as f32) * zoom;
                    // Use view helpers as if viewport is a square render_px box; map scroll center
                    let center_world_x = (container.scroll_left() as f32 + vw * 0.5) / zoom;
                    let center_world_y = (container.scroll_top() as f32 + vh * 0.5) / zoom;
                    // ViewBox not needed for clamping path here
                    let vs = VState::new(center_world_x as f64, center_world_y as f64, zoom as f64);
                    let clamped = clamp_helper(vs, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
                    let mut nv = v.clone();
                    nv.center_ux = (clamped.center_x / v.render_px as f64).clamp(0.0, 1.0) as f32;
                    nv.center_uy = (clamped.center_y / v.render_px as f64).clamp(0.0, 1.0) as f32;
                    view_state.set(nv);
                }
            }
        })
    };

    let on_wheel = {
        let container_ref = container_ref.clone();
        let view_state = view.clone();
        let view_cfg = view_cfg.clone();
        Callback::from(move |e: WheelEvent| {
            let wp = wheel_payload(&e);
            if wp.ctrl {
                e.prevent_default();
                let Some(container) = container_ref.cast::<HtmlDivElement>() else {
                    return;
                };
                // Use event offsets relative to target to avoid Element geometry API
                let cx = e.offset_x() as f32;
                let cy = e.offset_y() as f32;
                let v = (*view_state).clone();
                let base_zoom = if v.fit {
                    if v.render_px <= 1400 {
                        1.0
                    } else {
                        1400.0 / (v.render_px as f32)
                    }
                } else {
                    v.zoom
                };
                let factor = if wp.delta_y < 0.0 { 1.1 } else { 0.9 };
                let mut target = (base_zoom * factor).clamp(0.25, 6.0);
                // Snap if close to a known snap
                let snaps = &view_cfg.snaps;
                let nearest = crate::view::nearest_snap(snaps, target as f64) as f32;
                if (target - nearest).abs() < 0.05 { target = nearest; }
                // Translate to view.rs types (world space maps to render_px square)
                let vb = ViewBox::new(v.render_px as f64, v.render_px as f64);
                let vs = VState::new((v.center_ux * v.render_px as f32) as f64, (v.center_uy * v.render_px as f32) as f64, base_zoom as f64);
                let clamped = crate::view::apply_zoom(vb, vs, target as f64, cx as f64, cy as f64, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
                let mut nv = v.clone();
                // Leaving fit: record we are not in fit and keep pre-fit zoom stored when we next enter fit
                nv.fit = false;
                nv.zoom = clamped.zoom as f32;
                nv.center_ux = (clamped.center_x / v.render_px as f64).clamp(0.0, 1.0) as f32;
                nv.center_uy = (clamped.center_y / v.render_px as f64).clamp(0.0, 1.0) as f32;
                view_state.set(nv);
            }
        })
    };

    let on_double_click = {
        let view_state = view.clone();
        let container_ref = container_ref.clone();
        let view_cfg = view_cfg.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut v = (*view_state).clone();
            let mut cfg = (*view_cfg).clone();
            if v.fit {
                // Exit fit: restore pre-fit zoom
                v.fit = false;
                v.zoom = cfg.pre_fit_zoom as f32;
                cfg.fit_mode = false;
            } else {
                v.fit = true;
                cfg.fit_mode = true;
                cfg.pre_fit_zoom = v.zoom as f64;
                // Use view::fit semantics approximating viewport square
                if container_ref.cast::<HtmlDivElement>().is_some() {
                    let side = v.render_px as f64;
                    let vb = ViewBox::new(side, side);
                    let fitted = crate::view::fit(vb, side, side, 0.0);
                    v.zoom = (fitted.zoom as f32).min(1.0); // ensure we don't upscale beyond 100% in fit
                }
            }
            view_state.set(v);
            view_cfg.set(cfg);
        })
    };

    // Keyboard controls: arrows to nudge; Shift for larger; Space to toggle hand cursor
    {
        let space_down_set = space_down.clone();
        let container_ref = container_ref.clone();
        let view_state = view.clone();
        let view_cfg = view_cfg.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().unwrap();
            // Clone before moving into closures so we can use a separate handle for keyup
            let space_down_reset = space_down_set.clone();
            let keydown = gloo::events::EventListener::new(&window, "keydown", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                let kp = key_payload(e);
                if kp.key == '?' || (kp.key == 'h' && kp.ctrl) {
                    // well-known: ? often shows help
                    // Toggle help
                    // Prevent typing into inputs from triggering this: only when body/preview focused
                    e.prevent_default();
                    // Use a separate state to open/close
                    // Can't capture kb_help_open here (moved); we attach a dedicated listener below
                }
                if e.code() == "Space" {
                    space_down_set.set(true);
                    e.prevent_default();
                    return;
                }
                let Some(container) = container_ref.cast::<HtmlDivElement>() else {
                    return;
                };
                let step = if e.shift_key() { 80 } else { 20 };
                match e.key().as_str() {
                    "+" | "=" => {
                        // Zoom in to next snap
                        let v = (*view_state).clone();
                        let vw = container.client_width().max(1) as f32;
                        let vh = container.client_height().max(1) as f32;
                        let vp = vw.min(vh);
                        let base_zoom = if v.fit {
                            if (v.render_px as f32) <= vp { 1.0 } else { vp / (v.render_px as f32) }
                        } else { v.zoom };
                        let target = crate::view::next_snap(&view_cfg.snaps, base_zoom as f64);
                        let vb = ViewBox::new(v.render_px as f64, v.render_px as f64);
                        let vs = VState::new((v.center_ux * v.render_px as f32) as f64, (v.center_uy * v.render_px as f32) as f64, base_zoom as f64);
                        let clamped = crate::view::apply_zoom(vb, vs, target as f64, (vw as f64)*0.5, (vh as f64)*0.5, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
                        let mut nv = v.clone();
                        nv.fit = false;
                        nv.zoom = clamped.zoom as f32;
                        nv.center_ux = (clamped.center_x / v.render_px as f64).clamp(0.0, 1.0) as f32;
                        nv.center_uy = (clamped.center_y / v.render_px as f64).clamp(0.0, 1.0) as f32;
                        view_state.set(nv);
                        e.prevent_default();
                    }
                    "-" => {
                        // Zoom out to previous snap
                        let v = (*view_state).clone();
                        let vw = container.client_width().max(1) as f32;
                        let vh = container.client_height().max(1) as f32;
                        let vp = vw.min(vh);
                        let base_zoom = if v.fit {
                            if (v.render_px as f32) <= vp { 1.0 } else { vp / (v.render_px as f32) }
                        } else { v.zoom };
                        let target = crate::view::prev_snap(&view_cfg.snaps, base_zoom as f64);
                        let vb = ViewBox::new(v.render_px as f64, v.render_px as f64);
                        let vs = VState::new((v.center_ux * v.render_px as f32) as f64, (v.center_uy * v.render_px as f32) as f64, base_zoom as f64);
                        let clamped = crate::view::apply_zoom(vb, vs, target as f64, (vw as f64)*0.5, (vh as f64)*0.5, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
                        let mut nv = v.clone();
                        nv.fit = false;
                        nv.zoom = clamped.zoom as f32;
                        nv.center_ux = (clamped.center_x / v.render_px as f64).clamp(0.0, 1.0) as f32;
                        nv.center_uy = (clamped.center_y / v.render_px as f64).clamp(0.0, 1.0) as f32;
                        view_state.set(nv);
                        e.prevent_default();
                    }
                    "0" => {
                        // Fit toggle and restore pre-fit zoom
                        let mut v = (*view_state).clone();
                        let mut cfg = (*view_cfg).clone();
                        if v.fit {
                            v.fit = false;
                            v.zoom = cfg.pre_fit_zoom as f32;
                            cfg.fit_mode = false;
                        } else {
                            cfg.pre_fit_zoom = v.zoom as f64;
                            cfg.fit_mode = true;
                            v.fit = true;
                            // Compute fit zoom
                            let side = v.render_px as f64;
                            let vb = ViewBox::new(side, side);
                            let fitted = crate::view::fit(vb, side, side, 0.0);
                            v.zoom = (fitted.zoom as f32).min(1.0);
                        }
                        view_state.set(v);
                        view_cfg.set(cfg);
                        e.prevent_default();
                    }
                    "ArrowLeft" => {
                        container.set_scroll_left(container.scroll_left() - step);
                        e.prevent_default();
                    }
                    "ArrowRight" => {
                        container.set_scroll_left(container.scroll_left() + step);
                        e.prevent_default();
                    }
                    "ArrowUp" => {
                        container.set_scroll_top(container.scroll_top() - step);
                        e.prevent_default();
                    }
                    "ArrowDown" => {
                        container.set_scroll_top(container.scroll_top() + step);
                        e.prevent_default();
                    }
                    _ => {}
                }
                // Update center after nudge using helpers
                let v = (*view_state).clone();
                let vw = container.client_width().max(1) as f32;
                let vh = container.client_height().max(1) as f32;
                let vp = vw.min(vh);
                let zoom = if v.fit {
                    if (v.render_px as f32) <= vp {
                        1.0
                    } else {
                        vp / (v.render_px as f32)
                    }
                } else {
                    v.zoom
                };
                let center_world_x = (container.scroll_left() as f32 + vw * 0.5) / zoom;
                let center_world_y = (container.scroll_top() as f32 + vh * 0.5) / zoom;
                // ViewBox not required for clamping only
                let vs = VState::new(center_world_x as f64, center_world_y as f64, zoom as f64);
                let clamped = clamp_helper(vs, 0.25, 6.0, v.render_px as f64, v.render_px as f64);
                let mut nv = v.clone();
                nv.center_ux = (clamped.center_x / v.render_px as f64).clamp(0.0, 1.0) as f32;
                nv.center_uy = (clamped.center_y / v.render_px as f64).clamp(0.0, 1.0) as f32;
                view_state.set(nv);
            });

            let keyup = gloo::events::EventListener::new(&window, "keyup", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                if e.code() == "Space" {
                    space_down_reset.set(false);
                }
            });
            // cleanup
            move || {
                drop(keydown);
                drop(keyup);
            }
        });
    }

    // Early exit: mount scaffolding shell if flag enabled. Keep legacy state unused for now.
    if new_ui_enabled {
        use crate::components::split_layout::SplitLayout;
        return html! { <SplitLayout /> };
    }

    // Global key listener to toggle help overlay (H or ?), and Esc to close
    {
        let kb_help_open = kb_help_open.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().unwrap();
            let key = gloo::events::EventListener::new(&window, "keydown", move |event| {
                let e = event.dyn_ref::<KeyboardEvent>().unwrap();
                let kp = key_payload(e);
                if e.key() == "Escape" {
                    if *kb_help_open {
                        kb_help_open.set(false);
                    }
                } else if kp.key == '?' || kp.key.to_ascii_lowercase() == 'h' {
                    // Avoid when typing in inputs
                    let tgt = e.target();
                    let tag = tgt.and_then(|t| t.dyn_ref::<web_sys::Element>().map(|el| el.tag_name()));
                    let is_input = tag.as_deref() == Some("INPUT") || tag.as_deref() == Some("TEXTAREA");
                    if !is_input {
                        kb_help_open.set(!*kb_help_open);
                        e.prevent_default();
                    }
                }
            });
            move || {
                drop(key);
            }
        });
    }

    // Toolbar zoom controls
    let set_zoom = |factor: f32, fit: bool| {
        let view_state = view.clone();
        Callback::from(move |_| {
            let mut v = (*view_state).clone();
            v.fit = fit;
            if !fit {
                v.zoom = factor.clamp(0.25, 6.0);
            }
            view_state.set(v);
        })
    };

    use crate::components::activations_grid::ActivationsGrid;
    use crate::components::halves_debug_box::HalvesDebugBox;

    html! {
        <div class="app">
            // Easel header: label edit + sanitize preview
            <crate::components::easel_header::EaselHeader preset={preset.clone()} render_trigger={render_trigger_cb.clone()} />
            <h1 class="h1">{ "PF Synth Preset Editor" }</h1>
            <div class="toolbar" role="toolbar" aria-label="Main actions">
                <div class="mb-8">
                    <label>{"Presets: "}</label>
                    <select onchange={
                        {
                            let preset = preset.clone();
                            let selected_hash = selected_hash.clone();
                            let policy_cb = render_trigger_cb.clone();
                            Callback::from(move |e: Event| {
                                let input = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                let hash = input.value();
                                let preset2 = preset.clone();
                                let selected_hash2 = selected_hash.clone();
                                let policy_cb2 = policy_cb.clone();
                                wasm_bindgen_futures::spawn_local(async move {
                                    if hash.is_empty() { return; }
                                    if let Ok(p) = get_preset(&hash).await {
                                        preset2.set(p);
                                        selected_hash2.set(Some(hash));
                                        policy_cb2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                    }
                                });
                            })
                        }
                    }>
                        <option value="">{"--select--"}</option>
                        { for (*preset_list).iter().map(|(name, hash)| html!{<option value={hash.clone()}>{format!("{}", name)}</option>}) }
                    </select>
                    <button class="btn ml-8" onclick={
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
                    } disabled={selected_hash.is_none()}> {"Delete"} </button>
                </div>
                <fieldset class="theta-window" style="display:inline-block; padding:4px 8px; border:1px solid #333; margin-right:12px;">
                    <legend style="font-size:12px; padding:0 4px;">{"Theta Window"}</legend>
                    <div class="row gap-8" style="display:flex; flex-wrap:wrap; gap:8px; align-items:center;">
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::HalfSdLeft)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::HalfSdLeft); r.emit(()); })
                            }} />{"Left [-SD/2,0]"}
                        </label>
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::HalfSdFull)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::HalfSdFull); r.emit(()); })
                            }} />{"Full [-SD/2,SD/2]"}
                        </label>
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::HalfSdRight)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::HalfSdRight); r.emit(()); })
                            }} />{"Right [0,SD/2]"}
                        </label>
                        <span style="display:inline-block; width:8px;"></span>
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::FullSdLeft)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::FullSdLeft); r.emit(()); })
                            }} />{"Left [-SD,0]"}
                        </label>
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::FullSdFull)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::FullSdFull); r.emit(()); })
                            }} />{"Full [-SD,SD]"}
                        </label>
                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::FullSdRight)} onclick={{
                                let dm = domain_mode.clone(); let r = refresh.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::FullSdRight); r.emit(()); })
                            }} />{"Right [0,SD]"}
                        </label>

                        <label style="font-size:12px;">
                            <input type="radio" name="θmode" checked={matches!(*domain_mode, crate::core::DomainMode::Custom { min: 0.0, max: 0.0 })} onclick={{
                                let dm = domain_mode.clone();
                                Callback::from(move |_| { dm.set(crate::core::DomainMode::Custom { min: 0.0, max: 0.0 }); })
                            }} />{"Custom"}
                        </label>
                        { if let crate::core::DomainMode::Custom { min, max } = *domain_mode { html!{
                            <span style="display:inline-flex; gap:4px;">
                                <input aria-label="theta min" type="number" step="0.001" value={format!("{:.6}", min)} oninput={{
                                    let dm = domain_mode.clone(); let r = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let inp = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = inp.value().parse::<f64>() {
                                            let (_, old_max) = crate::core::domain_to_window(&*dm);
                                            let new_mode = crate::core::DomainMode::Custom { min: v, max: old_max };
                                            dm.set(new_mode.clone());
                                            // Validation: only fire refresh if min <= max
                                            if v <= old_max { r.emit(()); }
                                        }
                                    })
                                }} style="width:120px;" />
                                <input aria-label="theta max" type="number" step="0.001" value={format!("{:.6}", max)} oninput={{
                                    let dm = domain_mode.clone(); let r = refresh.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let inp = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = inp.value().parse::<f64>() {
                                            let (old_min, _) = crate::core::domain_to_window(&*dm);
                                            let new_mode = crate::core::DomainMode::Custom { min: old_min, max: v };
                                            dm.set(new_mode.clone());
                                            if old_min <= v { r.emit(()); }
                                        }
                                    })
                                }} style="width:120px;" />
                            </span>
                        } } else { html!{} } }
                    </div>
                </fieldset>

                <label for="size">{ "Size: " }</label>
                <select id="size" onchange={on_size_change}>
                    { for [RenderSize::Px512, RenderSize::Px700, RenderSize::Px1400, RenderSize::Px2100, RenderSize::Px2800, RenderSize::Px5600].into_iter().map(|s| {
                        let sel = *size == s;
                        let dis = if let Some(l) = &*limits { s.pixels() > l.max_render_px } else { false };
                        html!{<option value={s.pixels().to_string()} selected={sel} disabled={dis}>{s.label()}</option>}
                    })}
                </select>

                <label for="label_toggle" class="label ml-12">{ "Include label" }</label>
                <input id="label_toggle" class="checkbox" type="checkbox" checked={*include_label} onchange={on_label_toggle} />

                <fieldset class="ml-12" style="display:inline-block; padding:4px 8px; border:1px solid #333;">
                    <legend style="font-size:12px; padding:0 4px;">{"Radius"}</legend>
                    <label style="font-size:12px;">{"bias px"}
                        <input type="number" step="0.1" value={format!("{:.3}", *r_bias_px)} oninput={{
                            let r_bias_px = r_bias_px.clone(); let refresh = refresh.clone(); let gate_cb = render_trigger_cb.clone();
                            Callback::from(move |e: InputEvent| {
                                let inp = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                if let Ok(v) = inp.value().parse::<f64>() {
                                    r_bias_px.set(v.max(0.0));
                                    gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                }
                            })
                        }} style="width:100px; margin-left:6px;" />
                    </label>
                    <span style="display:inline-block; width:12px;"></span>
                    <label style="font-size:12px;">{"scale px"}
                        <input type="number" step="1" value={format!("{:.3}", *r_scale_px)} oninput={{
                            let r_scale_px = r_scale_px.clone(); let refresh = refresh.clone(); let gate_cb = render_trigger_cb.clone();
                            Callback::from(move |e: InputEvent| {
                                let inp = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                if let Ok(v) = inp.value().parse::<f64>() {
                                    r_scale_px.set(v.max(0.0));
                                    gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                }
                            })
                        }} style="width:120px; margin-left:6px;" />
                    </label>
                </fieldset>

                <crate::components::render_policy_control::RenderPolicyControl />
                <button onclick={on_click_render} class="btn btn-primary ml-12" disabled={matches!(get_render_trigger_policy(), RenderTriggerPolicy::AutoOnChange | RenderTriggerPolicy::AutoDebounced)}>{ if *loading { "Rendering…" } else { "Render" } }</button>
                <button onclick={on_download} class="btn ml-8" disabled={object_url.is_none()}> {"Download PNG"} </button>
                <span class="ml-16">
                    <button onclick={set_zoom(0.0, true)} class="btn">{"Fit"}</button>
                    <button onclick={set_zoom(1.0, false)} class="btn">{"100%"}</button>
                    <button onclick={set_zoom(2.0, false)} class="btn">{"200%"}</button>
                    <button onclick={set_zoom((*view).zoom * 0.8, false)} class="btn">{"-"}</button>
                    <button onclick={set_zoom((*view).zoom * 1.25, false)} class="btn">{"+"}</button>
                </span>
                <button class="btn ml-16" onclick={{ let kb_help_open = kb_help_open.clone(); Callback::from(move |_| kb_help_open.set(true)) }}>{"Keyboard Shortcuts"}</button>
                <div class="mt-16">
                    <HalvesDebugBox />
                </div>
                <span class="ml-16">
                    <label for="label_text">{"Label: "}</label>
                    <input id="label_text" value={preset.label.clone().unwrap_or_default()} oninput={{
                        let preset = preset.clone();
                        let refresh = refresh.clone();
                        let gate_cb = render_trigger_cb.clone();
                        Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            let mut p = (*preset).clone();
                            let val = input.value();
                            p.label = if val.is_empty() { None } else { Some(val) };
                            preset.set(p);
                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                        })
                    }} />
                </span>
                <span class="ml-16">
                    <button onclick={{
                        let preset = preset.clone();
                        let refresh = refresh.clone();
                        let notice = notice.clone();
                        let selected_hash = selected_hash.clone();
                        let gate_cb = render_trigger_cb.clone();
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
                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                        let policy_cb_outer = render_trigger_cb.clone();
                        Callback::from(move |_| {
                            if let Some(h) = (*selected_hash).clone() {
                                let preset = preset.clone();
                                let refresh = refresh.clone();
                                let notice2 = notice.clone();
                                let policy_cb = policy_cb_outer.clone();
                                wasm_bindgen_futures::spawn_local(async move {
                                    if let Ok(p) = get_preset(&h).await {
                                        preset.set(p);
                                        policy_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                        notice2.set(Some("Reset changes".into()));
                                    } else {
                                        notice2.set(Some("Failed to reset".into()));
                                    }
                                });
                            }
                        })
                    }} disabled={selected_hash.is_none()}> {"Reset"} </button>
                </span>

                <div class="panel">
                    <div class="panel-title">{"Activations (float)"}</div>
                    <div class="row items-center wrap gap-16 mb-8">
                        <label for="res_sel">{"Resolution: "}</label>
                        <select id="res_sel" onchange={{
                            let resolution = resolution.clone();
                            let activations = activations.clone();
                            let muted = muted.clone();
                            let activations_edit = activations_edit.clone();
                            let refresh = refresh.clone();
                            let gate_cb = render_trigger_cb.clone();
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
                                crate::persistence::set_str(crate::persistence::keys::ACTIVATIONS_RES, &n.to_string());
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_MUTED, &m);
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_EDIT, &ae);
                                // If shrinking, truncation already handled by resize
                                activations.set(a);
                                muted.set(m);
                                activations_edit.set(ae);
                                gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                            })
                        }}>
                            { for [4u32,12,18,32,50,100].into_iter().map(|v| {
                                let sel = *resolution == v;
                                html!{<option value={v.to_string()} selected={sel}>{v}</option>}
                            }) }
                        </select>
                    </div>

                    <ActivationsGrid resolution={resolution.clone()} activations={activations.clone()} activations_edit={activations_edit.clone()} muted={muted.clone()} on_change={refresh.clone()} />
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
                                            let gate_cb = render_trigger_cb.clone();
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
                                                    gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                                            let policy_cb = render_trigger_cb.clone();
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
                                                            policy_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                                        })}
                                                    />
                                                    {format!(" {}", idx+1)}
                                                </label>
                                            });
                                        }
                                    }
                                    html!{<div class="mt-6 row wrap gap-6">{ for items }</div>}
                                };
                                html!{<div>{length_input}{toggles}</div>}
                            }
                            p if matches!(p.activation, pf_synth_shared::Activation::Counts { .. }) => {
                                let preset_clone = preset.clone();
                                let refresh_len = refresh.clone();
                                let current_len = (*preset_clone).expected_l_len;
                                let policy_cb = render_trigger_cb.clone();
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
                                                    policy_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                                            let policy_cb = render_trigger_cb.clone();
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
                                                            policy_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                                                        }
                                                    })} />
                                                </span>
                                            });
                                        }
                                    }
                                    html!{<div class="mt-6 row wrap gap-8">{ for items }</div>}
                                };
                                html!{<div>{length_input}{inputs}</div>}
                            }
                            _ => html!{}
                        }
                    }
                </div>

                <div class="panel">
                    <div class="panel-title">{"Evolution / Yarn"}</div>
                    <div class="row wrap gap-16">
                        <label>{"Eα: "}
                            <input type="range" min="0" max="1" step="0.001"
                                value={format!("{:.3}", (*preset).evolution.alpha)}
                                oninput={{
                                    let preset = preset.clone();
                                    let refresh = refresh.clone();
                                    let gate_cb = render_trigger_cb.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.evolution.alpha = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                                    let gate_cb = render_trigger_cb.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.evolution.beta = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                                    let gate_cb = render_trigger_cb.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.yarn.alpha = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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
                                    let gate_cb = render_trigger_cb.clone();
                                    Callback::from(move |e: InputEvent| {
                                        let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                        if let Ok(v) = input.value().parse::<f32>() {
                                            let mut p = (*preset).clone();
                                            p.yarn.beta = v.clamp(0.0, 1.0);
                                            preset.set(p);
                                            gate_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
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

            { if let Some(l) = &*limits {
                html!{ <div class="text-muted mt-6">{format!("Server limits: max_render_px = {}", l.max_render_px)}</div> }
            } else { html!{} } }

            <div aria-live="polite" class="sr-only">{ if let Some(msg) = &*notice { msg.clone() } else { "".into() } }</div>
            { if let Some(msg) = &*notice { html!{<div class="toast">{msg.clone()}</div>} } else { html!{} } }

            <div class="preview" ref={container_ref.clone()} tabindex=0 aria-label="Preview image viewport"
                onmousedown={{ let f = focus_preview.clone(); let h = on_mouse_down.clone(); Callback::from(move |e: MouseEvent| { f.emit(()); h.emit(e); }) }}
                onmousemove={on_mouse_move} onmouseup={on_mouse_up} onwheel={on_wheel} ondblclick={on_double_click}
                style={format!("width:100%; height:100%; cursor:{}; outline:none;", if *dragging.borrow() || *space_down { "grabbing" } else { "grab" })}>
                <div ref={content_ref.clone()} class="preview-content">
                    {
                        if let Some(url) = &*object_url {
                            html! { <img src={url.clone()} alt="render" /> }
                        } else if *loading {
                            html! { <div class="text-subtle">{"Loading preview…"}</div> }
                        } else if let Some(err) = &*error {
                            html! { <div class="text-error">{format!("Error: {}", err)}</div> }
                        } else {
                            html! { <div class="text-subtle">{"No preview yet."}</div> }
                        }
                    }
                </div>
                { if *img_decoding { html!{<div class="loading-pill">{"Loading image…"}</div>} } else { html!{} } }
            </div>

            { if *kb_help_open {
                html!{
                    <div role="dialog" aria-modal="true" aria-labelledby="kb-title" class="overlay">
                        <div class="dialog">
                            <div class="dialog-titlebar">
                                <h2 id="kb-title" style="margin:0;">{"Keyboard Shortcuts"}</h2>
                                <button class="btn" onclick={{ let kb_help_open = kb_help_open.clone(); Callback::from(move |_| kb_help_open.set(false)) }}>{"Esc"}</button>
                            </div>
                            <p class="text-muted">{"Use well-known conventions. Press Esc to close. H or ? to toggle this help."}</p>
                            { if let Some(l) = &*limits { html!{<p class="text-muted">{format!("Server max render size: {} px", l.max_render_px)}</p>} } else { html!{} } }
                            <ul>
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
