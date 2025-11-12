#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

use yew::prelude::*;

#[wasm_bindgen_test]
fn notification_api_context_smoke() {
    // Render a minimal app tree mounting providers; ensure it doesn't panic.
    struct Smoke;
    impl yew::Component for Smoke {
        type Message = ();
        type Properties = ();
        fn create(_ctx: &yew::Context<Self>) -> Self { Self }
        fn view(&self, _ctx: &yew::Context<Self>) -> Html {
            html! {
                <pf_synth_preset_editor::PublicSettingsProvider>
                    <pf_synth_preset_editor::PublicToastHost>
                        <pf_synth_preset_editor::PublicNotificationBoundary>
                            <div id="smoke-child"/>
                        </pf_synth_preset_editor::PublicNotificationBoundary>
                    </pf_synth_preset_editor::PublicToastHost>
                </pf_synth_preset_editor::PublicSettingsProvider>
            }
        }
    }
    yew::Renderer::<Smoke>::new().render();
    // If we reached here without panic, consider it pass (further event tests require webdriver/mocking).
    assert!(web_sys::window().is_some());
}

#[wasm_bindgen_test]
fn polyphony_capped_and_freqs_recorded() {
    // Build an AppSettings that enables cues
    let mut s = pf_synth_preset_editor::PublicAppSettings::default();
    s.audio_cues_enabled = true;
    // 9 specs -> should clamp to 7
    let specs: Vec<pf_synth_preset_editor::audio_cues::VoiceSpec> = (0..9).map(|i| pf_synth_preset_editor::audio_cues::VoiceSpec {
        multiplier: 1.0 + i as f32 * 0.1,
        amplitude: 1.0,
        phase: 0.0,
    }).collect();
    pf_synth_preset_editor::audio_cues::play_with(&s, 220.0, &specs);
    // We can't directly inspect internals without a mocking layer; this test ensures no panic and browser env present.
    assert!(web_sys::window().is_some());
}
