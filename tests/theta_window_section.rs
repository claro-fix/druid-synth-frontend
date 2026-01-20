use pf_synth_preset_editor::theta;

#[test]
fn normalize_custom_bounds_swap_and_clamp() {
    let sd = theta::sd_f32();
    let ((a, b), swapped, clamped) = theta::normalize_custom_bounds(5.0, -5.0);
    assert!(swapped);
    assert!(!clamped, "Values within SD should not clamp");
    assert!(a <= b);
    let ((c, d), _s2, clamped2) = theta::normalize_custom_bounds(-10.0 * sd, 10.0 * sd);
    assert!(clamped2);
    assert!((c + sd).abs() < 1e-3 && (d - sd).abs() < 1e-3);
}
