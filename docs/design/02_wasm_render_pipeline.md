# WASM Render Pipeline & Architecture

Status: Transitioning to persistent RGBA surface (bloom preview + backend fallback)
Related: `docs/ui_canvas_render_spec.md`, `src/render_orchestrator/orchestrator.rs`, `src/render_orchestrator/payload.rs`, `south_north/docs/synth_multiresolution_bloom.md`

## Overview
Goal: power the multiresolution bloom experience. WASM delivers progressive, dyadic frames in a worker while the backend remains the source for final downloads. No user-facing mode dropdown; a single toggle switches Bloom preview vs backend-only. Target model: a single persistent RGBA surface that is repainted per pass—no data URLs or Blob indirection on the preview path.

Single source of truth:
- `CanvasDocument` (from `pf-synth-shared`) carries canvas_size + ordered entries. Layer visibility lives in `LayerMeta` and must be applied before hashing/dispatch.
- Render dispatch must remain deterministic: debounce 250 ms, retry/backoff 500,1000 ms for backend, latest-wins by req_id, and cache key = (hash, size_px, include_label).

## 1. The `south_north` Dependency Strategy

### Current Status: Already WASM-Compatible!
The `rug` dependency is **NOT a blocker** for WASM compilation. Testing confirms `cargo check --target wasm32-unknown-unknown -p pf-synth-preset-editor` already passes.

**Key Finding:**
- `rug` usage is isolated to `src/prime_lut_adapter.rs` in `south_north`, behind the optional `prime_lut` feature.
- The frontend simply omits the `prime_lut` feature when adding `south_north` as a dependency.
- Backend (native) compilation continues to use `prime_lut` feature for performance.

### Integration Strategy
When adding `south_north` to the frontend:
```toml
# pf-synth-preset-editor/Cargo.toml
[dependencies]
south_north = { path = "../south_north", default-features = false }
```

**Do NOT enable** the `prime_lut` feature for WASM builds. The rest of `south_north` compiles cleanly to `wasm32-unknown-unknown` without any modifications needed.

## 2. WasmRenderer Module (bloom-focused)
- Module `src/wasm_render.rs` exports `render_wasm_progressive(doc, size_px, include_label, req_id, hash)` and streams dyadic passes from a worker.
- Worker message contract:
    - Frame: `{ req_id, pass, width, height, rgba }` (RGBA length = width*height*4); stale frames (req_id < latest) are dropped by the main thread.
    - Complete: `{ req_id, complete: true }` when pass 7 (1+2+4+8+16+32+64 samples) finishes.
    - Error: `{ req_id, error }` surfaced inline in the UI when no render URL exists.
- Execution details (target state — persistent surface):
    1) Convert `CanvasDocument` -> `south_north::canvas::Canvas` with `global_size = size_px`; placement/output_size honored; theta applied without resample.
    2) Run dyadic progressive sampling with per-(width,height) buffer pools (RGBA/frame/mask). Buffers persist across requests of the same dimensions to avoid reallocations.
    3) Each pass paints into the pooled RGBA surface; the worker posts the RGBA slice (or ImageBitmap) to the main thread, which blits into a single persistent canvas surface (no toDataURL/Blob hops).
    4) Pass 7 marks `BloomStatus { pass, complete: true }`; backend dispatch may follow (see gating below). The final bloom frame matches backend fidelity for the same payload.
    5) Planner clones per request for determinism; shared mutable state is limited to per-size buffer pools, and the main thread owns the lone preview surface.

## 3. Orchestrator: Payload-Driven Routing (current behavior → target surface model)
- `RenderOrchestrator::request` accepts a fully assembled `RenderPayload` (doc + size + include_label); callers apply `LayerMeta.visible` before dispatch. There is no UI-side mutation of payload internals once dispatched.
- Hashing and cache keys include the full document (geometry + style), canvas size, and include_label flag. Geometry vs style hashes are tracked to let style-only edits reuse geometry caches while still invalidating style-dependent outputs.
- Render modes: `RenderMode::WasmBloom` (default) streams progressive frames; `RenderMode::BackendOnly` bypasses the worker. The mode toggle lives in the UI and feeds directly into orchestrator routing.
- Backend gating: in Bloom mode the backend request is deferred until bloom completes 7 passes. If a newer request preempts bloom, the backend dispatch is skipped for the canceled request.
- Latest-wins: monotonic req_id tags both worker frames and backend responses. Anything older than the current req_id is dropped without touching UI state. Accepted backend images replace bloom frames; swap state is surfaced via `BloomStatus` + backend flags.
- Cache + hygiene: live bloom previews blit into the persistent canvas surface (no object URLs). Backend images are still stored with revoke-on-evict semantics; decoded image LRU is bounded, and superseded URLs are revoked immediately. Error states surface inline when idle with no URL so the toast channel can remain focused on success/failure toasts. Document the surface lifecycle (create per size, reuse across passes, clear on cancel/size change) alongside URL revocation rules.

### Why This Is an Improvement
- Works with multi-layer docs (ordered entries already compose in `south_north::canvas::Canvas`).
- Keeps determinism/caching identical to backend path while adding preview swaps.
- No user choice needed; routing is automatic and policy-driven.

### Monotonic Request ID
- Keep existing monotonic req_id from `OrchestratorCore`; tag both WASM and backend results with it and drop stale.

## 4. Performance & Workers
- Default: worker-based WASM bloom. No main-thread heavy work.
- Optional: enable WASM threads in worker to parallelize spans; otherwise run serial inside worker with dyadic passes.

## 5. Backend Fallback
- Keep Axum backend as the gold-standard renderer (with `prime_lut`).
- Settings toggle "Force Backend Render" routes all requests to backend; WASM bloom is skipped.
- Backend endpoint must accept the same `CanvasDocument` JSON used for WASM (no divergence). Final backend render must match bloom final frame.
