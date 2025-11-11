//! WASM integration tests for viewport interactions.
//! These are gated behind the `force-webdriver` feature to avoid CI failures when WebDriver is absent.

#![cfg(feature = "force-webdriver")]

use wasm_bindgen_test::*;
use web_sys::{window, KeyboardEvent, WheelEvent};
use yew::platform::spawn_local;

wasm_bindgen_test_configure!(run_in_browser);

fn canvas_el() -> web_sys::Element {
    let document = window().unwrap().document().unwrap();
    document.query_selector("[data-testid=workspace-canvas]").unwrap().unwrap()
}

#[wasm_bindgen_test]
fn zoom_snaps_with_keys() {
    pf_synth_preset_editor::run_app();
    let canvas = canvas_el();
    // Focus canvas
    canvas.set_attribute("tabindex", "0").unwrap();
    canvas.dyn_ref::<web_sys::HtmlElement>().unwrap().focus().unwrap();

    let mut send_key = |key: &str| {
        let ev = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key(key)).unwrap();
        canvas.dispatch_event(&ev).unwrap();
    };

    // Capture initial zoom
    let mut zoom_prev = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    send_key("+");
    let zoom_next = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!(zoom_next > zoom_prev, "Zoom should increase on '+' snap");
    zoom_prev = zoom_next;
    send_key("-");
    let zoom_down = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!(zoom_down < zoom_prev, "Zoom should decrease on '-' snap");
}

#[wasm_bindgen_test]
fn fit_toggle_zero_and_double_click() {
    pf_synth_preset_editor::run_app();
    let canvas = canvas_el();
    canvas.set_attribute("tabindex", "0").unwrap();
    canvas.dyn_ref::<web_sys::HtmlElement>().unwrap().focus().unwrap();
    let z_before = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    // Press '0' to enter fit mode (zoom expected to change toward 1.0 here within bounds)
    let ev0 = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("0")).unwrap();
    canvas.dispatch_event(&ev0).unwrap();
    let z_fit = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!(z_fit != z_before, "Zoom should change after entering fit mode with '0'");
    // Double-click to exit fit mode (restore pre-fit zoom)
    let dbl = web_sys::MouseEvent::new("dblclick").unwrap();
    canvas.dispatch_event(&dbl).unwrap();
    let z_restored = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!((z_restored - z_before).abs() < 1e-6, "Zoom should restore pre-fit on double-click");
}

#[wasm_bindgen_test]
fn ctrl_wheel_smoothing_changes_zoom() {
    pf_synth_preset_editor::run_app();
    let canvas = canvas_el();
    canvas.set_attribute("tabindex", "0").unwrap();
    canvas.dyn_ref::<web_sys::HtmlElement>().unwrap().focus().unwrap();
    let zoom_initial = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();

    // Construct wheel event with ctrlKey true and negative delta_y (zoom in)
    let mut init = web_sys::WheelEventInit::new();
    init.delta_y(-1.0);
    init.ctrl_key(true);
    let wheel = WheelEvent::new_with_wheel_event_init_dict("wheel", &init).unwrap();
    canvas.dispatch_event(&wheel).unwrap();
    let zoom_after_in = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!(zoom_after_in > zoom_initial, "Negative delta_y with ctrl should zoom in");

    // Positive delta_y (zoom out)
    let mut init2 = web_sys::WheelEventInit::new();
    init2.delta_y(1.0);
    init2.ctrl_key(true);
    let wheel_out = WheelEvent::new_with_wheel_event_init_dict("wheel", &init2).unwrap();
    canvas.dispatch_event(&wheel_out).unwrap();
    let zoom_after_out = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    assert!(zoom_after_out < zoom_after_in, "Positive delta_y with ctrl should zoom out");
}

#[wasm_bindgen_test(async)]
async fn idle_rounds_to_near_snap() {
    pf_synth_preset_editor::run_app();
    let canvas = canvas_el();
    canvas.set_attribute("tabindex", "0").unwrap();
    canvas.dyn_ref::<web_sys::HtmlElement>().unwrap().focus().unwrap();

    // Simulate a zoom value very close to a snap (assuming 1.0 snap in default list) by dispatching internal state change: use keyboard '+' then manually tweak attribute.
    let ev_plus = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", web_sys::KeyboardEventInit::new().key("+")).unwrap();
    canvas.dispatch_event(&ev_plus).unwrap();
    let z_after = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    // Fabricate near-snap: slightly offset then dispatch a wheel with tiny delta causing schedule_idle_round
    let mut init = web_sys::WheelEventInit::new();
    init.delta_y(-0.2);
    init.ctrl_key(true);
    let wheel = WheelEvent::new_with_wheel_event_init_dict("wheel", &init).unwrap();
    canvas.dispatch_event(&wheel).unwrap();

    // Wait >250ms for idle rounding
    gloo::timers::future::TimeoutFuture::new(400).await;
    let z_final = canvas.get_attribute("data-zoom").unwrap().parse::<f64>().unwrap();
    // Assert final zoom equals one of default snaps within tolerance 3%
    let snaps = [0.5_f64, 1.0, 2.0, 3.0];
    let is_near = snaps.iter().any(|s| ((z_final - *s).abs() / *s) <= 0.03);
    assert!(is_near, "Idle rounding should snap zoom close to a defined snap; got {}", z_final);
}

#[wasm_bindgen_test]
fn anchor_stability_zoom_at_point() {
    pf_synth_preset_editor::run_app();
    let canvas = canvas_el();
    canvas.set_attribute("tabindex", "0").unwrap();
    let el = canvas.dyn_into::<web_sys::HtmlElement>().unwrap();
    el.focus().unwrap();
    // Get center of canvas bounding rect and dispatch wheel at that client point with ctrlKey
    let rect = canvas.get_bounding_client_rect();
    let client_x = (rect.x() + rect.width() * 0.5) as i32;
    let client_y = (rect.y() + rect.height() * 0.5) as i32;

    // Before zoom, capture center coords (world) from data attributes
    let cx_before = el.get_attribute("data-center-x").unwrap().parse::<f64>().unwrap();
    let cy_before = el.get_attribute("data-center-y").unwrap().parse::<f64>().unwrap();

    let mut init = web_sys::WheelEventInit::new();
    init.delta_y(-1.0); // zoom in
    init.ctrl_key(true);
    init.client_x(client_x);
    init.client_y(client_y);
    let wheel = WheelEvent::new_with_wheel_event_init_dict("wheel", &init).unwrap();
    canvas.dispatch_event(&wheel).unwrap();

    // After zoom, compute the world position under screen center via attributes: since anchor is the center, center should remain stable.
    let cx_after = el.get_attribute("data-center-x").unwrap().parse::<f64>().unwrap();
    let cy_after = el.get_attribute("data-center-y").unwrap().parse::<f64>().unwrap();

    let dx = (cx_after - cx_before).abs();
    let dy = (cy_after - cy_before).abs();
    assert!(dx <= 2.0 && dy <= 2.0, "World point under cursor should remain stable (dx={}, dy={})", dx, dy);
}
