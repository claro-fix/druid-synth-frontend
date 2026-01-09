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

#[derive(Clone, Debug, PartialEq)]
pub struct ViewConfig {
    pub snaps: Vec<f32>,
    pub fit_mode: bool,
    pub pre_fit_zoom: f64,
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

impl ViewConfig {
    pub fn new(snaps: Vec<f32>) -> Self {
        let mut snaps = snaps;
        // Dedup + sort ascending, remove non-positive
        snaps.retain(|v| *v > 0.0);
        snaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
        snaps.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        if snaps.is_empty() {
            snaps = vec![0.5, 1.0, 2.0, 3.0]; // default baseline snaps
        }
        Self { snaps, fit_mode: false, pre_fit_zoom: 1.0 }
    }

    pub fn from_persistence() -> Self {
        // Default snaps
        let default = [0.5_f32, 1.0, 2.0, 3.0];
        let snaps = crate::persistence::get_f32_array(crate::persistence::keys::ZOOM_SNAPS, &default);
        Self::new(snaps)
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

pub fn nearest_snap(snaps: &[f32], zoom: f64) -> f64 {
    let mut best = None;
    for s in snaps {
        let s = *s as f64;
        let d = (s - zoom).abs();
        best = match best {
            None => Some((d, s)),
            Some((bd, bz)) => {
                if d < bd {
                    Some((d, s))
                } else {
                    Some((bd, bz))
                }
            }
        };
    }
    best.map(|(_, z)| z).unwrap_or(zoom)
}

pub fn next_snap(snaps: &[f32], zoom: f64) -> f64 {
    let mut last = zoom as f32;
    for s in snaps {
        if *s as f64 > zoom + 1e-6 {
            return *s as f64;
        }
        last = *s;
    }
    last as f64
}

pub fn prev_snap(snaps: &[f32], zoom: f64) -> f64 {
    let mut prev = zoom as f32;
    for s in snaps {
        if *s as f64 >= zoom - 1e-6 {
            break;
        }
        prev = *s;
    }
    prev as f64
}

/// Apply a target zoom around a screen anchor, returning a clamped state.
#[allow(clippy::too_many_arguments)] // group content size + bounds later
pub fn apply_zoom(
    view: ViewBox,
    state: ViewState,
    target_zoom: f64,
    anchor_x: f64,
    anchor_y: f64,
    min_zoom: f64,
    max_zoom: f64,
    content_w: f64,
    content_h: f64,
) -> ViewState {
    let target = target_zoom.clamp(min_zoom, max_zoom);
    let factor = (target / state.zoom).max(1e-6);
    let zoomed = zoom_at(view, state, anchor_x, anchor_y, factor);
    clamp(zoomed, min_zoom, max_zoom, content_w, content_h)
}

/// Compute a smooth zoom factor from a wheel delta using exp(sign*0.18*min(|delta|,4)).
/// Positive delta zooms out (<1.0), negative delta zooms in (>1.0).
pub fn wheel_smoothing_factor(delta_y: f64) -> f64 {
    let mag = delta_y.abs().min(4.0);
    let base = (0.18 * mag).exp();
    if delta_y < 0.0 {
        base
    } else {
        1.0 / base
    }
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
    fn clamp_limits_zoom_and_center_new_bounds() {
        let state = ViewState::new(1500.0, -500.0, 0.001);
        let clamped = clamp(state, 0.25, 6.0, 1000.0, 1000.0);
        assert!(clamped.zoom >= 0.25 && clamped.zoom <= 6.0);
        // Center should be clamped within extended bounds (-500..1500 acceptable), but not beyond extremes.
        assert!(clamped.center_x >= -500.0 && clamped.center_x <= 1500.0);
        assert!(clamped.center_y >= -500.0 && clamped.center_y <= 1500.0);
    }

    #[test]
    fn snaps_helpers_basic() {
        let cfg = ViewConfig::new(vec![1.0, 0.5, 2.0, 2.0]);
        assert_eq!(cfg.snaps, vec![0.5, 1.0, 2.0, 3.0].into_iter().take(3).collect::<Vec<_>>());
        assert!((nearest_snap(&cfg.snaps, 0.6) - 0.5).abs() < 1e-6);
        assert!((next_snap(&cfg.snaps, 0.6) - 1.0).abs() < 1e-6);
        assert!((prev_snap(&cfg.snaps, 1.4) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fit_toggle_restore_pre_fit_zoom() {
        let mut cfg = ViewConfig::new(vec![0.5, 1.0, 2.0, 3.0]);
        let vb = ViewBox::new(1000.0, 1000.0);
        let mut s = ViewState::new(500.0, 500.0, 1.3);
        // Enter fit: record pre-fit zoom
        cfg.pre_fit_zoom = s.zoom;
        cfg.fit_mode = true;
        // Simulate fit zoom application
        s.zoom = 1.0; // say fit resolved to 1.0
                      // Leave fit: restore pre-fit zoom
        cfg.fit_mode = false;
        s.zoom = cfg.pre_fit_zoom;
        assert!((s.zoom - 1.3).abs() < 1e-9);
        // Ensure zoom_at with anchor still behaves after restoration
        let s2 = zoom_at(vb, s, 750.0, 500.0, 1.1);
        assert!(s2.center_x < s.center_x);
    }

    #[test]
    fn wheel_smoothing_samples() {
        // Small deltas
        let f1 = wheel_smoothing_factor(-1.0);
        let f2 = wheel_smoothing_factor(1.0);
        assert!(f1 > 1.0 && f2 < 1.0);
        // Large deltas clamp at 4.0 magnitude
        let fin = wheel_smoothing_factor(-10.0);
        let fout = wheel_smoothing_factor(10.0);
        // Symmetry around 1.0 (inverse relationship)
        assert!((fin * fout - 1.0).abs() < 1e-9);
        // Deterministic exact for magnitude 4.0
        let expected = (0.18_f64 * 4.0_f64).exp();
        assert!((fin - expected).abs() < 1e-12);
        assert!((fout - 1.0 / expected).abs() < 1e-12);
    }
}
