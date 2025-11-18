use yew::prelude::*;

/// Undo/Redo controls with disabled state derived by parent.
#[derive(Properties, PartialEq, Clone)]
pub struct UndoRedoControlsProps {
    pub can_undo: bool,
    pub can_redo: bool,
    pub on_undo: Callback<MouseEvent>,
    pub on_redo: Callback<MouseEvent>,
}

#[function_component(UndoRedoControls)]
pub fn undo_redo_controls(props: &UndoRedoControlsProps) -> Html {
    html! {
        <>
            <button class="btn" onclick={props.on_undo.clone()} disabled={!props.can_undo}>{"Undo"}</button>
            <button class="btn" onclick={props.on_redo.clone()} disabled={!props.can_redo}>{"Redo"}</button>
        </>
    }
}
