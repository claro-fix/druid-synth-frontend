//! Pure validation helpers for user-facing parameters.
//! Policy: reject invalids (no clamping). Keep functions tiny and deterministic.

/// Validate intensity C is within [1, 12].
pub fn validate_c(c: u32) -> Result<u32, &'static str> {
    if (1..=12).contains(&c) { Ok(c) } else { Err("C must be in 1..=12") }
}

/// Validate scale in pixels is finite and >= 12.0.
pub fn validate_scale_px(scale: f64) -> Result<f64, &'static str> {
    if scale.is_finite() && scale >= 12.0 { Ok(scale) } else { Err("Scale must be e= 12 px") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_bounds() {
        assert_eq!(validate_c(1).unwrap(), 1);
        assert!(validate_c(0).is_err());
        assert!(validate_c(13).is_err());
        assert_eq!(validate_c(12).unwrap(), 12);
    }

    #[test]
    fn scale_rules() {
        assert!((validate_scale_px(12.0).unwrap() - 12.0).abs() < 1e-12);
        assert!(validate_scale_px(11.99).is_err());
        assert!(validate_scale_px(f64::NAN).is_err());
        assert!(validate_scale_px(f64::INFINITY).is_err());
        assert!((validate_scale_px(256.0).unwrap() - 256.0).abs() < 1e-12);
    }
}
