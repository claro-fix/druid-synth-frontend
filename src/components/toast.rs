use yew::prelude::*;

#[derive(Clone)]
pub struct ToastRequest {
    pub message: String,
    pub action_label: Option<&'static str>,
    pub on_action: Option<Callback<()>>, // invoked when action button clicked
}

#[derive(Clone)]
struct ToastShown {
    id: u64,
    message: String,
    action_label: Option<&'static str>,
    on_action: Option<Callback<()>>,
}

#[derive(Clone, PartialEq)]
pub struct ToastApi {
    pub add: Callback<ToastRequest>,
    pub dismiss: Callback<u64>,
    pub clear: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub struct ToastHostProps {
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ToastHost)]
pub fn toast_host(props: &ToastHostProps) -> Html {
    let toasts = use_state(|| Vec::<ToastShown>::new());
    let next_id = use_state(|| 1_u64);

    let add = {
        let toasts = toasts.clone();
        let next_id = next_id.clone();
        Callback::from(move |req: ToastRequest| {
            let id = *next_id;
            next_id.set(id + 1);
            let mut v = (*toasts).clone();
            v.push(ToastShown { id, message: req.message, action_label: req.action_label, on_action: req.on_action });
            toasts.set(v);
        })
    };
    let dismiss = {
        let toasts = toasts.clone();
        Callback::from(move |id: u64| {
            let mut v = (*toasts).clone();
            if let Some(pos) = v.iter().position(|t| t.id == id) {
                v.remove(pos);
            }
            toasts.set(v);
        })
    };
    let clear = {
        let toasts = toasts.clone();
        Callback::from(move |_: ()| toasts.set(Vec::new()))
    };

    let api = ToastApi { add, dismiss: dismiss.clone(), clear };

    let render_list = (*toasts).clone();
    html! {
        <>
            <ContextProvider<ToastApi> context={api}>
                { for props.children.iter() }
            </ContextProvider<ToastApi>>
            <div style="position: fixed; bottom: 12px; left: 12px; display: flex; flex-direction: column; gap: 8px; z-index: 1000;">
                { for render_list.into_iter().map(|t| {
                    let dismiss_cb = dismiss.clone();
                    let id = t.id;
                    html!{
                        <div key={id} role="status" aria-live="polite" class="toast" style="padding: 8px; border: 1px solid #334; background: #112; color: #cde; display:flex; gap:8px; align-items:center; min-width: 300px; box-shadow: 0 6px 16px rgba(0,0,0,0.3);">
                            <span style="flex:0 1 auto;">{ t.message }</span>
                            <span style="flex:1 1 auto;" />
                            {
                                if let Some(label) = t.action_label {
                                    let on_action = t.on_action.clone();
                                    let dismiss2 = dismiss_cb.clone();
                                    html!{ <button class="btn btn--ghost" onclick={Callback::from(move |_| { if let Some(cb) = on_action.clone() { cb.emit(()); } dismiss2.emit(id); })}>{ label }</button> }
                                } else { html!{} }
                            }
                            <button class="btn btn--ghost" aria-label="Dismiss" onclick={Callback::from(move |_| dismiss_cb.emit(id))}>{"×"}</button>
                        </div>
                    }
                })}
            </div>
        </>
    }
}

// Minimal pure queue for unit tests of add/dismiss/clear semantics
#[derive(Default)]
struct ToastQueue {
    items: Vec<(u64, String)>,
    next_id: u64,
}
impl ToastQueue {
    fn add(&mut self, msg: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push((id, msg.to_string()));
        id
    }
    fn dismiss(&mut self, id: u64) {
        if let Some(pos) = self.items.iter().position(|(i, _)| *i == id) {
            self.items.remove(pos);
        }
    }
    fn clear(&mut self) {
        self.items.clear();
    }
    fn len(&self) -> usize {
        self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_queue_add_and_dismiss() {
        let mut q = ToastQueue::default();
        let a = q.add("a");
        let b = q.add("b");
        assert_eq!(q.len(), 2);
        q.dismiss(a);
        assert_eq!(q.len(), 1);
        q.dismiss(b);
        assert_eq!(q.len(), 0);
    }

    #[test]
    fn toast_queue_clear() {
        let mut q = ToastQueue::default();
        let _ = q.add("x");
        let _ = q.add("y");
        assert_eq!(q.len(), 2);
        q.clear();
        assert_eq!(q.len(), 0);
    }
}
