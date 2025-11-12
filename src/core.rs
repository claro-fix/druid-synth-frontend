use pf_synth_shared::{canonical_hash_hex, PfSynthPreset, Activation};
use serde::{Serialize, Deserialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RenderSize {
    Px512,
    Px700,
    Px1400,
    Px2100,
    Px2800,
    Px5600,
}

impl RenderSize {
    pub fn pixels(&self) -> u32 {
        match self {
            RenderSize::Px512 => 512,
            RenderSize::Px700 => 700,
            RenderSize::Px1400 => 1400,
            RenderSize::Px2100 => 2100,
            RenderSize::Px2800 => 2800,
            RenderSize::Px5600 => 5600,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            RenderSize::Px512 => "512",
            RenderSize::Px700 => "700",
            RenderSize::Px1400 => "1400",
            RenderSize::Px2100 => "2100",
            RenderSize::Px2800 => "2800",
            RenderSize::Px5600 => "5600",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub hash: String,
    pub size: u32,
    pub include_label: bool,
}

pub fn derive_cache_key(preset: &PfSynthPreset, size: RenderSize, include_label: bool) -> Result<CacheKey, String> {
    let hash = canonical_hash_hex(preset).map_err(|e| e.to_string())?;
    Ok(CacheKey { hash, size: size.pixels(), include_label })
}

pub fn render_filename(preset_name: &str, hash: &str, size: RenderSize) -> String {
    format!("{}-{}-{}.png", preset_name, hash, size.pixels())
}

// Legacy: preset-path payload (kept for compatibility in some calls)
pub fn render_request_payload(preset: &PfSynthPreset, size: RenderSize, include_label: bool, v_values: Option<&[f32]>) -> serde_json::Value {
    let mut obj = serde_json::json!({
        "preset": preset,
        "size_px": size.pixels(),
        "include_label": include_label,
    });
    if let Some(v) = v_values {
        // Preserve exact floats including negatives; serialize as f32 numbers
        let arr: Vec<serde_json::Value> =
            v.iter().map(|&x| serde_json::Value::Number(serde_json::Number::from_f64(x as f64).unwrap_or(serde_json::Number::from(0)))).collect();
        if let Some(m) = obj.as_object_mut() {
            m.insert("v_values".into(), serde_json::Value::Array(arr));
        }
    }
    obj
}

// New: params-path payload. Build PfSynthArgs-like object from V and size.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params {
    pub v: Vec<f64>,
    pub c: u32,
    pub y_alpha: f64,
    pub y_beta: f64,
    pub e_alpha: f64,
    pub e_beta: f64,
    pub r_bias_px: f64,
    pub r_scale_px: f64,
    // Theta domain half-width in radians; actual range is [-theta_domain, theta_domain].
    pub theta_domain: f64,
}

/// Build params from V values with explicit radius bias and scale. No implicit defaults.
pub fn build_params_from_v(v_values: &[f32], r_bias_px: f64, r_scale_px: f64) -> Params {
    Params {
        v: v_values.iter().map(|&x| x as f64).collect(),
        c: 1,
        y_alpha: 1.0,
        y_beta: 1.0,
        e_alpha: 1.0,
        e_beta: 1.0,
        r_bias_px,
        r_scale_px,
        theta_domain: SD,
    }
}

/// Exact parameter set used by backend test render_halves.rs for like-for-like comparisons.
pub fn test_parity_params() -> (Params, u32) {
    let size_px = 900u32;
    (
        Params { v: vec![0.0, 1.0, 1.0], c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 1.0, r_scale_px: 100.0, theta_domain: SD },
        size_px,
    )
}

pub const SD: f64 = 2.0 * std::f64::consts::PI * std::f64::consts::PI * std::f64::consts::PI;

// ───────────────────────────────────────────────────────────────────────────────
// Test-only helpers to mirror historical defaults when tests need a value.
#[cfg(test)]
pub const DEFAULT_R_SCALE_FRACTION: f64 = 0.42;
#[cfg(test)]
#[inline]
pub fn default_r_scale_for_size(size_px: u32) -> f64 {
    (size_px as f64) * DEFAULT_R_SCALE_FRACTION
}

// Explicit theta window selection modes. Custom carries raw min/max with no clamping.
#[derive(Clone, Debug, PartialEq)]
pub enum DomainMode {
    HalfSdLeft,
    HalfSdFull,
    HalfSdRight,
    FullSdLeft,
    FullSdFull,
    FullSdRight,
    Custom { min: f64, max: f64 },
}

/// Map a DomainMode to a (theta_min, theta_max) pair.
/// Policy: no clamping; values returned verbatim.
pub fn domain_to_window(mode: &DomainMode) -> (f64, f64) {
    let sd = SD;
    match mode {
        DomainMode::HalfSdLeft => (-sd * 0.5, 0.0),
        DomainMode::HalfSdFull => (-sd * 0.5, sd * 0.5),
        DomainMode::HalfSdRight => (0.0, sd * 0.5),
        DomainMode::FullSdLeft => (-sd, 0.0),
        DomainMode::FullSdFull => (-sd, sd),
        DomainMode::FullSdRight => (0.0, sd),
        DomainMode::Custom { min, max } => (*min, *max),
    }
}

pub fn render_request_params_payload(params: &Params, size_px: u32) -> serde_json::Value {
    serde_json::json!({
        "params": {
            "v": params.v,
            "c": params.c,
            "y_alpha": params.y_alpha,
            "y_beta": params.y_beta,
            "e_alpha": params.e_alpha,
            "e_beta": params.e_beta,
            "r_bias_px": params.r_bias_px,
            "r_scale_px": params.r_scale_px,
        },
        "size_px": size_px
    })
}

/// Convenience: Build params payload and include an explicit theta window at the root.
/// This mirrors the backend contract which expects `theta_min`/`theta_max` outside `params`.
pub fn render_request_params_payload_with_window(params: &Params, size_px: u32, theta_min: f64, theta_max: f64) -> serde_json::Value {
    let mut obj = render_request_params_payload(params, size_px);
    if let Some(m) = obj.as_object_mut() {
        m.insert("theta_min".into(), serde_json::json!(theta_min));
        m.insert("theta_max".into(), serde_json::json!(theta_max));
    }
    obj
}

// ───────────────────────────────────────────────────────────────────────────────
// Structural/Snapshot frames (spec-level types)
//
// These types separate the persistent, structure-only shape of a preset
// (which influences topology and cache identity) from a concrete render
// snapshot which binds exact floating V values and a view.

/// Structural Skeleton of a preset.
///
/// This frame carries the topology-only information derived from V as a
/// boolean presence vector `b`, plus the invariant parameters that affect
/// geometry shape but are not view choices.
///
/// Fields
/// - b: boolean(V) – canonical presence per index (true iff that partial is present).
/// - c: winding count / copies factor; integral.
/// - y_alpha, y_beta: yarn parameters (dimensionless scalars).
/// - e_alpha, e_beta: evolution parameters (dimensionless scalars).
#[derive(Clone, Debug, PartialEq)]
pub struct StructuralSkeleton {
    /// boolean(V): presence per activation index (trailing falses allowed/meaningful)
    pub b: Vec<bool>,
    /// copies/winding count (integral, = 1 typical)
    pub c: u32,
    /// yarn alpha (dimensionless)
    pub y_alpha: f64,
    /// yarn beta (dimensionless)
    pub y_beta: f64,
    /// evolution alpha (dimensionless)
    pub e_alpha: f64,
    /// evolution beta (dimensionless)
    pub e_beta: f64,
}

impl StructuralSkeleton {
    /// Create a new `StructuralSkeleton` from an explicit boolean presence vector `b`.
    pub fn new(b: Vec<bool>, c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64) -> Self {
        Self { b, c, y_alpha, y_beta, e_alpha, e_beta }
    }

    /// Convenience: compute `b = boolean(v)` from f32 activations and build the skeleton.
    /// Rule: b[i] = (v[i] != 0.0); trailing falses are preserved (no trimming).
    pub fn from_v(v: &[f32], c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64) -> Self {
        let b: Vec<bool> = v.iter().map(|&x| x != 0.0).collect();
        Self { b, c, y_alpha, y_beta, e_alpha, e_beta }
    }

    /// Return true if all a/b parameters (y_alpha, y_beta, e_alpha, e_beta)
    /// are already in unit form, defined as x in [0, 1).
    ///
    /// Notes
    /// - This does not clamp or modify; purely checks bounds.
    /// - Values at exactly 1.0 are considered out-of-unit and would wrap to 0.0.
    pub fn unit_validator(&self) -> bool {
        fn in_unit(x: f64) -> bool {
            (0.0..1.0).contains(&x)
        }
        in_unit(self.y_alpha) && in_unit(self.y_beta) && in_unit(self.e_alpha) && in_unit(self.e_beta)
    }

    /// Return a new skeleton with a/b parameters rectified (wrapped) into unit form
    /// using algebraic modulo 1: `x.rem_euclid(1.0)` → [0, 1).
    ///
    /// Policy
    /// - Finite values are wrapped via `rem_euclid(1.0)`; negative values map into [0,1).
    /// - Non-finite values (NaN, ±Inf) are passed through unmodified.
    /// - Presence vector `b` and `c` are left unchanged.
    pub fn unit_rectifier(&self) -> Self {
        fn wrap(x: f64) -> f64 {
            if x.is_finite() {
                x.rem_euclid(1.0)
            } else {
                x
            }
        }
        Self { b: self.b.clone(), c: self.c, y_alpha: wrap(self.y_alpha), y_beta: wrap(self.y_beta), e_alpha: wrap(self.e_alpha), e_beta: wrap(self.e_beta) }
    }
}

/// Unit for the view measurements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Unit {
    /// Pixels (device-independent assumption for our raster target)
    Px,
    /// Inches (physical length).
    ///
    /// Notes
    /// - Conversion to pixels requires a DPI (dots per inch) value.
    /// - Use `View::to_px(dpi)` to obtain a pixel-equivalent view for rendering.
    Inches,
}

/// Alias for a theta slice (theta_min, theta_max) in radians (Shadow Domain).
pub type ThetaSlice = (f64, f64);

/// Optional Cartesian view scope to “zoom/crop” post-polar composition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scope {
    /// Scale factors applied along X/Y in given unit (multiplicative)
    pub cartesian_scale_x: f64,
    pub cartesian_scale_y: f64,
    /// Offsets applied along X/Y in given unit (additive)
    pub cartesian_offset_x: f64,
    pub cartesian_offset_y: f64,
}

