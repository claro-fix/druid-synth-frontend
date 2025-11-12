#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn polyphony_capped_and_mixed() {
    // Enable audio cues
    let mut s = pf_synth_preset_editor::PublicAppSettings::default();
    s.audio_cues_enabled = true;

    // Reset counters (feature-gated)
    #[cfg(feature = "test-api")]
    pf_synth_preset_editor::audio_cues::test_reset_audio_counters();

    // Request 9 voices (should clamp to 7)
    let specs: Vec<pf_synth_preset_editor::audio_cues::VoiceSpec> = (0..9)
        .map(|i| pf_synth_preset_editor::audio_cues::VoiceSpec { multiplier: 1.0 + i as f32 * 0.1, amplitude: 1.0, phase: 0.0 })
        .collect();
    pf_synth_preset_editor::audio_cues::play_with(&s, 220.0, &specs);

    // Assert via snapshot
    #[cfg(feature = "test-api")]
    {
        let snap = pf_synth_preset_editor::audio_cues::test_get_audio_snapshot();
        assert_eq!(snap.voices_used, 7, "polyphony should clamp to 7");
        assert_eq!(snap.freqs.len(), 7, "recorded freqs should match voices used");
        assert!(snap.plays >= 1);
    }
}

#[wasm_bindgen_test]
fn voice_params_applied() {
    let mut s = pf_synth_preset_editor::PublicAppSettings::default();
    s.audio_cues_enabled = true;

    #[cfg(feature = "test-api")]
    pf_synth_preset_editor::audio_cues::test_reset_audio_counters();

    // Base f0 = 200 Hz; use specific multipliers and phases
    let base = 200.0_f32;
    let specs = [
        pf_synth_preset_editor::audio_cues::VoiceSpec { multiplier: 1.0, amplitude: 1.0, phase: 0.0 },
        pf_synth_preset_editor::audio_cues::VoiceSpec { multiplier: 2.0, amplitude: 0.5, phase: std::f32::consts::FRAC_PI_2 },
        pf_synth_preset_editor::audio_cues::VoiceSpec { multiplier: 0.5, amplitude: 0.5, phase: std::f32::consts::PI },
    ];
    pf_synth_preset_editor::audio_cues::play_with(&s, base, &specs);

    #[cfg(feature = "test-api")]
    {
        let snap = pf_synth_preset_editor::audio_cues::test_get_audio_snapshot();
        assert_eq!(snap.voices_used, 3);
        assert_eq!(snap.freqs, vec![base * 1.0, base * 2.0, base * 0.5]);
        // Phases recorded should match input order
        assert_eq!(snap.phases.len(), 3);
        assert!((snap.phases[0] - 0.0).abs() < 1e-6);
        assert!((snap.phases[1] - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((snap.phases[2] - std::f32::consts::PI).abs() < 1e-6);
    }
}
