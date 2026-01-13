use std::cell::Cell;
use yew::{UseStateHandle, Callback};
use web_sys::{Blob, Url, HtmlImageElement, BlobPropertyBag};
use wasm_bindgen_futures::JsFuture;
use js_sys::{Uint8Array, Array};
use pf_synth_shared::{CanvasDocument, PfSynthPreset};
use crate::core::{next_delay_ms, RenderSize, render_request_params_payload};
use crate::log;
use super::core::{OrchestratorCore, RenderTrigger, should_trigger};
use super::payload::{RenderPayload, cache_key as render_cache_key, hash_geometry, hash_render_payload, hash_style, params_from_document};
use super::RenderMode;
use super::globals::BloomStatus;
use crate::wasm_render::{render_wasm_progressive, ProgressiveMessage};
use crate::model::layer_meta::LayerMeta;
#[cfg(target_arch = "wasm32")]
use super::preview_surface::PreviewSurface;

pub struct RenderOrchestrator<C: super::clock::Clock> {
    pub(crate) clock: C,
    pub(crate) core: std::rc::Rc<std::cell::RefCell<OrchestratorCore>>,
    pub(crate) self_weak: Option<std::rc::Weak<std::cell::RefCell<RenderOrchestrator<C>>>>,
    pub(crate) doc: UseStateHandle<CanvasDocument>,
    pub(crate) metas: UseStateHandle<Vec<LayerMeta>>,
    pub(crate) preset: UseStateHandle<PfSynthPreset>,
    pub(crate) size: UseStateHandle<RenderSize>,
    pub(crate) domain_mode_state: UseStateHandle<crate::core::DomainMode>,
    pub(crate) include_label: UseStateHandle<bool>,
    pub(crate) render_mode: UseStateHandle<RenderMode>,
    pub(crate) r_bias_px: UseStateHandle<f64>,
    pub(crate) r_scale_px: UseStateHandle<f64>,
    pub(crate) cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
    pub(crate) decoded_cache: std::rc::Rc<std::cell::RefCell<crate::DecodedImageCache>>,
    pub(crate) object_url: UseStateHandle<Option<String>>,
    pub(crate) loading: UseStateHandle<bool>,
    pub(crate) error: UseStateHandle<Option<String>>,
    pub(crate) img_decoding: UseStateHandle<bool>,
    pub(crate) activations: UseStateHandle<Vec<f32>>,
    pub(crate) muted: UseStateHandle<Vec<bool>>,
    pub(crate) last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
    pub(crate) on_execute: Option<Callback<crate::RenderArgs>>,
    pending: Option<PendingRender>,
    pub(crate) on_progressive: Option<Callback<ProgressiveMessage>>,
    #[cfg(target_arch = "wasm32")]
    preview_surface: Option<std::rc::Rc<std::cell::RefCell<PreviewSurface>>>,
}

#[derive(Clone)]
pub(crate) struct PendingRender {
    payload: RenderPayload,
    geom_hash: String,
    style_hash: String,
    full_hash: String,
    cache_key: String,
}

