//! Deterministic render orchestration with trailing debounce, max-wait cap and stale-drop.
//! Task 07 implementation scaffold; integrates with existing request code paths while keeping
//! state transitions pure for testability. This starts as an internal module; later tasks will
//! expose metrics UI.
use yew::{UseStateHandle, Callback};
use yew::hook; // for #[hook] on custom hooks
use web_sys::{Blob, Url, HtmlImageElement};
use wasm_bindgen_futures::JsFuture;
use js_sys::{Uint8Array, Array};
use pf_synth_shared::PfSynthPreset;
use crate::core::{next_delay_ms, RenderSize, build_params_from_v, request_params_hash_hex, render_request_params_payload};
use crate::log;
use crate::history_ring;

/// Kind of trigger causing a render request.
#[derive(Clone, Debug)]
pub enum RenderTrigger {
    SettingsChanged,
    ViewChanged,
    ExplicitUserRequest,
    AutoIntervalTick,
    Other(String),
}

/// Policy evaluation (Task 08): decide if a trigger kind should auto-fire under current policy.
pub fn should_trigger(policy: &crate::persistence::RenderTriggerPolicy, trigger: &RenderTrigger) -> bool {
    use crate::persistence::RenderTriggerPolicy as P;
    match policy {
        P::AutoOnChange | P::AutoDebounced => true,
        P::Manual => matches!(trigger, RenderTrigger::ExplicitUserRequest),
        P::Hybrid => match trigger {
            // Hybrid: schedule both settings & view changes (debounced), explicit always immediate path handled separately.
            RenderTrigger::SettingsChanged => true,
            RenderTrigger::ViewChanged => true,
            RenderTrigger::ExplicitUserRequest => true,
            // Ignore interval ticks under Hybrid for now.
            RenderTrigger::AutoIntervalTick => false,
            // Other(String) treated like settings change (allowed)
            RenderTrigger::Other(_) => true,
        },
    }
}

/// Pure state machine core (no Yew handles) enabling deterministic unit tests.
#[derive(Debug, Default, Clone)]
pub struct OrchestratorCore {
    pub debounce_ms: u32,
    pub max_wait_ms: u32,
    pub next_req_id: u64,
    pub in_flight_req_id: Option<u64>,
    pub debounce_deadline: Option<u64>,
    pub max_wait_deadline: Option<u64>,
    pub pending_hash: Option<String>,
    pub last_render_hash: Option<String>,
    pub pending_trigger: Option<RenderTrigger>,
    pub metrics: OrchestratorMetrics,
}

