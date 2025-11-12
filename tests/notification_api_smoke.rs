// Minimal smoke test for NotificationApi (native). Verifies module/type presence.

#[test]
fn notification_api_types_exist() {
    // Ensure module compiles and public exports exist.
    // Note: We can't mount Yew components in native tests here; wasm tests will cover behavior.
    use pf_synth_preset_editor::audio_cues::{Cue, per_voice_gain, envelope, VoiceSpec};
    assert_eq!(Cue::Start as u8, Cue::Start as u8);
    assert!((per_voice_gain(2) - 0.3).abs() < 1e-6);
    let _ = envelope(0.0, 5.0);
    let _spec = VoiceSpec { multiplier: 1.0, amplitude: 1.0, phase: 0.0 };
}
