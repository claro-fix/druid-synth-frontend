use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ParamsProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    /// Radius scale in pixels (f64), must be >= 12.0
    pub r_scale_px: UseStateHandle<f64>,
    /// Optional external state for C param (1..=12)
    pub c_param: Option<UseStateHandle<u32>>, 
    /// Debounced render trigger (SettingsChanged)
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
}

#[function_component(PfSynthParamsPanel)]
pub fn pfsynth_params_panel(props: &ParamsProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() { t.cancel(); }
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
            let (a, b) = match which { "evolution" => (p.evolution.alpha, p.evolution.beta), _ => (p.yarn.alpha, p.yarn.beta) };
            let new_a = alpha_opt.unwrap_or(a); let new_b = beta_opt.unwrap_or(b);
            let ok = (0.0..=1.0).contains(&new_a) && (0.0..=1.0).contains(&new_b);
            if !ok {
                if let Some(api) = toast_api.as_ref() { api.add.emit(crate::components::toast::ToastRequest { message: format!("{} must be in [0,1]", which), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Error), duration_ms: Some(2500) }); }
                return;
            }
            if which == "evolution" { p.evolution.alpha = new_a; p.evolution.beta = new_b; } else { p.yarn.alpha = new_a; p.yarn.beta = new_b; }
            preset.set(p);
            schedule_render.emit(());
        }
    };

    // Integer C param 1..12
    let on_c_change = {
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        let c_state = props.c_param.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(val) = t.value().parse::<u32>() {
                    match crate::validation::validate_c(val) {
                        Ok(c_ok) => {
                            if let Some(h) = c_state.as_ref() { h.set(c_ok); }
                            crate::render_orchestrator::set_global_c_param(c_ok);
                            schedule_render.emit(());
                        }
                        Err(msg) => { if let Some(api) = toast_api.as_ref() { api.add.emit(crate::components::toast::ToastRequest { message: msg.into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Error), duration_ms: Some(2500) }); } }
                    }
                }
            }
        })
    };

    // Scale px (>= 12.0). Bias fixed at 0.0 (read-only).
    let on_scale_change = {
        let r_scale = props.r_scale_px.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value_as_number();
                match crate::validation::validate_scale_px(raw) {
                    Ok(v) => { r_scale.set(v); schedule_render.emit(()); }
                    Err(msg) => { if let Some(api) = toast_api.as_ref() { api.add.emit(crate::components::toast::ToastRequest { message: msg.into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Error), duration_ms: Some(2500) }); } }
                }
            }
        })
    };

    let p = (*props.preset).clone();
    let c_placeholder = "1".to_string();
    html! {
        <div class="panel" data-testid="panel-pfsynth-params" style="display:flex; flex-direction:column; gap:12px;">
            <h3>{"PF Synth Parameters"}</h3>
            <div style="display:grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items:center;">
                // Evol/Yarn
                <label for="p-e-a">{"Eα"}</label>
                <input id="p-e-a" type="range" min="0" max="1" step="0.001" value={format!("{:.3}", p.evolution.alpha)} oninput={Callback::from({ let set_pair=set_pair.clone(); move |e: InputEvent| { if let Some(t)=e.target_dyn_into::<web_sys::HtmlInputElement>(){ set_pair("evolution", Some(t.value_as_number() as f32), None); } } })} />
                <label for="p-e-b">{"Eβ"}</label>
                <input id="p-e-b" type="range" min="0" max="1" step="0.001" value={format!("{:.3}", p.evolution.beta)} oninput={Callback::from({ let set_pair=set_pair.clone(); move |e: InputEvent| { if let Some(t)=e.target_dyn_into::<web_sys::HtmlInputElement>(){ set_pair("evolution", None, Some(t.value_as_number() as f32)); } } })} />
                <label for="p-y-a">{"Yα"}</label>
                <input id="p-y-a" type="range" min="0" max="1" step="0.001" value={format!("{:.3}", p.yarn.alpha)} oninput={Callback::from({ let set_pair=set_pair.clone(); move |e: InputEvent| { if let Some(t)=e.target_dyn_into::<web_sys::HtmlInputElement>(){ set_pair("yarn", Some(t.value_as_number() as f32), None); } } })} />
                <label for="p-y-b">{"Yβ"}</label>
                <input id="p-y-b" type="range" min="0" max="1" step="0.001" value={format!("{:.3}", p.yarn.beta)} oninput={Callback::from({ let set_pair=set_pair.clone(); move |e: InputEvent| { if let Some(t)=e.target_dyn_into::<web_sys::HtmlInputElement>(){ set_pair("yarn", None, Some(t.value_as_number() as f32)); } } })} />
                // C parameter
                <label for="p-c">{"C (copies)"}</label>
                <input id="p-c" data-testid="p-c" type="number" min="1" max="12" step="1" value={c_placeholder} oninput={on_c_change} />
                // Scale & Bias
                <label for="p-scale">{"Scale (px)"}</label>
                <input id="p-scale" data-testid="p-scale" type="number" min="12" step="1" value={format!("{:.0}", *props.r_scale_px)} oninput={on_scale_change} />
                <label for="p-bias">{"Bias (px)"}</label>
                <input id="p-bias" data-testid="p-bias" type="number" value="0" readonly=true />
            </div>
        </div>
    }
}
