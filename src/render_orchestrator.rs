//! Deterministic render orchestration: facade module re-exporting split submodules.
//! This preserves the public API while organizing internals under `render_orchestrator/`.

mod core;
mod metrics;
mod clock;
mod globals;
mod service;
mod orchestrator;

// Public surface (unchanged paths for existing callers)
pub use core::{OrchestratorCore, OrchestratorMetrics, RenderTrigger, should_trigger};
pub use metrics::average_latency;
pub use clock::{Clock, RealClock};
pub use globals::{install_core_for_metrics, set_global_debounce_ms, global_metrics_snapshot, set_global_last_object_url, global_last_object_url};
pub use service::{Snapshot, OrchestratorService, OrchestratorContext, use_render_orchestrator, use_orchestrator_snapshot, OrchestratorServiceRc};
pub use orchestrator::RenderOrchestrator;
