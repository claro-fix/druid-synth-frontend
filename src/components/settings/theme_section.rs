use yew::prelude::*;

const DEFAULT_THEME: &str = "Dark"; // Dark|Light

#[function_component(ThemeSection)]
pub fn theme_section() -> Html {
    // Read current value from persistence
    let theme_current = crate::persistence::get_string(crate::persistence::keys::THEME, DEFAULT_THEME);

    let on_theme = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value();
        crate::persistence::set_string(crate::persistence::keys::THEME, &v);
        // Apply instantly by toggling body class if wasm
        #[cfg(target_arch = "wasm32")]
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = doc.body() {
                let _ = body.class_list().remove_1("theme-dark");
                let _ = body.class_list().remove_1("theme-light");
                let _ = body.class_list().add_1(if v == "Light" { "theme-light" } else { "theme-dark" });
            }
        }
    });

    html! {
        <div class="field">
            <label for="theme">{"Theme"}</label>
            <select id="theme" onchange={on_theme}>
                <option value="Dark" selected={theme_current == "Dark"}>{"Dark"}</option>
                <option value="Light" selected={theme_current == "Light"}>{"Light"}</option>
            </select>
            <p class="hint">{"Switch between Dark and Light. Applies instantly."}</p>
        </div>
    }
}