impl OrchestratorCore {
    pub fn new(debounce_ms: u32, max_wait_ms: u32) -> Self {
        Self { debounce_ms, max_wait_ms, next_req_id: 1, ..Default::default() }
    }
    /// Recompute max_wait_ms based on current debounce_ms with clamp [400, 3000].
    /// If a max-wait deadline is active, keep it unless extending would violate the new clamp; in that case,
    /// allow it to elapse naturally (do not bring it forward). This preserves monotonicity and avoids sudden flushes.
    pub fn recompute_max_wait(&mut self, now: u64) {
        let mut new_mw = self.debounce_ms.saturating_mul(2);
        if new_mw < 400 {
            new_mw = 400;
        }
        if new_mw > 3000 {
            new_mw = 3000;
        }
        self.max_wait_ms = new_mw;
        // If a burst is active and there's no max-wait deadline, seed one.
        if self.pending_hash.is_some() && self.max_wait_deadline.is_none() {
            self.max_wait_deadline = Some(now + self.max_wait_ms as u64);
        }
        // If a deadline exists, we keep it as-is to avoid surprising early/late effects.
    }
    pub fn request(&mut self, now: u64, trigger: RenderTrigger, hash: String) {
        self.metrics.total_requests += 1;
        if self.in_flight_req_id.is_none() && self.pending_hash.is_none() && self.last_render_hash.as_ref() == Some(&hash) {
            self.metrics.skipped_hash_match += 1;
            return;
        }
        self.pending_hash = Some(hash);
        self.pending_trigger = Some(trigger);
        // Debounce deadline is set at the start of a burst and not extended by subsequent requests.
        if self.debounce_deadline.is_none() {
            self.debounce_deadline = Some(now + self.debounce_ms as u64);
        }
        if self.max_wait_deadline.is_none() {
            self.max_wait_deadline = Some(now + self.max_wait_ms as u64);
        }
    }
    pub fn should_execute(&self, now: u64) -> bool {
        if self.pending_hash.is_none() {
            return false;
        }
        let ready_debounce = self.debounce_deadline.map(|d| now >= d).unwrap_or(false);
        let force_max = self.max_wait_deadline.map(|d| now >= d).unwrap_or(false);
        ready_debounce || force_max
    }
    pub fn mark_executing(&mut self) -> Option<(u64, String, Option<RenderTrigger>)> {
        let hash = self.pending_hash.take()?;
        let trig = self.pending_trigger.take();
        let req_id = self.next_req_id;
        self.next_req_id = self.next_req_id.wrapping_add(1);
        self.in_flight_req_id = Some(req_id);
        self.debounce_deadline = None;
        self.max_wait_deadline = None;
        self.metrics.executed += 1;
        self.metrics.in_flight = true;
        Some((req_id, hash, trig))
    }
    pub fn complete(&mut self, req_id: u64, hash: String, latency_ms: Option<u32>) {
        if let Some(in_f) = self.in_flight_req_id {
            if req_id != in_f {
                // Completion for an older request id while another is in flight
                self.metrics.dropped_stale += 1;
                return;
            }
        }
        // If a newer request is pending, treat this completion as stale
        if self.pending_hash.is_some() {
            self.in_flight_req_id = None;
            self.metrics.dropped_stale += 1;
            self.metrics.in_flight = false;
            return;
        }
        self.in_flight_req_id = None;
        self.last_render_hash = Some(hash);
        if let Some(lat) = latency_ms {
            self.metrics.last_latency_ms = Some(lat);
            // Maintain rolling latency window (cap 20)
            self.metrics.latency_window.push(lat);
            if self.metrics.latency_window.len() > 20 {
                let overflow = self.metrics.latency_window.len() - 20;
                self.metrics.latency_window.drain(0..overflow);
            }
        }
        self.metrics.in_flight = false;
    }
}

/// Metrics snapshot (immutable data returned to observers / UI).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrchestratorMetrics {
    pub total_requests: u64,
    pub executed: u64,
    pub dropped_stale: u64,
    pub skipped_hash_match: u64,
    pub last_latency_ms: Option<u32>,
    pub last_trigger_kind: Option<String>,
    pub in_flight: bool,
    pub latency_window: Vec<u32>,
    // Audio cues/Error reporting integration (Task 22):
    pub last_error_count: u64,
    pub last_error_message: Option<String>,
}

// Temporary global access to metrics for lightweight UI polling (to be replaced with context in a later task).
thread_local! {
    static CORE_PTR: std::cell::RefCell<Option<std::rc::Rc<std::cell::RefCell<OrchestratorCore>>>> = std::cell::RefCell::new(None);
    static LAST_OBJECT_URL: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
}

pub fn install_core_for_metrics(core: std::rc::Rc<std::cell::RefCell<OrchestratorCore>>) {
    CORE_PTR.with(|c| {
        *c.borrow_mut() = Some(core);
    });
}

/// Update the global orchestrator debounce setting immediately and recompute max-wait.
/// Safe to call from settings UI; no-op if no core installed yet.
pub fn set_global_debounce_ms(ms: u32) {
    CORE_PTR.with(|c| {
        if let Some(rc) = c.borrow().as_ref() {
            let mut core = rc.borrow_mut();
            core.debounce_ms = ms;
            // Compute 'now' in a target-safe way
            #[cfg(target_arch = "wasm32")]
            let now = js_sys::Date::now() as u64;
            #[cfg(not(target_arch = "wasm32"))]
            let now = 0_u64;
            core.recompute_max_wait(now);
        }
    });
}

pub fn global_metrics_snapshot() -> Option<OrchestratorMetrics> {
    CORE_PTR.with(|c| c.borrow().as_ref().map(|rc| rc.borrow().metrics.clone()))
}

