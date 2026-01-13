# Audit Prompt – Bloom Preview Hang and Incorrect Point Rendering

## Product quick facts
- App: PF Synth Preset Editor (Rust + Yew + WASM) for authoring PF Synth presets and rendering previews.
- Backend: Axum service (`pf-synth-backend`) provides final PNG renders; frontend also runs a WASM “bloom preview” path for progressive frames.
- Frontend entry: `src/lib.rs` (Yew); split layout shell at `src/components/split_layout.rs`; render orchestration at `src/render_orchestrator/*`; progressive renderer at `src/wasm_render.rs`.
- Canvas/UI: `PrimaryCanvasRow` displays the current image; history ring holds backend snapshots; render/export status lives in `RenderExportCluster`.
- Current render status (timeline): bloom preview added; live_url now feeds the canvas. Target is a single persistent RGBA surface with direct blits; current code still converts frames to data URLs, which may block the main thread.
- Feature flags: persistence is optional (`persist` feature). We run without extra flags in the default trunk serve.
- Date of issue context: 2026-01-12.

## Intended usage and user stories
- As a user, I edit activations, evolution, yarn, and theta/window parameters and expect a fast, progressive preview in the right canvas while backend work finishes.
- As renders occur, the status line/badges should show bloom passes, backend swap, and final readiness; the canvas should update per pass, then swap to backend final without blocking the UI.
- Persisted settings (when `persist` feature is on) should not affect determinism; no wall-clock values should enter render outputs.
- Visual correctness: PF Synth “point” render mode should show discrete point clouds (no connected paths) when style demands points. Path render mode should only connect when explicitly set.
- Performance expectation: first progressive frame within ~1s, UI responsive, no browser “slow script” warning; backend final swaps in without jank.

## Current broken user story (to reproduce)
1) Open the webapp (Creator view). The page hangs for ~10 seconds (Firefox “page slowing” warning).
2) After the hang, a few frames appear, but they show **connected paths** instead of the expected **point cloud** (PF Synth point mode should render discrete dots, not connected strokes).
3) The app then “reopens”/recovers; progressive intent is defeated, and the UI was blocked during the passes.

Additional observed behavior:
- Initial load sometimes stalls before any render; after stall, a burst of frames appears, then the app reloads/re-covers.
- Network panel shows backend request only after bloom complete; no incremental network errors observed during stall.
- live_url wiring exists, but the progressive path still does full-frame toDataURL conversions per pass.

## Suspected areas to audit
- Progressive pipeline: `src/wasm_render.rs` (dyadic passes, renderer mode, layer construction) and its integration in the `RenderOrchestrator` send handler (should stream RGBA/ImageBitmap into a persistent canvas surface; current data URL conversion is the suspected blocker).
- Canvas binding: `PrimaryCanvasRow` shows `live_url` from orchestrator snapshots; ensure progressive frames really flow there and not just backend finals.
- Render mode fidelity: Verify point mode vs path mode selection when composing layers (see `render_entry_with_geo` in `wasm_render.rs`).
- Long-task sources: data URL conversion (`toDataURL`), full-frame copies per pass, lack of yielding between passes, and any missing `requestAnimationFrame` / async breaks.
- History interaction: progressive frames are not pushed into history; only backend final is. Ensure live preview does not depend on history ring entries.
- Caches: `LruCache` and decoded cache may be bypassed for progressive frames; check if cache lookup/eviction causes extra work.
- Global status: bloom status lives in `globals`; ensure it is cleared/updated correctly to avoid stale UI or runaway work.

## What “good” should feel like
- Immediate first-pass preview (low-detail dots) within a frame or two; no browser slow-script warnings; UI remains responsive while passes refine.
- Correct visual mode: point cloud (no connected strokes) for PF Synth point renders.
- Backend final swaps in seamlessly; history ring still records backend snapshots only.
- Progressive frames should paint directly into the canvas (or via ImageBitmap transfer) without data URL/base64 conversions and with short yields between passes.

## Ask to the audit engineer
Please trace the full path (trigger → orchestrator → WASM progressive renderer → frame transport → canvas painting) and identify why:
1) The main thread blocks on initial load/renders.
2) Progressive frames render with connected paths instead of point clouds.
3) Progressive frames are not smoothly shown in the canvas before backend completion.

## Architectural breadcrumbs
- Triggers: activation changes emit `RenderTrigger::SettingsChanged` (see `split_layout.rs` render_trigger wiring); manual render is `ExplicitUserRequest`.
- Orchestrator debounce: 250 ms; latest-wins; backend gated until bloom Complete.
- Progressive send handler (orchestrator, target): receive RGBA/ImageBitmap frames, blit onto a single persistent canvas surface (no Blob/data URLs), update bloom status, and start backend on Complete. Current implementation still does RGBA → data URL via offscreen canvas and likely causes main-thread stalls.
- Display surface: `PrimaryCanvasRow` prefers `live_url` (from orchestrator snapshot) over history URLs; history comes from backend completion only.
- Renderer: `render_wasm_progressive` re-renders full frame per dyadic sample count and sends complete RGBA per pass; no incremental delta painting.
- Point vs path: `render_entry_with_geo` chooses RenderMode::Points vs RenderMode::Path based on entry style. Verify the style in the composed document matches expected point mode.

## Environment and constraints
- Default trunk serve, no custom features enabled (persist off by default).
- Target browser: Firefox observed; slow-script warnings appear during progressive passes.
- Codebase is Rust 2021; Yew 0.21; wasm-bindgen 0.2.100; web-sys features include CanvasRenderingContext2d and ImageData.

## Data to collect during audit
- Timeline of progressive frames: timestamps per pass, paint duration, whether paints hit the persistent surface, and any long tasks overlapping paint.
- Render mode per entry: confirm whether points or paths are requested in payload and in worker.
- Main-thread long tasks overlapping progressive passes (Performance tab).
- Any console errors during stall/recovery.

## Desired deliverable
- Root-cause(s) for hang and wrong visual mode.
- Minimal fixes to restore smooth, correct progressive previews: adopt the persistent RGBA surface (direct blits or ImageBitmap), add yields between passes, and correct point rendering mode.

Deliver findings and minimal fixes to restore smooth, correct progressive previews.
