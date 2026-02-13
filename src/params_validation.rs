//! Parameter validation helpers for scale (px) and intensity C.

/// Validate render scale in pixels. Allowed inclusive range: [12, 5600].
pub fn validate_scale_px(px: u32) -> Result<u32, &'static str> {
    if (12..=5600).contains(&px) {
        Ok(px)
    } else {
        Err("scale_px must be in [12,5600]")
    }
}

/// Re-export Intensity C validation and bounds.
pub use crate::validation::{validate_c, C_MAX, C_MIN};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_scale_ok_bounds_and_mid() {
        assert_eq!(validate_scale_px(12).unwrap(), 12);
        assert_eq!(validate_scale_px(5600).unwrap(), 5600);
        assert_eq!(validate_scale_px(1400).unwrap(), 1400);
    }

    #[test]
    fn validate_scale_err_out_of_range() {
        assert!(validate_scale_px(11).is_err());
        assert!(validate_scale_px(5601).is_err());
    }

    #[test]
    fn validate_c_ok_range() {
        for c in C_MIN..=C_MAX {
            assert_eq!(validate_c(c).unwrap(), c);
        }
    }

    #[test]
    fn validate_c_err_out_of_range() {
        assert!(validate_c(0).is_err());
        assert!(validate_c(C_MAX + 1).is_err());
    }
}
