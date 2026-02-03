//! Theta window presets and Shadow Domain helpers.
//! SD (Shadow Domain) magnitude is defined as SD = 8 * pi.

use crate::core::{domain_to_window, theta_preset_window, DomainMode, SD};
use crate::model::trace::TraceThetaPreset;

/// Compute Shadow Domain magnitude SD = 8 * pi as f64.
pub fn sd_f64() -> f64 {
    SD
}

/// SD as f32 convenience.
pub fn sd_f32() -> f32 {
    SD as f32
}

/// Default custom bounds used when no persisted values exist.
pub const DEFAULT_THETA_MIN: f32 = -(SD as f32);
pub const DEFAULT_THETA_MAX: f32 = SD as f32;

/// Canonical ordered presets A–H covering [-SD, SD] in 2π-wide bands.
pub const ALL_THETA_PRESETS: [TraceThetaPreset; 8] = [
    TraceThetaPreset::A,
    TraceThetaPreset::B,
    TraceThetaPreset::C,
    TraceThetaPreset::D,
    TraceThetaPreset::E,
    TraceThetaPreset::F,
    TraceThetaPreset::G,
    TraceThetaPreset::H,
];

/// Full preset catalog including extended named ranges.
pub const THETA_PRESET_CATALOG: [TraceThetaPreset; 15] = [
    TraceThetaPreset::A,
    TraceThetaPreset::B,
    TraceThetaPreset::C,
    TraceThetaPreset::D,
    TraceThetaPreset::E,
    TraceThetaPreset::F,
    TraceThetaPreset::G,
    TraceThetaPreset::H,
    TraceThetaPreset::Entire,
    TraceThetaPreset::Left,
    TraceThetaPreset::LeftOuter,
    TraceThetaPreset::LeftInner,
    TraceThetaPreset::Right,
    TraceThetaPreset::RightInner,
    TraceThetaPreset::RightOuter,
];

/// Default epsilon for preset range matching.
pub const PRESET_MATCH_EPS: f64 = 0.001;

/// Map a theta preset to its code string (A–H).
pub fn theta_preset_code(preset: TraceThetaPreset) -> &'static str {
    preset.code()
}

/// Parse a theta preset code (A–H). Returns None for unknown codes.
pub fn theta_preset_from_code(code: &str) -> Option<TraceThetaPreset> {
    TraceThetaPreset::from_code(code)
}

/// Match a theta range to one of the 8 presets within an absolute tolerance `eps`.
/// Returns `None` when no preset matches.
pub fn match_theta_window(minv: f64, maxv: f64, eps: f64) -> Option<TraceThetaPreset> {
    for preset in THETA_PRESET_CATALOG {
        let (a, b) = theta_preset_window(preset);
        if (minv - a).abs() <= eps && (maxv - b).abs() <= eps {
            return Some(preset);
        }
    }
    None
}

/// Decode a persisted code into a DomainMode, preserving custom bounds.
/// Legacy codes (Half/Full) are mapped to equivalent custom ranges.
pub fn domain_mode_from_code(code: &str, custom_min: f32, custom_max: f32) -> DomainMode {
    if let Some(p) = theta_preset_from_code(code) {
        return DomainMode::Preset { segment: p };
    }
    if let Some((minv, maxv)) = legacy_window_for_code(code) {
        return DomainMode::Custom { min: minv, max: maxv };
    }
    DomainMode::Custom { min: custom_min as f64, max: custom_max as f64 }
}

/// Encode a DomainMode to its persisted code representation.
pub fn domain_mode_to_code(mode: &DomainMode) -> String {
    match mode {
        DomainMode::Preset { segment } => theta_preset_code(*segment).to_string(),
        DomainMode::Custom { .. } => "Custom".into(),
    }
}

/// Resolve the effective window for a mode as f32 tuple.
pub fn effective_window(mode: &DomainMode) -> (f32, f32) {
    let (a, b) = domain_to_window(mode);
    (a as f32, b as f32)
}

fn legacy_window_for_code(code: &str) -> Option<(f64, f64)> {
    let sd = sd_f64();
    match code {
        "HalfSdLeft" => Some((-sd * 0.5, 0.0)),
        "HalfSdFull" => Some((-sd * 0.5, sd * 0.5)),
        "HalfSdRight" => Some((0.0, sd * 0.5)),
        "FullSdLeft" => Some((-sd, 0.0)),
        "FullSdFull" => Some((-sd, sd)),
        "FullSdRight" => Some((0.0, sd)),
        _ => None,
    }
}