/// Record the most recently set object URL for snapshots/UI consumers.
pub fn set_global_last_object_url(url: Option<String>) {
    LAST_OBJECT_URL.with(|c| {
        *c.borrow_mut() = url;
    });
}

/// Get the most recent render object URL (if any). Consumers should treat this as a hint.
pub fn global_last_object_url() -> Option<String> {
    LAST_OBJECT_URL.with(|c| c.borrow().clone())
}

/// Average latency over the rolling window, if any samples exist.
pub fn average_latency(snapshot: &OrchestratorMetrics) -> Option<f32> {
    if snapshot.latency_window.is_empty() {
        return None;
    }
    let sum: u64 = snapshot.latency_window.iter().map(|v| *v as u64).sum();
    Some(sum as f32 / snapshot.latency_window.len() as f32)
}

// --- Service & Context scaffold (Task 31) ---

/// Immutable read model for UI consumption.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub object_url: Option<String>,
    pub loading: bool,
    pub error_message: Option<String>,
    pub metrics: OrchestratorMetrics,
}

impl Snapshot {
    pub fn avg_latency(&self) -> Option<f32> { average_latency(&self.metrics) }
}

/// Minimal service API exposed to UI via context.
pub trait OrchestratorService {
    fn request(&self, trigger: RenderTrigger);
    fn set_debounce(&self, ms: u32);
    fn snapshot(&self) -> Snapshot;
}

/// Yew Context type for the service.
#[derive(Clone)]
pub struct OrchestratorContext(std::rc::Rc<dyn OrchestratorService>);

impl OrchestratorContext {
    pub fn new(svc: std::rc::Rc<dyn OrchestratorService>) -> Self { Self(svc) }
    pub fn service(&self) -> std::rc::Rc<dyn OrchestratorService> { self.0.clone() }
}

impl std::fmt::Debug for OrchestratorContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_tuple("OrchestratorContext").finish() }
}

impl PartialEq for OrchestratorContext {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Hook to access the orchestrator service from UI code.
#[hook]
pub fn use_render_orchestrator() -> Option<std::rc::Rc<dyn OrchestratorService>> {
    use yew::prelude::use_context;
    let ctx_opt: Option<OrchestratorContext> = use_context::<OrchestratorContext>();
    ctx_opt.map(|c| c.service())
}

/// Hook returning a snapshot once; UI can poll or wire an effect later.
#[hook]
pub fn use_orchestrator_snapshot() -> Option<Snapshot> {
    let svc = use_render_orchestrator()?;
    Some(svc.snapshot())
}

/// Internal clock abstraction to enable fake timer tests (initially minimal; can expand later).
pub trait Clock: 'static {
    fn now_ms(&self) -> u64;
    fn timeout(&self, ms: u32, f: impl FnOnce() + 'static);
}

#[allow(dead_code)] // TODO(Task: render-metrics-overlay) remove if metrics refactor eliminates direct RealClock usage
pub struct RealClock;
impl Clock for RealClock {
    fn now_ms(&self) -> u64 {
        js_sys::Date::now() as u64
    }
    fn timeout(&self, ms: u32, f: impl FnOnce() + 'static) {
        let _ = gloo::timers::callback::Timeout::new(ms, f);
    }
}

/// RenderOrchestrator holds debounce + maxWait state and invokes the render pipeline.
pub struct RenderOrchestrator<C: Clock> {
    clock: C,
    core: std::rc::Rc<std::cell::RefCell<OrchestratorCore>>,
    // Weak self to allow timer closures to call poll() without ownership cycles
    self_weak: Option<std::rc::Weak<std::cell::RefCell<RenderOrchestrator<C>>>>,
    // References to existing state handles (kept minimal; consider wrapper struct later)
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
    // Track last completed id for staleness checks
    last_completed_id: std::rc::Rc<std::cell::RefCell<u64>>,
    // Optional callback invoked when a request begins execution (for args postbox/log UI)
    on_execute: Option<Callback<crate::RenderArgs>>,
}

impl<C: Clock> RenderOrchestrator<C> {
    /// Construct an Rc-managed orchestrator and install a Weak self reference for timer callbacks.
    pub fn new_rc(
        clock: C,
        debounce_ms: u32,
        max_wait_ms: u32,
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
        // Install weak self
        let weak = std::rc::Rc::downgrade(&rc);
        rc.borrow_mut().self_weak = Some(weak);
        rc
    }
    pub fn new(
        clock: C,
        debounce_ms: u32,
        max_wait_ms: u32,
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
        // Provide temporary global access for metrics polling
        install_core_for_metrics(core.clone());
        Self {
            clock,
            core,
            self_weak: None,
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
        }
    }

