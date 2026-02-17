use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Debug)]
pub enum CodecError {
    Serialize(String),
    Base64(String),
    Deserialize(String),
    Validation(String),
    VersionMismatch { expected: u32, found: u32 },
}

pub trait UrlFragmentCodec
where
    Self: Sized + Serialize + DeserializeOwned,
{
    fn encode_to_fragment(&self) -> Result<String, CodecError>;
    fn decode_from_fragment(fragment: &str) -> Result<Self, CodecError>;
}

impl UrlFragmentCodec for pf_synth_shared::PfSynthPreset {
    fn encode_to_fragment(&self) -> Result<String, CodecError> {
        let bytes = serde_json::to_vec(self).map_err(|e| CodecError::Serialize(e.to_string()))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    fn decode_from_fragment(fragment: &str) -> Result<Self, CodecError> {
        let bytes = URL_SAFE_NO_PAD.decode(fragment).map_err(|e| CodecError::Base64(e.to_string()))?;
        let preset: pf_synth_shared::PfSynthPreset = serde_json::from_slice(&bytes).map_err(|e| CodecError::Deserialize(e.to_string()))?;

        const EXPECTED_VERSION: u32 = 1;
        if preset.version != EXPECTED_VERSION {
            return Err(CodecError::VersionMismatch { expected: EXPECTED_VERSION, found: preset.version });
        }

        Ok(preset)
    }
}

impl UrlFragmentCodec for pf_synth_shared::CanvasDocument {
    fn encode_to_fragment(&self) -> Result<String, CodecError> {
        let bytes = serde_json::to_vec(self).map_err(|e| CodecError::Serialize(e.to_string()))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    fn decode_from_fragment(fragment: &str) -> Result<Self, CodecError> {
        let bytes = URL_SAFE_NO_PAD.decode(fragment).map_err(|e| CodecError::Base64(e.to_string()))?;
        let doc: pf_synth_shared::CanvasDocument = serde_json::from_slice(&bytes).map_err(|e| CodecError::Deserialize(e.to_string()))?;
        Ok(doc)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderStateFragment {
    pub version: u32,
    pub doc: pf_synth_shared::CanvasDocument,
    pub metas: Vec<crate::model::layer_meta::LayerMeta>,
    pub activations: Vec<f32>,
    pub muted: Vec<bool>,
    pub size: crate::core::RenderSize,
    pub include_label: bool,
    pub theta_window: (f64, f64),
}

impl RenderStateFragment {
    fn validate(&self) -> Result<(), CodecError> {
        if self.activations.len() != self.muted.len() {
            return Err(CodecError::Validation("activations/muted length mismatch".into()));
        }
        if self.metas.len() != self.doc.entries.len() {
            return Err(CodecError::Validation("metas/doc length mismatch".into()));
        }
        const EXPECTED_DOC_VERSION: &str = "1.0";
        if self.doc.version != EXPECTED_DOC_VERSION {
            return Err(CodecError::Validation(format!("doc version mismatch expected={} found={}", EXPECTED_DOC_VERSION, self.doc.version)));
        }
        Ok(())
    }
}

impl UrlFragmentCodec for RenderStateFragment {
    fn encode_to_fragment(&self) -> Result<String, CodecError> {
        const EXPECTED_VERSION: u32 = 1;
        if self.version != EXPECTED_VERSION {
            return Err(CodecError::VersionMismatch { expected: EXPECTED_VERSION, found: self.version });
        }
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|e| CodecError::Serialize(e.to_string()))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    fn decode_from_fragment(fragment: &str) -> Result<Self, CodecError> {
        const EXPECTED_VERSION: u32 = 1;
        let bytes = URL_SAFE_NO_PAD.decode(fragment).map_err(|e| CodecError::Base64(e.to_string()))?;
        let frag: RenderStateFragment = serde_json::from_slice(&bytes).map_err(|e| CodecError::Deserialize(e.to_string()))?;
        if frag.version != EXPECTED_VERSION {
            return Err(CodecError::VersionMismatch { expected: EXPECTED_VERSION, found: frag.version });
        }
        frag.validate()?;
        Ok(frag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_synth_shared::{Activation, CanvasDocument, Pair, PfSynthPreset};
    use south_north::canvas::{CanvasEntry, CanvasFill, PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
    use south_north::math::SD;
    use south_north::pf_synth::core::PfSynthArgs;
    use south_north::style::{BlendMode, Color, PathCap, PathJoin, Stroke};
    use std::num::NonZeroU32;
    use crate::core::RenderSize;
    use crate::model::layer_meta::LayerMeta;

    fn counts_circle() -> PfSynthPreset {
        PfSynthPreset {
            label: Some("sanity_just_a_circle".into()),
            activation: Activation::Counts { v: vec![1] },
            evolution: Pair { alpha: 1.0, beta: 1.0 },
            yarn: Pair { alpha: 1.0, beta: 1.0 },
            resolution: NonZeroU32::new(1).unwrap(),
            expected_l_len: 1,
            version: 1,
        }
    }

    fn stylized_starfish_doc() -> CanvasDocument {
        let args = PfSynthArgs {
            v: vec![1.0, 1.0, 1.0, 1.0],
            l: None,
            c: 3,
            y_alpha: 0.42,
            y_beta: 0.81,
            e_alpha: 0.28,
            e_beta: 0.67,
            r_bias_px: 4.0,
            r_scale_px: 920.0,
        };

        let theta = ThetaSpec { start: -SD / 9.0, end: SD / 7.0, mode: RenderMode::Points, samples: 720 };

        let stroke = Stroke { width: 3.5, color: Color::from_hex32(0x00b3b880) };
        let fill = CanvasFill::flat_with_alpha(Color::from_hex24(0xff6f61, 1.0), 0.55);
        let style = StyleSpec { stroke: Some(stroke), fill, path_join: PathJoin::Round, line_cap: PathCap::Round, blend_mode: BlendMode::Screen, z: Some(5) };

        let placement = PlacementSpec { output_size: 900.0, offset_x: 24.0, offset_y: -36.0, rotation_deg: 18.0 };

        CanvasDocument { version: "1.0".into(), canvas_size: (1200, 1200), entries: vec![CanvasEntry { args, theta, style, placement }] }
    }

    fn floats_close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    fn render_state_fragment_valid_single_layer() -> RenderStateFragment {
        let doc = stylized_starfish_doc();
        let metas = vec![LayerMeta::new("layer-1", "Layer 1")];
        let activations = vec![0.0, 1.0, 0.0, 1.0];
        let muted = vec![false; activations.len()];
        RenderStateFragment { version: 1, doc, metas, activations, muted, size: RenderSize::Px512, include_label: true, theta_window: (-SD, SD) }
    }

    fn render_state_fragment_valid_multi_layer() -> RenderStateFragment {
        let mut doc = stylized_starfish_doc();
        // Add a second entry with different placement/theta to validate multi-layer preservation.
        if let Some(first) = doc.entries.first().cloned() {
            let mut second = first.clone();
            second.placement.output_size = 640.0;
            second.placement.offset_x = -48.0;
            second.theta.start = -SD / 3.0;
            second.theta.end = SD / 5.0;
            doc.entries.push(second);
        }
        let mut metas = vec![LayerMeta::new("layer-1", "Layer 1"), LayerMeta::new("layer-2", "Layer 2")];
        metas[1].visible = false;
        metas[1].blend_mode = BlendMode::Screen;
        metas[1].traces.get_mut(0).map(|t| {
            t.theta_start = -SD / 4.0;
            t.theta_end = SD / 4.0;
            t.stroke_width = 2.5;
        });
        let activations = vec![1.0, 0.0, 1.0, 0.0];
        let muted = vec![false; activations.len()];
        RenderStateFragment { version: 1, doc, metas, activations, muted, size: RenderSize::Px700, include_label: false, theta_window: (-SD / 2.0, SD / 2.0) }
    }

    fn render_state_fragment_valid_default_doc() -> RenderStateFragment {
        let args = PfSynthArgs::with_v(vec![0.5, 0.5]);
        let doc = CanvasDocument::single_entry_with_theta(args, 512, ThetaSpec::path(-SD, SD, pf_synth_shared::DEFAULT_THETA_SAMPLES));
        let metas = vec![LayerMeta::new("layer-1", "Layer 1")];
        let activations = vec![0.5, 0.5];
        let muted = vec![false; activations.len()];
        RenderStateFragment { version: 1, doc, metas, activations, muted, size: RenderSize::Px512, include_label: true, theta_window: (-SD, SD) }
    }

    #[test]
    fn roundtrip_counts_circle() {
        let preset = counts_circle();
        let frag = preset.encode_to_fragment().expect("encode");
        let decoded = PfSynthPreset::decode_from_fragment(&frag).expect("decode");
        assert_eq!(preset, decoded);
    }

    #[test]
    fn roundtrip_starfish_canvas_document() {
        let doc = stylized_starfish_doc();
        let frag = doc.encode_to_fragment().expect("encode doc");
        let decoded = CanvasDocument::decode_from_fragment(&frag).expect("decode doc");
        assert_eq!(doc.canvas_size, decoded.canvas_size);
        assert_eq!(doc.version, decoded.version);
        assert_eq!(doc.entries.len(), decoded.entries.len());
        let original = doc.entries.first().expect("entry");
        let restored = decoded.entries.first().expect("entry");
        assert_eq!(original.style, restored.style);
        assert_eq!(original.placement, restored.placement);
        assert_eq!(original.args.v, restored.args.v);
        assert!(floats_close(original.args.y_alpha, restored.args.y_alpha, 1e-9));
        assert!(floats_close(original.args.y_beta, restored.args.y_beta, 1e-9));
        assert!(floats_close(original.args.e_alpha, restored.args.e_alpha, 1e-9));
        assert!(floats_close(original.args.e_beta, restored.args.e_beta, 1e-9));
        assert!(floats_close(original.theta.start, restored.theta.start, 1e-9));
        assert!(floats_close(original.theta.end, restored.theta.end, 1e-9));
        assert_eq!(original.theta.mode, restored.theta.mode);
        assert_eq!(original.theta.samples, restored.theta.samples);
    }

    #[test]
    fn roundtrip_render_state_fragment_preserves_fields() {
        let frag = render_state_fragment_valid_single_layer();
        let encoded = frag.encode_to_fragment().expect("encode render state");
        let decoded = RenderStateFragment::decode_from_fragment(&encoded).expect("decode render state");

        let doc_json = serde_json::to_value(&frag.doc).expect("doc to value");
        let decoded_json = serde_json::to_value(&decoded.doc).expect("doc to value");
        assert_eq!(doc_json, decoded_json);
        assert_eq!(frag.metas, decoded.metas);
        assert_eq!(frag.activations, decoded.activations);
        assert_eq!(frag.muted, decoded.muted);
        assert_eq!(frag.size, decoded.size);
        assert_eq!(frag.include_label, decoded.include_label);
        assert!(floats_close(frag.theta_window.0, decoded.theta_window.0, 1e-9));
        assert!(floats_close(frag.theta_window.1, decoded.theta_window.1, 1e-9));
    }

    #[test]
    fn roundtrip_render_state_fragment_multi_layer() {
        let frag = render_state_fragment_valid_multi_layer();
        let encoded = frag.encode_to_fragment().expect("encode render state");
        let decoded = RenderStateFragment::decode_from_fragment(&encoded).expect("decode render state");
        assert_eq!(frag.metas.len(), decoded.metas.len());
        assert_eq!(frag.doc.entries.len(), decoded.doc.entries.len());
        assert_eq!(frag.metas[1].visible, decoded.metas[1].visible);
        assert_eq!(frag.metas[1].blend_mode, decoded.metas[1].blend_mode);
        assert_eq!(frag.doc.entries[1].placement.output_size, decoded.doc.entries[1].placement.output_size);
        assert!(floats_close(frag.theta_window.0, decoded.theta_window.0, 1e-9));
        assert!(floats_close(frag.theta_window.1, decoded.theta_window.1, 1e-9));
    }

    #[test]
    fn roundtrip_render_state_fragment_default_doc() {
        let frag = render_state_fragment_valid_default_doc();
        let encoded = frag.encode_to_fragment().expect("encode render state");
        let decoded = RenderStateFragment::decode_from_fragment(&encoded).expect("decode render state");
        assert_eq!(frag.doc.canvas_size, decoded.doc.canvas_size);
        assert_eq!(frag.doc.entries.len(), decoded.doc.entries.len());
        assert_eq!(frag.metas, decoded.metas);
        assert_eq!(frag.activations, decoded.activations);
        assert_eq!(frag.muted, decoded.muted);
        assert_eq!(frag.size, decoded.size);
    }

    #[test]
    fn render_state_fragment_invalid_base64_maps_to_error() {
        let err = RenderStateFragment::decode_from_fragment("%%%invalid%%%").unwrap_err();
        match err {
            CodecError::Base64(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn render_state_fragment_invalid_json_maps_to_deserialize_error() {
        let fragment = URL_SAFE_NO_PAD.encode("not-json".as_bytes());
        let err = RenderStateFragment::decode_from_fragment(&fragment).unwrap_err();
        match err {
            CodecError::Deserialize(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn render_state_fragment_version_mismatch_maps_to_error() {
        let mut frag = render_state_fragment_valid_single_layer();
        frag.version = 2;
        let encoded = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&frag).expect("json"));
        let err = RenderStateFragment::decode_from_fragment(&encoded).unwrap_err();
        match err {
            CodecError::VersionMismatch { expected, found } => {
                assert_eq!(expected, 1);
                assert_eq!(found, 2);
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn render_state_fragment_length_mismatch_maps_to_validation_error() {
        let mut frag = render_state_fragment_valid_single_layer();
        frag.metas.clear();
        let encoded = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&frag).expect("json"));
        let err = RenderStateFragment::decode_from_fragment(&encoded).unwrap_err();
        match err {
            CodecError::Validation(msg) => assert!(msg.contains("metas/doc length")),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn invalid_base64_maps_to_error() {
        let err = PfSynthPreset::decode_from_fragment("%%%invalid%%%").unwrap_err();
        match err {
            CodecError::Base64(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn invalid_json_maps_to_deserialize_error() {
        let fragment = URL_SAFE_NO_PAD.encode("not-json".as_bytes());
        let err = PfSynthPreset::decode_from_fragment(&fragment).unwrap_err();
        match err {
            CodecError::Deserialize(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn gzip_like_payload_maps_to_deserialize_error() {
        let gzip_like: [u8; 4] = [0x1F, 0x8B, 0x08, 0x00];
        let fragment = URL_SAFE_NO_PAD.encode(gzip_like);
        let err = PfSynthPreset::decode_from_fragment(&fragment).unwrap_err();
        match err {
            CodecError::Deserialize(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn version_mismatch_maps_to_error() {
        let mut preset = counts_circle();
        preset.version = 2;
        let fragment = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&preset).expect("json"));
        let err = PfSynthPreset::decode_from_fragment(&fragment).unwrap_err();
        match err {
            CodecError::VersionMismatch { expected, found } => {
                assert_eq!(expected, 1);
                assert_eq!(found, 2);
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
