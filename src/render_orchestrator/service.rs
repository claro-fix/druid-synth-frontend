use super::core::OrchestratorMetrics;
use crate::core::RenderSize;
use super::metrics::average_latency;
use yew::hook;

/// Immutable read model for UI consumption.
#[derive(Debug)]
pub struct Snapshot {
    pub object_url: Option<String>,
    pub loading: bool,
    pub error_message: Option<String>,
    pub metrics: OrchestratorMetrics,
    pub bloom_status: Option<super::BloomStatus>,
    pub backend_in_flight: bool,
    pub render_mode: super::RenderMode,
    #[cfg(target_arch = "wasm32")]
    pub preview_canvas: Option<web_sys::HtmlCanvasElement>,
}
impl Snapshot {
    pub fn avg_latency(&self) -> Option<f32> {
        average_latency(&self.metrics)
    }
}

impl Clone for Snapshot {
    fn clone(&self) -> Self {
        Self {
            object_url: self.object_url.clone(),
            loading: self.loading,
            error_message: self.error_message.clone(),
            metrics: self.metrics.clone(),
            bloom_status: self.bloom_status.clone(),
            backend_in_flight: self.backend_in_flight,
            render_mode: self.render_mode,
            #[cfg(target_arch = "wasm32")]
            preview_canvas: self.preview_canvas.clone(),
        }
    }
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            object_url: None,
            loading: false,
            error_message: None,
            metrics: OrchestratorMetrics::default(),
            bloom_status: None,
            backend_in_flight: false,
            render_mode: super::RenderMode::WasmBloom,
            #[cfg(target_arch = "wasm32")]
            preview_canvas: None,
        }
    }
}

impl PartialEq for Snapshot {
    fn eq(&self, other: &Self) -> bool {
        self.object_url == other.object_url
            && self.loading == other.loading
            && self.error_message == other.error_message
            && self.metrics == other.metrics
            && self.bloom_status == other.bloom_status
            && self.backend_in_flight == other.backend_in_flight
            && self.render_mode == other.render_mode
            && {
                #[cfg(target_arch = "wasm32")]
                {
                    self.preview_canvas.is_some() == other.preview_canvas.is_some()
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    true
                }
            }
    }
}

/// Minimal service API exposed to UI via context.
pub trait OrchestratorService {
    fn request(&self, trigger: super::core::RenderTrigger, payload: super::payload::RenderPayload);
    fn set_debounce(&self, ms: u32);
    fn snapshot(&self) -> Snapshot;
    fn set_size(&self, size: RenderSize);
    fn set_radius_params(&self, r_bias_px: f64, r_scale_px: f64);
    fn set_render_mode(&self, mode: super::RenderMode);
    /// Access underlying activations state handle (shared source of truth).
    fn activations_handle(&self) -> Option<yew::UseStateHandle<Vec<f32>>>;
    /// Access muted flags state handle.
    fn muted_handle(&self) -> Option<yew::UseStateHandle<Vec<bool>>>;
}

#[derive(Clone)]
pub struct OrchestratorContext(std::rc::Rc<dyn OrchestratorService>);
impl OrchestratorContext {
    pub fn new(svc: std::rc::Rc<dyn OrchestratorService>) -> Self {
        Self(svc)
    }
    pub fn service(&self) -> std::rc::Rc<dyn OrchestratorService> {
        self.0.clone()
    }
}
impl std::fmt::Debug for OrchestratorContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OrchestratorContext").finish()
    }
}
impl PartialEq for OrchestratorContext {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

#[hook]
pub fn use_render_orchestrator() -> Option<std::rc::Rc<dyn OrchestratorService>> {
    let ctx = yew::prelude::use_context::<OrchestratorContext>();
    ctx.map(|c| c.service())
}
#[hook]
pub fn use_orchestrator_snapshot() -> Option<Snapshot> {
    let svc = use_render_orchestrator()?;
    Some(svc.snapshot())
}

pub struct OrchestratorServiceRc<C: super::clock::Clock> {
    pub(crate) inner: std::rc::Rc<std::cell::RefCell<super::orchestrator::RenderOrchestrator<C>>>,
}
impl<C: super::clock::Clock> OrchestratorServiceRc<C> {
    pub fn new(inner: std::rc::Rc<std::cell::RefCell<super::orchestrator::RenderOrchestrator<C>>>) -> Self {
        Self { inner }
    }
}
impl<C: super::clock::Clock> OrchestratorService for OrchestratorServiceRc<C> {
    fn request(&self, trigger: super::core::RenderTrigger, payload: super::payload::RenderPayload) {
        if let Some(mut borrow) = self.inner.try_borrow_mut().ok() {
            borrow.request(trigger, payload);
        }
    }
    fn set_debounce(&self, ms: u32) {
        if let Some(mut borrow) = self.inner.try_borrow_mut().ok() {
            borrow.set_debounce_ms(ms);
        }
    }
    fn snapshot(&self) -> Snapshot {
        let inner = self.inner.borrow();
        let metrics = inner.metrics_snapshot();
        let object_url = super::globals::global_last_object_url();
        let bloom_status = super::globals::global_bloom_status();
        let backend_in_flight = metrics.in_flight;
        let error_message = metrics.last_error_message.clone();
        let render_mode = *inner.render_mode;
        #[cfg(target_arch = "wasm32")]
        let preview_canvas = if bloom_status.is_some() { inner.preview_canvas() } else { None };
        Snapshot {
            object_url,
            loading: backend_in_flight,
            error_message,
            metrics,
            bloom_status,
            backend_in_flight,
            render_mode,
            #[cfg(target_arch = "wasm32")]
            preview_canvas,
        }
    }
    fn set_size(&self, size: RenderSize) {
        if let Some(borrow) = self.inner.try_borrow().ok() {
            if *borrow.size != size {
                borrow.size.set(size);
            }
        }
    }
    fn set_radius_params(&self, r_bias_px: f64, r_scale_px: f64) {
        if let Some(borrow) = self.inner.try_borrow().ok() {
            if *borrow.r_bias_px != r_bias_px {
                borrow.r_bias_px.set(r_bias_px);
            }
            if *borrow.r_scale_px != r_scale_px {
                borrow.r_scale_px.set(r_scale_px);
            }
        }
    }
    fn set_render_mode(&self, mode: super::RenderMode) {
        if let Some(borrow) = self.inner.try_borrow().ok() {
            let handle = borrow.render_mode.clone();
            if *handle != mode {
                handle.set(mode);
            }
        }
    }
    fn activations_handle(&self) -> Option<yew::UseStateHandle<Vec<f32>>> {
        self.inner.try_borrow().ok().map(|b| b.activations.clone())
    }
    fn muted_handle(&self) -> Option<yew::UseStateHandle<Vec<bool>>> {
        self.inner.try_borrow().ok().map(|b| b.muted.clone())
    }
}
