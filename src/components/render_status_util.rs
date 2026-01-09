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

/// Format compact status line: "<size_px> px • <policy> • <debounce_ms> ms"
pub fn format_status_line(size_px: u32, policy: &RenderTriggerPolicy, debounce_ms: u32) -> String {
    format!("{} px • {} • {} ms", size_px, policy_label(policy), debounce_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::RenderTriggerPolicy as P;
    #[test]
    fn formats() {
        assert_eq!(format_status_line(1400, &P::AutoDebounced, 300), "1400 px • Debounced • 300 ms");
        assert_eq!(format_status_line(512, &P::Manual, 500), "512 px • Manual • 500 ms");
    }
}
