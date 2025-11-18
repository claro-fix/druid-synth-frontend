use yew::prelude::*;

use crate::components::toast::{ToastApi, ToastRequest, ToastKind};

const DEFAULT_EXPORT_INCLUDE_LABEL: bool = true;
const DEFAULT_EXPORT_FORMAT: &str = "PNG";
const DEFAULT_EXPORT_FILENAME_PATTERN: &str = "{label}--{hash8}.png";
const DEFAULT_EXPORT_EMBED_METADATA: bool = false;

#[function_component(ExportSection)]
pub fn export_section() -> Html {
    let toast_api = use_context::<ToastApi>();

    // Persistence-backed fields
    let include_label = crate::persistence::get_bool(
        crate::persistence::keys::EXPORT_INCLUDE_LABEL,
        DEFAULT_EXPORT_INCLUDE_LABEL,
    );
    let on_include_label = Callback::from(move |e: Event| {
        let inp = e
            .target_dyn_into::<web_sys::HtmlInputElement>()
            .expect("checkbox element");
        crate::persistence::set_bool(
            crate::persistence::keys::EXPORT_INCLUDE_LABEL,
            inp.checked(),
        );
    });

    let export_format = crate::persistence::get_string(
        crate::persistence::keys::EXPORT_FORMAT,
        DEFAULT_EXPORT_FORMAT,
    );
    let on_export_format = Callback::from(move |e: Event| {
        let sel = e
            .target_dyn_into::<web_sys::HtmlSelectElement>()
            .expect("select element");
        crate::persistence::set_string(
            crate::persistence::keys::EXPORT_FORMAT,
            &sel.value(),
        );
    });

    let embed_meta = crate::persistence::get_bool(
        crate::persistence::keys::EXPORT_EMBED_METADATA,
        DEFAULT_EXPORT_EMBED_METADATA,
    );
    let on_embed_meta = Callback::from(move |e: Event| {
        let inp = e
            .target_dyn_into::<web_sys::HtmlInputElement>()
            .expect("checkbox element");
        crate::persistence::set_bool(
            crate::persistence::keys::EXPORT_EMBED_METADATA,
            inp.checked(),
        );
    });

    // DPI: 0 means disabled. Persist directly on change.
    let export_dpi = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);
    let on_export_dpi = Callback::from(move |e: Event| {
        let sel = e
            .target_dyn_into::<web_sys::HtmlSelectElement>()
            .expect("select element");
        let v = sel.value().parse::<u32>().unwrap_or(0);
        crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, v);
    });

    // Filename pattern: keep a local buffer while typing, persist on blur.
    let pattern_text = use_state(|| {
        crate::persistence::get_string(
            crate::persistence::keys::EXPORT_FILENAME_PATTERN,
            DEFAULT_EXPORT_FILENAME_PATTERN,
        )
    });
    let on_pattern_input = {
        let pattern_text = pattern_text.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                pattern_text.set(inp.value());
            }
        })
    };
    let on_pattern_blur = {
        let pattern_text = pattern_text.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let s = (*pattern_text).clone();
            crate::persistence::set_string(
                crate::persistence::keys::EXPORT_FILENAME_PATTERN,
                &s,
            );
            // Warn for non-deterministic tokens
            if (s.contains("{date}") || s.contains("{time}")) && toast_api.is_some() {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(ToastRequest {
                        message: "Note: {date}/{time} introduce non-determinism.".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
        })
    };

    html! {
        <>
            <div class="field">
                <label for="export-label">{"Include label in export"}</label>
                <input id="export-label" type="checkbox" checked={include_label} onchange={on_include_label} />
            </div>
            <div class="field">
                <label for="export-format">{"Default format"}</label>
                <select id="export-format" onchange={on_export_format}>
                    <option value="PNG" selected={export_format=="PNG"}>{"PNG"}</option>
                </select>
            </div>
            <div class="field">
                <label for="export-embed-meta">{"Embed metadata (tEXt)"}</label>
                <input id="export-embed-meta" type="checkbox" checked={embed_meta} onchange={on_embed_meta} />
                <p class="hint">{"Adds preset, hash, size, and include_label to PNG as tEXt chunks when supported."}</p>
            </div>
            <div class="field">
                <label for="export-dpi">{"DPI hint"}</label>
                <select id="export-dpi" onchange={on_export_dpi}>
                    { for [0,72,96,150,300].into_iter().map(|d| html!{ <option value={d.to_string()} selected={export_dpi==d}>{ if d==0 { "Disabled".to_string() } else { format!("{} DPI", d) } }</option> }) }
                </select>
                <p class="hint">{"Viewer hint only; does not change pixels. Uses PNG pHYs (pixels-per-meter)."}</p>
            </div>
            <div class="field">
                <label for="export-pattern">{"Export filename pattern"}</label>
                <input id="export-pattern" type="text" value={(*pattern_text).clone()} oninput={on_pattern_input} onblur={on_pattern_blur} />
                {
                    if (*pattern_text).contains("{date}") || (*pattern_text).contains("{time}") {
                        html!{<p class="hint hint-warn">{"Note: {date}/{time} introduce non-determinism."}</p>}
                    } else { html!{} }
                }
            </div>
        </>
    }
}
