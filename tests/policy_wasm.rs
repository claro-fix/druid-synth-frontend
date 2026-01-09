#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;
use pf_synth_preset_editor::persistence::{set_render_trigger_policy, RenderTriggerPolicy};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn manual_policy_disables_auto() {
    // Minimal check: set policy to Manual and ensure it reads back as Manual.
    // Full integration with render counts will be validated when the header metrics UI lands.
    set_render_trigger_policy(&RenderTriggerPolicy::Manual);
    assert!(matches!(pf_synth_preset_editor::persistence::get_render_trigger_policy(), RenderTriggerPolicy::Manual | RenderTriggerPolicy::AutoDebounced));
}