/// View parameters for a concrete render.
///
/// Fields
/// - r_bias: additive radius bias (units in `unit`). Helps avoid degenerate r at origin.
/// - r_scale: multiplicative radius scale (units in `unit`). Controls overall size.
/// - slice: [theta_min, theta_max] in radians (Shadow Domain). No clamping is applied.
/// - unit: measurement unit for r_bias/r_scale; currently only Pixels.
/// - scope: optional Cartesian scale/offset (when set, consumers may crop/zoom).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct View {
    /// Radius bias (additive), in `unit`.
    pub r_bias: f64,
    /// Radius scale (multiplicative), in `unit`.
    pub r_scale: f64,
    /// Inclusive theta slice (theta_min, theta_max), radians in Shadow Domain.
    pub slice: ThetaSlice,
    /// Unit for r_bias/r_scale. Present for clarity and forward-compat.
    pub unit: Unit,
    /// Optional Cartesian scope (scale/offset) for zoom/crop; not used by backend yet.
    pub scope: Option<Scope>,
}

impl View {
    /// Construct a pixel-based View with an explicit theta slice.
    pub fn px(r_bias: f64, r_scale: f64, theta_min: f64, theta_max: f64) -> Self {
        Self { r_bias, r_scale, slice: (theta_min, theta_max), unit: Unit::Px, scope: None }
    }

