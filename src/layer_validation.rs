//! Validation helpers for layer inspector numeric fields.

/// Evolution/Yarn parameters must be non-negative.
pub fn validate_non_negative(label: &str, value: f64) -> Result<f64, String> {
    if value >= 0.0 {
        Ok(value)
    } else {
        Err(format!("{} must be >= 0", label))
    }
}

/// Theta domain must preserve ordering (start < end).
pub fn validate_theta_range(start: f64, end: f64) -> Result<(f64, f64), String> {
    if start < end {
        Ok((start, end))
    } else {
        Err("theta start must be < end".into())
    }
}

/// Stroke width must be strictly positive.
pub fn validate_stroke_width(width: f32) -> Result<f32, String> {
    if width > 0.0 {
        Ok(width)
    } else {
        Err("stroke width must be > 0".into())
    }
}

/// Radial scale must be strictly positive.
pub fn validate_r_scale_px(scale: f64) -> Result<f64, String> {
    if scale > 0.0 {
        Ok(scale)
    } else {
        Err("scale must be > 0".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evol_and_yarn_allow_zero_and_positive() {
        assert!(validate_non_negative("yarn", 0.0).is_ok());
        assert!(validate_non_negative("evolution", 0.5).is_ok());
    }

    #[test]
    fn evol_and_yarn_reject_negative() {
        assert!(validate_non_negative("yarn", -0.01).is_err());
        assert!(validate_non_negative("evolution", -1.0).is_err());
    }

    #[test]
    fn theta_range_requires_ordering() {
        assert!(validate_theta_range(-1.0, 1.0).is_ok());
        assert!(validate_theta_range(0.5, 0.5).is_err());
        assert!(validate_theta_range(2.0, -2.0).is_err());
    }

    #[test]
    fn stroke_width_and_scale_require_positive() {
        assert!(validate_stroke_width(0.1).is_ok());
        assert!(validate_stroke_width(0.0).is_err());
        assert!(validate_r_scale_px(1.0).is_ok());
        assert!(validate_r_scale_px(0.0).is_err());
    }
}
