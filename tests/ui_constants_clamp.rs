#[cfg(test)]
mod tests {
    use super::*;
}

use pf_synth_preset_editor::ui_constants::{MIN_LEFT_PX, MAX_LEFT_FRACTION};

/// Pure helper mirroring clamp logic (without DOM) for testing width decisions deterministically.
fn clamp_width(viewport_px: f64, desired: f64) -> f64 {
    let max_allowed = (viewport_px * MAX_LEFT_FRACTION).max(MIN_LEFT_PX + 1.0);
    desired.max(MIN_LEFT_PX).min(max_allowed)
}

#[test]
fn constants_expected_values() {
    assert_eq!(MIN_LEFT_PX, 304.0, "MIN_LEFT_PX drifted");
    assert!((MAX_LEFT_FRACTION - 0.5).abs() < f64::EPSILON, "MAX_LEFT_FRACTION drifted");
}

#[test]
fn clamp_respects_min_and_fraction() {
    // Small viewport: 800px → max_left = 400px (≥ MIN+1)
    assert_eq!(clamp_width(800.0, 100.0), MIN_LEFT_PX, "below min clamps to MIN_LEFT_PX");
    assert_eq!(clamp_width(800.0, 350.0), 350.0, "within range accepted");
    assert_eq!(clamp_width(800.0, 1000.0), 400.0, "above fraction clamps to half viewport");
}

#[test]
fn large_viewport_still_caps_at_half() {
    // Very large viewport 3000px → half = 1500px
    assert_eq!(clamp_width(3000.0, 2000.0), 1500.0);
    // Desired within range stays
    assert_eq!(clamp_width(3000.0, 1200.0), 1200.0);
}

#[test]
fn min_left_plus_one_behavior() {
    // Ensures when viewport extremely small such that half < MIN+1, we fallback to MIN+1.
    let vp = (MIN_LEFT_PX * 0.5).round(); // artificially tiny
    let clamped = clamp_width(vp, MIN_LEFT_PX + 50.0);
    assert!(clamped >= MIN_LEFT_PX, "never below min even with tiny viewport");
}