use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

use crate::render_orchestrator::{hash_geometry, RenderPayload};
use south_north::canvas::{CanvasEntry, CanvasFill, RenderMode, ThetaSpec};
use south_north::geometry::Geo;
use south_north::layer::{Layer, NegativeRadiusPolicy, Transform2D};
use south_north::pf_synth_core::pf_synth_geometry;
use south_north::render::Renderer;
use south_north::style::{BlendMode, Color, PathStyle, Stroke};
use south_north::theta::{JoinPolicy, SamplingPolicy as ThetaSamplingPolicy, ThetaArc, ThetaDomain};

/// Dyadic progressive passes: 1,2,4,8,16,32,64 samples worth of detail.
const DYADIC_PASSES: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
const BUFFER_POOL_MAX_SLOTS: usize = 4;

/// Frame message sent per pass.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressiveFrame {
    pub req_id: u64,
    pub pass: u8,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Worker→main message contract.
#[derive(Debug, Clone, PartialEq)]
pub enum ProgressiveMessage {
    Frame(ProgressiveFrame),
    Complete { req_id: u64 },
    Error { req_id: u64, error: String },
}

/// Errors produced by the WASM progressive renderer.
#[derive(thiserror::Error, Debug)]
pub enum RenderError {
    #[error("hash error: {0}")]
    Hash(String),
    #[error("send error: {0}")]
    Send(String),
}

#[derive(Default)]
struct PoolEntry {
    rgba: Vec<u8>,
    mask: Vec<u8>,
    png_scratch: Vec<u8>,
}

thread_local! {
    static BUFFER_POOL: RefCell<HashMap<(u32, u32), PoolEntry>> = RefCell::new(HashMap::new());
    static BUFFER_POOL_ORDER: RefCell<VecDeque<(u32, u32)>> = RefCell::new(VecDeque::new());
    static GEOMETRY_CACHE: RefCell<HashMap<String, Vec<Geo>>> = RefCell::new(HashMap::new());
}

fn take_buffers(width: u32, height: u32) -> PoolEntry {
    let len_rgba = (width as usize) * (height as usize) * 4;
    let len_mask = (width as usize) * (height as usize);
    BUFFER_POOL.with(|pool| {
        BUFFER_POOL_ORDER.with(|order| {
            let mut pool = pool.borrow_mut();
            let mut order = order.borrow_mut();
            if let Some(pos) = order.iter().position(|k| *k == (width, height)) {
                order.remove(pos);
            }
            let mut entry = pool.remove(&(width, height)).unwrap_or_default();
            if entry.rgba.len() != len_rgba {
                entry.rgba = vec![0; len_rgba];
            }
            if entry.mask.len() != len_mask {
                entry.mask = vec![0; len_mask];
            }
            entry.png_scratch.clear();
            entry
        })
    })
}

fn put_buffers(width: u32, height: u32, mut entry: PoolEntry) {
    entry.mask.fill(0);
    entry.rgba.fill(0);
    BUFFER_POOL.with(|pool| {
        BUFFER_POOL_ORDER.with(|order| {
            let mut pool = pool.borrow_mut();
            let mut order = order.borrow_mut();
            let key = (width, height);
            if let Some(pos) = order.iter().position(|k| *k == key) {
                order.remove(pos);
            }
            order.push_back(key);
            pool.insert(key, entry);
            while order.len() > BUFFER_POOL_MAX_SLOTS {
                if let Some(evicted) = order.pop_front() {
                    pool.remove(&evicted);
                }
            }
        })
    });
}

fn cache_geometries(doc: &pf_synth_shared::CanvasDocument, geom_hash: &str) -> Vec<Geo> {
    GEOMETRY_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(hit) = cache.get(geom_hash) {
            return hit.clone();
        }
        let mut geos = Vec::with_capacity(doc.entries.len());
        for entry in &doc.entries {
            geos.push(pf_synth_geometry(&entry.args));
        }
        cache.insert(geom_hash.to_string(), geos.clone());
        geos
    })
}

