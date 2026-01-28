use crate::errors::ApiError;
use std::borrow::Cow;

/// Validates activation values for preset operations.
/// Returns Ok(()) if valid, or an appropriate ApiError if invalid.
pub fn validate_activations(activations: &[f64]) -> Result<(), ApiError> {
    if activations.is_empty() || activations.iter().all(|&v| v == 0.0) {
        return Err(ApiError::InvalidActivationSet {
            message: Cow::Borrowed("Activation set cannot be empty or all zeros."),
        });
    }
    Ok(())
}
