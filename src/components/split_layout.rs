use yew::prelude::*;
use crate::components::pip_nav::PipNav;
use crate::components::easel_runtime_header::EaselRuntimeHeader;
use web_sys::{WheelEvent, KeyboardEvent, MouseEvent};
use wasm_bindgen::JsCast;

const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 6.0;

#[derive(PartialEq, Clone, Copy)]
pub enum PageKind {
    Gallery,
    Easel,
    Info,
}

#[function_component(SplitLayout)]
pub fn split_layout() -> Html {
    let page = use_state(|| PageKind::Gallery);
    // Placeholder preset & trigger handles for header integration until full new-UI state wiring lands.
    // Reuse minimal Untitled preset (not yet sharing legacy state).
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });
    let render_trigger = Callback::from(|t: crate::render_orchestrator::RenderTrigger| {
        // Emit explicit user request only for now (new UI not yet driving legacy orchestrator)
        if matches!(t, crate::render_orchestrator::RenderTrigger::ExplicitUserRequest) {
            // invoke refresh via global metrics side-effects (orchestrator created in legacy path)
            // No direct call here until shared context introduced.
        }
    });
    let on_sel = {
        let page = page.clone();
        Callback::from(move |kind: PageKind| page.set(kind))
    };
    let left_content = match *page {
        PageKind::Gallery => html! { <div class="panel" data-testid="panel-gallery">{"Gallery (placeholder)"}</div> },
        PageKind::Easel => html! { <div class="panel" data-testid="panel-easel">{"Easel (placeholder)"}</div> },
        PageKind::Info => html! { <div class="panel" data-testid="panel-info">{"Info (placeholder)"}</div> },
    };
    let app_settings = use_context::<crate::settings::AppSettingsContext>();
    let variant_class = if app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false) {
        "right-pane--with-recent"
    } else { "right-pane--current-only" };
    // Temporary toggle for Task 13 variant control
    let toggle_recent = {
        let app_settings = app_settings.clone();
        Callback::from(move |_| {
            if let Some(ctx) = app_settings.as_ref() {
                ctx.set_show_recent_in_canvas.emit(!ctx.settings.show_recent_in_canvas);
            }
        })
    };
    let recent_enabled = app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false);
    // View state for the primary canvas pane
    let canvas_ref = use_node_ref();
    let view_box = use_state(|| crate::view::ViewBox::new(1000.0, 1000.0));
    let view_state = use_state(|| crate::view::ViewState::new(500.0, 500.0, 1.0));
    let view_cfg = use_state(|| crate::view::ViewConfig::from_persistence());
    // Content size is currently fixed in examples; handlers use constants until wired to actual content bounds.
    let idle_round_timer = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);

    // Measure canvas on mount and on window resize (minimal: measure once on mount)
    {
        let view_box = view_box.clone();
        let canvas_ref = canvas_ref.clone();
        use_effect(move || {
            if let Some(el) = canvas_ref.cast::<web_sys::HtmlElement>() {
                let w = el.client_width() as f64;
                let h = el.client_height() as f64;
                if w > 0.0 && h > 0.0 { view_box.set(crate::view::ViewBox::new(w, h)); }
            }
            || ()
        });
    }

    // Helper to update test-friendly attributes on the canvas element
    let update_canvas_data_attrs = {
        let canvas_ref = canvas_ref.clone();
        let view_state = view_state.clone();
        Callback::from(move |_: ()| {
            if let Some(el) = canvas_ref.cast::<web_sys::HtmlElement>() {
                let s = *view_state;
                let _ = el.set_attribute("data-center-x", &format!("{:.6}", s.center_x));
                let _ = el.set_attribute("data-center-y", &format!("{:.6}", s.center_y));
                let _ = el.set_attribute("data-zoom", &format!("{:.6}", s.zoom));
            }
        })
    };

    // Idle rounding after interaction ends
    let schedule_idle_round = {
        let view_state = view_state.clone();
        let view_box_s = view_box.clone();
        let view_cfg_s = view_cfg.clone();
        let idle_round_timer = idle_round_timer.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        Callback::from(move |_: ()| {
            // cancel existing
            if let Some(t) = idle_round_timer.borrow_mut().take() { t.cancel(); }
            let view_state2 = view_state.clone();
            let view_box2 = view_box_s.clone();
            let view_cfg2 = view_cfg_s.clone();
            let idle_round_timer2 = idle_round_timer.clone();
            let update_canvas_data_attrs2 = update_canvas_data_attrs.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                let s = *view_state2;
                let snaps = &view_cfg2.snaps;
                let nearest = crate::view::nearest_snap(snaps, s.zoom);
                let tol = 0.03; // 3%
                if ((nearest - s.zoom).abs() / nearest) <= tol && !view_cfg2.fit_mode {
                    // round to nearest around center
                    let vb = *view_box2;
                    let centered = crate::view::apply_zoom(
                        vb, s, nearest, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0,
                    );
                    view_state2.set(centered);
                    update_canvas_data_attrs2.emit(());
                }
            });
            *idle_round_timer2.borrow_mut() = Some(handle);
        })
    };

    // Wheel handler (Ctrl+wheel smoothing)
    let onwheel = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        Callback::from(move |e: WheelEvent| {
            if !e.ctrl_key() { return; }
            e.prevent_default();
            let vb = *view_box;
            let s = *view_state;
            let factor = crate::view::wheel_smoothing_factor(e.delta_y());
            // Compute precise anchor using element bounding rect; fallback to center if unavailable.
            let (ax, ay) = if let Some(target) = e
                .current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            {
                let rect = target.get_bounding_client_rect();
                let x = e.client_x() as f64 - rect.x();
                let y = e.client_y() as f64 - rect.y();
                (x.max(0.0).min(vb.width), y.max(0.0).min(vb.height))
            } else {
                (vb.width * 0.5, vb.height * 0.5)
            };
            let next = crate::view::apply_zoom(vb, s, s.zoom * factor, ax, ay, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
            view_state.set(next);
            update_canvas_data_attrs.emit(());
            schedule_idle_round.emit(());
        })
    };

    // Key handler: + / - for snaps, 0 toggles fit
    let onkeydown = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            match key.as_str() {
                "+" | "=" => {
                    let target = crate::view::next_snap(&cfg.snaps, s.zoom);
                    let vb = *view_box;
                    s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    view_state.set(s);
                    schedule_idle_round.emit(());
                }
                "-" => {
                    let target = crate::view::prev_snap(&cfg.snaps, s.zoom);
                    let vb = *view_box;
                    s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    view_state.set(s);
                    schedule_idle_round.emit(());
                }
                "0" => {
                    if cfg.fit_mode {
                        cfg.fit_mode = false;
                        let target = cfg.pre_fit_zoom.max(MIN_ZOOM).min(MAX_ZOOM);
                        let vb = *view_box;
                        s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    } else {
                        cfg.fit_mode = true;
                        cfg.pre_fit_zoom = s.zoom;
                        let vb = *view_box;
                        let fit_s = crate::view::fit(vb, 1000.0, 1000.0, 0.0);
                        s.zoom = fit_s.zoom.max(MIN_ZOOM).min(MAX_ZOOM);
                    }
                    view_cfg.set(cfg);
                    view_state.set(s);
                }
                _ => {}
            }
            update_canvas_data_attrs.emit(());
        })
    };

    // Double-click toggles fit
    let ondblclick = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            if cfg.fit_mode {
                cfg.fit_mode = false;
                let target = cfg.pre_fit_zoom.max(MIN_ZOOM).min(MAX_ZOOM);
                let vb = *view_box;
                s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
            } else {
                cfg.fit_mode = true;
                cfg.pre_fit_zoom = s.zoom;
                let vb = *view_box;
                let fit_s = crate::view::fit(vb, 1000.0, 1000.0, 0.0);
                s.zoom = fit_s.zoom.max(MIN_ZOOM).min(MAX_ZOOM);
            }
            view_cfg.set(cfg);
            view_state.set(s);
            update_canvas_data_attrs.emit(());
        })
    };

    html! {
        <div class="splitlayout-root" data-testid="splitlayout-root" role="application" aria-label="Preset Editor Application Shell">
            <div class="splitlayout-left" role="complementary" aria-label="Side Panels">
                <div class="splitlayout-left-header toolbar" role="navigation" aria-label="Primary Navigation">
                    <PipNav current={*page} on_change={on_sel} />
                </div>
                <div class="splitlayout-left-scroll" role="region" aria-label={match *page { PageKind::Gallery => "Gallery Panel", PageKind::Easel => "Easel Panel", PageKind::Info => "Info Panel" }}>{left_content}</div>
            </div>
            <div class={classes!("splitlayout-right", variant_class)} style="position: relative;" role="main" aria-label="Workspace Area">
                <div class="splitlayout-right-top" data-testid="workspace-top" role="region" aria-label="Primary Canvas Row">
                    { if matches!(*page, PageKind::Easel) { html!{ <EaselRuntimeHeader preset={preset.clone()} render_trigger={render_trigger.clone()} /> } } else { html!{"Primary Canvas Row (placeholder)"} } }
                    <div
                        ref={canvas_ref.clone()}
                        data-testid="workspace-canvas"
                        tabindex={"0"}
                        role="region"
                        aria-label="Canvas"
                        style="height: 400px; background: #0d0f12; border: 1px solid #222; margin-top: 8px; outline: none;"
                        onwheel={onwheel}
                        onkeydown={onkeydown}
                        ondblclick={ondblclick}
                    >
                        {" "}
                    </div>
                </div>
                <div class="splitlayout-right-bottom" data-testid="workspace-bottom" role="region" aria-label="History Strip">{"History Strip (placeholder)"}</div>
                <div class="splitlayout-variant-toggle" role="group" aria-label="Layout Variant Controls">
                    <button type="button" onclick={toggle_recent} data-testid="toggle-recent" aria-pressed={if recent_enabled {"true"} else {"false"}} aria-label="Toggle Recent Canvas Visibility">{
                        if recent_enabled {"Disable Recent Canvas"} else {"Enable Recent Canvas"}
                    }</button>
                </div>
                { if matches!(*page, PageKind::Easel) {
                    html!{ <crate::components::render_metrics_overlay::RenderMetricsOverlay initially_visible={false} /> }
                } else { html!{} } }
            </div>
        </div>
    }
}

/*
TODO (future tasks):
- Replace temporary nav buttons with PipNav (task 02).
- Populate panels with real controls and content.
- Introduce accessibility roles & region jump shortcuts (task 19).
*/
