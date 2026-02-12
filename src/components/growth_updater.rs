use yew::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use gloo::timers::callback::Timeout;

/// Callback signature for the canonical set_pair updater: (which, alpha_opt, beta_opt)
pub type SetPair = Callback<(&'static str, Option<f32>, Option<f32>)>;

/// Create a `SetPair` callback that mirrors the behaviour of the original
/// `set_pair` closure in `pfsynth_params_panel.rs` (validation, toast on error,
/// and a 250ms debounced `schedule_render`).
///
/// `after_commit` (optional) is invoked after validation succeeds and before
/// the debounced render is scheduled; it receives the resolved pair values
/// (new_a, new_b) alongside the `which` selector.
pub fn make_set_pair_with_hook(
    preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    toast_api: Option<crate::components::toast::ToastApi>,
    after_commit: Option<Callback<(&'static str, f32, f32)>>,
) -> SetPair {
    let debounce: Rc<RefCell<Option<Timeout>>> = Rc::new(RefCell::new(None));

    let schedule_render = {
        let debounce = debounce.clone();
        let rt = render_trigger.clone();
        Callback::from(move |_| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            let handle = Timeout::new(250, move || {
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
            });
            *debounce.borrow_mut() = Some(handle);
        })
    };

    let preset_handle = preset.clone();
    let toast = toast_api.clone();

    Callback::from(move |(which, alpha_opt, beta_opt): (&'static str, Option<f32>, Option<f32>)| {
        let mut p = (*preset_handle).clone();
        let (a, b) = if which == "evolution" { (p.evolution.alpha, p.evolution.beta) } else { (p.yarn.alpha, p.yarn.beta) };
        let new_a = alpha_opt.unwrap_or(a);
        let new_b = beta_opt.unwrap_or(b);

        // Range-check behaviour: evolution in [0,1], yarn in [0,2]
        let (min_allowed, max_allowed) = if which == "yarn" { (0.0_f32, 2.0_f32) } else { (0.0_f32, 1.0_f32) };
        let ok = (min_allowed..=max_allowed).contains(&new_a) && (min_allowed..=max_allowed).contains(&new_b);
        if !ok {
            if let Some(api) = toast.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: format!("{} must be in [{:.0},{:.0}]", which, min_allowed, max_allowed),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Error),
                    duration_ms: Some(2500),
                });
            }
            return;
        }

        if which == "evolution" {
            p.evolution.alpha = new_a;
            p.evolution.beta = new_b;
        } else {
            p.yarn.alpha = new_a;
            p.yarn.beta = new_b;
        }

        if let Some(cb) = after_commit.as_ref() {
            cb.emit((which, new_a, new_b));
        }

        preset_handle.set(p);
        schedule_render.emit(());
    })
}

/// Backward-compatible helper without an `after_commit` hook.
pub fn make_set_pair(
    preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    toast_api: Option<crate::components::toast::ToastApi>,
) -> SetPair {
    make_set_pair_with_hook(preset, render_trigger, toast_api, None)
}
