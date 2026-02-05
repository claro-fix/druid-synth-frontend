//! Helpers for DiscreteNumberSlider component (quantization + positioning)
//!
//! These are pure functions used by the UI component. Kept minimal and well-tested.

/// Quantize a value into an index and quantized value using `d_step` subdivisions.
///
/// Rules (authoritative):
/// - If `d_step <= 1` or `max == min` -> single bucket: index=0, quantized=min.
/// - `step = (max - min) / d_step`
/// - `raw_index = (value - min) / step`
/// - `index = clamp(round(raw_index), 0, d_step)`
/// - `quantized = min + index * step`
pub fn quantize_value(value: f64, min: f64, max: f64, d_step: usize) -> (usize, f64) {
    if d_step <= 1 || (max - min).abs() <= std::f64::EPSILON {
        return (0usize, min);
    }
    let d_step_f = d_step as f64;
    let step = (max - min) / d_step_f;
    if !step.is_finite() || step == 0.0 {
        return (0usize, min);
    }
    let raw_index = (value - min) / step;
    let mut idx = raw_index.round();
    if !idx.is_finite() {
        idx = 0.0;
    }
    if idx < 0.0 {
        idx = 0.0;
    }
    if idx > d_step_f {
        idx = d_step_f;
    }
    let index = idx as usize;
    let quantized = min + (index as f64) * step;
    (index, quantized)
}

/// Percent position (0.0..100.0) for a given index in 0..=d_step.
pub fn percent_for_index(index: usize, d_step: usize) -> f32 {
    if d_step <= 1 {
        return 0.0_f32;
    }
    let steps = d_step as f32;
    let idx = index as f32;
    ((idx / steps) * 100.0).clamp(0.0, 100.0)
}