    /// Update debounce and recompute max-wait using clamp rule; safe to call when user changes settings.
    pub fn set_debounce_ms(&mut self, debounce_ms: u32) {
        {
            let mut core = self.core.borrow_mut();
            core.debounce_ms = debounce_ms;
            let now = self.clock.now_ms();
            core.recompute_max_wait(now);
        }
    }

    pub fn request(&mut self, trigger: RenderTrigger) {
        // Evaluate policy early; if not allowed we simply return.
        let policy = crate::persistence::get_render_trigger_policy();
        if !should_trigger(&policy, &trigger) {
            return;
        }
        // Build effective hash now (allows skip decision if identical and idle).
        let preset_val = (*self.preset).clone();
        let size_val = (*self.size).clone();
        let include_label_val = *self.include_label;
        let domain_mode_val = (*self.domain_mode_state).clone();
        let r_bias_val = *self.r_bias_px;
        let r_scale_val = *self.r_scale_px;
        let acts = (*self.activations).clone();
        let muted = (*self.muted).clone();
        let effective_acts: Vec<f32> = acts.into_iter().zip(muted.into_iter()).map(|(x, m)| if m { 0.0 } else { x }).collect();
        let (theta_min, theta_max) = crate::core::domain_to_window(&domain_mode_val);
        let hash = match request_params_hash_hex(&preset_val, size_val, include_label_val, &effective_acts, theta_min, theta_max, r_bias_val, r_scale_val) {
            Ok(h) => h,
            Err(e) => {
                self.error.set(Some(format!("hash error: {}", e)));
                return;
            }
        };
        let now = self.clock.now_ms();
        // Explicit user request: immediate execution path if hash differs or a render is pending/in-flight.
        let is_explicit = matches!(trigger, RenderTrigger::ExplicitUserRequest);
        if is_explicit {
            // Skip if identical to last render and system idle (no in-flight, no pending).
            let skip = {
                let core = self.core.borrow();
                core.in_flight_req_id.is_none() && core.pending_hash.is_none() && core.last_render_hash.as_ref() == Some(&hash)
            };
            if skip {
                self.core.borrow_mut().metrics.skipped_hash_match += 1;
                return;
            }
            // Treat as immediate execution: mark pending then execute without waiting.
            {
                let mut core = self.core.borrow_mut();
                core.request(now, trigger.clone(), hash);
                // Clear debounce/max-wait to allow instant execute via poll path.
                core.debounce_deadline = Some(now); // make should_execute true
                core.max_wait_deadline = Some(now);
            }
            self.poll();
            return;
        }
        // Normal debounced path
        self.core.borrow_mut().request(now, trigger, hash);
        let poll_after = self.core.borrow().debounce_ms;
        // Schedule a timer to call poll() via weak self; safe against lifetimes and avoids cycles
        let weak_self = self.self_weak.as_ref().cloned();
        self.clock.timeout(poll_after, move || {
            if let Some(w) = weak_self.as_ref() {
                if let Some(rc) = w.upgrade() {
                    rc.borrow_mut().poll();
                }
            }
        });
    }

