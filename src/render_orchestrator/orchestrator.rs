use yew::{UseStateHandle, Callback};
use web_sys::{Blob, Url, HtmlImageElement, BlobPropertyBag};
use wasm_bindgen_futures::JsFuture;
use js_sys::{Uint8Array, Array};
use pf_synth_shared::{CanvasDocument, PfSynthPreset};
use crate::core::{next_delay_ms, RenderSize, render_request_params_payload};
use crate::log;
use super::core::{OrchestratorCore, RenderTrigger, should_trigger};
use super::payload::{RenderPayload, hash_geometry, hash_render_payload, hash_style, params_from_document};
use crate::model::layer_meta::LayerMeta;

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
    pub(crate) r_bias_px: UseStateHandle<f64>,
    pub(crate) r_scale_px: UseStateHandle<f64>,
    pub(crate) cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
    pub(crate) object_url: UseStateHandle<Option<String>>,
    pub(crate) loading: UseStateHandle<bool>,
    pub(crate) error: UseStateHandle<Option<String>>,
    pub(crate) img_decoding: UseStateHandle<bool>,
    pub(crate) activations: UseStateHandle<Vec<f32>>,
    pub(crate) muted: UseStateHandle<Vec<bool>>,
    pub(crate) last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
    pub(crate) on_execute: Option<Callback<crate::RenderArgs>>,
    pub(crate) pending_payload: Option<RenderPayload>,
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
        r_bias_px: UseStateHandle<f64>,
        r_scale_px: UseStateHandle<f64>,
        cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
        object_url: UseStateHandle<Option<String>>,
        loading: UseStateHandle<bool>,
        error: UseStateHandle<Option<String>>,
        img_decoding: UseStateHandle<bool>,
        activations: UseStateHandle<Vec<f32>>,
        muted: UseStateHandle<Vec<bool>>,
        last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
        on_execute: Option<Callback<crate::RenderArgs>>,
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
            r_bias_px,
            r_scale_px,
            cache,
            object_url,
            loading,
            error,
            img_decoding,
            activations,
            muted,
            last_completed_id,
            on_execute,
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
        r_bias_px: UseStateHandle<f64>,
        r_scale_px: UseStateHandle<f64>,
        cache: std::rc::Rc<std::cell::RefCell<crate::LruCache>>,
        object_url: UseStateHandle<Option<String>>,
        loading: UseStateHandle<bool>,
        error: UseStateHandle<Option<String>>,
        img_decoding: UseStateHandle<bool>,
        activations: UseStateHandle<Vec<f32>>,
        muted: UseStateHandle<Vec<bool>>,
        last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
        on_execute: Option<Callback<crate::RenderArgs>>,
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
            r_bias_px,
            r_scale_px,
            cache,
            object_url,
            loading,
            error,
            img_decoding,
            activations,
            muted,
            last_completed_id,
            on_execute,
            pending_payload: None,
        }
    }

    pub fn set_debounce_ms(&mut self, debounce_ms: u32) {
        let mut core = self.core.borrow_mut();
        core.debounce_ms = debounce_ms;
        let now = self.clock.now_ms();
        core.recompute_max_wait(now);
    }
    pub fn request(&mut self, trigger: RenderTrigger, payload: RenderPayload) {
        let policy = crate::persistence::get_render_trigger_policy();
        if !should_trigger(&policy, &trigger) {
            return;
        }
        let hash = match hash_render_payload(&payload) {
            Ok(h) => h,
            Err(e) => {
                self.error.set(Some(format!("hash error: {}", e)));
                return;
            }
        };
        let now = self.clock.now_ms();
        let is_explicit = matches!(trigger, RenderTrigger::ExplicitUserRequest);
        if is_explicit {
            let skip = {
                let core = self.core.borrow();
                core.in_flight_req_id.is_none() && core.pending_hash.is_none() && core.last_render_hash.as_ref() == Some(&hash)
            };
            if skip {
                self.core.borrow_mut().metrics.skipped_hash_match += 1;
                self.pending_payload = None;
                return;
            }
            self.pending_payload = Some(payload);
            {
                let mut core = self.core.borrow_mut();
                core.request(now, trigger.clone(), hash);
                core.debounce_deadline = Some(now);
                core.max_wait_deadline = Some(now);
            }
            self.poll();
            return;
        }
        self.pending_payload = Some(payload);
        self.core.borrow_mut().request(now, trigger, hash);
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
        let (req_id, hash, trig) = match self.core.borrow_mut().mark_executing() {
            Some(t) => t,
            None => return,
        };
        let trigger = trig.map(|t| format!("{:?}", t));
        self.loading.set(true);
        self.error.set(None);
        let payload = match self.pending_payload.take() {
            Some(p) => p,
            None => {
                self.error.set(Some("payload missing".into()));
                self.loading.set(false);
                self.core.borrow_mut().complete(req_id, hash.clone(), None);
                return;
            }
        };
        let domain_mode_val = (*self.domain_mode_state).clone();
        let (theta_min, theta_max) = crate::core::domain_to_window(&domain_mode_val);
        let r_bias_val = *self.r_bias_px;
        let r_scale_val = *self.r_scale_px;
        let geom_hash = match super::payload::hash_geometry(&payload) {
            Ok(h) => h,
            Err(e) => {
                self.error.set(Some(format!("hash error: {}", e)));
                self.loading.set(false);
                self.core.borrow_mut().complete(req_id, hash.clone(), None);
                return;
            }
        };
        let style_hash = match super::payload::hash_style(&payload) {
            Ok(h) => h,
            Err(e) => {
                self.error.set(Some(format!("hash error: {}", e)));
                self.loading.set(false);
                self.core.borrow_mut().complete(req_id, hash.clone(), None);
                return;
            }
        };
        let params = match params_from_document(&payload.doc) {
            Some(p) => p,
            None => {
                self.error.set(Some("empty document".into()));
                self.loading.set(false);
                return;
            }
        };
        if let Some(cb) = self.on_execute.as_ref() {
            let args = crate::RenderArgs {
                req_id,
                hash: hash.clone(),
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
        let nz_count = payload
            .doc
            .entries
            .first()
            .map(|e| e.args.v.iter().filter(|&&x| x != 0.0).count())
            .unwrap_or(0);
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
        let cache = self.cache.clone();
        let object_url = self.object_url.clone();
        let loading = self.loading.clone();
        let error = self.error.clone();
        let img_decoding = self.img_decoding.clone();
        let last_completed_id = self.last_completed_id.clone();
        let core_rc = self.core.clone();
        let started_ms = self.clock.now_ms();
        let geom_hash_cl = geom_hash.clone();
        let style_hash_cl = style_hash.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let req_hash = hash.clone();
            let key = (geom_hash_cl.clone(), style_hash_cl.clone(), payload.size.pixels(), payload.include_label);
            if let Some(url) = cache.borrow_mut().get(&key).cloned() {
                log("orchestrator: cache hit (execute)");
                let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                core_rc.borrow_mut().complete(req_id, req_hash.clone(), Some(latency));
                if !stale {
                    object_url.set(Some(url.clone()));
                    super::globals::set_global_last_object_url(Some(url));
                    *last_completed_id.borrow_mut() = req_id;
                }
                loading.set(false);
                return;
            }
            let mut attempt = 0u32;
            let bytes = loop {
                let mut payload = render_request_params_payload(&params, payload.size.pixels());
                if let Some(obj) = payload.as_object_mut() {
                    obj.insert("theta_min".into(), serde_json::json!(theta_min));
                    obj.insert("theta_max".into(), serde_json::json!(theta_max));
                }
                match crate::api::render_png_params(payload.clone()).await {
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
                    core_rc.borrow_mut().complete(req_id, req_hash.clone(), Some(latency));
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
                    // Ensure the Blob has the correct MIME type for reliable decode/display.
                    let mut opts = BlobPropertyBag::new();
                    opts.set_type("image/png");
                    let blob = Blob::new_with_u8_array_sequence_and_options(&blob_parts, &opts).unwrap();
                    let url = Url::create_object_url_with_blob(&blob).unwrap();
                    cache.borrow_mut().put(key, url.clone());
                    super::globals::set_global_last_object_url(Some(url.clone()));
                    img_decoding.set(true);
                    let object_url2 = object_url.clone();
                    let img_decoding2 = img_decoding.clone();
                    let url_for_async = url.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let image = HtmlImageElement::new().unwrap();
                        image.set_src(&url_for_async);
                        let _ = JsFuture::from(image.decode()).await;
                        object_url2.set(Some(url_for_async.clone()));
                        super::globals::set_global_last_object_url(Some(url_for_async));
                        img_decoding2.set(false);
                    });
                    *last_completed_id.borrow_mut() = req_id;
                    crate::history_ring::push_snapshot(&req_hash, &url);
                }
                Err(e) => {
                    {
                        let mut core = core_rc.borrow_mut();
                        core.metrics.last_error_count = core.metrics.last_error_count.saturating_add(1);
                        core.metrics.last_error_message = Some(format!("{}", e));
                    }
                    core_rc.borrow_mut().complete(req_id, req_hash.clone(), None);
                    error.set(Some(format!("request error: {}", e)));
                }
            }
            loading.set(false);
        });
        self.core.borrow_mut().metrics.last_trigger_kind = trigger;
    }
    pub fn metrics_snapshot(&self) -> super::core::OrchestratorMetrics {
        self.core.borrow().metrics.clone()
    }
}
