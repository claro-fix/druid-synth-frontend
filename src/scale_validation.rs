use thiserror::Error;

pub const SCALE_MIN: u32 = 12;
pub const SCALE_MAX: u32 = 5600;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScaleValidationError {
    #[error("empty input")]
    Empty,
    #[error("non-numeric input")]
    NonNumeric,
    #[error("out of range {0}..{1}")]
    OutOfRange(u32, u32),
}

pub fn validate_scale(input: &str, min: u32, max: u32) -> Result<u32, ScaleValidationError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ScaleValidationError::Empty);
    }
    let raw = trimmed.parse::<u32>().map_err(|_| ScaleValidationError::NonNumeric)?;
    if raw < min || raw > max {
        return Err(ScaleValidationError::OutOfRange(min, max));
    }
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_ok_bounds() {
        assert_eq!(validate_scale("12", SCALE_MIN, SCALE_MAX).unwrap(), 12);
        assert_eq!(validate_scale("5600", SCALE_MIN, SCALE_MAX).unwrap(), 5600);
    }
    #[test]
    fn validate_trim() {
        assert_eq!(validate_scale(" 1400 ", SCALE_MIN, SCALE_MAX).unwrap(), 1400);
    }
    #[test]
    fn validate_empty() {
        assert_eq!(validate_scale(" ", SCALE_MIN, SCALE_MAX).unwrap_err(), ScaleValidationError::Empty);
    }
    #[test]
    fn validate_non_numeric() {
        assert_eq!(validate_scale("abc", SCALE_MIN, SCALE_MAX).unwrap_err(), ScaleValidationError::NonNumeric);
    }
    #[test]
    fn validate_out_of_range_low() {
        assert_eq!(validate_scale("11", SCALE_MIN, SCALE_MAX).unwrap_err(), ScaleValidationError::OutOfRange(SCALE_MIN, SCALE_MAX));
    }
    #[test]
    fn validate_out_of_range_high() {
        assert_eq!(validate_scale("5601", SCALE_MIN, SCALE_MAX).unwrap_err(), ScaleValidationError::OutOfRange(SCALE_MIN, SCALE_MAX));
    }
}
