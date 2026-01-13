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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_render_mode_is_bloom() {
        assert_eq!(RenderMode::default(), RenderMode::WasmBloom);
    }

    #[test]
    fn backend_only_is_distinct_from_bloom() {
        assert_ne!(RenderMode::BackendOnly, RenderMode::WasmBloom);
    }
}