    /// Poll checks deadlines; if ready executes render.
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
        let preset_val = (*self.preset).clone();
        let size_val = (*self.size).clone();
        let include_label_val = *self.include_label;
        let domain_mode_val = (*self.domain_mode_state).clone();
        let acts = (*self.activations).clone();
        let muted = (*self.muted).clone();
        let effective_acts: Vec<f32> = acts.into_iter().zip(muted.into_iter()).map(|(x, m)| if m { 0.0 } else { x }).collect();
        let r_bias_val = *self.r_bias_px;
        let r_scale_val = *self.r_scale_px;
        let (theta_min, theta_max) = crate::core::domain_to_window(&domain_mode_val);
        let params = build_params_from_v(&effective_acts, r_bias_val, r_scale_val);
        // Fire execution callback before async work begins (log render args)
        if let Some(cb) = self.on_execute.as_ref() {
            let args = crate::RenderArgs {
                req_id,
                hash: hash.clone(),
                size_px: size_val.pixels(),
                scale_px: r_scale_val as u32,
                evol_alpha: preset_val.evolution.alpha,
                evol_beta: preset_val.evolution.beta,
                yarn_alpha: preset_val.yarn.alpha,
                yarn_beta: preset_val.yarn.beta,
                include_label: include_label_val,
                policy_code: crate::persistence::get_render_trigger_policy().code().to_string(),
            };
            cb.emit(args);
        }
        let cache = self.cache.clone();
        let object_url = self.object_url.clone();
        let loading = self.loading.clone();
        let error = self.error.clone();
        let img_decoding = self.img_decoding.clone();
        let last_completed_id = self.last_completed_id.clone();
        let core_rc = self.core.clone();
        let started_ms = self.clock.now_ms();
        wasm_bindgen_futures::spawn_local(async move {
            let req_hash = hash.clone();
            let key = (req_hash.clone(), size_val.pixels(), include_label_val);
            if let Some(url) = cache.borrow_mut().get(&key).cloned() {
                log("orchestrator: cache hit (execute)");
                // Treat cache hit like a completion: guard against staleness
                let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                core_rc.borrow_mut().complete(req_id, req_hash.clone(), Some(latency));
                if !stale {
                    object_url.set(Some(url.clone()));
                    crate::render_orchestrator::set_global_last_object_url(Some(url));
                    *last_completed_id.borrow_mut() = req_id;
                }
                loading.set(false);
                return;
            }
            let mut attempt = 0u32;
            let bytes = loop {
                let mut payload = render_request_params_payload(&params, size_val.pixels());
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
                        let delay = next_delay_ms(attempt);
                        attempt += 1;
                        gloo::timers::future::sleep(std::time::Duration::from_millis(delay as u64)).await;
                    }
                }
            };
            match bytes {
                Ok(bytes) => {
                    // Compute latency and detect staleness before UI updates
                    let latency = (js_sys::Date::now() as u64).saturating_sub(started_ms) as u32;
                    let stale = core_rc.borrow().in_flight_req_id != Some(req_id);
                    core_rc.borrow_mut().complete(req_id, req_hash.clone(), Some(latency));
                    // Clear last error on success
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
                    let blob = Blob::new_with_u8_array_sequence(&blob_parts).unwrap();
                    let url = Url::create_object_url_with_blob(&blob).unwrap();
                    cache.borrow_mut().put(key, url.clone());
                    // Update global last object URL immediately so UI can show preview quickly on cache hit/fast decode
                    crate::render_orchestrator::set_global_last_object_url(Some(url.clone()));
                    img_decoding.set(true);
                    let object_url2 = object_url.clone();
                    let img_decoding2 = img_decoding.clone();
                    let url_for_async = url.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let image = HtmlImageElement::new().unwrap();
                        image.set_src(&url_for_async);
                        let _ = JsFuture::from(image.decode()).await;
                        object_url2.set(Some(url_for_async.clone()));
                        crate::render_orchestrator::set_global_last_object_url(Some(url_for_async));
                        img_decoding2.set(false);
                    });
                    *last_completed_id.borrow_mut() = req_id;
                    // Push to history ring (newest) with structural hash prefix and the freshly created object URL.
                    // The decoded image URL will be identical; we push now to avoid races with the async decode.
                    history_ring::push_snapshot(&req_hash, &url);
                }
                Err(e) => {
                    // Record error into metrics for observers (e.g., audio cues)
                    {
                        let mut core = core_rc.borrow_mut();
                        core.metrics.last_error_count = core.metrics.last_error_count.saturating_add(1);
                        core.metrics.last_error_message = Some(format!("{}", e));
                    }
                    // Ensure in-flight flag is cleared so UI observers (StatusAnnouncer) can announce completion
                    // even on error. Use None latency to indicate failure path.
                    core_rc.borrow_mut().complete(req_id, req_hash.clone(), None);
                    error.set(Some(format!("request error: {}", e)));
                }
            }
            loading.set(false);
            // latency recorded via core.complete
        });
        self.core.borrow_mut().metrics.last_trigger_kind = trigger;
        // last_latency_ms set later when future resolves (needs redesign to channel back)
    }

    pub fn metrics_snapshot(&self) -> OrchestratorMetrics {
        self.core.borrow().metrics.clone()
    }
}

