use serde_json::json;

use pf_synth_shared::{canonical_hash_hex, PfSynthPreset};
use sha2::{Digest, Sha256};

use super::render_size::RenderSize;
use super::params::Params;

pub fn render_request_payload(preset: &PfSynthPreset, size: RenderSize, include_label: bool, v_values: Option<&[f32]>) -> serde_json::Value {
    let mut obj = json!({ "preset": preset, "size_px": size.pixels(), "include_label": include_label });
    if let Some(v) = v_values {
        let arr: Vec<serde_json::Value> = v.iter().map(|&x| serde_json::Value::Number(serde_json::Number::from_f64(x as f64).unwrap_or(serde_json::Number::from(0)))).collect();
        if let Some(m) = obj.as_object_mut() { m.insert("v_values".into(), serde_json::Value::Array(arr)); }
    }
    obj
}

pub fn render_request_params_payload(params: &Params, size_px: u32) -> serde_json::Value {
    json!({
        "params": {
            "v": params.v,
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

#[allow(clippy::too_many_arguments)]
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
    let v_bits: Vec<String> = v_values.iter().map(|&x| format!("{:08x}", x.to_bits())).collect();
    // Include structural parameters that influence geometry: evolution, yarn.
    let e_a = preset.evolution.alpha;
    let e_b = preset.evolution.beta;
    let y_a = preset.yarn.alpha;
    let y_b = preset.yarn.beta;
    let key_str = format!(
        "p={}|size={}|label={}|e=({:.6},{:.6})|y=({:.6},{:.6})|tmin={:.9}|tmax={:.9}|bias={:.9}|scale={:.9}|v=[{}]",
        p_hash,
        size.pixels(),
        include_label as u8,
        e_a,
        e_b,
        y_a,
        y_b,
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

pub fn next_delay_ms(attempt: u32) -> u32 {
    let base = 500u32; let max = 8000u32; let shift = attempt.min(4);
    let factor = 1u32.checked_shl(shift).unwrap_or(1);
    (base.saturating_mul(factor)).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_synth_shared::PfSynthPreset;
    fn dummy_preset() -> PfSynthPreset { PfSynthPreset { label: None, activation: pf_synth_shared::Activation::Binary { v: vec![true] }, evolution: pf_synth_shared::Pair { alpha: 0.25, beta: 0.5 }, yarn: pf_synth_shared::Pair { alpha: 0.75, beta: 0.125 }, resolution: std::num::NonZeroU32::new(1).unwrap(), expected_l_len: 1, version: 1 } }
    #[test]
    fn hash_changes_on_structural_params() {
        let mut p1 = dummy_preset();
        let p2 = p1.clone();
        let v: Vec<f32> = vec![0.0,1.0,2.0];
        let h1 = request_params_hash_hex(&p1, RenderSize::Px512, false, &v, 0.0, 1.0, 0.0, 1400.0).unwrap();
        let mut p3 = p2.clone();
        p3.evolution.alpha = 0.33; // evolution change
        let h3 = request_params_hash_hex(&p3, RenderSize::Px512, false, &v, 0.0, 1.0, 0.0, 1400.0).unwrap();
        assert_ne!(h1, h3, "hash must differ when evolution alpha changes");
        let mut p4 = p2.clone();
        p4.yarn.beta = 0.222; // yarn change
        let h4 = request_params_hash_hex(&p4, RenderSize::Px512, false, &v, 0.0, 1.0, 0.0, 1400.0).unwrap();
        assert_ne!(h1, h4, "hash must differ when yarn beta changes");
    }
}
