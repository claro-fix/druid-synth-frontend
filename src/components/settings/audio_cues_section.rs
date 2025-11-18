use yew::prelude::*;

#[function_component(AudioCuesSection)]
pub fn audio_cues_section() -> Html {
    let app_ctx = use_context::<crate::settings::AppSettingsContext>();

    let audio_enabled = app_ctx
        .as_ref()
        .map(|c| c.settings.audio_cues_enabled)
        .unwrap_or(true);

    let on_audio_enabled = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |e: Event| {
            if let Some(ctx) = app_ctx.as_ref() {
                let inp = e
                    .target_dyn_into::<web_sys::HtmlInputElement>()
                    .expect("checkbox element");
                ctx.set_audio_cues_enabled.clone().emit(inp.checked());
            }
        })
    };

    let decay = app_ctx
        .as_ref()
        .map(|c| c.settings.notify_duration_decay)
        .unwrap_or(5.0);
    let f0 = app_ctx
        .as_ref()
        .map(|c| c.settings.notify_f0_norm)
        .unwrap_or(0.5);
    let dynr = app_ctx
        .as_ref()
        .map(|c| c.settings.notify_dyn_range)
        .unwrap_or(0.6);

    html! {
        <>
            <div class="field">
                <label for="audio-enabled">{"Enable audio cues"}</label>
                <input id="audio-enabled" type="checkbox" checked={audio_enabled} onchange={on_audio_enabled} />
            </div>
            <div class="field" aria-readonly="true">
                <p class="hint">{ format!("Decay {:.1}s • f0 {:.0}% • dyn {:.0}%", decay, f0*100.0, dynr*100.0) }</p>
            </div>
        </>
    }
}