    /// Construct an inches-based View with an explicit theta slice.
    ///
    /// Values for `r_bias` and `r_scale` are expressed in inches. Convert to
    /// pixels using `to_px(dpi)` when preparing a raster render.
    pub fn inches(r_bias: f64, r_scale: f64, theta_min: f64, theta_max: f64) -> Self {
        Self { r_bias, r_scale, slice: (theta_min, theta_max), unit: Unit::Inches, scope: None }
    }

    /// Return a pixel-based View, converting inches to pixels using the
    /// provided `dpi` if needed. If this view is already pixel-based, returns
    /// a clone.
    ///
    /// Contract
    /// - `dpi` must be strictly positive when converting from inches.
    /// - No clamping is applied to theta slice values.
    pub fn to_px(&self, dpi: f64) -> Self {
        match self.unit {
            Unit::Px => self.clone(),
            Unit::Inches => {
                assert!(dpi > 0.0, "dpi must be > 0 for inches→pixels conversion");
                let (tmin, tmax) = self.slice;
                // Convert scope too if present
                let mut v = Self::px(self.r_bias * dpi, self.r_scale * dpi, tmin, tmax);
                if let Some(s) = &self.scope {
                    v.scope = Some(Scope {
                        cartesian_scale_x: s.cartesian_scale_x * dpi,
                        cartesian_scale_y: s.cartesian_scale_y * dpi,
                        cartesian_offset_x: s.cartesian_offset_x * dpi,
                        cartesian_offset_y: s.cartesian_offset_y * dpi,
                    });
                }
                v
            }
        }
    }
}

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
pub fn map_activations_to_binary(values: &[f32], muted: &[bool]) -> Vec<bool> {
    let n = values.len().min(muted.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let v = values[i];
        let m = muted[i];
        out.push(!m && v != 0.0);
    }
    while out.last().copied() == Some(false) {
        out.pop();
    }
    out
}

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

