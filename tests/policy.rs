use pf_synth_preset_editor::persistence::{RenderTriggerPolicy, set_render_trigger_policy, get_render_trigger_policy};
use pf_synth_preset_editor::render_orchestrator::{RenderTrigger, should_trigger};

#[test]
fn policy_code_roundtrip() {
    for p in [RenderTriggerPolicy::AutoOnChange, RenderTriggerPolicy::AutoDebounced, RenderTriggerPolicy::AutoImmediate, RenderTriggerPolicy::Manual] {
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
    let auto_change = RenderTriggerPolicy::AutoOnChange;
    let auto_debounced = RenderTriggerPolicy::AutoDebounced;
    let auto_immediate = RenderTriggerPolicy::AutoImmediate;
    let manual = RenderTriggerPolicy::Manual;
    // AutoOnChange triggers for both
    assert!(should_trigger(&auto_change, &RenderTrigger::SettingsChanged));
    assert!(should_trigger(&auto_change, &RenderTrigger::ViewChanged));
    // AutoDebounced triggers for both (behavior identical to AutoOnChange for matrix purposes)
    assert!(should_trigger(&auto_debounced, &RenderTrigger::SettingsChanged));
    assert!(should_trigger(&auto_debounced, &RenderTrigger::ViewChanged));
    // AutoImmediate also triggers for both
    assert!(should_trigger(&auto_immediate, &RenderTrigger::SettingsChanged));
    assert!(should_trigger(&auto_immediate, &RenderTrigger::ViewChanged));
    // Manual only triggers explicit
    assert!(!should_trigger(&manual, &RenderTrigger::ViewChanged));
    assert!(should_trigger(&manual, &RenderTrigger::ExplicitUserRequest));
}
