use pf_synth_preset_editor::granularity::{compute_breakpoints, snap};

#[test]
fn snap_value_just_below_midpoint_rounds_down() {
    let bp = compute_breakpoints(4); // 0,0.25,0.5,0.75,1
    let just_below_mid = 0.374_99_f32; // midpoint between 0.25 and 0.5 is 0.375
    let snapped = snap(just_below_mid, &bp);
    assert!((snapped - 0.25).abs() < 1e-6);
}

#[test]
fn snap_value_just_above_midpoint_rounds_up() {
    let bp = compute_breakpoints(4);
    let just_above_mid = 0.375_01_f32;
    let snapped = snap(just_above_mid, &bp);
    assert!((snapped - 0.5).abs() < 1e-6);
}

#[test]
fn snap_large_custom_behavior_reference_10000() {
    // Large preset N=10000 supports four decimal places.
    let bp = compute_breakpoints(10000);
    let v = 0.98765_f32; // random value
    let snapped = snap(v, &bp);
    let idx = (v * 10000.0).round() as usize; // tie-up logic
    let expected = bp[idx];
    assert!((snapped - expected).abs() < 1e-6);
}
