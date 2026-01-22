use yew::prelude::*;

/// API surface returned by the baseline hook for save/restore controls
#[derive(Clone, PartialEq)]
pub struct BaselineApi {
    pub present: bool,
    pub save: Callback<()>,
    pub restore: Callback<()>,
}

/// Encapsulates baseline snapshot load/apply/save/restore behavior.
/// - Loads and applies persisted baseline on mount if present.
/// - Exposes save/restore callbacks and a present flag for UI wiring.
#[hook]
pub fn use_baseline_api(
    preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    scale_px_state: UseStateHandle<u32>,
    c_state: UseStateHandle<u32>,
    activations: UseStateHandle<Vec<f32>>,
    muted: UseStateHandle<Vec<bool>>,
    acts_reset_token: UseStateHandle<u64>,
    render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
) -> BaselineApi {
    let baseline_snapshot = use_state(|| None::<crate::snapshots::baseline::BaselineSnapshot>);

    // On mount: if a snapshot exists, apply it and set present=true
    {
    let baseline_snapshot = baseline_snapshot.clone();
        let preset = preset.clone();
        let scale_px_state = scale_px_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let c_state_mount = c_state.clone();
        use_effect_with((), move |_| {
            crate::log("BaselineHook: apply on mount if persisted");
            if let Some(bs) = crate::persistence::get_json::<crate::snapshots::baseline::BaselineSnapshot>(
                crate::persistence::keys::BASELINE_SNAPSHOT,
            ) {
                bs.apply(&preset, &scale_px_state, &c_state_mount, &activations, &muted);
                baseline_snapshot.set(Some(bs));
            }
            || ()
        });
    }

    // Toast API for notifications
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Save callback
    let save = {
        let preset = preset.clone();
        let scale_px_state = scale_px_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let c_state_local = c_state.clone();
    let baseline_snapshot = baseline_snapshot.clone();
    let toast_api = toast_api.clone();
        Callback::from(move |_: ()| {
            let snap = crate::snapshots::baseline::BaselineSnapshot::capture(
                &preset,
                *scale_px_state,
                *c_state_local,
                &activations,
                &muted,
            );
            baseline_snapshot.set(Some(snap.clone()));
            crate::persistence::set_json(crate::persistence::keys::BASELINE_SNAPSHOT, &snap);
            if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "Baseline snapshot saved".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Restore callback: apply persisted baseline, bump reset token, trigger a settings-changed render
    let restore = {
        let preset = preset.clone();
        let scale_px_state = scale_px_state.clone();
        let c_state_local = c_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let acts_reset_token = acts_reset_token.clone();
    let toast_api = toast_api.clone();
        let render_trigger_cb = render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(bs) = crate::persistence::get_json::<crate::snapshots::baseline::BaselineSnapshot>(
                crate::persistence::keys::BASELINE_SNAPSHOT,
            ) {
                bs.apply(&preset, &scale_px_state, &c_state_local, &activations, &muted);
                let next = (*acts_reset_token).wrapping_add(1);
                acts_reset_token.set(next);
                render_trigger_cb.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Baseline snapshot restored".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            } else if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "No baseline snapshot saved yet".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Warn),
                    duration_ms: None,
                });
            }
        })
    };

    BaselineApi { present: (*baseline_snapshot).is_some(), save, restore }
}