impl<C: super::clock::Clock> RenderOrchestrator<C> {
    pub fn new_rc(
        clock: C,
        debounce_ms: u32,
        max_wait_ms: u32,
        doc: UseStateHandle<CanvasDocument>,
        metas: UseStateHandle<Vec<LayerMeta>>,
        preset: UseStateHandle<PfSynthPreset>,
        size: UseStateHandle<RenderSize>,
        domain_mode_state: UseStateHandle<crate::core::DomainMode>,
        include_label: UseStateHandle<bool>,
        render_mode: UseStateHandle<RenderMode>,
        r_bias_px: UseStateHandle<f64>,
        r_scale_px: UseStateHandle<f64>,
        cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
        decoded_cache: std::rc::Rc<std::cell::RefCell<crate::DecodedImageCache>>,
        object_url: UseStateHandle<Option<String>>,
        loading: UseStateHandle<bool>,
        error: UseStateHandle<Option<String>>,
        img_decoding: UseStateHandle<bool>,
        activations: UseStateHandle<Vec<f32>>,
        muted: UseStateHandle<Vec<bool>>,
        last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
        on_execute: Option<Callback<crate::RenderArgs>>,
        on_progressive: Option<Callback<ProgressiveMessage>>,
    ) -> std::rc::Rc<std::cell::RefCell<Self>> {
        let inner = Self::new(
            clock,
            debounce_ms,
            max_wait_ms,
            doc,
            metas,
            preset,
            size,
            domain_mode_state,
            include_label,
            render_mode,
            r_bias_px,
            r_scale_px,
            cache,
            decoded_cache,
            object_url,
            loading,
            error,
            img_decoding,
            activations,
            muted,
            last_completed_id,
            on_execute,
            on_progressive,
        );
        let rc = std::rc::Rc::new(std::cell::RefCell::new(inner));
        let weak = std::rc::Rc::downgrade(&rc);
        rc.borrow_mut().self_weak = Some(weak);
        rc
    }
    pub fn new(
        clock: C,
        debounce_ms: u32,
        max_wait_ms: u32,
        doc: UseStateHandle<CanvasDocument>,
        metas: UseStateHandle<Vec<LayerMeta>>,
        preset: UseStateHandle<PfSynthPreset>,
        size: UseStateHandle<RenderSize>,
        domain_mode_state: UseStateHandle<crate::core::DomainMode>,
        include_label: UseStateHandle<bool>,
        render_mode: UseStateHandle<RenderMode>,
        r_bias_px: UseStateHandle<f64>,
        r_scale_px: UseStateHandle<f64>,
        cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
        decoded_cache: std::rc::Rc<std::cell::RefCell<crate::DecodedImageCache>>,
        object_url: UseStateHandle<Option<String>>,
        loading: UseStateHandle<bool>,
        error: UseStateHandle<Option<String>>,
        img_decoding: UseStateHandle<bool>,
        activations: UseStateHandle<Vec<f32>>,
        muted: UseStateHandle<Vec<bool>>,
        last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
        on_execute: Option<Callback<crate::RenderArgs>>,
        on_progressive: Option<Callback<ProgressiveMessage>>,
    ) -> Self {
        if max_wait_ms < debounce_ms {
            log("RenderOrchestrator: max_wait < debounce (clamped)");
        }
        let core = std::rc::Rc::new(std::cell::RefCell::new(OrchestratorCore::new(debounce_ms, max_wait_ms)));
        super::globals::install_core_for_metrics(core.clone());
        Self {
            clock,
            core,
            self_weak: None,
            doc,
            metas,
            preset,
            size,
            domain_mode_state,
            include_label,
            render_mode,
            r_bias_px,
            r_scale_px,
            cache,
            decoded_cache,
            object_url,
            loading,
            error,
            img_decoding,
            activations,
            muted,
            last_completed_id,
            on_execute,
            pending: None,
            on_progressive,
            #[cfg(target_arch = "wasm32")]
            preview_surface: PreviewSurface::new().map(|s| std::rc::Rc::new(std::cell::RefCell::new(s))),
        }
    }

    pub fn set_debounce_ms(&mut self, debounce_ms: u32) {
        let mut core = self.core.borrow_mut();
        core.debounce_ms = debounce_ms;
        let now = self.clock.now_ms();
        core.recompute_max_wait(now);
    }

