use yew::prelude::*;

/// Toolbar actions for per-selection batch operations.
///
/// Contract: emits op strings understood by the parent grid ("activate", "deactivate", "toggle", "to_binary").
#[derive(Properties, PartialEq, Clone)]
pub struct ActivationBatchActionsProps {
    /// Callback to emit an operation label.
    pub on_emit: Callback<&'static str>,
}

#[function_component(ActivationBatchActions)]
pub fn activation_batch_actions(props: &ActivationBatchActionsProps) -> Html {
    html! {
        <>
            <button class="btn btn--ghost" onclick={{ let on_emit = props.on_emit.clone(); Callback::from(move |_| on_emit.emit("activate")) }}>{"Activate"}</button>
            <button class="btn btn--ghost" onclick={{ let on_emit = props.on_emit.clone(); Callback::from(move |_| on_emit.emit("deactivate")) }}>{"Deactivate"}</button>
            <button class="btn btn--ghost" onclick={{ let on_emit = props.on_emit.clone(); Callback::from(move |_| on_emit.emit("toggle")) }}>{"Toggle"}</button>
        </>
    }
}