fn render_entry_with_geo(entry: &CanvasEntry, geo: Geo, samples: usize) -> Vec<Layer> {
    let theta = ThetaSpec { samples, ..entry.theta.clone() };
    let base_z = entry.style.z.unwrap_or(0);
    let mut layers: Vec<Layer> = Vec::new();
    let mut radial_added = false;

    if let CanvasFill::Radial { mode, theta: theta_span, policy, neg_r } = &entry.style.fill {
        let radial_layer = Layer::radial_fill_with_policy(geo.clone(), *theta_span, mode.clone(), *policy, *neg_r, base_z);
        layers.push(radial_layer);
        radial_added = true;
    }

    let mut order_cursor = if radial_added { base_z.saturating_add(1) } else { base_z };
    let sampling = ThetaSamplingPolicy::ByCount { segments: theta.samples.max(2) };

    match theta.mode {
        RenderMode::Points => {
            let arc = ThetaArc { start: theta.start, end: theta.end, sampling };
            let thetas = arc.expand_thetas();
            let mut pts = Vec::with_capacity(thetas.len());
            for th in thetas {
                let r = geo.r(th, 0.0);
                if r.is_finite() {
                    pts.push((r * th.cos(), r * th.sin()));
                }
            }

            if pts.is_empty() {
                return layers;
            }

            if let CanvasFill::Flat { color, alpha } = entry.style.fill {
                let mut c = color;
                c.a *= alpha.clamp(0.0, 1.0);
                let radius_px = entry.style.stroke.map(|s| s.width).unwrap_or(2.0);
                let pts32: Vec<(f32, f32)> = pts.iter().map(|(x, y)| (*x as f32, *y as f32)).collect();
                layers.push(Layer::point_cloud(&pts32, radius_px.max(0.5), c, entry.style.blend_mode, order_cursor));
            }
        }
        RenderMode::Path => {
            let domain = ThetaDomain(vec![ThetaArc { start: theta.start, end: theta.end, sampling }]);
            let stroke = entry.style.stroke.unwrap_or(Stroke::new(1.0, Color::new(0.0, 0.0, 0.0, 1.0)));
            let path_style = PathStyle { stroke, join: entry.style.path_join, cap: entry.style.line_cap, ..PathStyle::default() };
            layers.push(Layer::path_style(geo.clone(), domain, JoinPolicy::default(), path_style, entry.style.blend_mode, order_cursor));
        }
    }

    layers
}

fn compose_layers(entries: &[CanvasEntry], geos: &[Geo], samples: usize) -> Vec<Layer> {
    let mut layers: Vec<Layer> = Vec::new();
    for (entry, geo) in entries.iter().zip(geos.iter()) {
        let mut entry_layers = render_entry_with_geo(entry, geo.clone(), samples);
        let mut local = Transform2D::default();
        local = local.rotate(entry.placement.rotation_deg.to_radians()).translate(entry.placement.offset_x, entry.placement.offset_y);
        for lay in entry_layers.drain(..) {
            layers.push(lay.with_local_transform(local));
        }
    }
    layers
}

