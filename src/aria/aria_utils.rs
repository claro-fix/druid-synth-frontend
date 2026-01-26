//! ARIA attribute helpers for PF Synth UI components.

/// Returns a role attribute value.
pub fn role(value: &str) -> (&'static str, String) {
    ("role", value.to_string())
}

/// Returns an aria-label attribute value.
pub fn aria_label(label: &str) -> (&'static str, String) {
    ("aria-label", label.to_string())
}

/// Returns an aria-live attribute value.
pub fn aria_live(live: &str) -> (&'static str, String) {
    ("aria-live", live.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role() {
        assert_eq!(role("button"), ("role", "button".to_string()));
        assert_eq!(role("dialog"), ("role", "dialog".to_string()));
        assert_eq!(role("status"), ("role", "status".to_string()));
    }

    #[test]
    fn test_aria_label() {
        assert_eq!(aria_label("Play"), ("aria-label", "Play".to_string()));
        assert_eq!(aria_label("") , ("aria-label", "".to_string()));
        assert_eq!(aria_label("Special: !@#"), ("aria-label", "Special: !@#".to_string()));
    }

    #[test]
    fn test_aria_live() {
        assert_eq!(aria_live("polite"), ("aria-live", "polite".to_string()));
        assert_eq!(aria_live("assertive"), ("aria-live", "assertive".to_string()));
        assert_eq!(aria_live("off"), ("aria-live", "off".to_string()));
    }
}
