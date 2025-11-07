use pf_synth_shared::{canonical_hash_hex, PfSynthPreset, Activation};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
#[derive(Clone, Debug, PartialEq)]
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

pub fn build_params_from_v(v_values: &[f32], size_px: u32) -> Params {
    Params {
        v: v_values.iter().map(|&x| x as f64).collect(),
        // canonical defaults per SN PfSynthArgs::with_v
        c: 1,
        y_alpha: 1.0,
        y_beta: 1.0,
        e_alpha: 1.0,
        e_beta: 1.0,
        // A small positive bias helps avoid degenerate radii at the exact origin.
        // Prior SN defaults used ~100 px; we keep that here for initial visibility.
        r_bias_px: 100.0,
        // Choose a conservative scale so the contour is visible within the square canvas.
        // Mirror south_north example behaviour: ~0.42 * min_dim.
        r_scale_px: (size_px as f64) * 0.42,
        theta_domain: south_north_and_sd(),
    }
}

// Helper to fetch SD (2*pi^3). If the south_north crate isn’t available in WASM directly,
// mirror the constant here deterministically.
pub fn south_north_and_sd() -> f64 {
    let pi = std::f64::consts::PI;
    2.0 * pi * pi * pi
}

// Explicit theta window selection modes. Custom carries raw min/max with no clamping.
#[derive(Clone, Debug, PartialEq)]
pub enum DomainMode {
    HalfSdLeft,
    HalfSdFull,
    HalfSdRight,
    Custom { min: f64, max: f64 },
}

/// Map a DomainMode to a (theta_min, theta_max) pair.
/// Policy: no clamping; values returned verbatim.
pub fn domain_to_window(mode: &DomainMode) -> (f64, f64) {
    let sd = south_north_and_sd();
    match mode {
        DomainMode::HalfSdLeft => (-sd * 0.5, 0.0),
        DomainMode::HalfSdFull => (-sd * 0.5, sd * 0.5),
        DomainMode::HalfSdRight => (0.0, sd * 0.5),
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
        let params = build_params_from_v(&vals, 1400);
        assert_eq!(params.v, vec![0.0, -1.0, 2.5]);
        assert!((params.r_scale_px - 1400.0 * 0.42).abs() < 1e-9);
        let json = render_request_params_payload(&params, 1400);
        let obj = json.as_object().unwrap();
        assert!(obj.get("include_label").is_none());
        let p = obj.get("params").unwrap().as_object().unwrap();
        assert!((p.get("r_scale_px").unwrap().as_f64().unwrap() - 1400.0 * 0.42).abs() < 1e-9);
        assert_eq!(obj.get("size_px").unwrap().as_u64().unwrap(), 1400);
    }
}
