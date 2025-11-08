//! Core view math helpers for pan/zoom and fitting content to a container.
//! Pure and deterministic; safe to unit test on host.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewBox {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewState {
    pub center_x: f64,
    pub center_y: f64,
    pub zoom: f64, // world pixels per screen pixel
}

impl ViewBox {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

impl ViewState {
    pub fn new(center_x: f64, center_y: f64, zoom: f64) -> Self {
        Self { center_x, center_y, zoom }
    }
}

pub fn fit(view: ViewBox, content_w: f64, content_h: f64, padding: f64) -> ViewState {
    let vw = (view.width - 2.0 * padding).max(1.0);
    let vh = (view.height - 2.0 * padding).max(1.0);
    let zw = content_w / vw;
    let zh = content_h / vh;
    let zoom = zw.max(zh).max(1e-6);
    ViewState { center_x: content_w * 0.5, center_y: content_h * 0.5, zoom }
}

/// Zoom keeping the world point under the given screen point fixed.
pub fn zoom_at(view: ViewBox, state: ViewState, screen_x: f64, screen_y: f64, zoom_delta: f64) -> ViewState {
    let prev_zoom = state.zoom;
    let next_zoom = (prev_zoom * zoom_delta).max(1e-6);

    // Map screen -> world before and after, keep world point stable by adjusting center.
    let screen_cx = view.width * 0.5;
    let screen_cy = view.height * 0.5;

    let dx_screen = screen_x - screen_cx;
    let dy_screen = screen_y - screen_cy;

    // world delta = screen delta * zoom
    let wx_prev = state.center_x + dx_screen * prev_zoom;
    let wy_prev = state.center_y + dy_screen * prev_zoom;

    // Solve for center so that wx_prev remains under the cursor with next_zoom
    let center_x = wx_prev - dx_screen * next_zoom;
    let center_y = wy_prev - dy_screen * next_zoom;

    ViewState { center_x, center_y, zoom: next_zoom }
}

pub fn clamp(state: ViewState, min_zoom: f64, max_zoom: f64, content_w: f64, content_h: f64) -> ViewState {
    let zoom = state.zoom.clamp(min_zoom.max(1e-6), max_zoom.max(min_zoom));

    // Clamp center so that content remains at least partially visible at current zoom
    let half_w = (content_w * 0.5).max(0.0);
    let half_h = (content_h * 0.5).max(0.0);
    let cx = state.center_x.clamp(-half_w, content_w + half_w);
    let cy = state.center_y.clamp(-half_h, content_h + half_h);

    ViewState { center_x: cx, center_y: cy, zoom }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_square_in_rect() {
        let vb = ViewBox::new(1200.0, 800.0);
        let s = fit(vb, 1000.0, 1000.0, 0.0);
        // Should center at (500,500) and choose zoom so the larger ratio dominates.
        assert!((s.center_x - 500.0).abs() < 1e-9);
        assert!((s.center_y - 500.0).abs() < 1e-9);
        // zoom = content/view = 1000/800 = 1.25
        assert!((s.zoom - 1.25).abs() < 1e-9);
    }

    #[test]
    fn zoom_at_keeps_cursor_world_point() {
        let vb = ViewBox::new(1000.0, 1000.0);
        let s0 = ViewState::new(500.0, 500.0, 1.0);
        // Cursor at 750, 500 (right of center)
        let s1 = zoom_at(vb, s0, 750.0, 500.0, 2.0);
        // After zooming in 2x, the center should move so that the world point at cursor stays.
        // With our mapping, center shifts left (smaller center_x) to compensate.
        assert!(s1.center_x < s0.center_x);
        assert!((s1.zoom - 2.0).abs() < 1e-12);
    }

    #[test]
    fn clamp_limits_zoom_and_center() {
        let state = ViewState::new(1500.0, -500.0, 0.001);
        let clamped = clamp(state, 0.5, 4.0, 1000.0, 1000.0);
        assert!(clamped.zoom >= 0.5 && clamped.zoom <= 4.0);
        // Center should be clamped within extended bounds (-500..1500 acceptable), but not beyond extremes.
        assert!(clamped.center_x >= -500.0 && clamped.center_x <= 1500.0);
        assert!(clamped.center_y >= -500.0 && clamped.center_y <= 1500.0);
    }
}
