use yew::prelude::*;

const DEFAULT_SHOW_RECENT_IN_CANVAS: bool = true;

#[function_component(RecentToggleSection)]
pub fn recent_toggle_section() -> Html {
    let app_ctx = use_context::<crate::settings::AppSettingsContext>();
    let show_recent = app_ctx
        .as_ref()
        .map(|c| c.settings.show_recent_in_canvas)
        .unwrap_or(DEFAULT_SHOW_RECENT_IN_CANVAS);
    let on_show_recent = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |e: Event| {
            if let Some(cb) = app_ctx.as_ref().map(|c| c.set_show_recent_in_canvas.clone()) {
                let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
                cb.emit(inp.checked());
            }
        })
    };

    html! {
        <div class="field">
            <label for="show-recent">{"Show Recent in Canvas"}</label>
            <input id="show-recent" type="checkbox" checked={show_recent} onchange={on_show_recent} />
            <p class="hint">{"Display previous render side-by-side when space allows."}</p>
        </div>
    }
}
