// Facade: re-export cohesive core submodules
pub mod render_size;
pub mod params;
pub mod domain;
pub mod skeleton;
pub mod units;
pub mod payloads;

pub use render_size::RenderSize;
pub use params::{Params, build_params_from_v};
pub use domain::{SD, DomainMode, domain_to_window};
pub use skeleton::StructuralSkeleton;
pub use units::{Unit, ThetaSlice, Scope, View};
pub use payloads::{render_request_payload, render_request_params_payload, request_params_hash_hex, next_delay_ms};

use serde::{Serialize, Deserialize};
use pf_synth_shared::PfSynthPreset;

// Deprecated cache key & filename helpers removed; request_params_hash_hex is the single authoritative hash.

// request payload builders moved to payloads module

// New: params-path payload. Build PfSynthArgs-like object from V and size.
// Params moved

/// Exact parameter set used by backend test render_halves.rs for like-for-like comparisons.
pub fn test_parity_params() -> (Params, u32) {
    let size_px = 900u32;
    (
        Params { v: vec![0.0, 1.0, 1.0], c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 1.0, r_scale_px: 100.0, theta_domain: SD },
        size_px,
    )
}
// SD moved

// ───────────────────────────────────────────────────────────────────────────────
// Test-only helpers to mirror historical defaults when tests need a value.
#[cfg(test)]
pub const DEFAULT_R_SCALE_FRACTION: f64 = 0.42;
#[cfg(test)]
#[inline]
pub fn default_r_scale_for_size(size_px: u32) -> f64 {
    (size_px as f64) * DEFAULT_R_SCALE_FRACTION
}

// DomainMode moved

// domain_to_window moved

// render_request_params_payload moved

/// Convenience: Build params payload and include an explicit theta window at the root.
/// This mirrors the backend contract which expects `theta_min`/`theta_max` outside `params`.
// Deprecated window variant removed; callers construct explicit JSON when theta window is needed.

// ───────────────────────────────────────────────────────────────────────────────
// Structural/Snapshot frames (spec-level types)
//
// These types separate the persistent, structure-only shape of a preset
// (which influences topology and cache identity) from a concrete render
// snapshot which binds exact floating V values and a view.

// StructuralSkeleton now lives in `core/skeleton.rs` and is re-exported above.

// Unit moved

// ThetaSlice moved

/// Optional Cartesian view scope to “zoom/crop” post-polar composition.
// Scope moved

/// View parameters for a concrete render.
///
/// Fields
/// - r_bias: additive radius bias (units in `unit`). Helps avoid degenerate r at origin.
/// - r_scale: multiplicative radius scale (units in `unit`). Controls overall size.
/// - slice: [theta_min, theta_max] in radians (Shadow Domain). No clamping is applied.
/// - unit: measurement unit for r_bias/r_scale; currently only Pixels.
/// - scope: optional Cartesian scale/offset (when set, consumers may crop/zoom).
// View moved

// View impl moved

/// Snapshot frame: a concrete, fully-specified render state.
///
/// This combines exact floating V values (order-preserving) with the invariant
/// parameters and a concrete view, making it sufficient to request a
/// deterministic raster from the backend.
///
/// Fields
/// - v: exact activations as f64 (converted from original f32 when needed).
/// - c: winding/copies factor.
/// - y_alpha, y_beta: yarn parameters.
/// - e_alpha, e_beta: evolution parameters.
/// - view: radius bias/scale and theta slice, with unit Px.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Exact activations; signs and ordering preserved.
    pub v: Vec<f64>,
    /// copies/winding count (integral, >= 1 typical)
    pub c: u32,
    /// yarn alpha (dimensionless)
    pub y_alpha: f64,
    /// yarn beta (dimensionless)
    pub y_beta: f64,
    /// evolution alpha (dimensionless)
    pub e_alpha: f64,
    /// evolution beta (dimensionless)
    pub e_beta: f64,
    /// View: radius policy + theta slice, units, and optional scope
    pub view: View,
}

impl Snapshot {
    /// Create a new `Snapshot` from exact f64 activations and a View.
    pub fn new(v: Vec<f64>, c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64, view: View) -> Self {
        Self { v, c, y_alpha, y_beta, e_alpha, e_beta, view }
    }

    /// Convenience: build from f32 activations, converting to f64 exactly.
    pub fn from_f32(v: &[f32], c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64, view: View) -> Self {
        let vf: Vec<f64> = v.iter().map(|&x| x as f64).collect();
        Self { v: vf, c, y_alpha, y_beta, e_alpha, e_beta, view }
    }

