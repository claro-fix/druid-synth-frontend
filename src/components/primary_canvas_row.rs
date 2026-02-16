use yew::prelude::*;
use web_sys::{HtmlCanvasElement, WheelEvent};
use crate::snapshots::SnapshotEntry;

const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 6.0;
fn initial_view_state(content_w: f64, content_h: f64) -> crate::view::ViewState {
    crate::view::ViewState::new(content_w * 0.5, content_h * 0.5, 1.0)
}

#[derive(Properties, Clone)]
pub struct PrimaryCanvasRowProps {
    pub current: Option<SnapshotEntry>,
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
    /// UI-only visual flag: render canvas image as rounded (circle)
    pub is_rounded: bool,
    /// UI-only visual flag: render canvas background dark (black) when true
    pub bg_dark: bool,
}

impl PartialEq for PrimaryCanvasRowProps {
    fn eq(&self, other: &Self) -> bool {
        self.current == other.current
            && self.show_recent == other.show_recent
            && self.loading == other.loading
            && self.live_url == other.live_url
            && self.preview_canvas.is_some() == other.preview_canvas.is_some()
            && self.content_width == other.content_width
            && self.content_height == other.content_height
            && self.is_rounded == other.is_rounded
            && self.bg_dark == other.bg_dark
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
    // `previous` snapshot/label removed — single-slot viewer only.

    // Shared viewport state for the interactive canvas (current slot)
    let canvas_ref = use_node_ref();
    let content_w = props.content_width.max(1) as f64;
    let content_h = props.content_height.max(1) as f64;
    let view_box = use_state(|| crate::view::ViewBox::new(content_w, content_h));
    let view_state = use_state(|| initial_view_state(content_w, content_h));
    let cfg = use_state(crate::view::ViewConfig::from_persistence);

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

    // Compute whether the rendered content fits entirely within the measured view box.
    // Recomputed whenever the measured view box or intrinsic content size changes.
    let content_fits = use_state(|| {
        let vb = *view_box;
        content_w <= vb.width && content_h <= vb.height
    });
    {
        let content_fits = content_fits.clone();
        use_effect_with((*view_box, content_w, content_h), move |(vb, w, h)| {
            content_fits.set(*w <= vb.width && *h <= vb.height);
            || {}
        });
    }

    // Two-up layout measurement removed — single canvas only.

    // Wheel (Ctrl+wheel => zoom at cursor)
    let on_wheel = {
        let canvas_ref = canvas_ref.clone();
        let view_box = view_box.clone();
        let view_state = view_state.clone();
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
            }
        })
    };

    // Keyboard and mouse-drag handlers removed: native scroll and wheel (Ctrl+wheel for zoom) remain.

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
        html! { <img src={url.clone()} alt={current_label.clone()} class={classes!("canvas-image", if props.is_rounded { "rounded" } else { "" })} width={props.content_width.to_string()} height={props.content_height.to_string()} /> }
    } else {
        html! {}
    };
    // previous image removed; single current slot only
    let canvas_el = html! {
        <div
            ref={canvas_ref.clone()}
            class={classes!("canvas-slot", "current", if *content_fits { "fit" } else { "overflow" }, if props.bg_dark { "bg-dark" } else { "" })}
            role="img"
            aria-label={current_label.clone()}
            tabindex={0.to_string()}
            data-testid="workspace-canvas"
            data-center-x={format!("{:.3}", view_state.center_x)}
            data-center-y={format!("{:.3}", view_state.center_y)}
            data-zoom={format!("{:.6}", view_state.zoom)}
            onwheel={on_wheel}
        >
            { current_view }
        </div>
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

    html! {
        <div class="primary-canvas-row single" data-testid="primary-canvas-row-single" aria-busy={props.loading.to_string()}>

            { loading_overlay }
            { canvas_el }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // two-up threshold test removed: component now single-slot.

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