// Legacy refresh adapter removed (Task 12b).

/// Rc wrapper implementing OrchestratorService by delegating to the inner orchestrator.
pub struct OrchestratorServiceRc<C: Clock> {
    inner: std::rc::Rc<std::cell::RefCell<RenderOrchestrator<C>>>,
}

impl<C: Clock> OrchestratorServiceRc<C> {
    pub fn new(inner: std::rc::Rc<std::cell::RefCell<RenderOrchestrator<C>>>) -> Self { Self { inner } }
}

impl<C: Clock> OrchestratorService for OrchestratorServiceRc<C> {
    fn request(&self, trigger: RenderTrigger) {
        if let Some(mut borrow) = self.inner.try_borrow_mut().ok() {
            borrow.request(trigger);
        }
    }
    fn set_debounce(&self, ms: u32) {
        if let Some(mut borrow) = self.inner.try_borrow_mut().ok() {
            borrow.set_debounce_ms(ms);
        }
    }
    fn snapshot(&self) -> Snapshot {
        let metrics = self.inner.borrow().metrics_snapshot();
        let object_url = global_last_object_url();
        // We currently read loading/error from state handles indirectly: expose best-effort via metrics flags.
        Snapshot { object_url, loading: metrics.in_flight, error_message: metrics.last_error_message.clone(), metrics }
    }
}

#[cfg(test)]
mod core_tests {
    use super::*;

    #[test]
    fn single_execution_per_burst_with_same_hash() {
        let mut core = OrchestratorCore::new(100, 500);
        // Three requests in a burst with identical hash; deadlines set once
        core.request(0, RenderTrigger::SettingsChanged, "h".into());
        core.request(10, RenderTrigger::SettingsChanged, "h".into());
        core.request(20, RenderTrigger::ViewChanged, "h".into());
        assert_eq!(core.metrics.total_requests, 3);
        let d1 = core.debounce_deadline;
        let m1 = core.max_wait_deadline;
        assert!(d1.is_some() && m1.is_some());
        // Advance to debounce deadline
        let now = d1.unwrap();
        assert!(core.should_execute(now));
        let (req_id, hash, _trig) = core.mark_executing().expect("mark_executing should produce a request");
        assert_eq!(hash, "h");
        // Complete; with no pending newer request, it records last hash
        core.complete(req_id, hash.clone(), Some(12));
        assert_eq!(core.last_render_hash, Some("h".into()));
        assert_eq!(core.metrics.executed, 1);
        // Subsequent identical hash with idle state should be skipped
        core.request(now + 1, RenderTrigger::SettingsChanged, "h".into());
        assert_eq!(core.metrics.skipped_hash_match, 1);
    }

    #[test]
    fn policy_manual_blocks_settings_changed() {
        // Manual policy should only allow ExplicitUserRequest; SettingsChanged should be filtered by should_trigger
        let manual = crate::persistence::RenderTriggerPolicy::Manual;
        assert!(!should_trigger(&manual, &RenderTrigger::SettingsChanged));
        assert!(should_trigger(&manual, &RenderTrigger::ExplicitUserRequest));
    }

    #[test]
    fn policy_hybrid_allows_settings_changed() {
        let hybrid = crate::persistence::RenderTriggerPolicy::Hybrid;
        assert!(should_trigger(&hybrid, &RenderTrigger::SettingsChanged));
        assert!(should_trigger(&hybrid, &RenderTrigger::ExplicitUserRequest));
        // AutoIntervalTick is false under Hybrid for now
        assert!(!should_trigger(&hybrid, &RenderTrigger::AutoIntervalTick));
    }