    // Note: no convenience constructor; callers must pass an explicit View.

    /// Validate r_bias >= 0.0 (r_bias is user-editable; zero allowed). Returns true if valid.
    pub fn r_bias_valid(&self) -> bool {
        self.view.r_bias >= 0.0
    }
}

/// Map float activations (including negatives) with muted flags into a boolean presence vector.
/// Rule: presence = (not muted) && (value != 0.0). Trailing falses are trimmed for canonical form.
// Binary activation mapping removed (unused in active UI path).

/// Apply mute mask to activations: muted entries become 0.0f32; others preserved verbatim
/// (including sign and fractional part). Length is min(values.len(), muted.len()).
pub fn apply_mute(values: &[f32], muted: &[bool]) -> Vec<f32> {
    let n = values.len().min(muted.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if muted[i] { 0.0 } else { values[i] });
    }
    out
}

/// Backend is mute-agnostic; muted activations are zeroed client-side prior to hashing or payload construction.

/// Return a cloned preset with its activation replaced by Binary presence and expected_l_len updated.
// Deprecated binary activation replacement helper removed.

// request_params_hash_hex moved

/// Cache key that incorporates both the preset structural hash and the exact V values hash.
// Deprecated combined cache key with V removed.

// Viewport state for pan/zoom
// ViewState retained in dedicated view.rs; duplicate definition removed.

// next_delay_ms moved

#[cfg(test)]
mod tests {
    use super::*;
    use pf_synth_shared::PfSynthPreset;
    fn base_preset() -> PfSynthPreset {
        PfSynthPreset {
            label: Some("Untitled".into()),
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
            evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: 8,
            version: 1,
        }
    }

