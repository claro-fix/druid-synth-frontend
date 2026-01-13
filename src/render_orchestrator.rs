//! Deterministic render orchestration: facade module re-exporting split submodules.
//! This preserves the public API while organizing internals under `render_orchestrator/`.

mod clock;
mod core;
mod globals;
mod metrics;
mod mode;
mod orchestrator;
mod payload;
#[cfg(target_arch = "wasm32")]
mod preview_surface;
mod service;

// Public surface (unchanged paths for existing callers)
pub use core::{OrchestratorCore, OrchestratorMetrics, RenderTrigger, should_trigger};
pub use metrics::average_latency;
pub use clock::{Clock, RealClock};
pub use globals::{
    install_core_for_metrics, set_global_debounce_ms, global_metrics_snapshot, set_global_last_object_url, global_last_object_url, set_bloom_status,
    global_bloom_status, BloomStatus,
};
pub use service::{Snapshot, OrchestratorService, OrchestratorContext, use_render_orchestrator, use_orchestrator_snapshot, OrchestratorServiceRc};
pub use orchestrator::RenderOrchestrator;
pub use payload::{
    RenderPayload, apply_activations_and_visibility, assemble_payload, build_canvas_document, filter_visible_entries, hash_geometry, hash_render_payload,
    hash_style, params_from_document,
};
pub use mode::RenderMode;
