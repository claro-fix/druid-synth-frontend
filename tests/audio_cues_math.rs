// Unit tests for audio cues math (native). No wasm required.

#[test]
fn envelope_monotonic_and_bounds() {
    let x = 5.0_f32;
    let e0 = pf_synth_preset_editor::audio_cues::envelope(0.0, x);
    let e02 = pf_synth_preset_editor::audio_cues::envelope(0.2, x);
    let e04 = pf_synth_preset_editor::audio_cues::envelope(0.4, x);
    let e10 = pf_synth_preset_editor::audio_cues::envelope(1.0, x);
    assert!(e0 <= 1.0 + 1e-6 && e0 >= 0.0);
    assert!(e02 < e0 && e02 > 0.0);
    assert!(e04 < e02);
    assert!(e10 < e04);
}

#[test]
fn mixer_scales_per_voice() {
    assert!((pf_synth_preset_editor::audio_cues::per_voice_gain(1) - 0.6).abs() < 1e-6);
    assert!((pf_synth_preset_editor::audio_cues::per_voice_gain(3) - 0.2).abs() < 1e-6);
    assert!((pf_synth_preset_editor::audio_cues::per_voice_gain(7) - (0.6 / 7.0)).abs() < 1e-6);
}
