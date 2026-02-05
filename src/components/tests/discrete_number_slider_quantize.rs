use crate::components::discrete_number_slider::{percent_for_index, quantize_value};

#[test]
fn exact_division_round_trip() {
    let min = 0.0f64;
    let max = 1.0f64;
    let d_step = 4usize; // step = 0.25
    let step = (max - min) / d_step as f64;
    for i in 0..=d_step {
        let v = min + (i as f64) * step;
        let (idx, q) = quantize_value(v, min, max, d_step);
        assert_eq!(idx, i);
        assert!((q - v).abs() < 1e-12, "quantized differs: {} vs {}", q, v);
        let pct = percent_for_index(i, d_step);
        let expected_pct = (i as f32) / (d_step as f32) * 100.0;
        assert!((pct - expected_pct).abs() < 1e-6);
    }
}

#[test]
fn non_divisible_ranges() {
    let min = 0.0f64;
    let max = 1.0f64;
    let d_step = 3usize; // step ~= 0.333333
    let step = (max - min) / d_step as f64;
    let v = 0.6f64;
    let (idx, q) = quantize_value(v, min, max, d_step);
    // raw_index = 1.8 -> round -> 2
    assert_eq!(idx, 2usize);
    assert!((q - (min + 2.0 * step)).abs() < 1e-12);
    // epsilon check (step/4)
    let eps = step / 4.0;
    let around = q + eps * 0.1; // within quarter-step
    let (idx2, _q2) = quantize_value(around, min, max, d_step);
    assert_eq!(idx2, idx);
}

#[test]
fn out_of_range_clamps() {
    let min = 0.0f64;
    let max = 1.0f64;
    let d_step = 4usize;
    let (idx_low, q_low) = quantize_value(-10.0, min, max, d_step);
    assert_eq!(idx_low, 0);
    assert!((q_low - min).abs() < 1e-12);
    let (idx_high, q_high) = quantize_value(10.0, min, max, d_step);
    assert_eq!(idx_high, d_step);
    assert!((q_high - max).abs() < 1e-12);
}

#[test]
fn single_bucket_behavior() {
    let min = 2.0f64;
    let max = 2.0f64; // degenerate
    let (idx, q) = quantize_value(2.0, min, max, 10);
    assert_eq!(idx, 0);
    assert!((q - min).abs() < 1e-12);
    let (idx2, q2) = quantize_value(2.0, min, max, 1);
    assert_eq!(idx2, 0);
    assert!((q2 - min).abs() < 1e-12);
}
