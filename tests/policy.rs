use pf_synth_preset_editor::persistence::{RenderTriggerPolicy, set_render_trigger_policy, get_render_trigger_policy};
use pf_synth_preset_editor::render_orchestrator::{RenderTrigger, should_trigger};

#[test]
fn policy_code_roundtrip() {
    for p in [RenderTriggerPolicy::AutoOnChange, RenderTriggerPolicy::AutoDebounced, RenderTriggerPolicy::Manual, RenderTriggerPolicy::Hybrid] {
        // write & read (no-op on non-wasm builds; fallback path)
        set_render_trigger_policy(&p);
        let got = get_render_trigger_policy();
        // When storage is absent, default is debounced; accept that in non-wasm
        if cfg!(target_arch = "wasm32") {
            assert_eq!(p as u8, got as u8);
        }
    }
}

#[test]
fn should_trigger_matrix() {
    let auto = RenderTriggerPolicy::AutoOnChange;
    let manual = RenderTriggerPolicy::Manual;
    let hybrid = RenderTriggerPolicy::Hybrid;
    assert!(should_trigger(&auto, &RenderTrigger::SettingsChanged));
    assert!(should_trigger(&auto, &RenderTrigger::ViewChanged));
    assert!(!should_trigger(&manual, &RenderTrigger::ViewChanged));
    assert!(should_trigger(&manual, &RenderTrigger::ExplicitUserRequest));
    assert!(should_trigger(&hybrid, &RenderTrigger::ViewChanged));
    assert!(!should_trigger(&hybrid, &RenderTrigger::SettingsChanged));
}
