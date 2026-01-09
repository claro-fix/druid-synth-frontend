// Ensure play_cue is a no-op when audio_cues_enabled = false (native path only verifies it compiles and returns quickly).

#[test]
fn play_cue_noop_when_disabled() {
    let mut s = pf_synth_preset_editor::PublicAppSettings::default();
    s.audio_cues_enabled = false;
    // Should be a no-op; just ensure it compiles and doesn't panic.
    pf_synth_preset_editor::audio_cues::play_cue(&s, pf_synth_preset_editor::audio_cues::Cue::Start);
}