/// Convenience: build legacy render payload applying the mute mask first.
/// Backend is mute-agnostic; contract clarified so muted activations are zeroed client-side.
/// This leaves `render_request_payload` unchanged for callers that already pre-process values.
#[allow(dead_code)] // TODO(Task: integrate legacy preset render path) remove when wired into api::render_png callers
pub fn render_request_payload_with_mute(preset: &PfSynthPreset, size: RenderSize, include_label: bool, v_values: &[f32], muted: &[bool]) -> serde_json::Value {
    let effective = apply_mute(v_values, muted);
    render_request_payload(preset, size, include_label, Some(&effective))
}

/// Return a cloned preset with its activation replaced by Binary presence and expected_l_len updated.
pub fn preset_with_binary_activation(p: &PfSynthPreset, presence: Vec<bool>) -> PfSynthPreset {
    let mut clone = p.clone();
    clone.activation = Activation::Binary { v: presence.clone() };
    clone.expected_l_len = presence.len();
    clone
}

/// Compute a stable hash for the V values (exact f32 bit patterns).
pub fn v_values_hash_hex(v: &[f32]) -> String {
    // Encode as array of 8-char lowercase hex bit strings for determinism
    let bit_hex: Vec<String> = v.iter().map(|&x| format!("{:08x}", x.to_bits())).collect();
    let json = serde_json::Value::Array(bit_hex.into_iter().map(serde_json::Value::String).collect());
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(&json).unwrap());
    hex::encode(hasher.finalize())
}

/// Build a single stable SHA-256 hex over the full user-controlled render inputs.
/// Inputs included: preset structural hash, exact f32 V bit patterns (order preserved),
/// size_px, include_label flag, theta_min, theta_max, r_bias_px, r_scale_px.
/// This collapses prior dual-hash schemes into one deterministic key.
#[allow(clippy::too_many_arguments)] // TODO(refactor-hash-builder): group window + radius into struct
pub fn request_params_hash_hex(
    preset: &PfSynthPreset,
    size: RenderSize,
    include_label: bool,
    v_values: &[f32],
    theta_min: f64,
    theta_max: f64,
    r_bias_px: f64,
    r_scale_px: f64,
) -> Result<String, String> {
    let p_hash = canonical_hash_hex(preset).map_err(|e| e.to_string())?;
    // Convert V to f32 bit hex strings for canonical float representation
    let v_bits: Vec<String> = v_values.iter().map(|&x| format!("{:08x}", x.to_bits())).collect();
    // Assemble a canonical string in a fixed field order
    let key_str = format!(
        "p={}|size={}|label={}|tmin={:.9}|tmax={:.9}|bias={:.9}|scale={:.9}|v=[{}]",
        p_hash,
        size.pixels(),
        include_label as u8,
        theta_min,
        theta_max,
        r_bias_px,
        r_scale_px,
        v_bits.join(","),
    );
    let mut hasher = Sha256::new();
    hasher.update(key_str.as_bytes());
    Ok(hex::encode(hasher.finalize()))
}

/// Cache key that incorporates both the preset structural hash and the exact V values hash.
pub fn derive_cache_key_with_v(preset: &PfSynthPreset, size: RenderSize, include_label: bool, v_values: &[f32]) -> Result<CacheKey, String> {
    let p_hash = canonical_hash_hex(preset).map_err(|e| e.to_string())?;
    let v_hash = v_values_hash_hex(v_values);
    let combined = format!("{}:{}", p_hash, v_hash);
    Ok(CacheKey { hash: combined, size: size.pixels(), include_label })
}

