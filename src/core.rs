use pf_synth_shared::{canonical_hash_hex, PfSynthPreset};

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
    pub fn label(&self) -> &'static str { match self {
        RenderSize::Px512 => "512",
        RenderSize::Px700 => "700",
        RenderSize::Px1400 => "1400",
        RenderSize::Px2100 => "2100",
        RenderSize::Px2800 => "2800",
        RenderSize::Px5600 => "5600",
    }}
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

pub fn render_request_payload(preset: &PfSynthPreset, size: RenderSize, include_label: bool) -> serde_json::Value {
    serde_json::json!({
        "preset": preset,
        "size_px": size.pixels(),
        "include_label": include_label,
    })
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
        let fname = render_filename(name, "abc", RenderSize::Px1400);
        assert_eq!(fname, "foo-abc-1400.png");
    }

    #[test]
    fn payload_shape() {
        let p = base_preset();
        let v = render_request_payload(&p, RenderSize::Px512, true);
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
}
