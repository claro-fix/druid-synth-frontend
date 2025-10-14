use pf_synth_shared::{canonical_hash_hex, PfSynthPreset};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderSize {
    Small,
    Medium,
    Large,
}

impl RenderSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            RenderSize::Small => "small",
            RenderSize::Medium => "medium",
            RenderSize::Large => "large",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub hash: String,
    pub size: &'static str,
    pub include_label: bool,
}

pub fn derive_cache_key(
    preset: &PfSynthPreset,
    size: RenderSize,
    include_label: bool,
) -> Result<CacheKey, String> {
    let hash = canonical_hash_hex(preset).map_err(|e| e.to_string())?;
    Ok(CacheKey { hash, size: size.as_str(), include_label })
}

pub fn render_filename(preset_name: &str, hash: &str, size: RenderSize) -> String {
    format!("{}-{}-{}.png", preset_name, hash, size.as_str())
}

pub fn render_request_payload(
    preset: &PfSynthPreset,
    size: RenderSize,
    include_label: bool,
) -> serde_json::Value {
    serde_json::json!({
        "preset": preset,
        "size": size.as_str(),
        "include_label": include_label,
    })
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
        let k1 = derive_cache_key(&p, RenderSize::Small, true).unwrap();
        let k2 = derive_cache_key(&p, RenderSize::Medium, true).unwrap();
        let k3 = derive_cache_key(&p, RenderSize::Small, false).unwrap();
        assert_ne!(k1, k2);
        assert_ne!(k1, k3);
        assert_ne!(k2, k3);
    }

    #[test]
    fn filename_formatting() {
        let name = "foo";
        let fname = render_filename(name, "abc", RenderSize::Large);
        assert_eq!(fname, "foo-abc-large.png");
    }

    #[test]
    fn payload_shape() {
        let p = base_preset();
        let v = render_request_payload(&p, RenderSize::Small, true);
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("preset"));
        assert_eq!(obj.get("size").unwrap().as_str().unwrap(), "small");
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
}
