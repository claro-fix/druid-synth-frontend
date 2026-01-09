use yew::prelude::*;

const DEFAULT_HISTORY_K: u32 = 8;
const DEFAULT_MAX_HISTORY: u32 = 64;

fn clamp_ge_one(v: u32) -> u32 {
    v.max(1)
}

#[function_component(HistoryControlsSection)]
pub fn history_controls_section() -> Html {
    let app_ctx = use_context::<crate::settings::AppSettingsContext>();
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    let history_k_ctx = app_ctx.as_ref().map(|c| c.settings.history_k as u32).unwrap_or(DEFAULT_HISTORY_K);
    let hist_state = use_state(|| history_k_ctx);
    let on_hist_input = {
        let hist_state = hist_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                hist_state.set(v);
            }
        })
    };
    let on_hist_blur = {
        let app_ctx = app_ctx.clone();
        let hist_state = hist_state.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_ge_one(*hist_state).max(1).min(64);
            if v != *hist_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: format!("History thumbnails clamped to {}", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_history_k.emit(v as usize);
            }
            hist_state.set(v);
        })
    };

    let max_hist_ctx = app_ctx.as_ref().map(|c| c.settings.max_history as u32).unwrap_or(DEFAULT_MAX_HISTORY);
    let max_hist_state = use_state(|| max_hist_ctx);
    let on_max_hist_input = {
        let max_hist_state = max_hist_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                max_hist_state.set(v);
            }
        })
    };
    let on_max_hist_blur = {
        let max_hist_state = max_hist_state.clone();
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_ge_one(*max_hist_state).min(256);
            if v != *max_hist_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: format!("Max history clamped to {}", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_max_history.emit(v as usize);
            }
            max_hist_state.set(v);
        })
    };

    html! {
        <div>
            <div class="field">
                <label for="history-k">{"History thumbnails"}</label>
                <input id="history-k" type="number" min="1" max="64" aria-invalid={( *hist_state < 1 || *hist_state > 64 ).to_string()} value={format!("{}", *hist_state)} oninput={on_hist_input} onblur={on_hist_blur} />
                <p class="hint">{"Visible thumbnails (K). Min 1."}</p>
            </div>
            <div class="field">
                <label for="max-history">{"Max history (memory cap)"}</label>
                <input id="max-history" type="number" min="1" aria-invalid={( *max_hist_state < 1 ).to_string()} value={format!("{}", *max_hist_state)} oninput={on_max_hist_input} onblur={on_max_hist_blur} />
            </div>
        </div>
    }
}
