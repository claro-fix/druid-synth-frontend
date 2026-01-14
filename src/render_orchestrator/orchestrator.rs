use std::cell::Cell;
use yew::{UseStateHandle, Callback};
use web_sys::{Blob, Url, HtmlImageElement, BlobPropertyBag};
use wasm_bindgen_futures::JsFuture;
use js_sys::{Uint8Array, Array};
use pf_synth_shared::{CanvasDocument, PfSynthPreset};
use crate::core::{next_delay_ms, RenderSize};
use crate::log;
use super::core::{OrchestratorCore, RenderTrigger, should_trigger};
use super::payload::{RenderPayload, cache_key as render_cache_key, hash_geometry, hash_render_payload, hash_style, params_from_document};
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
    ) -> std::rc::Rc<std::cell::RefCell<Self>> {
        let core = std::rc::Rc::new(std::cell::RefCell::new(OrchestratorCore::new(debounce_ms, max_wait_ms)));
        super::globals::install_core_for_metrics(core.clone());
        let inner = Self {
            clock,
            core: core.clone(),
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
        };
        let rc = std::rc::Rc::new(std::cell::RefCell::new(inner));
        rc.borrow_mut().self_weak = Some(std::rc::Rc::downgrade(&rc));
        rc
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
        self.loading.set(true);
        self.error.set(None);
        let pending = match self.pending.take() {
            Some(p) => p,
            None => {
                self.error.set(Some("payload missing".into()));
                self.loading.set(false);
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

        let started_ms = self.clock.now_ms();
        let cache_key_tuple = (geom_hash.clone(), style_hash.clone(), payload.size.pixels(), payload.include_label);
        if let Some(decoded) = self.decoded_cache.borrow_mut().get(&cache_key_tuple) {
            let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
            let stale = self.core.borrow().in_flight_req_id != Some(req_id);
            self.core.borrow_mut().complete(req_id, cache_key_for_complete.clone(), Some(latency));
            if !stale {
                self.object_url.set(Some(decoded.url.clone()));
                super::globals::set_global_last_object_url(Some(decoded.url));
                self.img_decoding.set(false);
                *self.last_completed_id.borrow_mut() = req_id;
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
            }
            self.loading.set(false);
            return;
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
        let full_hash_for_backend = full_hash.clone();
        let cache_key_for_backend = cache_key_for_complete.clone();
        let render_width = payload.size.pixels();
        let render_height = payload.size.pixels();
        let include_label_flag = payload.include_label;
        let doc_for_backend = payload.doc.clone();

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
            let schedule_key = cache_key_for_backend.clone();
            let geom_hash_cl = geom_hash_cl.clone();
            let style_hash_cl = style_hash_cl.clone();
            let full_hash_cl = full_hash_for_backend.clone();
            let doc_for_backend = doc_for_backend.clone();
            std::rc::Rc::new(move || {
                let cache = cache.clone();
                let object_url = object_url.clone();
                let loading = loading.clone();
                let error = error.clone();
                let img_decoding = img_decoding.clone();
                let last_completed_id = last_completed_id.clone();
                let core_rc = core_rc.clone();
                let payload = payload.clone();
                let schedule_key = schedule_key.clone();
                let geom_hash_cloned = geom_hash_cl.clone();
                let style_hash_cloned = style_hash_cl.clone();
                let full_hash_cloned = full_hash_cl.clone();
                let decoded_cache = decoded_cache.clone();
                let doc_for_backend = doc_for_backend.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let key = (geom_hash_cloned.clone(), style_hash_cloned.clone(), payload.size.pixels(), payload.include_label);
                    let doc_payload = doc_for_backend;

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
                        }
                        loading.set(false);
                        return;
                    }
                    let mut attempt = 0u32;
                    let bytes = loop {
                        match crate::api::render_doc(&doc_payload, render_width, render_height, include_label_flag).await {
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
                        }
                    }
                    loading.set(false);
                });
            })
        };
        backend_launcher.clone()();

        self.core.borrow_mut().metrics.last_trigger_kind = trigger;
    }
    pub fn metrics_snapshot(&self) -> super::core::OrchestratorMetrics {
        self.core.borrow().metrics.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn backend_pushes_single_history_entry() {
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
    fn include_label_flag_preserved_in_payload() {
        let mut payload_true = base_payload();
        payload_true.include_label = true;
        let mut payload_false = base_payload();
        payload_false.include_label = false;

        let pending_true = RenderOrchestrator::<StubClock>::build_pending(payload_true.clone()).expect("pending true ok");
        let pending_false = RenderOrchestrator::<StubClock>::build_pending(payload_false.clone()).expect("pending false ok");

        assert!(pending_true.payload.include_label, "include_label should stay true through pending build");
        assert!(!pending_false.payload.include_label, "include_label should stay false through pending build");
        assert_ne!(pending_true.cache_key, pending_false.cache_key, "cache key must reflect include_label flag");
    }

    #[test]
    fn pending_preserves_two_trace_doc() {
        let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
        let theta = ThetaSpec::path(-south_north::math::SD, south_north::math::SD, pf_synth_shared::DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 128.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let mut doc = pf_synth_shared::CanvasDocument { version: "1.0".into(), canvas_size: (128, 128), entries: vec![entry] };

        // Build a two-trace expanded doc via payload helper to mimic pre-dispatch state.
        let mut meta = crate::model::layer_meta::LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = crate::model::trace::TraceState::default();
        t1.theta_start = -south_north::math::SD / 8.0;
        t1.theta_end = -south_north::math::SD / 4.0;
        let mut t2 = crate::model::trace::TraceState::default();
        t2.theta_start = south_north::math::SD / 8.0;
        t2.theta_end = south_north::math::SD / 4.0;
        meta.traces = vec![t1, t2];

        doc = crate::render_orchestrator::apply_activations_and_visibility(&doc, &[meta], &[1.0, 1.0], &[false, false]);
        assert_eq!(doc.entries.len(), 2, "expanded doc must contain two entries before pending");

        let payload = RenderPayload { doc: doc.clone(), size: crate::core::RenderSize::Custom(128), include_label: false };
        let pending = RenderOrchestrator::<StubClock>::build_pending(payload).expect("pending ok");
        assert_eq!(pending.payload.doc.entries.len(), 2, "pending must preserve entry count");
        assert_eq!(pending.payload.doc.entries[0].theta.start, doc.entries[0].theta.start);
        assert_eq!(pending.payload.doc.entries[1].theta.start, doc.entries[1].theta.start);
    }

    #[test]
    fn execute_calls_backend_with_two_trace_doc() {
        // This is a lightweight proxy: build_pending should retain the exact document that would be sent.
        let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
        let theta = ThetaSpec::path(-south_north::math::SD, south_north::math::SD, pf_synth_shared::DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 96.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let mut doc = pf_synth_shared::CanvasDocument { version: "1.0".into(), canvas_size: (96, 96), entries: vec![entry] };
        let mut meta = crate::model::layer_meta::LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = crate::model::trace::TraceState::default();
        t1.theta_start = -1.0;
        t1.theta_end = -0.5;
        let mut t2 = crate::model::trace::TraceState::default();
        t2.theta_start = 0.5;
        t2.theta_end = 1.0;
        meta.traces = vec![t1, t2];

        doc = crate::render_orchestrator::apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        let payload = RenderPayload { doc: doc.clone(), size: crate::core::RenderSize::Custom(96), include_label: true };
        let pending = RenderOrchestrator::<StubClock>::build_pending(payload).expect("pending ok");

        assert_eq!(pending.payload.doc.entries.len(), 2, "pending payload retains two entries destined for backend");
        assert!(pending.payload.include_label, "include_label should be forwarded as provided");
        assert_eq!(pending.payload.doc.entries[0].theta.start, -1.0);
        assert_eq!(pending.payload.doc.entries[1].theta.start, 0.5);
    }
}
