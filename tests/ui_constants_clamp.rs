// module-level tests only; no nested test modules needed

use pf_synth_preset_editor::ui_constants::{MIN_LEFT_PX, MAX_LEFT_FRACTION};

fn clamp_width(viewport_px: f64, desired: f64) -> f64 {
    let max_allowed = (viewport_px * MAX_LEFT_FRACTION).max(MIN_LEFT_PX + 1.0);
    desired.max(MIN_LEFT_PX).min(max_allowed)
}

#[test]
fn constants_expected_values() {
    assert_eq!(MIN_LEFT_PX, 360.0, "MIN_LEFT_PX drifted");
    assert!((MAX_LEFT_FRACTION - 0.5).abs() < f64::EPSILON, "MAX_LEFT_FRACTION drifted");
}

#[test]
fn clamp_respects_min_and_fraction() {
    assert_eq!(clamp_width(800.0, 100.0), MIN_LEFT_PX, "below min clamps to MIN_LEFT_PX");
    assert_eq!(clamp_width(800.0, 350.0), MIN_LEFT_PX, "below min snaps up to MIN_LEFT_PX");
    assert_eq!(clamp_width(800.0, 1000.0), 400.0, "above fraction clamps to half viewport");
}

#[test]
fn large_viewport_still_caps_at_half() {
    assert_eq!(clamp_width(3000.0, 2000.0), 1500.0);
    assert_eq!(clamp_width(3000.0, 1200.0), 1200.0);
}

#[test]
fn min_left_plus_one_behavior() {
    let vp = (MIN_LEFT_PX * 0.5).round(); // artificially tiny
    let clamped = clamp_width(vp, MIN_LEFT_PX + 50.0);
    assert!(clamped >= MIN_LEFT_PX, "never below min even with tiny viewport");
}