/// Normalize custom bounds: swap if min>max and clamp to [-SD, SD].
/// Returns ((min, max), swapped, clamped).
pub fn normalize_custom_bounds(minv: f32, maxv: f32) -> ((f32, f32), bool, bool) {
    let sd = sd_f32();
    let mut a = minv;
    let mut b = maxv;
    let mut swapped = false;
    if a > b {
        std::mem::swap(&mut a, &mut b);
        swapped = true;
    }
    let mut clamped = false;
    let lo = -sd;
    let hi = sd;
    let ca = a.clamp(lo, hi);
    let cb = b.clamp(lo, hi);
    if ca != a || cb != b {
        clamped = true;
    }
    ((ca, cb), swapped, clamped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_roundtrip_full_catalog() {
        for preset in THETA_PRESET_CATALOG {
            assert_eq!(theta_preset_from_code(theta_preset_code(preset)), Some(preset));
        }
        assert_eq!(domain_mode_to_code(&DomainMode::Custom { min: -1.0, max: 1.0 }), "Custom");
    }

    #[test]
    fn preset_mapping_respects_sd_canonical() {
        let sd = sd_f64();
        for (idx, preset) in ALL_THETA_PRESETS.iter().enumerate() {
            let (minv, maxv) = theta_preset_window(*preset);
            let expected_min = -sd + (idx as f64) * (sd * 0.25);
            let expected_max = expected_min + sd * 0.25;
            assert!((minv - expected_min).abs() < 1e-9);
            assert!((maxv - expected_max).abs() < 1e-9);
        }
    }

    #[test]
    fn preset_mapping_respects_extended_ranges() {
        let sd = sd_f64();
        let cases = [
            (TraceThetaPreset::Entire, (-sd, sd)),
            (TraceThetaPreset::Left, (-sd, 0.0)),
            (TraceThetaPreset::LeftOuter, (-sd, -sd * 0.5)),
            (TraceThetaPreset::LeftInner, (-sd * 0.5, 0.0)),
            (TraceThetaPreset::Right, (0.0, sd)),
            (TraceThetaPreset::RightInner, (0.0, sd * 0.5)),
            (TraceThetaPreset::RightOuter, (sd * 0.5, sd)),
        ];
        for (preset, (emin, emax)) in cases {
            let (minv, maxv) = theta_preset_window(preset);
            assert!((minv - emin).abs() < 1e-9);
            assert!((maxv - emax).abs() < 1e-9);
        }
    }

    #[test]
    fn normalize_swaps_and_clamps() {
        let sd = sd_f32();
        let ((a, b), swapped, clamped) = normalize_custom_bounds(5.0, -5.0);
        assert!(swapped && !clamped);
        assert!(a <= b);
        let ((a2, b2), _s, c2) = normalize_custom_bounds(-10.0 * sd, 10.0 * sd);
        assert!(c2);
        assert!((a2 + sd).abs() < 1e-3 && (b2 - sd).abs() < 1e-3);
    }

    #[test]
    fn match_theta_window_canonical() {
        let eps = PRESET_MATCH_EPS;
        let sd = sd_f64();
        assert_eq!(match_theta_window(-sd, -sd + SD * 0.25, eps), Some(TraceThetaPreset::A));
        assert_eq!(match_theta_window(-sd + SD * 0.25, -sd + SD * 0.5, eps), Some(TraceThetaPreset::B));
        assert_eq!(match_theta_window(-sd + SD * 0.5, -sd + SD * 0.75, eps), Some(TraceThetaPreset::C));
        assert_eq!(match_theta_window(-sd + SD * 0.75, 0.0, eps), Some(TraceThetaPreset::D));
        assert_eq!(match_theta_window(0.0, SD * 0.25, eps), Some(TraceThetaPreset::E));
        assert_eq!(match_theta_window(SD * 0.25, SD * 0.5, eps), Some(TraceThetaPreset::F));
        assert_eq!(match_theta_window(SD * 0.5, SD * 0.75, eps), Some(TraceThetaPreset::G));
        assert_eq!(match_theta_window(SD * 0.75, SD, eps), Some(TraceThetaPreset::H));
    }

    #[test]
    fn match_theta_window_extended_matches() {
        let sd = sd_f64();
        let eps = PRESET_MATCH_EPS;
        assert_eq!(match_theta_window(-sd, sd, eps), Some(TraceThetaPreset::Entire));
        assert_eq!(match_theta_window(-sd, 0.0, eps), Some(TraceThetaPreset::Left));
        assert_eq!(match_theta_window(-sd, -sd * 0.5, eps), Some(TraceThetaPreset::LeftOuter));
        assert_eq!(match_theta_window(-sd * 0.5, 0.0, eps), Some(TraceThetaPreset::LeftInner));
        assert_eq!(match_theta_window(0.0, sd, eps), Some(TraceThetaPreset::Right));
        assert_eq!(match_theta_window(0.0, sd * 0.5, eps), Some(TraceThetaPreset::RightInner));
        assert_eq!(match_theta_window(sd * 0.5, sd, eps), Some(TraceThetaPreset::RightOuter));
    }

    #[test]
    fn match_theta_window_custom_when_no_match() {
        let eps = 1e-3;
        assert_eq!(match_theta_window(-1.0, 1.0, eps), None);
        assert_eq!(match_theta_window(10.0, -10.0, eps), None);
    }

    #[test]
    fn legacy_codes_map_to_custom_ranges() {
        let sd = sd_f64();
        let mode = domain_mode_from_code("FullSdFull", 0.0, 0.0);
        assert_eq!(domain_to_window(&mode), (-sd, sd));
        let mode = domain_mode_from_code("HalfSdLeft", 1.0, 2.0);
        assert_eq!(domain_to_window(&mode), (-sd * 0.5, 0.0));
    }
}