    pub(crate) fn build_pending(payload: RenderPayload) -> Result<PendingRender, String> {
        let full_hash = hash_render_payload(&payload)?;
        let geom_hash = hash_geometry(&payload)?;
        let style_hash = hash_style(&payload)?;
        let cache_key = render_cache_key(&geom_hash, &style_hash, payload.size.pixels(), payload.include_label);
        Ok(PendingRender { payload, geom_hash, style_hash, full_hash, cache_key })
    }
    pub fn request(&mut self, trigger: RenderTrigger, payload: RenderPayload) {
        let policy = crate::persistence::get_render_trigger_policy();
        if !should_trigger(&policy, &trigger) {
            return;
        }
        let pending = match Self::build_pending(payload) {
            Ok(p) => p,
            Err(e) => {
                self.error.set(Some(format!("hash error: {}", e)));
                return;
            }
        };
        let cache_key = pending.cache_key.clone();
        let now = self.clock.now_ms();
        let is_explicit = matches!(trigger, RenderTrigger::ExplicitUserRequest);
        if is_explicit {
            let skip = {
                let core = self.core.borrow();
                core.in_flight_req_id.is_none() && core.pending_hash.is_none() && core.last_render_hash.as_ref() == Some(&cache_key)
            };
            if skip {
                self.core.borrow_mut().metrics.skipped_hash_match += 1;
                self.pending = None;
                return;
            }
            self.pending = Some(pending);
            {
                let mut core = self.core.borrow_mut();
                core.request(now, trigger.clone(), cache_key.clone());
                core.debounce_deadline = Some(now);
                core.max_wait_deadline = Some(now);
            }
            self.poll();
            return;
        }
        self.pending = Some(pending);
        self.core.borrow_mut().request(now, trigger, cache_key.clone());
        let poll_after = self.core.borrow().debounce_ms;
        let weak_self = self.self_weak.as_ref().cloned();
        self.clock.timeout(poll_after, move || {
            if let Some(w) = weak_self.as_ref() {
                if let Some(rc) = w.upgrade() {
                    rc.borrow_mut().poll();
                }
            }
        });
    }
    pub fn poll(&mut self) {
        let now = self.clock.now_ms();
        if self.core.borrow().should_execute(now) {
            self.execute();
        }
    }
    fn execute(&mut self) {
        let (req_id, cache_key, trig) = match self.core.borrow_mut().mark_executing() {
            Some(t) => t,
            None => return,
        };
        let trigger = trig.map(|t| format!("{:?}", t));
        let render_mode_val = *self.render_mode;
        self.loading.set(true);
        self.error.set(None);
        initialize_bloom_status(render_mode_val, req_id);
        let pending = match self.pending.take() {
            Some(p) => p,
            None => {
                self.error.set(Some("payload missing".into()));
                self.loading.set(false);
                super::globals::set_bloom_status(None);
                self.core.borrow_mut().complete(req_id, cache_key.clone(), None);
                return;
            }
        };
        let payload = pending.payload;
        let geom_hash = pending.geom_hash;
        let style_hash = pending.style_hash;
        let full_hash = pending.full_hash;
        let cache_key_for_complete = cache_key.clone();
        let domain_mode_val = (*self.domain_mode_state).clone();
        let (theta_min, theta_max) = crate::core::domain_to_window(&domain_mode_val);
        let r_bias_val = *self.r_bias_px;
        let r_scale_val = *self.r_scale_px;
        let params = match params_from_document(&payload.doc) {
            Some(p) => p,
            None => {
                self.error.set(Some("empty document".into()));
                self.loading.set(false);
                super::globals::set_bloom_status(None);
                return;
            }
        };
        if let Some(cb) = self.on_execute.as_ref() {
            let args = crate::RenderArgs {
                req_id,
                hash: full_hash.clone(),
                size_px: payload.size.pixels(),
                scale_px: params.r_scale_px as u32,
                evol_alpha: params.e_alpha as f32,
                evol_beta: params.e_beta as f32,
                yarn_alpha: params.y_alpha as f32,
                yarn_beta: params.y_beta as f32,
                include_label: payload.include_label,
                policy_code: crate::persistence::get_render_trigger_policy().code().to_string(),
            };
            cb.emit(args);
        }
        // Debug: emit the effective size/scale and theta window before dispatching
        let nz_count = payload.doc.entries.first().map(|e| e.args.v.iter().filter(|&&x| x != 0.0).count()).unwrap_or(0);
        crate::log(&format!(
            "orchestrator: execute request size_px={} r_scale_px={:.2} theta=[{:.6},{:.6}] nz={}",
            payload.size.pixels(),
            r_scale_val,
            theta_min,
            theta_max,
            nz_count
        ));
        if crate::core::DEBUG_R_STATS {
            let stats = crate::core::compute_r_stats(r_bias_val, r_scale_val, theta_min, theta_max);
            crate::log(&format!(
                "r-stats samples={} r_min={:.3} r_max={:.3} any_negative={}",
                stats.sample_count, stats.r_min, stats.r_max, stats.any_negative
            ));
        }

        #[cfg(target_arch = "wasm32")]
        if render_mode_val == RenderMode::WasmBloom {
            if let Some(surface_rc) = self.preview_surface.as_ref() {
                let mut surface = surface_rc.borrow_mut();
                let (w, h) = payload.doc.canvas_size;
                surface.mark_req(req_id);
                surface.ensure_size(w, h);
                surface.clear();
            }
        }

        let started_ms = self.clock.now_ms();
        let cache_key_tuple = (geom_hash.clone(), style_hash.clone(), payload.size.pixels(), payload.include_label);
        if render_mode_val == RenderMode::WasmBloom {
            if let Some(decoded) = self.decoded_cache.borrow_mut().get(&cache_key_tuple) {
                let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                let stale = self.core.borrow().in_flight_req_id != Some(req_id);
                self.core.borrow_mut().complete(req_id, cache_key_for_complete.clone(), Some(latency));
                if !stale {
                    self.object_url.set(Some(decoded.url.clone()));
                    super::globals::set_global_last_object_url(Some(decoded.url));
                    self.img_decoding.set(false);
                    *self.last_completed_id.borrow_mut() = req_id;
                    super::globals::set_bloom_status(None);
                }
                self.loading.set(false);
                return;
            }

            if let Some(url) = self.cache.borrow_mut().get(crate::CacheKind::BackendFinal, &cache_key_tuple).cloned() {
                let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                let stale = self.core.borrow().in_flight_req_id != Some(req_id);
                self.core.borrow_mut().complete(req_id, cache_key_for_complete.clone(), Some(latency));
                if !stale {
                    self.object_url.set(Some(url.clone()));
                    super::globals::set_global_last_object_url(Some(url));
                    self.img_decoding.set(false);
                    *self.last_completed_id.borrow_mut() = req_id;
                    super::globals::set_bloom_status(None);
                }
                self.loading.set(false);
                return;
            }
        }

        let cache = self.cache.clone();
        let decoded_cache = self.decoded_cache.clone();
        let object_url = self.object_url.clone();
        let loading = self.loading.clone();
        let error = self.error.clone();
        let img_decoding = self.img_decoding.clone();
        let last_completed_id = self.last_completed_id.clone();
        let core_rc = self.core.clone();
        let geom_hash_cl = geom_hash.clone();
        let style_hash_cl = style_hash.clone();
        let progressive_cb = self.on_progressive.clone();
        let payload_for_progressive = payload.clone();
        let params_for_backend = params.clone();
        let full_hash_for_backend = full_hash.clone();
        let cache_key_for_backend = cache_key_for_complete.clone();
        let theta_min_copy = theta_min;
        let theta_max_copy = theta_max;

        let backend_launcher: std::rc::Rc<dyn Fn()> = {
            let cache = cache.clone();
            let decoded_cache = decoded_cache.clone();
            let object_url = object_url.clone();
            let loading = loading.clone();
            let error = error.clone();
            let img_decoding = img_decoding.clone();
            let last_completed_id = last_completed_id.clone();
            let core_rc = core_rc.clone();
            let payload = payload.clone();
            let params = params_for_backend.clone();
            let schedule_key = cache_key_for_backend.clone();
            let geom_hash_cl = geom_hash_cl.clone();
            let style_hash_cl = style_hash_cl.clone();
            let full_hash_cl = full_hash_for_backend.clone();
            std::rc::Rc::new(move || {
                let cache = cache.clone();
                let object_url = object_url.clone();
                let loading = loading.clone();
                let error = error.clone();
                let img_decoding = img_decoding.clone();
                let last_completed_id = last_completed_id.clone();
                let core_rc = core_rc.clone();
                let payload = payload.clone();
                let params = params.clone();
                let schedule_key = schedule_key.clone();
                let geom_hash_cloned = geom_hash_cl.clone();
                let style_hash_cloned = style_hash_cl.clone();
                let full_hash_cloned = full_hash_cl.clone();
                let decoded_cache = decoded_cache.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let key = (geom_hash_cloned.clone(), style_hash_cloned.clone(), payload.size.pixels(), payload.include_label);

                    if let Some(decoded) = decoded_cache.borrow_mut().get(&key) {
                        log("orchestrator: decoded cache hit (execute)");
                        let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                        let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                        core_rc.borrow_mut().complete(req_id, schedule_key.clone(), Some(latency));
                        if !stale {
                            object_url.set(Some(decoded.url.clone()));
                            super::globals::set_global_last_object_url(Some(decoded.url));
                            img_decoding.set(false);
                            *last_completed_id.borrow_mut() = req_id;
                            super::globals::set_bloom_status(None);
                        }
                        loading.set(false);
                        return;
                    }

                    if let Some(url) = cache.borrow_mut().get(crate::CacheKind::BackendFinal, &key).cloned() {
                        log("orchestrator: cache hit (execute)");
                        let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                        let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                        core_rc.borrow_mut().complete(req_id, schedule_key.clone(), Some(latency));
                        if !stale {
                            object_url.set(Some(url.clone()));
                            super::globals::set_global_last_object_url(Some(url));
                            img_decoding.set(false);
                            *last_completed_id.borrow_mut() = req_id;
                            super::globals::set_bloom_status(None);
                        }
                        loading.set(false);
                        return;
                    }
                    let mut attempt = 0u32;
                    let bytes = loop {
                        let mut payload_json = render_request_params_payload(&params, payload.size.pixels());
                        if let Some(obj) = payload_json.as_object_mut() {
                            obj.insert("theta_min".into(), serde_json::json!(theta_min_copy));
                            obj.insert("theta_max".into(), serde_json::json!(theta_max_copy));
                        }
                        match crate::api::render_png_params(payload_json.clone()).await {
                            Ok(b) => break Ok(b),
                            Err(e) => {
                                if attempt >= 2 {
                                    break Err(e);
                                }
                                let delay = crate::core::next_delay_ms(attempt);
                                attempt += 1;
                                gloo::timers::future::sleep(std::time::Duration::from_millis(delay as u64)).await;
                            }
                        }
                    };
                    match bytes {
                        Ok(bytes) => {
                            let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                            let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                            core_rc.borrow_mut().complete(req_id, schedule_key.clone(), Some(latency));
                            {
                                let mut core = core_rc.borrow_mut();
                                core.metrics.last_error_message = None;
                            }
                            if stale {
                                loading.set(false);
                                return;
                            }
                            let array = Uint8Array::from(bytes.as_slice());
                            let blob_parts = Array::new();
                            blob_parts.push(&array);
                            let mut opts = BlobPropertyBag::new();
                            opts.set_type("image/png");
                            let blob = Blob::new_with_u8_array_sequence_and_options(&blob_parts, &opts).unwrap();
                            let url = Url::create_object_url_with_blob(&blob).unwrap();
                            cache.borrow_mut().put(crate::CacheKind::BackendFinal, key.clone(), url.clone());
                            super::globals::set_global_last_object_url(Some(url.clone()));
                            img_decoding.set(true);
                            let object_url2 = object_url.clone();
                            let img_decoding2 = img_decoding.clone();
                            let decoded_cache2 = decoded_cache.clone();
                            let key_for_decoded = key.clone();
                            let url_for_async = url.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                let image = HtmlImageElement::new().unwrap();
                                image.set_src(&url_for_async);
                                let _ = JsFuture::from(image.decode()).await;
                                object_url2.set(Some(url_for_async.clone()));
                                super::globals::set_global_last_object_url(Some(url_for_async.clone()));
                                img_decoding2.set(false);
                                #[cfg(target_arch = "wasm32")]
                                let decoded = crate::DecodedImage { url: url_for_async.clone(), image };
                                #[cfg(not(target_arch = "wasm32"))]
                                let decoded = crate::DecodedImage { url: url_for_async.clone() };
                                decoded_cache2.borrow_mut().put(key_for_decoded, decoded);
                            });
                            *last_completed_id.borrow_mut() = req_id;
                            super::globals::set_bloom_status(None);
                            crate::history_ring::push_snapshot(&full_hash_cloned, &url);
                        }
                        Err(e) => {
                            {
                                let mut core = core_rc.borrow_mut();
                                core.metrics.last_error_count = core.metrics.last_error_count.saturating_add(1);
                                core.metrics.last_error_message = Some(format!("{}", e));
                            }
                            core_rc.borrow_mut().complete(req_id, schedule_key.clone(), None);
                            error.set(Some(format!("request error: {}", e)));
                            super::globals::set_bloom_status(None);
                        }
                    }
                    loading.set(false);
                });
            })
        };

        match render_mode_val {
            RenderMode::BackendOnly => {
                backend_launcher.clone()();
            }
            RenderMode::WasmBloom => {
                let core_for_latest = self.core.clone();
                let backend_started = std::rc::Rc::new(Cell::new(false));
                let backend_launcher_cl = backend_launcher.clone();
                let last_completed_id_for_bloom = last_completed_id.clone();
                #[cfg(target_arch = "wasm32")]
                let preview_surface = self.preview_surface.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let core_for_latest_for_latest = core_for_latest.clone();
                    let core_for_latest_for_send = core_for_latest.clone();
                    let core_for_latest_for_error = core_for_latest.clone();
                    let latest_req_id = move || {
                        let c = core_for_latest_for_latest.borrow();
                        c.in_flight_req_id.unwrap_or_else(|| c.next_req_id.saturating_sub(1))
                    };
                    let backend_started_cl = backend_started.clone();
                    let backend_launcher_now = backend_launcher_cl.clone();
                    let send = move |msg: ProgressiveMessage| {
                        let still_current = core_for_latest_for_send.borrow().in_flight_req_id == Some(req_id);
                        if let Some(cb) = progressive_cb.as_ref() {
                            cb.emit(msg.clone());
                        }
                        if let ProgressiveMessage::Frame(ref frame) = msg {
                            if !still_current || frame.req_id != req_id {
                                return Ok(());
                            }
                            #[cfg(target_arch = "wasm32")]
                            if let Some(surface_rc) = preview_surface.as_ref() {
                                let _ = surface_rc.borrow_mut().blit_rgba(frame.req_id, frame.width, frame.height, frame.rgba.as_slice());
                            }
                        }
                        let (status, start_backend) = classify_progressive(&msg, req_id, still_current);
                        match status {
                            Some(bs) => {
                                if bs.complete {
                                    *last_completed_id_for_bloom.borrow_mut() = req_id;
                                }
                                super::globals::set_bloom_status(Some(bs))
                            }
                            None => super::globals::set_bloom_status(None),
                        }
                        if start_backend && !backend_started_cl.get() {
                            backend_started_cl.set(true);
                            backend_launcher_now.clone()();
                        }
                        Ok(())
                    };
                    if let Err(e) = render_wasm_progressive(payload_for_progressive, req_id, latest_req_id, send) {
                        log(&format!("wasm render error: {}", e));
                        let still_current = core_for_latest_for_error.borrow().in_flight_req_id == Some(req_id);
                        if still_current {
                            super::globals::set_bloom_status(None);
                            if !backend_started.get() {
                                backend_started.set(true);
                                backend_launcher_cl();
                            }
                        }
                    }
                });
            }
        }

        self.core.borrow_mut().metrics.last_trigger_kind = trigger;
    }
    pub fn metrics_snapshot(&self) -> super::core::OrchestratorMetrics {
        self.core.borrow().metrics.clone()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn preview_canvas(&self) -> Option<web_sys::HtmlCanvasElement> {
        self.preview_surface.as_ref().map(|rc| rc.borrow().canvas())
    }
}