// Viewport state for pan/zoom
#[derive(Clone, Debug, PartialEq)]
pub struct ViewState {
    pub render_px: u32, // image size in px, square
    pub zoom: f32,      // 1.0 = 1:1
    pub center_ux: f32, // normalized [0..1]
    pub center_uy: f32, // normalized [0..1]
    pub fit: bool,      // true => auto-fit to 1400 box
}

impl ViewState {
    pub fn new(render_px: u32) -> Self {
        Self { render_px, zoom: 1.0, center_ux: 0.5, center_uy: 0.5, fit: render_px > 1400 }
    }
    pub fn clamp(&mut self) {
        self.zoom = self.zoom.clamp(0.25, 6.0);
        self.center_ux = self.center_ux.clamp(0.0, 1.0);
        self.center_uy = self.center_uy.clamp(0.0, 1.0);
    }
}

// Simple capped exponential backoff in milliseconds: 500, 1000, 2000, 4000, 8000
pub fn next_delay_ms(attempt: u32) -> u32 {
    let base = 500u32;
    let max = 8000u32;
    let shift = attempt.min(4);
    let factor = 1u32.checked_shl(shift).unwrap_or(1);
    (base.saturating_mul(factor)).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn cache_key_changes_with_size_and_label() {
        let p = base_preset();
        let k1 = derive_cache_key(&p, RenderSize::Px512, true).unwrap();
        let k2 = derive_cache_key(&p, RenderSize::Px700, true).unwrap();
        let k3 = derive_cache_key(&p, RenderSize::Px512, false).unwrap();
        assert_ne!(k1, k2);
        assert_ne!(k1, k3);
        assert_ne!(k2, k3);
    }

    #[test]
    fn filename_formatting() {
        let name = "foo";
        let fname = render_filename(name, "abc", RenderSize::Px1400);
        assert_eq!(fname, "foo-abc-1400.png");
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
    fn mapping_negative_and_zero_and_muted() {
        let vals = vec![0.0, -1.0, 2.5, 0.0, -0.0];
        let muted = vec![false, false, true, false, false];
        let b = map_activations_to_binary(&vals, &muted);
        // indices: 0=false (0.0), 1=true (-1.0), 2=false (muted), 3=false (0.0), 4=false (-0.0 equals 0.0)
        assert_eq!(b, vec![false, true]); // trailing falses trimmed
    }

    #[test]
    fn cache_key_changes_with_v_values() {
        let p = base_preset();
        let v1 = vec![0.0, -1.0, 0.0];
        let v2 = vec![0.0, 2.0, 0.0]; // same presence, different magnitude/sign -> different key
        let k1 = derive_cache_key_with_v(&p, RenderSize::Px700, true, &v1).unwrap();
        let k2 = derive_cache_key_with_v(&p, RenderSize::Px700, true, &v2).unwrap();
        assert_ne!(k1, k2);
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
    fn payload_with_window_includes_theta() {
        let vals = vec![1.0_f32, 0.0, -2.0];
        let params = build_params_from_v(&vals, 2.0, 123.4);
        let j = render_request_params_payload_with_window(&params, 900, -1.234, 2.468);
        let o = j.as_object().unwrap();
        assert_eq!(o.get("size_px").unwrap().as_u64().unwrap(), 900);
        assert!((o.get("theta_min").unwrap().as_f64().unwrap() + 1.234).abs() < 1e-12);
        assert!((o.get("theta_max").unwrap().as_f64().unwrap() - 2.468).abs() < 1e-12);
        let p = o.get("params").unwrap().as_object().unwrap();
        assert_eq!(p.get("v").unwrap().as_array().unwrap().len(), 3);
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
    fn render_request_payload_with_mute_applies_mask() {
        let p = base_preset();
        let v = vec![0.0_f32, -1.25, 3.5, 2.0];
        let m = vec![false, true, false, true];
        let payload = render_request_payload_with_mute(&p, RenderSize::Px512, false, &v, &m);
        let obj = payload.as_object().unwrap();
        let arr = obj.get("v_values").unwrap().as_array().unwrap();
        // Muted indices become 0.0
        assert_eq!(arr.len(), 4);
        assert_eq!(arr[0].as_f64().unwrap(), 0.0);
        assert_eq!(arr[1].as_f64().unwrap(), 0.0, "muted second index must be zeroed");
        assert!(arr[2].as_f64().unwrap() > 3.0);
        assert_eq!(arr[3].as_f64().unwrap(), 0.0, "muted last index must be zeroed");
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