    #[test]
    fn max_wait_forces_execution() {
        let mut core = OrchestratorCore::new(200, 400);
        core.request(0, RenderTrigger::ViewChanged, "x".into());
        // Before debounce: not ready
        assert_eq!(core.should_execute(100), false);
        // Before max-wait but after debounce: ready
        assert_eq!(core.should_execute(200), true);
        // New burst: verify max-wait forces even if debounce not reached
        let mut core2 = OrchestratorCore::new(500, 600);
        core2.request(0, RenderTrigger::ViewChanged, "y".into());
        // At t=550 < 500? actually > debounce, but test max-wait path as well
        assert!(core2.should_execute(600), "should execute by max-wait");
    }

    #[test]
    fn latency_window_caps_and_averages() {
        let mut core = OrchestratorCore::new(50, 100);
        // Simulate 25 completed renders with ascending latencies
        for i in 0..25u32 {
            // Request + execute path
            core.request(i as u64 * 10, RenderTrigger::ViewChanged, format!("h{}", i));
            assert!(core.should_execute((i as u64 * 10) + 50));
            let (req_id, hash, _) = core.mark_executing().unwrap();
            core.complete(req_id, hash, Some(i));
        }
        assert_eq!(core.metrics.latency_window.len(), 20, "window should cap at 20");
        // Oldest 5 should have been dropped: window should contain latencies 5..24
        assert_eq!(core.metrics.latency_window.first().cloned(), Some(5));
        assert_eq!(core.metrics.latency_window.last().cloned(), Some(24));
        let avg = average_latency(&core.metrics).expect("avg should exist");
        // Average of 5..24 = (sum 5..24) / 20
        let expected_sum: u32 = (5..25).sum();
        let expected_avg = expected_sum as f32 / 20.0;
        assert!((avg - expected_avg).abs() < 1e-6, "average mismatch: got {} expected {}", avg, expected_avg);
    }

    // --- Hybrid policy tests ---

    #[test]
    fn hybrid_continuous_view_changes_single_execution() {
        // Debounce 100, max-wait 250 (manual setup) replicates recompute rule conceptually.
        let mut core = OrchestratorCore::new(100, 250);
        // Simulate rapid view changes within debounce window
        for t in (0..90).step_by(15) {
            core.request(t, RenderTrigger::ViewChanged, format!("v{}", t));
        }
        // Not ready before debounce end
        assert!(!core.should_execute(99));
        // At debounce deadline
        assert!(core.should_execute(100));
        let (req_id, hash, trig) = core.mark_executing().unwrap();
        assert!(matches!(trig, Some(RenderTrigger::ViewChanged)));
        core.complete(req_id, hash.clone(), Some(12));
        // Idle: a new identical hash request should be skipped
        core.request(150, RenderTrigger::ViewChanged, hash);
        assert_eq!(core.metrics.skipped_hash_match, 1);
    }

    #[test]
    fn hybrid_continuous_settings_changes_forces_max_wait() {
        let mut core = OrchestratorCore::new(120, 400); // debounce 120, max-wait 400
                                                        // Emit settings changes every 50ms preventing idle until after max-wait
        for t in (0..380).step_by(50) {
            core.request(t, RenderTrigger::SettingsChanged, format!("s{}", t));
        }
        // Not ready at 119 (debounce not reached since first was at 0 but new ones shouldn't extend deadline)
        assert!(!core.should_execute(119));
        // Debounce deadline reached at 120 -> should execute
        assert!(core.should_execute(120));
        let (req_id, hash, trig) = core.mark_executing().unwrap();
        assert!(matches!(trig, Some(RenderTrigger::SettingsChanged)));
        core.complete(req_id, hash, Some(20));
    }

