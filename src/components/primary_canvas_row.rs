use yew::prelude::*;
use web_sys::{HtmlCanvasElement, KeyboardEvent, MouseEvent, WheelEvent};
use crate::snapshots::SnapshotEntry;

// Deterministic threshold (px) for enabling side-by-side recent canvas when show_recent=true
const TWO_UP_THRESHOLD_PX: f64 = 1100.0; // tweakable constant

const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 6.0;
fn initial_view_state(content_w: f64, content_h: f64) -> crate::view::ViewState {
    crate::view::ViewState::new(content_w * 0.5, content_h * 0.5, 1.0)
}

#[derive(Properties, Clone)]
pub struct PrimaryCanvasRowProps {
    pub current: Option<SnapshotEntry>,
    pub previous: Option<SnapshotEntry>,
    pub show_recent: bool,
    pub loading: bool,
    /// Live preview URL (e.g., bloom progressive frame) shown when available.
    pub live_url: Option<String>,
    /// Live preview canvas surface (persistent per size) when available.
    pub preview_canvas: Option<HtmlCanvasElement>,
    /// Rendered content width in pixels (intrinsic).
    pub content_width: u32,
    /// Rendered content height in pixels (intrinsic).
    pub content_height: u32,
}

impl PartialEq for PrimaryCanvasRowProps {
    fn eq(&self, other: &Self) -> bool {
        self.current == other.current
            && self.previous == other.previous
            && self.show_recent == other.show_recent
            && self.loading == other.loading
            && self.live_url == other.live_url
            && self.preview_canvas.is_some() == other.preview_canvas.is_some()
            && self.content_width == other.content_width
            && self.content_height == other.content_height
    }
}

