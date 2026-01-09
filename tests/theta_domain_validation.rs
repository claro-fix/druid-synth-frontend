use pf_synth_preset_editor::validation::{validate_theta_domain, ValidationError};

#[test]
fn min_greater_equal_max_rejected() {
    assert_eq!(validate_theta_domain(Some(1.0), Some(1.0)), Err(ValidationError::MinGreaterEqualMax));
    assert_eq!(validate_theta_domain(Some(2.0), Some(1.0)), Err(ValidationError::MinGreaterEqualMax));
}

#[test]
fn parse_error_rejected() {
    assert_eq!(validate_theta_domain(None, Some(0.0)), Err(ValidationError::ParseError));
    assert_eq!(validate_theta_domain(Some(0.0), None), Err(ValidationError::ParseError));
}

#[test]
fn valid_range_ok() {
    assert_eq!(validate_theta_domain(Some(-0.5), Some(0.5)), Ok(()));
}
