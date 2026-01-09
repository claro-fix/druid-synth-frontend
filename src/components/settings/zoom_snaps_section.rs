use yew::prelude::*;

use crate::components::settings::helpers::{format_zoom_snaps, parse_zoom_snaps_str, DEFAULT_ZOOM_SNAPS};

#[function_component(ZoomSnapsSection)]
pub fn zoom_snaps_section() -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    let snaps_vec = crate::persistence::get_f32_array(crate::persistence::keys::ZOOM_SNAPS, DEFAULT_ZOOM_SNAPS);
    let snaps_text = use_state(|| format_zoom_snaps(&snaps_vec));
    let on_snaps_input = {
        let snaps_text = snaps_text.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                snaps_text.set(inp.value());
            }
        })
    };
    let on_snaps_blur = {
        let snaps_text = snaps_text.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let norm = parse_zoom_snaps_str(&snaps_text);
            let s = format_zoom_snaps(&norm);
            if let Some(api) = toast_api.clone() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: format!("Zoom snaps normalized to [{}]", s),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
            crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, &norm);
            snaps_text.set(s);
        })
    };

    html! {
        <div class="field">
            <label for="zoom-snaps">{"Zoom snaps"}</label>
            <input id="zoom-snaps" type="text" value={(*snaps_text).clone()} oninput={on_snaps_input} onblur={on_snaps_blur} />
            <p class="hint">{"Comma-separated list. Normalized to [0.25, 6.0]."}</p>
        </div>
    }
}
