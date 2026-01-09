/// Centralized deterministic status strings for accessibility/live regions.
pub fn rendering_start() -> &'static str {
    "Rendering…"
}

pub fn render_complete_ms(ms: u32) -> String {
    // Stable format: "Render complete in {ms} ms."
    format!("Render complete in {} ms.", ms)
}
