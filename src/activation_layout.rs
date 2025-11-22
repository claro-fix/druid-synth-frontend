//! Pure helpers for activation grid layout & classification.
//! Deterministic, no side effects.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationState {
    Positive,
    Negative,
    Muted,
    Zero,
}

/// Classify value + muted flag into a state for CSS.
pub fn classify_state(value: f64, muted: bool) -> ActivationState {
    if muted {
        return ActivationState::Muted;
    }
    if value > 0.0 {
        ActivationState::Positive
    } else if value < 0.0 {
        ActivationState::Negative
    } else {
        ActivationState::Zero
    }
}

/// Format weight with fixed 3 decimal places (always show trailing zeros).
pub fn format_weight(value: f64) -> String {
    format!("{:.3}", value)
}

/// Compute page subset indices (exclusive end) for a given total length.
/// Returns (start,end) where end <= total.
pub fn page_subset(total: usize, page_index: usize, page_size: usize) -> (usize, usize) {
    let start = page_index.saturating_mul(page_size);
    let end = (start + page_size).min(total);
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_positive() {
        assert_eq!(classify_state(0.1, false), ActivationState::Positive);
    }
    #[test]
    fn classify_negative() {
        assert_eq!(classify_state(-0.1, false), ActivationState::Negative);
    }
    #[test]
    fn classify_zero() {
        assert_eq!(classify_state(0.0, false), ActivationState::Zero);
    }
    #[test]
    fn classify_muted_overrides() {
        assert_eq!(classify_state(-3.2, true), ActivationState::Muted);
    }

    #[test]
    fn format_fixed_decimals() {
        assert_eq!(format_weight(1.0), "1.000");
        assert_eq!(format_weight(-3.14159), "-3.142");
    }

    #[test]
    fn subset_basic() {
        assert_eq!(page_subset(10, 0, 6), (0, 6));
        assert_eq!(page_subset(10, 1, 6), (6, 10));
    }
    #[test]
    fn subset_clamps_end() {
        assert_eq!(page_subset(5, 0, 6), (0, 5));
    }
}
