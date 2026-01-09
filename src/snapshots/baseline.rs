use serde::{Serialize, Deserialize};

/// Baseline snapshot capturing PF Synth parameter + activation state for deterministic restore.
/// Stored under persistence key `BASELINE_SNAPSHOT` when feature `persist` is enabled.
/// Fields are intentionally flat (no nested structs) to keep JSON stable and diffable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaselineSnapshot {
    pub resolution: u32,
    pub scale_px: u32,
    pub evol_alpha: f32,
    pub evol_beta: f32,
    pub yarn_alpha: f32,
    pub yarn_beta: f32,
    pub c: u32,
    pub activations: Vec<f32>,
    pub muted: Vec<bool>,
}

impl BaselineSnapshot {
    pub fn capture(preset: &pf_synth_shared::PfSynthPreset, scale_px: u32, c: u32, activations: &[f32], muted: &[bool]) -> Self {
        Self {
            resolution: preset.resolution.get(),
            scale_px,
            evol_alpha: preset.evolution.alpha,
            evol_beta: preset.evolution.beta,
            yarn_alpha: preset.yarn.alpha,
            yarn_beta: preset.yarn.beta,
            c,
            activations: activations.to_vec(),
            muted: muted.to_vec(),
        }
    }

    /// Apply this baseline onto the provided state handles. Returns number of fields applied.
    /// Does not trigger renders itself; caller should emit appropriate render triggers.
    pub fn apply(
        &self,
        preset: &yew::UseStateHandle<pf_synth_shared::PfSynthPreset>,
        scale_px_state: &yew::UseStateHandle<u32>,
        c_state: &yew::UseStateHandle<u32>,
        activations_state: &yew::UseStateHandle<Vec<f32>>,
        muted_state: &yew::UseStateHandle<Vec<bool>>,
    ) -> usize {
        let mut applied = 0usize;
        let mut p = (**preset).clone();
        p.evolution.alpha = self.evol_alpha;
        applied += 1;
        p.evolution.beta = self.evol_beta;
        applied += 1;
        p.yarn.alpha = self.yarn_alpha;
        applied += 1;
        p.yarn.beta = self.yarn_beta;
        applied += 1;
        if let Some(nz) = std::num::NonZeroU32::new(self.resolution.max(1)) {
            // clamp to >=1
            p.resolution = nz;
            applied += 1;
        }
        preset.set(p);
        scale_px_state.set(self.scale_px);
        applied += 1;
        c_state.set(self.c.max(1));
        applied += 1; // Intensity C clamped to >=1; validation elsewhere
        activations_state.set(self.activations.clone());
        applied += 1;
        muted_state.set(self.muted.clone());
        applied += 1;
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_preset() -> pf_synth_shared::PfSynthPreset {
        pf_synth_shared::PfSynthPreset {
            label: Some("T".into()),
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 4] },
            evolution: pf_synth_shared::Pair { alpha: 1.1, beta: 2.2 },
            yarn: pf_synth_shared::Pair { alpha: 3.3, beta: 4.4 },
            resolution: std::num::NonZeroU32::new(700).unwrap(),
            expected_l_len: 4,
            version: 1,
        }
    }

    #[test]
    fn json_roundtrip() {
        let p = mk_preset();
        let acts = vec![0.1, 0.2, 0.3, 0.4];
        let muted = vec![true, false, true, false];
        let snap = BaselineSnapshot::capture(&p, 1024, 7, &acts, &muted);
        let json = serde_json::to_string(&snap).expect("serialize");
        let de: BaselineSnapshot = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(snap, de, "roundtrip should be identical");
        assert_eq!(de.scale_px, 1024);
        assert_eq!(de.c, 7);
        assert_eq!(de.activations, acts);
        assert_eq!(de.muted, muted);
    }
}
