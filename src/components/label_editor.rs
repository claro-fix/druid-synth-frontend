use yew::prelude::*;

/// State machine for label editing: draft vs committed.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelState {
    pub draft: String,
    pub committed: String,
}

impl LabelState {
    pub fn new(committed: impl Into<String>) -> Self {
        let c = committed.into();
        Self { draft: c.clone(), committed: c }
    }
    pub fn set_draft(&mut self, s: impl Into<String>) {
        self.draft = s.into();
    }
    pub fn commit(&mut self) {
        self.committed = self.draft.clone();
    }
    pub fn undo(&mut self) {
        self.draft = self.committed.clone();
    }
    pub fn is_dirty(&self) -> bool {
        self.draft != self.committed
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct LabelEditorProps {
    /// External label state handle (Option<String>) to integrate with preset or persistence.
    pub label_handle: UseStateHandle<Option<String>>,
    /// Callback fired when a new committed value is produced (after Enter/blur commit).
    pub on_commit: Callback<Option<String>>,
}

#[function_component(LabelEditor)]
pub fn label_editor(props: &LabelEditorProps) -> Html {
    let mut initial = "".to_string();
    if let Some(v) = (*props.label_handle).as_ref() {
        initial = v.clone();
    }
    let state = use_state(|| LabelState::new(initial.clone()));
    // Update internal draft when external committed changes (if not dirty locally)
    {
        let state = state.clone();
        let external_label = (*props.label_handle).clone();
        use_effect_with(external_label, move |lab: &Option<String>| {
            // Only sync if local not dirty to avoid stomping user edits
            if !state.is_dirty() {
                let next_committed = lab.clone().unwrap_or_default();
                if state.committed != next_committed {
                    let mut s = (*state).clone();
                    s.committed = next_committed.clone();
                    s.draft = next_committed;
                    state.set(s);
                }
            }
            || ()
        });
    }
    let on_input = {
        let state = state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let mut s = (*state).clone();
                s.set_draft(inp.value());
                state.set(s);
            }
        })
    };
    let commit_current = {
        let state = state.clone();
        let label_handle = props.label_handle.clone();
        let on_commit_cb = props.on_commit.clone();
        Callback::from(move |_e: FocusEvent| {
            let mut s = (*state).clone();
            if s.is_dirty() {
                s.commit();
            }
            // Treat empty committed string as None
            let committed_opt = if s.committed.trim().is_empty() { None } else { Some(s.committed.clone()) };
            let committed_for_log = committed_opt.clone();
            state.set(s);
            label_handle.set(committed_opt.clone());
            on_commit_cb.emit(committed_opt);
            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&format!("pfse:label:commit {:?}", committed_for_log).into());
        })
    };
    let on_keydown = {
        let state = state.clone();
        let label_handle = props.label_handle.clone();
        let on_commit_cb = props.on_commit.clone();
        Callback::from(move |e: KeyboardEvent| match e.key().as_str() {
            "Enter" => {
                e.prevent_default();
                let mut s = (*state).clone();
                if s.is_dirty() {
                    s.commit();
                }
                let committed_opt = if s.committed.trim().is_empty() { None } else { Some(s.committed.clone()) };
                let committed_for_log = committed_opt.clone();
                state.set(s);
                label_handle.set(committed_opt.clone());
                on_commit_cb.emit(committed_opt);
                #[cfg(target_arch = "wasm32")]
                web_sys::console::log_1(&format!("pfse:label:commit {:?}", committed_for_log).into());
            }
            "Escape" => {
                e.prevent_default();
                let mut s = (*state).clone();
                if s.is_dirty() {
                    s.undo();
                }
                let draft_after = s.draft.clone();
                state.set(s);
                #[cfg(target_arch = "wasm32")]
                web_sys::console::log_1(&format!("pfse:label:undo to '{}' via Escape", draft_after).into());
            }
            _ => {}
        })
    };
    let undo_action = {
        let state = state.clone();
        Callback::from(move |_| {
            let mut s = (*state).clone();
            if s.is_dirty() {
                s.undo();
            }
            let draft_after = s.draft.clone();
            state.set(s);
            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&format!("pfse:label:undo to '{}'", draft_after).into());
        })
    };
    let dirty = state.is_dirty();
    html! {
        <div class="label-editor stack-4" data-testid="label-editor" aria-label="Preset label editor">
            <div class="row-1fr-auto items-center gap-4">
                <input
                    id="label-input"
                    data-testid="label-input"
                    class="input"
                    type="text"
                    value={state.draft.clone()}
                    oninput={on_input}
                    onblur={commit_current.clone()}
                    onkeydown={on_keydown}
                    aria-label="Preset label input"
                    placeholder="Enter label" />
                <button
                    id="label-undo-btn"
                    data-testid="label-undo-btn"
                    class={classes!("btn", if dirty {"btn-critical"} else {"btn"})}
                    onclick={undo_action}
                    disabled={!dirty}
                    aria-label="Undo label change"
                >{"Undo"}</button>
            </div>
            <div aria-live="polite" class="sr-only" id="label-live" data-testid="label-live">{ if dirty { "Label edited" } else { "Label clean" } }</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn label_state_transitions() {
        let mut ls = LabelState::new("Alpha");
        assert!(!ls.is_dirty());
        ls.set_draft("Beta");
        assert!(ls.is_dirty());
        ls.undo();
        assert_eq!(ls.draft, "Alpha");
        ls.set_draft("Beta");
        ls.commit();
        assert_eq!(ls.committed, "Beta");
        assert!(!ls.is_dirty());
        ls.set_draft("   ");
        assert!(ls.is_dirty());
    }
}
