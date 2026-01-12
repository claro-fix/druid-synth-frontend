/// Render dispatch mode used by the orchestrator.
/// WasmBloom streams progressive frames first; BackendOnly skips the worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMode {
    WasmBloom,
    BackendOnly,
}

impl Default for RenderMode {
    fn default() -> Self {
        RenderMode::WasmBloom
    }
}
