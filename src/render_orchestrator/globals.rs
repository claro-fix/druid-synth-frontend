use super::core::OrchestratorCore;

thread_local! {
    static CORE_PTR: std::cell::RefCell<Option<std::rc::Rc<std::cell::RefCell<OrchestratorCore>>>> = std::cell::RefCell::new(None);
    static LAST_OBJECT_URL: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
        static BLOOM_STATUS: std::cell::RefCell<Option<BloomStatus>> = std::cell::RefCell::new(None);
}

/// Progressive bloom status emitted by the worker path.
#[derive(Clone, Debug, PartialEq)]
pub struct BloomStatus {
    pub req_id: u64,
    pub pass: Option<u8>,
    pub complete: bool,
}

pub fn install_core_for_metrics(core: std::rc::Rc<std::cell::RefCell<OrchestratorCore>>) {
    CORE_PTR.with(|c| {
        *c.borrow_mut() = Some(core);
    });
}
pub fn set_global_debounce_ms(ms: u32) {
    CORE_PTR.with(|c| {
        if let Some(rc) = c.borrow().as_ref() {
            let mut core = rc.borrow_mut();
            core.debounce_ms = ms;
            #[cfg(target_arch = "wasm32")]
            let now = js_sys::Date::now() as u64;
            #[cfg(not(target_arch = "wasm32"))]
            let now = 0_u64;
            core.recompute_max_wait(now);
        }
    });
}
pub fn global_metrics_snapshot() -> Option<super::core::OrchestratorMetrics> {
    CORE_PTR.with(|c| c.borrow().as_ref().map(|rc| rc.borrow().metrics.clone()))
}
pub fn set_global_last_object_url(url: Option<String>) {
    LAST_OBJECT_URL.with(|c| {
        *c.borrow_mut() = url;
    });
}
pub fn global_last_object_url() -> Option<String> {
    LAST_OBJECT_URL.with(|c| c.borrow().clone())
}

pub fn set_bloom_status(status: Option<BloomStatus>) {
    BLOOM_STATUS.with(|s| {
        *s.borrow_mut() = status;
    });
}

pub fn global_bloom_status() -> Option<BloomStatus> {
    BLOOM_STATUS.with(|s| s.borrow().clone())
}
