//! Theta window presets and Shadow Domain helpers.
//! SD (Shadow Domain) magnitude is defined as SD = 8 * pi.

/// Compute Shadow Domain magnitude SD = 8 * pi as f64.
pub fn sd_f64() -> f64 {
    8.0_f64 * std::f64::consts::PI
}

/// SD as f32 convenience.
pub fn sd_f32() -> f32 {
    sd_f64() as f32
}

/// Match a theta range to a preset within an absolute tolerance `eps`.
/// Returns `ThetaWindow::Custom` when no preset matches.
pub fn match_theta_window(minv: f64, maxv: f64, eps: f64) -> ThetaWindow {
    let sd = sd_f64();
    let candidates: &[(ThetaWindow, (f64, f64))] = &[
        (ThetaWindow::HalfSdLeft, (-sd * 0.5, 0.0)),
        (ThetaWindow::HalfSdFull, (-sd * 0.5, sd * 0.5)),
        (ThetaWindow::HalfSdRight, (0.0, sd * 0.5)),
        (ThetaWindow::FullSdLeft, (-sd, 0.0)),
        (ThetaWindow::FullSdFull, (-sd, sd)),
        (ThetaWindow::FullSdRight, (0.0, sd)),
    ];
    for (mode, (a, b)) in candidates {
        if (minv - *a).abs() <= eps && (maxv - *b).abs() <= eps {
            return *mode;
        }
    }
    ThetaWindow::Custom
}

/// Theta window presets. Codes mirror SettingsPanel values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThetaWindow {
    HalfSdLeft,
    HalfSdFull, // centered half-range [-SD/2, SD/2]
    HalfSdRight,
    FullSdLeft,  // [-SD, 0]
    FullSdFull,  // [-SD, SD]
    FullSdRight, // [0, SD]
    Custom,
}

impl ThetaWindow {
    pub fn to_code(self) -> &'static str {
        match self {
            ThetaWindow::HalfSdLeft => "HalfSdLeft",
            ThetaWindow::HalfSdFull => "HalfSdFull",
            ThetaWindow::HalfSdRight => "HalfSdRight",
            ThetaWindow::FullSdLeft => "FullSdLeft",
            ThetaWindow::FullSdFull => "FullSdFull",
            ThetaWindow::FullSdRight => "FullSdRight",
            ThetaWindow::Custom => "Custom",
        }
    }
    pub fn from_code(s: &str) -> Self {
        match s {
            "HalfSdLeft" => Self::HalfSdLeft,
            "HalfSdFull" => Self::HalfSdFull,
            "HalfSdRight" => Self::HalfSdRight,
            "FullSdLeft" => Self::FullSdLeft,
            "FullSdFull" => Self::FullSdFull,
            "FullSdRight" => Self::FullSdRight,
            _ => Self::Custom,
        }
    }
}

/// Map a preset to a concrete [min, max] range. For Custom, the provided bounds are normalized.
pub fn preset_range(mode: ThetaWindow, custom_min: f32, custom_max: f32) -> (f32, f32) {
    let sd = sd_f32();
    match mode {
        ThetaWindow::FullSdFull => (-sd, sd),
        ThetaWindow::FullSdLeft => (-sd, 0.0),
        ThetaWindow::FullSdRight => (0.0, sd),
        ThetaWindow::HalfSdFull => (-sd * 0.5, sd * 0.5),
        // Corrected semantics: HalfSdLeft covers left half centered at zero => [-SD/2, 0]
        ThetaWindow::HalfSdLeft => (-sd * 0.5, 0.0),
        // HalfSdRight covers right half centered at zero => [0, SD/2]
        ThetaWindow::HalfSdRight => (0.0, sd * 0.5),
        ThetaWindow::Custom => normalize_custom_bounds(custom_min, custom_max).0,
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
    fn codes_roundtrip() {
        for m in [
            ThetaWindow::HalfSdLeft,
            ThetaWindow::HalfSdFull,
            ThetaWindow::HalfSdRight,
            ThetaWindow::FullSdLeft,
            ThetaWindow::FullSdFull,
            ThetaWindow::FullSdRight,
            ThetaWindow::Custom,
        ] {
            assert_eq!(ThetaWindow::from_code(m.to_code()), m);
        }
    }

    #[test]
    fn preset_mapping_respects_sd() {
        let sd = sd_f32();
        let (a, b) = preset_range(ThetaWindow::FullSdFull, 0.0, 0.0);
        assert!((a + sd).abs() < 1e-3 && (b - sd).abs() < 1e-3);
        let (a, b) = preset_range(ThetaWindow::HalfSdFull, 0.0, 0.0);
        assert!((a + sd * 0.5).abs() < 1e-3 && (b - sd * 0.5).abs() < 1e-3);
        let (a, b) = preset_range(ThetaWindow::HalfSdLeft, 0.0, 0.0);
        assert!((a + sd * 0.5).abs() < 1e-3 && (b - 0.0).abs() < 1e-3);
        let (a, b) = preset_range(ThetaWindow::HalfSdRight, 0.0, 0.0);
        assert!((a - 0.0).abs() < 1e-3 && (b - sd * 0.5).abs() < 1e-3);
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
        let sd = sd_f64();
        let eps = 1e-3;
        assert_eq!(match_theta_window(-sd, sd, eps), ThetaWindow::FullSdFull);
        assert_eq!(match_theta_window(-sd, 0.0, eps), ThetaWindow::FullSdLeft);
        assert_eq!(match_theta_window(0.0, sd, eps), ThetaWindow::FullSdRight);
        assert_eq!(match_theta_window(-sd * 0.5, sd * 0.5, eps), ThetaWindow::HalfSdFull);
        assert_eq!(match_theta_window(-sd * 0.5, 0.0, eps), ThetaWindow::HalfSdLeft);
        assert_eq!(match_theta_window(0.0, sd * 0.5, eps), ThetaWindow::HalfSdRight);
    }

    #[test]
    fn match_theta_window_tolerance() {
        let sd = sd_f64();
        let eps = 1e-3;
        assert_eq!(match_theta_window(-sd + 5e-4, sd - 4e-4, eps), ThetaWindow::FullSdFull);
        assert_eq!(match_theta_window(-sd * 0.5 - 8e-4, 0.0 + 9e-4, eps), ThetaWindow::HalfSdLeft);
    }

    #[test]
    fn match_theta_window_custom_when_no_match() {
        let eps = 1e-3;
        assert_eq!(match_theta_window(-1.0, 1.0, eps), ThetaWindow::Custom);
        assert_eq!(match_theta_window(10.0, -10.0, eps), ThetaWindow::Custom);
    }
}
