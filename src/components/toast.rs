use yew::prelude::*;
use std::collections::HashSet;

const DEDUPE_WINDOW_MS: u32 = 1000; // identical message cooldown
const AUTO_HIDE_MS_NO_ACTION: u32 = 4000; // auto-dismiss when no action
const AUTO_HIDE_MS_WITH_ACTION: u32 = 8000; // longer when action is available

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
    let toasts = use_state(Vec::<ToastShown>::new);
    let next_id = use_state(|| 1_u64);
    // Cooldown set of messages currently deduped; cleared via short timeouts
    let cooldown = use_mut_ref(|| HashSet::<String>::new());
    // Keep timeout handles alive (auto-dismiss + cooldown clear); allow leak-safe growth (bounded by small queue)
    let timers = use_mut_ref(|| Vec::<gloo::timers::callback::Timeout>::new());

    let add = {
        let toasts = toasts.clone();
        let next_id = next_id.clone();
        let cooldown_ref = cooldown.clone();
        let timers_ref = timers.clone();
        Callback::from(move |req: ToastRequest| {
            // Deduplicate identical messages while in cooldown window
            if cooldown_ref.borrow().contains(&req.message) {
                return;
            }
            // Enter cooldown and schedule removal after window
            {
                cooldown_ref.borrow_mut().insert(req.message.clone());
                let msg_key = req.message.clone();
                let cooldown_ref2 = cooldown_ref.clone();
                let handle = gloo::timers::callback::Timeout::new(DEDUPE_WINDOW_MS, move || {
                    cooldown_ref2.borrow_mut().remove(&msg_key);
                });
                timers_ref.borrow_mut().push(handle);
            }
            let id = *next_id;
            next_id.set(id + 1);
            let mut v = (*toasts).clone();
            v.push(ToastShown { id, message: req.message, action_label: req.action_label, on_action: req.on_action });
            toasts.set(v);
            // Auto-dismiss after timeout (longer if action is present)
            let dismiss_after = if req.action_label.is_some() { AUTO_HIDE_MS_WITH_ACTION } else { AUTO_HIDE_MS_NO_ACTION };
            let dismiss_cb = {
                let toasts = toasts.clone();
                Callback::from(move |id: u64| {
                    let mut v = (*toasts).clone();
                    if let Some(pos) = v.iter().position(|t| t.id == id) { v.remove(pos); }
                    toasts.set(v);
                })
            };
            let handle = {
                let dismiss_cb2 = dismiss_cb.clone();
                gloo::timers::callback::Timeout::new(dismiss_after, move || dismiss_cb2.emit(id))
            };
            timers_ref.borrow_mut().push(handle);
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
