//! Shared numeric formatting utilities.
//! Provides a compact float formatter used across UI components to ensure
//! consistent precision and trimming behavior.
//!
//! Policy:
//! - Default display precision max = 4 decimal places.
//! - Trailing zeros trimmed; trailing decimal point trimmed.
//! - Values rounded (standard nearest, ties to even via format! behavior).
//! - "-0" normalized to "0".
//! - NaN preserved as "NaN".
//! - Infinity preserved as "inf" / "-inf".
//!
//! Use `format_compact_f32` for UI display (activations grid, theta window, etc.).

pub const DISPLAY_PRECISION_MAX: usize = 4;

/// Format a f32 with up to DISPLAY_PRECISION_MAX decimals, trimming trailing zeros and any
/// trailing decimal point. Keeps sign except normalizes -0 to 0. Returns "NaN" for NaN.
pub fn format_compact_f32(v: f32) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v.is_sign_positive() { "inf".into() } else { "-inf".into() };
    }
    // Round using standard formatting first.
    let s = format!("{:.1$}", v, DISPLAY_PRECISION_MAX);
    // Trim trailing zeros.
    let trimmed = s.trim_end_matches('0');
    let trimmed = if trimmed.ends_with('.') { &trimmed[..trimmed.len() - 1] } else { trimmed };
    // Normalize -0 case.
    if trimmed == "-0" {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_zeros_and_dot() {
        assert_eq!(format_compact_f32(1.2300), "1.23");
        assert_eq!(format_compact_f32(5.0), "5");
        assert_eq!(format_compact_f32(5.1000), "5.1");
    }

    #[test]
    fn handles_negative_zero() {
        let neg_zero = -0.0f32;
        assert_eq!(format_compact_f32(neg_zero), "0");
    }

    #[test]
    fn preserves_nan_and_inf() {
        assert_eq!(format_compact_f32(f32::NAN), "NaN");
        assert_eq!(format_compact_f32(f32::INFINITY), "inf");
        assert_eq!(format_compact_f32(f32::NEG_INFINITY), "-inf");
    }

    #[test]
    fn rounds_and_limits_precision() {
        assert_eq!(format_compact_f32(0.123456), "0.1235"); // 4 decimals max
        assert_eq!(format_compact_f32(-0.123456), "-0.1235");
    }
}
