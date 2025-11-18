use yew::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Properties, Clone, PartialEq)]
pub struct PaneDividerProps {
    pub container_ref: NodeRef,
    pub left_px: UseStateHandle<f64>,
    #[prop_or(280.0)]
    pub min_left_px: f64,
    #[prop_or(0.5)]
    pub max_left_fraction: f64,
    #[prop_or(8.0)]
    pub gutter_w: f64,
}

/// Vertical separator between left and right panes with mouse drag and keyboard resize.
#[function_component(PaneDivider)]
pub fn pane_divider(props: &PaneDividerProps) -> Html {
    let clamp_left = {
        let container_ref = props.container_ref.clone();
        let min_left = props.min_left_px;
        let max_frac = props.max_left_fraction;
        Callback::from(move |desired: f64| {
            let mut max_allowed = 640.0; // fallback default
            if let Some(el) = container_ref.cast::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                max_allowed = (rect.width() * max_frac).max(min_left + 1.0);
            }
            desired.max(min_left).min(max_allowed)
        })
    };

    let dragging = use_mut_ref(|| false);
    let on_mousedown = {
        let container_ref = props.container_ref.clone();
        let left_px = props.left_px.clone();
        let clamp_left_cb = clamp_left.clone();
        let drag_flag = dragging.clone();
        Callback::from(move |e: web_sys::MouseEvent| {
            e.prevent_default();
            *drag_flag.borrow_mut() = true;
            let container_ref2 = container_ref.clone();
            let left_px2 = left_px.clone();
            let clamp_left_cb2 = clamp_left_cb.clone();
            let drag_flag_move = drag_flag.clone();
            let move_listener = gloo::events::EventListener::new(&web_sys::window().unwrap(), "mousemove", move |ev| {
                if !*drag_flag_move.borrow() {
                    return;
                }
                if let Some(me) = ev.dyn_ref::<web_sys::MouseEvent>() {
                    if let Some(el) = container_ref2.cast::<web_sys::HtmlElement>() {
                        let rect = el.get_bounding_client_rect();
                        let rel_x = (me.client_x() as f64 - rect.x()).max(0.0);
                        let target = clamp_left_cb2.emit(rel_x);
                        left_px2.set(target);
                    }
                }
            });
            let drag_flag_up = drag_flag.clone();
            let up_listener = gloo::events::EventListener::new(&web_sys::window().unwrap(), "mouseup", move |_ev| {
                *drag_flag_up.borrow_mut() = false;
            });
            std::mem::forget(move_listener);
            std::mem::forget(up_listener);
        })
    };

    let on_keydown = {
        let left_px = props.left_px.clone();
        let clamp_left_cb = clamp_left.clone();
        let min_left = props.min_left_px;
        Callback::from(move |e: web_sys::KeyboardEvent| {
            let step = if e.shift_key() { 24.0 } else { 12.0 };
            match e.key().as_str() {
                "ArrowLeft" => { e.prevent_default(); left_px.set(clamp_left_cb.emit((*left_px) - step)); }
                "ArrowRight" => { e.prevent_default(); left_px.set(clamp_left_cb.emit((*left_px) + step)); }
                "Home" => { e.prevent_default(); left_px.set(clamp_left_cb.emit(min_left)); }
                "End" => { e.prevent_default(); left_px.set(clamp_left_cb.emit(f64::INFINITY)); }
                _ => {}
            }
        })
    };

    html! {
        <div
            class="splitlayout-gutter"
            role="separator"
            aria-orientation="vertical"
            tabindex={0}
            aria-label="Resize panels"
            aria-valuemin={(props.min_left_px as i32).to_string()}
            aria-valuemax={(9999_i32).to_string()}
            aria-valuenow={((*props.left_px) as i32).to_string()}
            onmousedown={on_mousedown}
            onkeydown={on_keydown}
            data-testid="splitlayout-gutter"
        />
    }
}
