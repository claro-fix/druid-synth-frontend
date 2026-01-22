use crate::persistence::RenderTriggerPolicy;

fn policy_label(p: &RenderTriggerPolicy) -> &'static str {
    use RenderTriggerPolicy as P;
    match p {
        P::AutoOnChange => "Auto",
        P::AutoDebounced => "Debounced",
        P::AutoImmediate => "Immediate",
        P::Manual => "Manual",
    }
}

/// Format compact status line: "<width>x<height> px (render <min>) • <policy> • <debounce_ms> ms"
pub fn format_status_line(width_px: u32, height_px: u32, render_px: u32, policy: &RenderTriggerPolicy, debounce_ms: u32) -> String {
    format!("{}×{} px (render {}) • {} • {} ms", width_px, height_px, render_px, policy_label(policy), debounce_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::RenderTriggerPolicy as P;
    #[test]
    fn formats() {
        assert_eq!(format_status_line(1400, 1400, 1400, &P::AutoDebounced, 400), "1400×1400 px (render 1400) • Debounced • 400 ms");
        assert_eq!(format_status_line(1920, 1080, 1080, &P::Manual, 500), "1920×1080 px (render 1080) • Manual • 500 ms");
    }
}
