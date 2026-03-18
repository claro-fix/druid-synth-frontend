use pf_synth_backend::validation::validate_activations;
use pf_synth_backend::errors::ApiError;

#[test]
fn test_validate_activations_empty() {
    let result = validate_activations(&[]);
    assert!(matches!(result, Err(ApiError::InvalidActivationSet { .. })));
}

#[test]
fn test_validate_activations_all_zeros() {
    let result = validate_activations(&[0.0, 0.0, 0.0]);
    assert!(matches!(result, Err(ApiError::InvalidActivationSet { .. })));
}

#[test]
fn test_validate_activations_valid() {
    let result = validate_activations(&[1.0, 2.0, 3.0]);
    assert!(result.is_ok());
    let result = validate_activations(&[1.0, 0.0, 3.0]);
    assert!(result.is_ok());
}