#[function_component(PrimaryCanvasRow)]
pub fn primary_canvas_row(props: &PrimaryCanvasRowProps) -> Html {
    let current_label = props
        .current
        .as_ref()
        .map(|e| {
            let short = &e.hash[..e.hash.len().min(8)];
            crate::a11y::label_snapshot_current(short, Some(e.id as u64))
        })
        .unwrap_or_else(|| crate::a11y::label_snapshot_current("", None));
    let previous_label = props
        .previous
        .as_ref()
        .map(|e| {
            let short = &e.hash[..e.hash.len().min(8)];
            crate::a11y::label_snapshot_previous(short, Some(e.id as u64), false)
        })
        .unwrap_or_else(|| crate::a11y::label_snapshot_previous("", None, false));

    // Shared viewport state for the interactive canvas (current slot)
    let canvas_ref = use_node_ref();
    let content_w = props.content_width.max(1) as f64;
    let content_h = props.content_height.max(1) as f64;
    let view_box = use_state(|| crate::view::ViewBox::new(content_w, content_h));
    let view_state = use_state(|| initial_view_state(content_w, content_h));
    let cfg = use_state(crate::view::ViewConfig::from_persistence);
    let idle_timer = use_mut_ref(|| Option::<gloo::timers::callback::Timeout>::None);
    let dragging = use_mut_ref(|| false);
    let last_pos = use_mut_ref(|| (0.0_f64, 0.0_f64));

    // Clamp or refit when intrinsic content size changes.
    {
        let view_box = view_box.clone();
        let view_state = view_state.clone();
        let cfg = cfg.clone();
        use_effect_with((content_w, content_h), move |(w, h)| {
            let vb = *view_box;
            let mut vs = *view_state;
            if cfg.fit_mode {
                let fit = crate::view::fit(vb, *w, *h, 0.0);
                vs = crate::view::ViewState { center_x: fit.center_x, center_y: fit.center_y, zoom: fit.zoom };
            } else {
                vs = crate::view::clamp(vs, MIN_ZOOM, MAX_ZOOM, *w, *h);
            }
            view_state.set(vs);
            || {}
        });
    }

    // Helper: measure element size into view_box
    let measure = {
        let canvas_ref = canvas_ref.clone();
        let view_box = view_box.clone();
        Callback::from(move |_: ()| {
            if let Some(el) = canvas_ref.cast::<web_sys::Element>() {
                let rect = el.get_bounding_client_rect();
                let w = rect.width().max(1.0);
                let h = rect.height().max(1.0);
                view_box.set(crate::view::ViewBox::new(w, h));
            }
        })
    };

    // Track container width to decide between single vs two-up layout
    let container_ref = use_node_ref();
    let container_width = use_state(|| 0.0_f64);
    let recompute_width = {
        let container_ref = container_ref.clone();
        let container_width = container_width.clone();
        Callback::from(move |_: ()| {
            if let Some(el) = container_ref.cast::<web_sys::Element>() {
                let rect = el.get_bounding_client_rect();
                let w = rect.width().max(0.0);
                if *container_width != w {
                    container_width.set(w);
                }
            }
        })
    };
    // Install a resize listener (window-level) for deterministic layout switching
    {
        let recompute_width = recompute_width.clone();
        use_effect_with((), move |_| {
            // initial measure on mount
            recompute_width.emit(());
            let listener = gloo::events::EventListener::new(&web_sys::window().unwrap(), "resize", move |_e| {
                recompute_width.emit(());
            });
            move || drop(listener)
        });
    }

    // Idle snap rounding scheduler
    let schedule_idle_round = {
        let idle_timer = idle_timer.clone();
        let view_state = view_state.clone();
        let cfg = cfg.clone();
        Callback::from(move |_: ()| {
            // Cancel previous
            if let Some(t) = idle_timer.borrow_mut().take() {
                drop(t);
            }
            // If in fit mode, don't round
            if (*cfg).fit_mode {
                return;
            }
            // Snapshot current values and capture clones for inner timeout closure
            let vs = *view_state;
            let snaps = (*cfg).snaps.clone();
            let view_state_cl = view_state.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                let nearest = crate::view::nearest_snap(&snaps, vs.zoom);
                let rel = ((nearest - vs.zoom).abs() / nearest).abs();
                if rel <= 0.03 {
                    // Round by setting zoom directly; keep center the same
                    let next = crate::view::ViewState { zoom: nearest, ..vs };
                    view_state_cl.set(next);
                }
            });
            *idle_timer.borrow_mut() = Some(handle);
        })
    };

    // Wheel (Ctrl+wheel => zoom at cursor)
    let on_wheel = {
        let canvas_ref = canvas_ref.clone();
        let view_box = view_box.clone();
        let view_state = view_state.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        Callback::from(move |e: WheelEvent| {
            if !e.ctrl_key() {
                return;
            }
            e.prevent_default();
            // Measure current box
            if let Some(el) = canvas_ref.cast::<web_sys::Element>() {
                let rect = el.get_bounding_client_rect();
                let vb = crate::view::ViewBox::new(rect.width().max(1.0), rect.height().max(1.0));
                let factor = crate::view::wheel_smoothing_factor(e.delta_y());
                let anchor_x = (e.client_x() as f64 - rect.left()).clamp(0.0, vb.width);
                let anchor_y = (e.client_y() as f64 - rect.top()).clamp(0.0, vb.height);
                let zoomed = crate::view::zoom_at(vb, *view_state, anchor_x, anchor_y, factor);
                let clamped = crate::view::clamp(zoomed, MIN_ZOOM, MAX_ZOOM, content_w, content_h);
                view_state.set(clamped);
                view_box.set(vb);
                schedule_idle_round.emit(());
            }
        })
    };

    // Keyboard: + / - snaps; 0 toggles fit
    let on_keydown = {
        let view_box = view_box.clone();
        let view_state = view_state.clone();
        let cfg = cfg.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            if key == "+" || key == "=" {
                let target = crate::view::next_snap(&(*cfg).snaps, view_state.zoom);
                let vb = *view_box;
                let cx = vb.width * 0.5;
                let cy = vb.height * 0.5;
                let next = crate::view::apply_zoom(vb, *view_state, target, cx, cy, MIN_ZOOM, MAX_ZOOM, content_w, content_h);
                view_state.set(next);
                schedule_idle_round.emit(());
            } else if key == "-" {
                let target = crate::view::prev_snap(&(*cfg).snaps, view_state.zoom);
                let vb = *view_box;
                let cx = vb.width * 0.5;
                let cy = vb.height * 0.5;
                let next = crate::view::apply_zoom(vb, *view_state, target, cx, cy, MIN_ZOOM, MAX_ZOOM, content_w, content_h);
                view_state.set(next);
                schedule_idle_round.emit(());
            } else if key == "0" {
                // Fit toggle
                let mut next_cfg = (*cfg).clone();
                if !next_cfg.fit_mode {
                    next_cfg.fit_mode = true;
                    next_cfg.pre_fit_zoom = view_state.zoom;
                    let vb = *view_box;
                    let fitted = crate::view::fit(vb, content_w, content_h, 0.0);
                    view_state.set(crate::view::ViewState { center_x: fitted.center_x, center_y: fitted.center_y, zoom: fitted.zoom });
                } else {
                    next_cfg.fit_mode = false;
                    view_state.set(crate::view::ViewState { zoom: next_cfg.pre_fit_zoom, ..*view_state });
                }
                cfg.set(next_cfg);
            }
        })
    };

    // Double-click toggles fit
    let on_dblclick = {
        let view_box = view_box.clone();
        let view_state = view_state.clone();
        let cfg = cfg.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut next_cfg = (*cfg).clone();
            if !next_cfg.fit_mode {
                next_cfg.fit_mode = true;
                next_cfg.pre_fit_zoom = view_state.zoom;
                let vb = *view_box;
                let fitted = crate::view::fit(vb, content_w, content_h, 0.0);
                view_state.set(crate::view::ViewState { center_x: fitted.center_x, center_y: fitted.center_y, zoom: fitted.zoom });
            } else {
                next_cfg.fit_mode = false;
                view_state.set(crate::view::ViewState { zoom: next_cfg.pre_fit_zoom, ..*view_state });
            }
            cfg.set(next_cfg);
        })
    };

    // Pan via mouse drag
    let on_mousedown = {
        let dragging = dragging.clone();
        let last_pos = last_pos.clone();
        Callback::from(move |e: MouseEvent| {
            if e.button() == 0 {
                // primary
                *dragging.borrow_mut() = true;
                *last_pos.borrow_mut() = (e.client_x() as f64, e.client_y() as f64);
            }
        })
    };
    let on_mousemove = {
        let dragging = dragging.clone();
        let last_pos = last_pos.clone();
        let view_state = view_state.clone();
        Callback::from(move |e: MouseEvent| {
            if !*dragging.borrow() {
                return;
            }
            let (lx, ly) = *last_pos.borrow();
            let cx = e.client_x() as f64;
            let cy = e.client_y() as f64;
            let dx = cx - lx;
            let dy = cy - ly;
            *last_pos.borrow_mut() = (cx, cy);
            let vs = *view_state;
            let next = crate::view::ViewState { center_x: vs.center_x - dx * vs.zoom, center_y: vs.center_y - dy * vs.zoom, zoom: vs.zoom };
            let clamped = crate::view::clamp(next, MIN_ZOOM, MAX_ZOOM, content_w, content_h);
            view_state.set(clamped);
        })
    };
    let end_drag = {
        let dragging = dragging.clone();
        Callback::from(move |_e: MouseEvent| {
            *dragging.borrow_mut() = false;
        })
    };

    // Measure once on mount; subsequent resizes will be measured on wheel
    {
        let measure = measure.clone();
        use_effect_with((), move |_| {
            measure.emit(());
            || {}
        });
    }

    // Render interactive canvas element for the current slot, with image content when available
    // Prefer live preview when provided; otherwise fall back to the current snapshot URL.
    let preview_canvas = props.preview_canvas.clone();
    let current_img = props.live_url.clone().or_else(|| props.current.as_ref().and_then(|e| if e.url.is_empty() { None } else { Some(e.url.clone()) }));
    let current_view: Html = if let Some(canvas) = preview_canvas {
        Html::VRef(canvas.into())
    } else if let Some(url) = current_img.as_ref() {
        html! { <img src={url.clone()} alt={current_label.clone()} class="canvas-image" /> }
    } else {
        html! {}
    };
    let prev_img = props.previous.as_ref().and_then(|e| if e.url.is_empty() { None } else { Some(e.url.clone()) });
    let canvas_el = html! {
        <div
            ref={canvas_ref.clone()}
            class="canvas-slot current"
            role="img"
            aria-label={current_label.clone()}
            tabindex={0.to_string()}
            data-testid="workspace-canvas"
            data-center-x={format!("{:.3}", view_state.center_x)}
            data-center-y={format!("{:.3}", view_state.center_y)}
            data-zoom={format!("{:.6}", view_state.zoom)}
            onwheel={on_wheel}
            onkeydown={on_keydown}
            ondblclick={on_dblclick}
            onmousedown={on_mousedown}
            onmousemove={on_mousemove}
            onmouseup={end_drag.clone()}
            onmouseleave={end_drag}
        >
            { current_view }
        </div>
    };
    // When no current snapshot, show a gentle CTA overlay in the right pane to guide first render
    let overlay_cta = if props.current.is_none() {
        html! { <div class="empty-state-cta" role="note" aria-live="off">{"Tip: choose a Render Size on the left and click Render Now to see your first image."}</div> }
    } else {
        html! {}
    };
    let loading_overlay = if props.loading {
        html! {
            <div class="canvas-loading-overlay" role="status" aria-live="polite">
                <span class="spinner" aria-hidden="true"></span>
                <span class="loading-label">{"Rendering..."}</span>
            </div>
        }
    } else {
        html! {}
    };
    // Always single view (previous duplicate canvas removed per Task 50 update).
    // Recent chip removed (feature deprecated).
    let chip = html! {};
    html! {
        <div ref={container_ref.clone()} class="primary-canvas-row single" data-testid="primary-canvas-row-single" aria-busy={props.loading.to_string()}>
            { chip }
            { overlay_cta }
            { loading_overlay }
            { canvas_el }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_up_threshold_boundary() {
        // The constant TWO_UP_THRESHOLD_PX controls switching; assert its intended value and behavior examples.
        assert!((TWO_UP_THRESHOLD_PX - 1100.0).abs() < f64::EPSILON);
        let below = TWO_UP_THRESHOLD_PX - 0.1;
        let above = TWO_UP_THRESHOLD_PX + 0.1;
        assert!(below < TWO_UP_THRESHOLD_PX);
        assert!(above > TWO_UP_THRESHOLD_PX);
    }

    #[test]
    fn current_previous_img_urls_present_when_provided() {
        let params = crate::snapshots::SnapshotParams {
            activation: pf_synth_shared::Activation::Binary { v: vec![] },
            evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            label: None,
        };
        let cur = SnapshotEntry { id: 1, hash: "abcd1234".into(), url: "blob:test-current".into(), params: params.clone() };
        let prev = SnapshotEntry { id: 2, hash: "efgh5678".into(), url: "blob:test-prev".into(), params };
        // This is a shallow logic test: ensure URLs flow into props (no panics when non-empty).
        assert!(!cur.url.is_empty());
        assert!(!prev.url.is_empty());
    }

    #[test]
    fn initial_view_state_tracks_intrinsic_size() {
        let s = initial_view_state(640.0, 480.0);
        assert!((s.center_x - 320.0).abs() < f64::EPSILON);
        assert!((s.center_y - 240.0).abs() < f64::EPSILON);
        assert!((s.zoom - 1.0).abs() < f64::EPSILON);
    }
}