/// Run progressive dyadic passes and emit frames via `send`.
/// Latest-wins is enforced by checking `latest_req_id()` before each pass.
pub fn render_wasm_progressive<L, S>(payload: RenderPayload, req_id: u64, latest_req_id: L, mut send: S) -> Result<(), RenderError>
where
    L: Fn() -> u64,
    S: FnMut(ProgressiveMessage) -> Result<(), String>,
{
    let geom_hash = hash_geometry(&payload).map_err(RenderError::Hash)?;
    let (width, height) = payload.doc.canvas_size;
    let geos = cache_geometries(&payload.doc, &geom_hash);

    for (idx, samples) in DYADIC_PASSES.iter().enumerate() {
        if latest_req_id() > req_id {
            return Ok(());
        }
        let layers = compose_layers(&payload.doc.entries, &geos, *samples);
        let mut frame = Renderer::render(&layers, 0.0, (width as usize, height as usize));
        let mut buffers = take_buffers(width, height);
        let expected_len = (width as usize) * (height as usize) * 4;
        if frame.data.len() != expected_len {
            return Err(RenderError::Send("frame buffer size mismatch".into()));
        }
        buffers.rgba[..expected_len].copy_from_slice(&frame.data);
        send(ProgressiveMessage::Frame(ProgressiveFrame { req_id, pass: idx as u8, width, height, rgba: buffers.rgba.clone() })).map_err(RenderError::Send)?;
        frame.recycle();
        put_buffers(width, height, buffers);
    }

    if latest_req_id() <= req_id {
        send(ProgressiveMessage::Complete { req_id }).map_err(RenderError::Send)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::HashSet;
    use south_north::canvas::{PlacementSpec, StyleSpec};
    use south_north::pf_synth::core::PfSynthArgs;
    use south_north::style::BlendMode;

    fn base_payload() -> RenderPayload {
        let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
        let theta = ThetaSpec::path(-south_north::math::SD, south_north::math::SD, pf_synth_shared::DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 256.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = pf_synth_shared::CanvasDocument { version: "1.0".into(), canvas_size: (256, 256), entries: vec![entry] };
        RenderPayload { doc, size: crate::core::RenderSize::Custom(256), include_label: true }
    }

    fn clear_pools() {
        BUFFER_POOL.with(|p| p.borrow_mut().clear());
        BUFFER_POOL_ORDER.with(|o| o.borrow_mut().clear());
        GEOMETRY_CACHE.with(|c| c.borrow_mut().clear());
    }

    #[test]
    fn style_only_reuses_geometry_cache() {
        let payload = base_payload();
        render_wasm_progressive(payload.clone(), 1, || 1, |_| Ok(())).expect("first render ok");
        let cache_len = GEOMETRY_CACHE.with(|c| c.borrow().len());
        let mut styled = payload.clone();
        if let Some(entry) = styled.doc.entries.first_mut() {
            entry.style.blend_mode = BlendMode::Screen;
        }
        render_wasm_progressive(styled, 2, || 2, |_| Ok(())).expect("second render ok");
        let cache_len_after = GEOMETRY_CACHE.with(|c| c.borrow().len());
        assert_eq!(cache_len, cache_len_after, "geometry cache should be reused on style-only edits");
    }

    #[test]
    fn drops_when_stale_req_id_detected() {
        let payload = base_payload();
        let mut frames = 0u32;
        let res = render_wasm_progressive(
            payload,
            1,
            || 2,
            |msg| {
                if matches!(msg, ProgressiveMessage::Frame(_)) {
                    frames += 1;
                }
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(frames, 0, "no frames should be emitted when stale");
    }

    #[test]
    fn buffer_pool_reuses_entries_per_size() {
        clear_pools();
        let payload = base_payload();
        render_wasm_progressive(payload.clone(), 1, || 1, |_| Ok(())).expect("first render ok");
        let keys_after_first = BUFFER_POOL.with(|p| p.borrow().keys().cloned().collect::<HashSet<_>>());
        assert!(keys_after_first.contains(&(256, 256)));
        assert_eq!(keys_after_first.len(), 1, "one buffer slot cached for the initial size");

        render_wasm_progressive(payload.clone(), 2, || 2, |_| Ok(())).expect("second render ok");
        let keys_after_second = BUFFER_POOL.with(|p| p.borrow().keys().cloned().collect::<HashSet<_>>());
        assert_eq!(keys_after_second, keys_after_first, "pool should reuse the same slot for identical sizes");

        let mut larger = payload;
        larger.doc.canvas_size = (512, 512);
        larger.size = crate::core::RenderSize::Px512;
        render_wasm_progressive(larger, 3, || 3, |_| Ok(())).expect("third render ok");
        let keys_after_third = BUFFER_POOL.with(|p| p.borrow().keys().cloned().collect::<HashSet<_>>());
        assert!(keys_after_third.contains(&(256, 256)));
        assert!(keys_after_third.contains(&(512, 512)));
        assert_eq!(keys_after_third.len(), 2, "pool should segregate entries by size");
    }

    #[test]
    fn emits_seven_frames_then_complete() {
        clear_pools();
        let payload = base_payload();
        let mut passes: Vec<u8> = Vec::new();
        let mut completes = 0u32;
        render_wasm_progressive(
            payload,
            9,
            || 9,
            |msg| {
                match msg {
                    ProgressiveMessage::Frame(f) => passes.push(f.pass),
                    ProgressiveMessage::Complete { .. } => completes += 1,
                    ProgressiveMessage::Error { error, .. } => panic!("unexpected error: {}", error),
                }
                Ok(())
            },
        )
        .expect("progressive render ok");
        assert_eq!(passes.len(), 7, "bloom gating expects seven dyadic passes before backend dispatch");
        assert_eq!(passes.first(), Some(&0));
        assert_eq!(passes.last(), Some(&6));
        assert_eq!(completes, 1);
    }

    #[test]
    fn complete_fires_when_latest_matches_req() {
        clear_pools();
        let payload = base_payload();
        let mut completes = 0u32;
        let mut frames = 0u32;
        render_wasm_progressive(
            payload,
            11,
            || 11,
            |msg| {
                match msg {
                    ProgressiveMessage::Frame(_) => frames += 1,
                    ProgressiveMessage::Complete { .. } => completes += 1,
                    _ => {}
                }
                Ok(())
            },
        )
        .expect("progressive render ok");
        assert_eq!(frames, 7, "should emit seven frames when current");
        assert_eq!(completes, 1, "complete should fire once when latest matches");
    }

    #[test]
    fn stale_request_emits_no_frames_or_complete() {
        let payload = base_payload();
        let mut frames = 0u32;
        let mut completes = 0u32;
        let res = render_wasm_progressive(
            payload,
            5,
            || 6,
            |msg| {
                match msg {
                    ProgressiveMessage::Frame(_) => frames += 1,
                    ProgressiveMessage::Complete { .. } => completes += 1,
                    _ => {}
                }
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(frames, 0, "stale requests must not emit frames");
        assert_eq!(completes, 0, "stale requests must not emit complete");
    }

    #[test]
    fn send_error_is_propagated_and_stops_stream() {
        let payload = base_payload();
        let mut sends = 0u32;
        let res = render_wasm_progressive(
            payload,
            7,
            || 7,
            |msg| {
                sends += 1;
                match msg {
                    ProgressiveMessage::Frame(_) => Err("boom".into()),
                    _ => Ok(()),
                }
            },
        );
        match res {
            Err(RenderError::Send(e)) => assert_eq!(e, "boom"),
            other => panic!("expected send error, got {:?}", other),
        }
        assert_eq!(sends, 1, "stream should stop after first send failure");
    }

    #[test]
    fn cancellation_midway_blocks_remaining_passes_and_complete() {
        clear_pools();
        let payload = base_payload();
        let cancelled = Cell::new(false);
        let mut frames = 0u32;
        let mut completes = 0u32;
        let res = render_wasm_progressive(
            payload,
            5,
            || if cancelled.get() { 6 } else { 5 },
            |msg| {
                match msg {
                    ProgressiveMessage::Frame(_) => {
                        frames += 1;
                        cancelled.set(true);
                    }
                    ProgressiveMessage::Complete { .. } => completes += 1,
                    ProgressiveMessage::Error { error, .. } => panic!("unexpected error: {}", error),
                }
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(frames, 1, "should emit only the first frame before cancellation");
        assert_eq!(completes, 0, "cancellation must prevent complete emission");
    }

    #[test]
    fn buffer_pool_is_capped_by_slot_count() {
        clear_pools();
        let mut payload = base_payload();
        let sizes = [(256, 256), (512, 512), (640, 640), (800, 800), (1024, 1024)];
        for (idx, (w, h)) in sizes.iter().enumerate() {
            payload.doc.canvas_size = (*w, *h);
            payload.size = crate::core::RenderSize::Custom(*w);
            let _ = render_wasm_progressive(payload.clone(), idx as u64, || idx as u64, |_| Ok(()));
        }
        BUFFER_POOL.with(|p| {
            BUFFER_POOL_ORDER.with(|o| {
                assert!(p.borrow().len() <= BUFFER_POOL_MAX_SLOTS, "pool should be bounded");
                assert!(o.borrow().len() <= BUFFER_POOL_MAX_SLOTS, "order should track bounded pool");
            });
        });
    }
}
