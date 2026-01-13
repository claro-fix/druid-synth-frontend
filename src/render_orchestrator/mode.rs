/// Render dispatch mode used by the orchestrator.
/// Progressive/bloom path removed; backend-only is the single mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMode {
    BackendOnly,
}

impl Default for RenderMode {
    fn default() -> Self {
        RenderMode::BackendOnly
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_render_mode_is_backend_only() {
        assert_eq!(RenderMode::default(), RenderMode::BackendOnly);
    }
}
