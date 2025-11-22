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
    // We no longer debounce on every intermediate slider move to avoid focus/pointer loss.
    // Instead, we trigger the render only on interaction end (pointerup or blur) with a short trailing debounce.
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            *debounce.borrow_mut() = Some(gloo::timers::callback::Timeout::new(120, move || {
                rt2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            }));
        })
    };

    let set_pair = {
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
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
        }
    };

    let p = (*props.preset).clone();
    let on_ea_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("evolution", Some(t.value_as_number() as f32), None);
            }
        })
    };
    let on_ea_end = {
        let schedule_render = schedule_render.clone();
        Callback::from(move |_e: web_sys::PointerEvent| schedule_render.emit(()))
    };
    let on_ea_blur = {
        let schedule_render = schedule_render.clone();
        Callback::from(move |_e: web_sys::FocusEvent| schedule_render.emit(()))
    };
    let on_eb_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("evolution", None, Some(t.value_as_number() as f32));
            }
        })
    };
    let on_eb_end = {
        let schedule_render = schedule_render.clone();
        Callback::from(move |_e: web_sys::PointerEvent| schedule_render.emit(()))
    };
    let on_eb_blur = {
        let schedule_render = schedule_render.clone();
        Callback::from(move |_e: web_sys::FocusEvent| schedule_render.emit(()))
    };
    let on_ya_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                set_pair("yarn", Some(t.value_as_number() as f32), None);
            }
        })
    };
    let on_yb_input = {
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
            <div class="grid-2 cols-center">
                <label for="slider-e-a">{"Eα"}</label>
                <input id="slider-e-a" data-testid="slider-e-a" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.evolution.alpha)} oninput={on_ea_input} onpointerup={on_ea_end.clone()} onblur={on_ea_blur.clone()} />

                <label for="slider-e-b">{"Eβ"}</label>
                <input id="slider-e-b" data-testid="slider-e-b" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.evolution.beta)} oninput={on_eb_input} onpointerup={on_eb_end.clone()} onblur={on_eb_blur.clone()} />

                <label for="slider-y-a">{"Yα"}</label>
                <input id="slider-y-a" data-testid="slider-y-a" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.yarn.alpha)} oninput={on_ya_input} />

                <label for="slider-y-b">{"Yβ"}</label>
                <input id="slider-y-b" data-testid="slider-y-b" type="range" min="0" max="1" step="0.001"
                    value={format!("{:.3}", p.yarn.beta)} oninput={on_yb_input} />
            </div>
        </div>
    }
}