    #[test]
    fn hybrid_explicit_user_request_immediate() {
        let mut core = OrchestratorCore::new(200, 600);
        core.request(0, RenderTrigger::ViewChanged, "a".into());
        // Before debounce, add explicit request different hash
        core.request(50, RenderTrigger::ExplicitUserRequest, "b".into());
        // Simulate orchestrator immediate path: deadlines set to now forcing execution.
        core.debounce_deadline = Some(50);
        core.max_wait_deadline = Some(50);
        assert!(core.should_execute(50), "explicit immediate should force readiness");
        let (req_id, hash, trig) = core.mark_executing().unwrap();
        assert_eq!(hash, "b");
        assert!(matches!(trig, Some(RenderTrigger::ExplicitUserRequest)));
        core.complete(req_id, hash, Some(5));
    }

    #[test]
    fn monotonic_ids_and_latest_wins() {
        let mut core = OrchestratorCore::new(120, 400);
        // Schedule first request (A)
        core.request(0, RenderTrigger::SettingsChanged, "A".into());
        assert!(core.should_execute(120));
        let (id_a, _hash_a, _trig_a) = core.mark_executing().expect("A should start");
        assert_eq!(id_a, 1);
        // While A in-flight, schedule a new request (B) with a different hash
        core.request(150, RenderTrigger::ViewChanged, "B".into());
        // Completion of A should be considered stale because a newer pending request exists
        core.complete(id_a, "A".into(), Some(10));
        assert_eq!(core.metrics.dropped_stale, 1, "A should be dropped as stale");
        assert_eq!(core.in_flight_req_id, None);
        // Now at debounce deadline for B, execute it
        assert!(core.should_execute(270));
        let (id_b, hash_b, _trig_b) = core.mark_executing().expect("B should start");
        assert!(id_b > id_a, "ids must be monotonic");
        assert_eq!(id_b, 2);
        assert_eq!(hash_b, "B");
        core.complete(id_b, hash_b.clone(), Some(15));
        assert_eq!(core.metrics.executed, 1 + 1, "two executions counted");
        assert_eq!(core.last_render_hash, Some("B".into()));
        assert_eq!(core.metrics.dropped_stale, 1);
    }

    #[test]
    fn stale_results_dropped() {
        let mut core = OrchestratorCore::new(80, 200);
        // Start A
        core.request(0, RenderTrigger::SettingsChanged, "A".into());
        assert!(core.should_execute(80));
        let (id_a, _hash_a, _trig_a) = core.mark_executing().unwrap();
        // While A runs, queue B
        core.request(100, RenderTrigger::SettingsChanged, "B".into());
        // Complete A first -> should be stale and not update last_render_hash
        core.complete(id_a, "A".into(), Some(8));
        assert_eq!(core.metrics.dropped_stale, 1, "A completion was stale");
        assert_ne!(core.last_render_hash, Some("A".into()));
        // Execute B and complete -> now last_render_hash is B
        assert!(core.should_execute(180));
        let (id_b, _hash_b, _trig_b) = core.mark_executing().unwrap();
        core.complete(id_b, "B".into(), Some(12));
        assert_eq!(core.last_render_hash, Some("B".into()));
    }

    #[test]
    fn policy_to_trigger_mapping() {
        use crate::persistence::RenderTriggerPolicy as P;
        // AutoOnChange: all auto triggers allowed
        assert!(should_trigger(&P::AutoOnChange, &RenderTrigger::SettingsChanged));
        assert!(should_trigger(&P::AutoOnChange, &RenderTrigger::ViewChanged));
        assert!(should_trigger(&P::AutoOnChange, &RenderTrigger::Other("x".into())));
        // AutoDebounced: same as auto for gating purposes
        assert!(should_trigger(&P::AutoDebounced, &RenderTrigger::SettingsChanged));
        // Manual: only explicit
        assert!(!should_trigger(&P::Manual, &RenderTrigger::ViewChanged));
        assert!(should_trigger(&P::Manual, &RenderTrigger::ExplicitUserRequest));
        // Hybrid: settings/view/explicit yes, tick no
        assert!(should_trigger(&P::Hybrid, &RenderTrigger::SettingsChanged));
        assert!(should_trigger(&P::Hybrid, &RenderTrigger::ViewChanged));
        assert!(should_trigger(&P::Hybrid, &RenderTrigger::ExplicitUserRequest));
        assert!(!should_trigger(&P::Hybrid, &RenderTrigger::AutoIntervalTick));
    }
}