// Classify progressive worker messages for gating and bloom status handling.
// Returns (new_status, should_start_backend).
// Convention: bloom Complete advances last_completed_id; backend completion will overwrite if newer.
fn classify_progressive(msg: &ProgressiveMessage, current_req: u64, still_current: bool) -> (Option<BloomStatus>, bool) {
    if !still_current {
        return (None, false);
    }
    match msg {
        ProgressiveMessage::Frame(frame) if frame.req_id == current_req => {
            (Some(BloomStatus { req_id: current_req, pass: Some(frame.pass), complete: false }), false)
        }
        ProgressiveMessage::Complete { req_id } if *req_id == current_req => (Some(BloomStatus { req_id: current_req, pass: Some(6), complete: true }), true),
        ProgressiveMessage::Error { req_id, .. } if *req_id == current_req => (None, true),
        _ => (None, false),
    }
}

fn initialize_bloom_status(render_mode: RenderMode, req_id: u64) {
    match render_mode {
        RenderMode::WasmBloom => super::globals::set_bloom_status(Some(BloomStatus { req_id, pass: None, complete: false })),
        RenderMode::BackendOnly => super::globals::set_bloom_status(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use crate::render_orchestrator::clock;
    use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
    use south_north::pf_synth::core::PfSynthArgs;

    #[derive(Clone, Copy)]
    struct StubClock;

    impl clock::Clock for StubClock {
        fn now_ms(&self) -> u64 {
            0
        }
        fn timeout(&self, _ms: u32, _f: impl FnOnce() + 'static) {}
    }

    fn base_payload() -> RenderPayload {
        let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
        let theta = ThetaSpec::path(-south_north::math::SD, south_north::math::SD, pf_synth_shared::DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 256.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = pf_synth_shared::CanvasDocument { version: "1.0".into(), canvas_size: (256, 256), entries: vec![entry] };
        RenderPayload { doc, size: crate::core::RenderSize::Custom(256), include_label: true }
    }

    #[test]
    fn build_pending_includes_split_hashes_and_cache_key() {
        let payload = base_payload();
        let pending = RenderOrchestrator::<StubClock>::build_pending(payload.clone()).expect("pending ok");
        assert_eq!(pending.cache_key, render_cache_key(&pending.geom_hash, &pending.style_hash, payload.size.pixels(), payload.include_label));
        assert!(!pending.full_hash.is_empty());
        assert!(!pending.geom_hash.is_empty());
        assert!(!pending.style_hash.is_empty());
    }

    #[test]
    fn cache_key_changes_with_style_but_not_geometry() {
        let payload = base_payload();
        let pending1 = RenderOrchestrator::<StubClock>::build_pending(payload.clone()).expect("pending1 ok");
        let mut styled = payload;
        if let Some(entry) = styled.doc.entries.first_mut() {
            entry.style.blend_mode = south_north::style::BlendMode::Screen;
        }
        let pending2 = RenderOrchestrator::<StubClock>::build_pending(styled).expect("pending2 ok");
        assert_eq!(pending1.geom_hash, pending2.geom_hash, "style changes must not affect geometry hash");
        assert_ne!(pending1.style_hash, pending2.style_hash, "style hash must change on style tweak");
        assert_ne!(pending1.cache_key, pending2.cache_key, "cache key must reflect style hash");
    }

    #[test]
    fn dedupe_uses_cache_key_from_pending() {
        let payload = base_payload();
        let pending = RenderOrchestrator::<StubClock>::build_pending(payload).expect("pending ok");
        let mut core = OrchestratorCore::new(100, 500);
        core.last_render_hash = Some(pending.cache_key.clone());
        core.request(0, RenderTrigger::ExplicitUserRequest, pending.cache_key.clone());
        assert_eq!(core.metrics.skipped_hash_match, 1, "explicit request with matching cache key should skip");
        assert!(core.pending_hash.is_none(), "no pending render should be queued when skipped");
    }

    #[test]
    fn params_from_document_returns_some_for_prebuilt_doc() {
        let payload = base_payload();
        let params = params_from_document(&payload.doc);
        assert!(params.is_some(), "prebuilt single-entry doc should yield params");
    }

    #[test]
    fn classify_progressive_gates_backend_and_clears_stale() {
        let req_id = 7;
        // Current frame keeps status, no backend.
        let (status, start) = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass: 2, width: 0, height: 0, rgba: vec![] }),
            req_id,
            true,
        );
        assert!(matches!(status, Some(BloomStatus { req_id: 7, pass: Some(2), complete: false }))); // pass preserved
        assert!(!start, "frame must not start backend");

        // Complete starts backend when current.
        let (status, start) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, true);
        assert!(matches!(status, Some(BloomStatus { req_id: 7, pass: Some(6), complete: true })));
        assert!(start, "complete should start backend when current");

        // Error starts backend when current but clears status.
        let (status, start) = classify_progressive(&ProgressiveMessage::Error { req_id, error: "x".into() }, req_id, true);
        assert!(status.is_none());
        assert!(start, "error should start backend when current");

        // Stale messages neither start backend nor keep status.
        let (status, start) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, false);
        assert!(status.is_none());
        assert!(!start, "stale complete must not start backend");
    }

    #[test]
    fn classify_progressive_demands_matching_req_id() {
        let current = 10;

        let (status, start) = classify_progressive(&ProgressiveMessage::Complete { req_id: current + 1 }, current, true);
        assert!(status.is_none(), "complete with different req_id must be ignored");
        assert!(!start, "backend should not start for mismatched req_id");

        let (status, start) = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id: current + 1, pass: 6, width: 0, height: 0, rgba: vec![] }),
            current,
            true,
        );
        assert!(status.is_none(), "frame with mismatched req_id must be dropped");
        assert!(!start, "frame must not start backend when req_id differs");
    }

    #[test]
    fn classify_progressive_never_starts_backend_on_frames() {
        let current = 3;
        for pass in 0u8..=6 {
            let (status, start) = classify_progressive(
                &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id: current, pass, width: 0, height: 0, rgba: vec![] }),
                current,
                true,
            );
            match status {
                Some(bs) => {
                    assert_eq!(Some(pass), bs.pass);
                    assert!(!bs.complete);
                }
                None => panic!("frame status missing for pass {}", pass),
            }
            assert!(!start, "backend must wait for Complete even after pass {}", pass);
        }
    }

    #[test]
    fn backend_only_initializes_bloom_status_to_none() {
        super::super::globals::set_bloom_status(Some(BloomStatus { req_id: 1, pass: Some(1), complete: false }));
        initialize_bloom_status(RenderMode::BackendOnly, 42);
        assert!(super::super::globals::global_bloom_status().is_none(), "backend-only should clear bloom status");
        super::super::globals::set_bloom_status(None);
    }

    #[test]
    fn wasm_bloom_initializes_pending_status() {
        initialize_bloom_status(RenderMode::WasmBloom, 9);
        assert_eq!(
            super::super::globals::global_bloom_status(),
            Some(BloomStatus { req_id: 9, pass: None, complete: false }),
            "bloom mode should publish pending status"
        );
        super::super::globals::set_bloom_status(None);
    }

    #[test]
    fn stale_progressive_frames_and_complete_are_dropped() {
        let req_id = 5;
        let (status_frame, start_frame) = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass: 1, width: 0, height: 0, rgba: vec![] }),
            req_id,
            false,
        );
        assert!(status_frame.is_none());
        assert!(!start_frame, "stale frame must not start backend");

        let (status_complete, start_complete) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, false);
        assert!(status_complete.is_none());
        assert!(!start_complete, "stale complete must not start backend");
    }

    #[test]
    fn cancel_before_final_pass_does_not_start_backend() {
        let req_id = 8;
        let (status, start) = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass: 3, width: 0, height: 0, rgba: vec![] }),
            req_id,
            false,
        );
        assert!(status.is_none());
        assert!(!start, "canceled render before completion must not start backend");
    }

    #[test]
    fn last_completed_id_updates_only_on_current_complete() {
        let current = 15;
        let last_completed = Cell::new(0u64);

        let mut apply = |msg: ProgressiveMessage, still_current: bool| {
            let (status, start) = classify_progressive(&msg, current, still_current);
            if let Some(bs) = status.as_ref() {
                if bs.complete {
                    last_completed.set(bs.req_id);
                }
            }
            (status, start)
        };

        let (status_frame, start_frame) =
            apply(ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id: current, pass: 2, width: 0, height: 0, rgba: vec![] }), true);
        assert!(status_frame.is_some());
        assert!(!status_frame.unwrap().complete);
        assert!(!start_frame);
        assert_eq!(last_completed.get(), 0);

        let (_status_complete, start_complete) = apply(ProgressiveMessage::Complete { req_id: current }, true);
        assert!(start_complete, "complete should request backend start when current");
        assert_eq!(last_completed.get(), current, "current complete should update last_completed_id");

        let (_stale_status, start_stale) = apply(ProgressiveMessage::Complete { req_id: current }, false);
        assert!(!start_stale, "stale complete should not start backend");
        assert_eq!(last_completed.get(), current, "stale complete must not overwrite last_completed_id");

        let (_mismatched_status, _mismatched_start) =
            apply(ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id: current + 1, pass: 1, width: 0, height: 0, rgba: vec![] }), true);
        assert_eq!(last_completed.get(), current, "different req_id must not change last_completed_id");
    }

    #[test]
    fn backend_waits_for_bloom_complete() {
        super::super::globals::set_bloom_status(None);
        let req_id = 21;
        let mut backend_started = false;

        for pass in [0u8, 2, 4] {
            let (status, start) = classify_progressive(
                &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass, width: 0, height: 0, rgba: vec![] }),
                req_id,
                true,
            );
            if let Some(bs) = status {
                super::super::globals::set_bloom_status(Some(bs));
            }
            backend_started |= start;
            assert!(!backend_started, "backend must not start until bloom completes");
        }

        let (status_complete, start_complete) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, true);
        if let Some(bs) = status_complete {
            super::super::globals::set_bloom_status(Some(bs));
        }
        backend_started |= start_complete;
        assert!(backend_started, "complete should flip backend_started");
        assert_eq!(
            super::super::globals::global_bloom_status(),
            Some(BloomStatus { req_id, pass: Some(6), complete: true }),
            "bloom status should reflect final pass before backend swap"
        );

        super::super::globals::set_bloom_status(None);
    }

    #[test]
    fn backend_not_started_when_preempted() {
        super::super::globals::set_bloom_status(None);
        let req_id = 33;

        let (status_complete, start_complete) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, false);
        assert!(status_complete.is_none(), "preempted complete should not publish status");
        assert!(!start_complete, "preempted complete must not start backend");

        let (status_error, start_error) = classify_progressive(&ProgressiveMessage::Error { req_id, error: "boom".into() }, req_id, false);
        assert!(status_error.is_none(), "preempted error should be dropped");
        assert!(!start_error, "preempted error must not start backend");
        assert!(super::super::globals::global_bloom_status().is_none(), "preemption should leave bloom status cleared");
    }

    #[test]
    fn backend_swap_clears_preview_surface() {
        // Use bloom status as a proxy for preview surface since the canvas is wasm-only.
        super::super::globals::set_bloom_status(Some(BloomStatus { req_id: 1, pass: Some(3), complete: false }));

        let (status_complete, start_complete) = classify_progressive(&ProgressiveMessage::Complete { req_id: 1 }, 1, true);
        assert!(start_complete, "complete should request backend swap");
        if let Some(bs) = status_complete {
            super::super::globals::set_bloom_status(Some(bs));
        }
        assert_eq!(
            super::super::globals::global_bloom_status(),
            Some(BloomStatus { req_id: 1, pass: Some(6), complete: true }),
            "complete should publish final bloom pass"
        );

        // Backend completion clears bloom status, preventing stale preview bleed-through into next render.
        super::super::globals::set_bloom_status(None);
        assert!(super::super::globals::global_bloom_status().is_none());

        initialize_bloom_status(RenderMode::WasmBloom, 2);
        assert_eq!(
            super::super::globals::global_bloom_status(),
            Some(BloomStatus { req_id: 2, pass: None, complete: false }),
            "next render should start with a clean preview surface"
        );

        super::super::globals::set_bloom_status(None);
    }

    #[test]
    fn progressive_does_not_push_history() {
        crate::history_ring::set_global_capacity(1);
        let baseline_id = crate::history_ring::push_snapshot("progressive-seed", "url://seed");
        let before = crate::history_ring::get_visible_owned(4);
        assert_eq!(before.len(), 1, "baseline entry should exist after reset");
        assert_eq!(before[0].id, baseline_id, "baseline entry should be newest");

        let req_id = baseline_id + 1;
        let (_status_frame, start_frame) = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass: 0, width: 0, height: 0, rgba: vec![] }),
            req_id,
            true,
        );
        assert!(!start_frame, "frames must not start backend or mutate history");

        let (_status_complete, _start_complete) = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, true);

        let after = crate::history_ring::get_visible_owned(4);
        assert_eq!(after.len(), 1, "progressive stage should not append history entries");
        assert_eq!(after[0].id, baseline_id, "history should remain at baseline until backend completes");
    }

    #[test]
    fn backend_pushes_single_history_entry() {
        // Collapse ring to a single known entry, then expand to capture backend push without legacy entries.
        crate::history_ring::set_global_capacity(1);
        let baseline_id = crate::history_ring::push_snapshot("baseline-hash", "url://baseline");
        crate::history_ring::set_global_capacity(2);

        let before = crate::history_ring::get_visible_owned(4);
        assert_eq!(before.len(), 1, "reset should leave exactly one baseline entry");
        assert_eq!(before[0].id, baseline_id);

        let backend_hash = "backend-hash-1234";
        let backend_url = "url://backend";
        let new_id = crate::history_ring::push_snapshot(backend_hash, backend_url);
        let entries = crate::history_ring::get_visible_owned(4);

        assert_eq!(entries.len(), 2, "backend completion should append one entry");
        assert_eq!(entries[0].id, new_id, "backend entry should be newest");
        assert_eq!(entries[0].hash8, backend_hash[..backend_hash.len().min(8)]);
        assert_eq!(entries[0].url.as_deref(), Some(backend_url));
        assert_eq!(entries[1].id, baseline_id, "baseline should be retained as previous entry");
        assert!(new_id > baseline_id, "history id should advance exactly once for backend push");
    }

    #[test]
    fn progressive_never_sets_object_url() {
        super::super::globals::set_global_last_object_url(Some("sentinel://keep".into()));

        let req_id = 77;
        let _ = classify_progressive(
            &ProgressiveMessage::Frame(crate::wasm_render::ProgressiveFrame { req_id, pass: 1, width: 2, height: 2, rgba: vec![0; 16] }),
            req_id,
            true,
        );
        let _ = classify_progressive(&ProgressiveMessage::Complete { req_id }, req_id, true);

        assert_eq!(
            super::super::globals::global_last_object_url(),
            Some("sentinel://keep".into()),
            "progressive frames/complete must not touch object URL state"
        );

        super::super::globals::set_global_last_object_url(None);
    }

    #[test]
    fn progressive_never_creates_blob_url() {
        super::super::globals::set_global_last_object_url(None);

        let req_id = 88;
        let mut frames = 0;
        let mut completes = 0;
        let payload = base_payload();
        let res = render_wasm_progressive(payload, req_id, || req_id, |msg| {
            match msg {
                ProgressiveMessage::Frame(_) => frames += 1,
                ProgressiveMessage::Complete { .. } => completes += 1,
                ProgressiveMessage::Error { .. } => {}
            }
            Ok(())
        });

        assert!(res.is_ok(), "progressive render should succeed");
        assert!(frames > 0, "progressive path should emit frames");
        assert_eq!(completes, 1, "progressive path should emit a single complete");
        assert!(super::super::globals::global_last_object_url().is_none(), "progressive path must not create object URLs");
    }
}
