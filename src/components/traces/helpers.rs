use crate::model::trace::{TraceState, TraceThetaPreset};
use crate::theta::PRESET_MATCH_EPS;
use south_north::canvas::CanvasEntry;

pub fn display_theta_preset(trace: &TraceState) -> TraceThetaPreset {
    if matches!(trace.theta_preset, TraceThetaPreset::Custom(_, _)) {
        return trace.theta_preset.clone();
    }
    match TraceThetaPreset::match_window(trace.theta_start, trace.theta_end, PRESET_MATCH_EPS) {
        Some(p) => p,
        None => trace.theta_preset.clone(),
    }
}

pub fn display_theta_preset_for_entry(entry: &CanvasEntry) -> TraceThetaPreset {
    match TraceThetaPreset::match_window(entry.theta.start, entry.theta.end, PRESET_MATCH_EPS) {
        Some(p) => p,
        None => TraceThetaPreset::Custom(entry.theta.start, entry.theta.end),
    }
}

pub fn trace_preset_window(preset: &TraceThetaPreset) -> Option<(f64, f64)> {
    preset.window()
}

pub fn trace_preset_label(preset: &TraceThetaPreset) -> &'static str {
    match preset {
        TraceThetaPreset::A => "A (-8pi,-6pi]",
        TraceThetaPreset::B => "B (-6pi,-4pi]",
        TraceThetaPreset::C => "C (-4pi,-2pi]",
        TraceThetaPreset::D => "D (-2pi,0]",
        TraceThetaPreset::E => "E [0,2pi]",
        TraceThetaPreset::F => "F [2pi,4pi]",
        TraceThetaPreset::G => "G [4pi,6pi]",
        TraceThetaPreset::H => "H [6pi,8pi]",
        TraceThetaPreset::Entire => "Entire [-8pi,8pi]",
        TraceThetaPreset::Left => "Left [-8pi,0)",
        TraceThetaPreset::LeftOuter => "LeftOuter [-8pi,-4pi)",
        TraceThetaPreset::LeftInner => "LeftInner [-4pi,0)",
        TraceThetaPreset::Right => "Right (0,8pi]",
        TraceThetaPreset::RightInner => "RightInner (0,4pi]",
        TraceThetaPreset::RightOuter => "RightOuter (4pi,8pi]",
        TraceThetaPreset::Custom(..) => "Custom",
    }
}

pub fn format_percent(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let p = v * 100.0;
    let eps = 1e-9;
    if (p - p.round()).abs() < eps {
        return format!("{}%", p.round() as i64);
    }
    if (p * 10.0 - (p * 10.0).round()).abs() < eps {
        return format!("{:.1}%", p);
    }
    format!("{:.3}%", p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_synth_shared::canvas_document::{CanvasDocument, DEFAULT_THETA_SAMPLES};
    use south_north::canvas::ThetaSpec;
    use south_north::math::SD;
    use south_north::pf_synth::core::PfSynthArgs;

    #[test]
    fn display_theta_preset_preserves_custom() {
        let mut trace = TraceState::default();
        trace.theta_preset = TraceThetaPreset::Custom(1.0, 2.0);
        trace.theta_start = 1.0;
        trace.theta_end = 2.0;
        let preset = display_theta_preset(&trace);
        assert!(matches!(preset, TraceThetaPreset::Custom(a, b) if (a, b) == (1.0, 2.0)));
    }

    #[test]
    fn display_theta_preset_canonizes_numeric_window() {
        let mut trace = TraceState::default();
        trace.theta_preset = TraceThetaPreset::H;
        trace.theta_start = -SD;
        trace.theta_end = SD;
        let preset = display_theta_preset(&trace);
        assert_eq!(preset, TraceThetaPreset::Entire);
    }

    #[test]
    fn display_theta_preset_for_entry_matches_window() {
        let args = PfSynthArgs { v: vec![1.0], l: None, c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 0.0, r_scale_px: 256.0 };
        let theta = ThetaSpec::path(-SD, 0.0, DEFAULT_THETA_SAMPLES);
        let doc = CanvasDocument::single_entry_with_theta(args, 512, theta);
        let entry = doc.entries.first().expect("entry");
        assert_eq!(display_theta_preset_for_entry(entry), TraceThetaPreset::Left);
    }

    #[test]
    fn trace_preset_window_and_label_match() {
        let window = trace_preset_window(&TraceThetaPreset::LeftOuter).expect("window");
        assert_eq!(window, (-SD, -SD * 0.5));
        assert_eq!(trace_preset_label(&TraceThetaPreset::LeftOuter), "LeftOuter [-8pi,-4pi)");
    }

    #[test]
    fn format_percent_rounds_expected() {
        assert_eq!(format_percent(0.12), "12%");
        assert_eq!(format_percent(0.125), "12.5%");
        assert_eq!(format_percent(0.1234), "12.340%");
        assert_eq!(format_percent(f64::NAN), "");
    }
}
