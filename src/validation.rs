//! Validation helpers for PF Synth editor inputs.
//! Task 60: Theta domain validation & styling.
//!
//! Assumptions:
//! - Canonical Shadow Domain (SD) = 8 * pi (see `theta::sd_f32`). A full period spans [-SD, SD].
//! - Any real theta is allowed; for custom window bounds we only enforce min < max.
//! - Clamping to [-SD, SD] happens via `theta::normalize_custom_bounds` already; validation here
//!   focuses on structural correctness (ordering, parse errors) not numeric range membership.
//!
//! Policy:
//! - If min >= max -> error (MinGreaterEqualMax).
//! - If parse failed before reaching this function -> caller should pass None and treat as ParseError.
//! - Returns Ok(()) when strictly min < max.
use std::fmt;

/// Validation errors for theta domain inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    MinGreaterEqualMax,
    ParseError,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::MinGreaterEqualMax => write!(f, "Min must be less than Max"),
            ValidationError::ParseError => write!(f, "Invalid number"),
        }
    }
}

/// Validate theta domain bounds.
/// Caller provides parsed f32 values (or None if parse failed).
pub fn validate_theta_domain(minv: Option<f32>, maxv: Option<f32>) -> Result<(), ValidationError> {
    let minp = minv.ok_or(ValidationError::ParseError)?;
    let maxp = maxv.ok_or(ValidationError::ParseError)?;
    if minp >= maxp {
        return Err(ValidationError::MinGreaterEqualMax);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_equal() {
        assert_eq!(validate_theta_domain(Some(1.0), Some(1.0)), Err(ValidationError::MinGreaterEqualMax));
    }

    #[test]
    fn rejects_min_greater() {
        assert_eq!(validate_theta_domain(Some(2.0), Some(1.0)), Err(ValidationError::MinGreaterEqualMax));
    }

    #[test]
    fn rejects_parse_error() {
        assert_eq!(validate_theta_domain(None, Some(1.0)), Err(ValidationError::ParseError));
        assert_eq!(validate_theta_domain(Some(1.0), None), Err(ValidationError::ParseError));
    }

    #[test]
    fn accepts_strictly_increasing() {
        assert_eq!(validate_theta_domain(Some(-1.0), Some(1.0)), Ok(()));
    }
}
// Additional simple validation helpers (non-theta)

/// App-wide bounds for intensity C (copies/winding count).
pub const C_MIN: u32 = 1;
pub const C_MAX: u32 = 6;
const C_ERR: &str = "C must be in 1..=6";

/// Validate intensity C using app-wide bounds.
pub fn validate_c(c: u32) -> Result<u32, &'static str> {
    if c < C_MIN || c > C_MAX {
        Err(C_ERR)
    } else {
        Ok(c)
    }
}

/// Validate scale in pixels is finite and >= 12.0.
pub fn validate_scale_px(scale: f64) -> Result<f64, &'static str> {
    if scale.is_finite() && scale >= 12.0 {
        Ok(scale)
    } else {
        Err("Scale must be >= 12 px")
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;
    #[test]
    fn c_bounds() {
        assert_eq!(validate_c(C_MIN).unwrap(), C_MIN);
        assert!(validate_c(0).is_err());
        assert!(validate_c(C_MAX + 1).is_err());
        assert_eq!(validate_c(C_MAX).unwrap(), C_MAX);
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
