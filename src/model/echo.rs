use crate::model::layer_meta::LayerMeta;
use south_north::canvas::CanvasEntry;

/// Parameters controlling generation of echo copies from a base canvas entry.
#[derive(Debug, Clone, PartialEq)]
pub struct EchoSpec {
    pub count: u32,
    pub offset_x: f64,
    pub offset_y: f64,
    pub scale: f64,
    pub alpha_decay: f32,
    pub evol_alpha: f64,
    pub evol_beta: f64,
    pub yarn_alpha: f64,
    pub yarn_beta: f64,
    pub c_multiplier: f64,
}

impl Default for EchoSpec {
    fn default() -> Self {
        Self {
            count: 1,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        }
    }
}

/// Generate echo copies of a base entry and metadata with deterministic per-step adjustments.
pub fn generate_echo_copies(base_entry: &CanvasEntry, base_meta: &LayerMeta, spec: &EchoSpec, next_id_seed: u64) -> (Vec<CanvasEntry>, Vec<LayerMeta>, u64) {
    if spec.count == 0 {
        return (Vec::new(), Vec::new(), next_id_seed);
    }
    let mut entries = Vec::with_capacity(spec.count as usize);
    let mut metas = Vec::with_capacity(spec.count as usize);
    let mut id_seed = next_id_seed;
    for i in 0..spec.count {
        let step = (i + 1) as u32;
        let mut entry = base_entry.clone();
        entry.placement.offset_x = base_entry.placement.offset_x + spec.offset_x * step as f64;
        entry.placement.offset_y = base_entry.placement.offset_y + spec.offset_y * step as f64;
        entry.placement.output_size = base_entry.placement.output_size * spec.scale.powi(step as i32);
        if let Some(stroke) = entry.style.stroke.as_mut() {
            if let Some(base_stroke) = base_entry.style.stroke.as_ref() {
                let base_alpha = base_stroke.color.a;
                stroke.color.a = (base_alpha * spec.alpha_decay.powf(step as f32)).max(0.0);
            }
        }
        entry.args.e_alpha *= spec.evol_alpha.powf(step as f64);
        entry.args.e_beta *= spec.evol_beta.powf(step as f64);
        entry.args.y_alpha *= spec.yarn_alpha.powf(step as f64);
        entry.args.y_beta *= spec.yarn_beta.powf(step as f64);
        let base_c = base_entry.args.c as f64;
        let scaled_c = (base_c * spec.c_multiplier.powf(step as f64)).round().max(1.0);
        entry.args.c = scaled_c as u32;
        let id = format!("layer-{}", id_seed);
        id_seed += 1;
        let mut meta = LayerMeta::new(id, format!("{} echo {}", base_meta.name, step));
        meta.visible = base_meta.visible;
        entries.push(entry);
        metas.push(meta);
    }
    (entries, metas, id_seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_synth_shared::CanvasDocument;
    use south_north::canvas::PlacementSpec;
    use south_north::style::{Color, Stroke};

    fn base_entry() -> CanvasEntry {
        let mut doc = CanvasDocument { version: "1.0".into(), canvas_size: (512, 512), entries: Vec::new() };
        let mut entry = crate::components::canvas_store::default_entry_like(&doc);
        entry.style.stroke = Some(Stroke::new(2.0, Color::from_srgb(1.0, 0.0, 0.0, 1.0)));
        entry.placement = PlacementSpec { output_size: 100.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 };
        entry
    }

    #[test]
    fn generates_expected_offsets_and_ids() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 3,
            offset_x: 10.0,
            offset_y: -5.0,
            scale: 0.9,
            alpha_decay: 0.8,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, metas, next_id) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries.len(), 3);
        assert_eq!(metas.len(), 3);
        assert_eq!(next_id, 5);
        assert_eq!(metas[0].id, "layer-2");
        assert_eq!(metas[2].id, "layer-4");
        assert_eq!(entries[0].placement.offset_x, 10.0);
        assert_eq!(entries[1].placement.offset_x, 20.0);
        assert_eq!(entries[2].placement.offset_x, 30.0);
        assert!((entries[0].placement.output_size - 90.0).abs() < 1e-6);
        assert!((entries[1].placement.output_size - 81.0).abs() < 1e-6);
        assert!((entries[2].placement.output_size - 72.9).abs() < 1e-6);
    }

    #[test]
    fn applies_alpha_decay_to_stroke_only() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 0.5,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        let a1 = entries[0].style.stroke.as_ref().unwrap().color.a;
        let a2 = entries[1].style.stroke.as_ref().unwrap().color.a;
        assert!((a1 - 0.5).abs() < 1e-6);
        assert!((a2 - 0.25).abs() < 1e-6);
    }

    #[test]
    fn offsets_apply_per_step() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 3.0,
            offset_y: -2.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries[0].placement.offset_x, 3.0);
        assert_eq!(entries[1].placement.offset_x, 6.0);
        assert_eq!(entries[0].placement.offset_y, -2.0);
        assert_eq!(entries[1].placement.offset_y, -4.0);
    }

    #[test]
    fn offsets_zero_no_change() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries[0].placement.offset_x, entry.placement.offset_x);
        assert_eq!(entries[1].placement.offset_x, entry.placement.offset_x);
        assert_eq!(entries[0].placement.offset_y, entry.placement.offset_y);
        assert_eq!(entries[1].placement.offset_y, entry.placement.offset_y);
    }

    #[test]
    fn output_size_scales_per_step() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.1,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].placement.output_size - entry.placement.output_size * 1.1).abs() < 1e-6);
        assert!((entries[1].placement.output_size - entry.placement.output_size * 1.21).abs() < 1e-6);
    }

    #[test]
    fn output_size_unchanged_when_scale_one() {
        let entry = base_entry();
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].placement.output_size - entry.placement.output_size).abs() < 1e-6);
        assert!((entries[1].placement.output_size - entry.placement.output_size).abs() < 1e-6);
    }

    #[test]
    fn stroke_alpha_decays_per_step() {
        let mut entry = base_entry();
        entry.style.stroke.as_mut().unwrap().color.a = 0.8;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 0.5,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].style.stroke.as_ref().unwrap().color.a - 0.4).abs() < 1e-6);
        assert!((entries[1].style.stroke.as_ref().unwrap().color.a - 0.2).abs() < 1e-6);
    }

    #[test]
    fn stroke_alpha_unchanged_when_decay_one() {
        let mut entry = base_entry();
        entry.style.stroke.as_mut().unwrap().color.a = 0.6;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].style.stroke.as_ref().unwrap().color.a - 0.6).abs() < 1e-6);
        assert!((entries[1].style.stroke.as_ref().unwrap().color.a - 0.6).abs() < 1e-6);
    }

    #[test]
    fn evolution_mutates_per_step() {
        let mut entry = base_entry();
        entry.args.e_alpha = 2.0;
        entry.args.e_beta = 3.0;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.5,
            evol_beta: 0.5,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].args.e_alpha - 3.0).abs() < 1e-6);
        assert!((entries[1].args.e_alpha - 4.5).abs() < 1e-6);
        assert!((entries[0].args.e_beta - 1.5).abs() < 1e-6);
        assert!((entries[1].args.e_beta - 0.75).abs() < 1e-6);
    }

    #[test]
    fn evolution_unchanged_with_mult_one() {
        let mut entry = base_entry();
        entry.args.e_alpha = 2.0;
        entry.args.e_beta = 3.0;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].args.e_alpha - 2.0).abs() < 1e-6);
        assert!((entries[1].args.e_alpha - 2.0).abs() < 1e-6);
        assert!((entries[0].args.e_beta - 3.0).abs() < 1e-6);
        assert!((entries[1].args.e_beta - 3.0).abs() < 1e-6);
    }

    #[test]
    fn yarn_mutates_per_step() {
        let mut entry = base_entry();
        entry.args.y_alpha = 4.0;
        entry.args.y_beta = 5.0;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 0.5,
            yarn_beta: 2.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].args.y_alpha - 2.0).abs() < 1e-6);
        assert!((entries[1].args.y_alpha - 1.0).abs() < 1e-6);
        assert!((entries[0].args.y_beta - 10.0).abs() < 1e-6);
        assert!((entries[1].args.y_beta - 20.0).abs() < 1e-6);
    }

    #[test]
    fn yarn_unchanged_with_mult_one() {
        let mut entry = base_entry();
        entry.args.y_alpha = 4.0;
        entry.args.y_beta = 5.0;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert!((entries[0].args.y_alpha - 4.0).abs() < 1e-6);
        assert!((entries[1].args.y_alpha - 4.0).abs() < 1e-6);
        assert!((entries[0].args.y_beta - 5.0).abs() < 1e-6);
        assert!((entries[1].args.y_beta - 5.0).abs() < 1e-6);
    }

    #[test]
    fn c_increases_with_multiplier() {
        let mut entry = base_entry();
        entry.args.c = 2;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.5,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries[0].args.c, 3);
        assert_eq!(entries[1].args.c, 5);
    }

    #[test]
    fn c_unchanged_with_multiplier_one() {
        let mut entry = base_entry();
        entry.args.c = 2;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            alpha_decay: 1.0,
            evol_alpha: 1.0,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 1.0,
            c_multiplier: 1.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries[0].args.c, 2);
        assert_eq!(entries[1].args.c, 2);
    }

    #[test]
    fn multi_property_animation_applies_all() {
        let mut entry = base_entry();
        entry.args.e_alpha = 2.0;
        entry.args.y_beta = 4.0;
        entry.args.c = 3;
        let meta = LayerMeta::new("layer-1", "Layer 1");
        let spec = EchoSpec {
            count: 2,
            offset_x: 5.0,
            offset_y: -1.0,
            scale: 1.2,
            alpha_decay: 0.8,
            evol_alpha: 1.5,
            evol_beta: 1.0,
            yarn_alpha: 1.0,
            yarn_beta: 2.0,
            c_multiplier: 2.0,
        };
        let (entries, _, _) = generate_echo_copies(&entry, &meta, &spec, 2);
        assert_eq!(entries[0].placement.offset_x, entry.placement.offset_x + 5.0);
        assert_eq!(entries[0].placement.offset_y, entry.placement.offset_y - 1.0);
        assert!((entries[0].placement.output_size - entry.placement.output_size * 1.2).abs() < 1e-6);
        assert!((entries[0].style.stroke.as_ref().unwrap().color.a - 0.8).abs() < 1e-6);
        assert!((entries[0].args.e_alpha - 3.0).abs() < 1e-6);
        assert!((entries[0].args.y_beta - 8.0).abs() < 1e-6);
        assert_eq!(entries[0].args.c, 6);
        assert_eq!(entries[1].placement.offset_x, entry.placement.offset_x + 10.0);
        assert_eq!(entries[1].placement.offset_y, entry.placement.offset_y - 2.0);
        assert!((entries[1].placement.output_size - entry.placement.output_size * 1.44).abs() < 1e-6);
        assert!((entries[1].style.stroke.as_ref().unwrap().color.a - 0.64).abs() < 1e-6);
        assert!((entries[1].args.e_alpha - 4.5).abs() < 1e-6);
        assert!((entries[1].args.y_beta - 16.0).abs() < 1e-6);
        assert_eq!(entries[1].args.c, 12);
    }
}
