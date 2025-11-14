use yew::prelude::*;

/// Evol/Yarn control panel with four sliders in [0,1].
/// No clamping: out-of-range values are rejected and surface an error toast.
#[derive(Properties, PartialEq, Clone)]
pub struct EvolYarnProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    /// Debounced render trigger callback. Called with SettingsChanged after 250 ms of inactivity.
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
}

#[function_component(EvolYarnPanel)]
pub fn evolyarn_panel(props: &EvolYarnProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            });
            *debounce.borrow_mut() = Some(handle);
        })
    };

    let set_pair = {
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        move |which: &'static str, alpha_opt: Option<f32>, beta_opt: Option<f32>| {
            let mut p = (*preset).clone();
            let (a, b) = match which {
                "evolution" => (p.evolution.alpha, p.evolution.beta),
                _ => (p.yarn.alpha, p.yarn.beta),
            };
            let new_a = alpha_opt.unwrap_or(a);
            let new_b = beta_opt.unwrap_or(b);
            // Validation: strictly reject out-of-range
            let ok = (0.0..=1.0).contains(&new_a) && (0.0..=1.0).contains(&new_b);
            if !ok {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: format!("{} values must be in [0,1]", which).into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Error),
                        duration_ms: Some(2500),
                    });
                }
                return;
            }
            match which {
                "evolution" => {
                    p.evolution.alpha = new_a;
                    p.evolution.beta = new_b;
                }
                _ => {
                    p.yarn.alpha = new_a;
                    p.yarn.beta = new_b;
                }
            }
            preset.set(p);
            schedule_render.emit(());
        }
    };

    let p = (*props.preset).clone();
    let on_ea = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("evolution", Some(t.value_as_number() as f32), None);
            }
        })
    };
    let on_eb = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("evolution", None, Some(t.value_as_number() as f32));
            }
        })
    };
    let on_ya = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("yarn", Some(t.value_as_number() as f32), None);
            }
        })
    };
    let on_yb = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("yarn", None, Some(t.value_as_number() as f32));
            }
        })
    };

    html! {
        <div class="panel" data-testid="panel-evolyarn">
            <h3>{"Evolution & Yarn"}</h3>
            <div style="display:grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items:center;">
                <label for="slider-e-a">{"Eα"}</label>
                <input id="slider-e-a" data-testid="slider-e-a" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.evolution.alpha)} oninput={on_ea} />

                <label for="slider-e-b">{"Eβ"}</label>
                <input id="slider-e-b" data-testid="slider-e-b" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.evolution.beta)} oninput={on_eb} />

                <label for="slider-y-a">{"Yα"}</label>
                <input id="slider-y-a" data-testid="slider-y-a" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.yarn.alpha)} oninput={on_ya} />

                <label for="slider-y-b">{"Yβ"}</label>
                <input id="slider-y-b" data-testid="slider-y-b" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.yarn.beta)} oninput={on_yb} />
            </div>
        </div>
    }
}