    #[test]
    fn payload_shape() {
        let p = base_preset();
        let v = render_request_payload(&p, RenderSize::Px512, true, None);
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("preset"));
        assert_eq!(obj.get("size_px").unwrap().as_u64().unwrap(), 512u64);
        assert_eq!(obj.get("include_label").unwrap().as_bool().unwrap(), true);
    }

    #[test]
    fn retry_strategy() {
        assert_eq!(next_delay_ms(0), 500);
        assert_eq!(next_delay_ms(1), 1000);
        assert_eq!(next_delay_ms(2), 2000);
        assert_eq!(next_delay_ms(3), 4000);
        assert_eq!(next_delay_ms(4), 8000);
        assert_eq!(next_delay_ms(5), 8000);
    }

    #[test]
    fn payload_includes_v_values_and_preserves_sign() {
        let p = base_preset();
        let vv = vec![0.0, -1.25, 3.5];
        let val = render_request_payload(&p, RenderSize::Px512, false, Some(&vv));
        let obj = val.as_object().unwrap();
        let arr = obj.get("v_values").unwrap().as_array().unwrap();
        assert_eq!(arr.len(), 3);
        assert!(arr[1].as_f64().unwrap() < 0.0);
        assert!(arr[2].as_f64().unwrap() > 3.0);
    }

    #[test]
    fn params_payload_shape_and_scale_mapping() {
        let vals = vec![0.0_f32, -1.0, 2.5];
        let explicit_scale = 777.7;
        let explicit_bias = 5.5;
        let params = build_params_from_v(&vals, explicit_bias, explicit_scale);
        assert_eq!(params.v, vec![0.0, -1.0, 2.5]);
        assert!((params.r_scale_px - explicit_scale).abs() < 1e-9);
        let json = render_request_params_payload(&params, 1400);
        let obj = json.as_object().unwrap();
        assert!(obj.get("include_label").is_none());
        let p = obj.get("params").unwrap().as_object().unwrap();
        assert!((p.get("r_scale_px").unwrap().as_f64().unwrap() - explicit_scale).abs() < 1e-9);
        assert!((p.get("r_bias_px").unwrap().as_f64().unwrap() - explicit_bias).abs() < 1e-9);
        assert_eq!(obj.get("size_px").unwrap().as_u64().unwrap(), 1400);
    }

    #[test]
    fn domain_mode_to_window_mapping() {
        let sd = SD;
        assert_eq!(domain_to_window(&DomainMode::HalfSdLeft), (-sd * 0.5, 0.0));
        assert_eq!(domain_to_window(&DomainMode::HalfSdFull), (-sd * 0.5, sd * 0.5));
        assert_eq!(domain_to_window(&DomainMode::HalfSdRight), (0.0, sd * 0.5));
        assert_eq!(domain_to_window(&DomainMode::FullSdLeft), (-sd, 0.0));
        assert_eq!(domain_to_window(&DomainMode::FullSdFull), (-sd, sd));
        assert_eq!(domain_to_window(&DomainMode::FullSdRight), (0.0, sd));
        assert_eq!(domain_to_window(&DomainMode::Custom { min: -1.0, max: 2.0 }), (-1.0, 2.0));
    }

    #[test]
    fn inches_to_px_conversion() {
        let w_in = View::inches(0.5, 2.0, -0.1, 0.1);
        let w_px = w_in.to_px(300.0);
        assert_eq!(w_px.unit, Unit::Px);
        assert!((w_px.r_bias - 150.0).abs() < 1e-12);
        assert!((w_px.r_scale - 600.0).abs() < 1e-12);
        assert!((w_px.slice.0 + 0.1).abs() < 1e-12);
        assert!((w_px.slice.1 - 0.1).abs() < 1e-12);
    }

    #[test]
    fn apply_mute_zeroes_only_muted() {
        let v = vec![0.0_f32, -1.25, 3.5, 2.0];
        let m = vec![false, true, false, true];
        let e = apply_mute(&v, &m);
        assert_eq!(e, vec![0.0, 0.0, 3.5, 0.0]);
    }

    #[test]
    fn hash_changes_with_window_and_params() {
        let p = base_preset();
        let size = RenderSize::Px700;
        let v1 = vec![0.0_f32, 1.0, 0.0];
        let v2 = vec![0.0_f32, 2.0, 0.0];
        let params = build_params_from_v(&v1, 3.0, 456.0);
        let h1 = request_params_hash_hex(&p, size, false, &v1, -1.0, 1.0, params.r_bias_px, params.r_scale_px).unwrap();
        // Change theta window
        let h2 = request_params_hash_hex(&p, size, false, &v1, -0.5, 0.5, params.r_bias_px, params.r_scale_px).unwrap();
        assert_ne!(h1, h2);
        // Change v values
        let h3 = request_params_hash_hex(&p, size, false, &v2, -1.0, 1.0, params.r_bias_px, params.r_scale_px).unwrap();
        assert_ne!(h1, h3);
        // Change bias/scale
        let h4 = request_params_hash_hex(&p, size, false, &v1, -1.0, 1.0, params.r_bias_px + 1.0, params.r_scale_px).unwrap();
        let h5 = request_params_hash_hex(&p, size, false, &v1, -1.0, 1.0, params.r_bias_px, params.r_scale_px + 10.0).unwrap();
        assert_ne!(h1, h4);
        assert_ne!(h1, h5);
        // Change size or label flag
        let h6 = request_params_hash_hex(&p, RenderSize::Px512, false, &v1, -1.0, 1.0, params.r_bias_px, params.r_scale_px).unwrap();
        let h7 = request_params_hash_hex(&p, size, true, &v1, -1.0, 1.0, params.r_bias_px, params.r_scale_px).unwrap();
        assert_ne!(h1, h6);
        assert_ne!(h1, h7);
    }

    // ────────────────────────────────────────────────────────────────────────────
    // unit_validator / unit_rectifier coverage

    #[test]
    fn validator_true_for_all_in_range() {
        let sk = StructuralSkeleton::new(vec![true], 1, 0.0, 0.5, 0.999_999, 0.25);
        assert!(sk.unit_validator());
    }

    #[test]
    fn validator_false_for_exact_one() {
        let sk = StructuralSkeleton::new(vec![], 1, 1.0, 0.0, 0.0, 0.0);
        assert!(!sk.unit_validator());
    }

    #[test]
    fn validator_false_for_negative() {
        let sk = StructuralSkeleton::new(vec![], 1, -0.2, 0.3, 0.4, 0.5);
        assert!(!sk.unit_validator());
    }

    #[test]
    fn rectifier_wraps_negative_and_greater_equal_one() {
        let sk = StructuralSkeleton::new(vec![false; 2], 2, -0.25, 1.75, 2.2, -3.4);
        let r = sk.unit_rectifier();
        // rem_euclid behavior examples:
        // -0.25 -> 0.75
        // 1.75 -> 0.75
        // 2.2  -> 0.2
        // -3.4 -> (-3.4 % 1 + 1) % 1 = 0.6
        assert!((r.y_alpha - 0.75).abs() < 1e-12);
        assert!((r.y_beta - 0.75).abs() < 1e-12);
        assert!((r.e_alpha - 0.2).abs() < 1e-12);
        assert!((r.e_beta - 0.6).abs() < 1e-12);
        assert!(r.unit_validator());
    }

    #[test]
    fn rectifier_preserves_non_finite() {
        let sk = StructuralSkeleton::new(vec![], 1, f64::NAN, f64::INFINITY, -f64::INFINITY, 0.2);
        let r = sk.unit_rectifier();
        assert!(r.y_alpha.is_nan());
        assert!(r.y_beta.is_infinite() && r.y_beta.is_sign_positive());
        assert!(r.e_alpha.is_infinite() && r.e_alpha.is_sign_negative());
        // 0.2 finite remains unchanged because already unit
        assert!((r.e_beta - 0.2).abs() < 1e-12);
        // Validator must fail due to non-finite values
        assert!(!r.unit_validator());
    }

    #[test]
    fn rectifier_idempotent_on_already_unit_values() {
        let sk = StructuralSkeleton::new(vec![true, true], 3, 0.0, 0.5, 0.75, 0.25);
        let r1 = sk.unit_rectifier();
        let r2 = r1.unit_rectifier();
        assert_eq!(r1.y_alpha, r2.y_alpha);
        assert_eq!(r1.y_beta, r2.y_beta);
        assert_eq!(r1.e_alpha, r2.e_alpha);
        assert_eq!(r1.e_beta, r2.e_beta);
    }

    #[test]
    fn snapshot_r_bias_validator() {
        let s_ok = Snapshot::new(vec![1.0], 1, 1.0, 1.0, 1.0, 1.0, View::px(1.0, default_r_scale_for_size(512), -1.0, 1.0));
        assert!(s_ok.r_bias_valid());
        let mut s_bad = s_ok.clone();
        s_bad.view.r_bias = -0.001;
        assert!(!s_bad.r_bias_valid());
        let mut s_zero = s_ok.clone();
        s_zero.view.r_bias = 0.0;
        assert!(s_zero.r_bias_valid());
    }

    #[test]
    fn snapshot_json_roundtrip() {
        let snap = Snapshot::new(vec![0.0, 1.0, -2.5], 1, 1.0, 1.0, 1.0, 1.0, View::px(1.0, 100.0, -0.5, 0.75));
        let j = serde_json::to_value(&snap).expect("serialize snapshot");
        // spot-check fields
        let o = j.as_object().unwrap();
        assert_eq!(o.get("c").unwrap().as_u64().unwrap(), 1);
        let w = o.get("view").unwrap().as_object().unwrap();
        assert_eq!(w.get("unit").unwrap().as_str().unwrap(), "Px");
        assert!((w.get("r_bias").unwrap().as_f64().unwrap() - 1.0).abs() < 1e-12);
        // roundtrip
        let dec: Snapshot = serde_json::from_value(j).expect("deserialize snapshot");
        assert_eq!(dec, snap);
    }

    #[test]
    fn default_r_scale_helper_consistency() {
        // Fraction should apply uniformly across sizes
        let s1 = default_r_scale_for_size(512);
        let s2 = default_r_scale_for_size(1400);
        assert!((s1 - 512.0 * DEFAULT_R_SCALE_FRACTION).abs() < 1e-12);
        assert!((s2 - 1400.0 * DEFAULT_R_SCALE_FRACTION).abs() < 1e-12);
        // Snapshot constructor for size should match helper
        let snap = Snapshot::new(vec![1.0, 0.0], 1, 1.0, 1.0, 1.0, 1.0, View::px(1.0, default_r_scale_for_size(1400), -0.5, 0.5));
        assert!((snap.view.r_scale - s2).abs() < 1e-12);
    }

    #[test]
    fn scope_serde_and_to_px_conversion() {
        let mut v = View::inches(0.25, 2.0, -0.2, 0.3);
        v.scope = Some(Scope { cartesian_scale_x: 1.0, cartesian_scale_y: 0.5, cartesian_offset_x: 0.1, cartesian_offset_y: -0.2 });
        let j = serde_json::to_value(&v).unwrap();
        let back: View = serde_json::from_value(j).unwrap();
        assert_eq!(back.unit, Unit::Inches);
        assert!(back.scope.is_some());
        let px = back.to_px(200.0);
        assert_eq!(px.unit, Unit::Px);
        let s = px.scope.unwrap();
        assert!((s.cartesian_scale_x - 200.0).abs() < 1e-9);
        assert!((s.cartesian_scale_y - 100.0).abs() < 1e-9);
        assert!((s.cartesian_offset_x - 20.0).abs() < 1e-9);
        assert!((s.cartesian_offset_y + 40.0).abs() < 1e-9);
    }
}
