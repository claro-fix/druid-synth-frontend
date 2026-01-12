# WASM Render Pipeline & Architecture

Status: Draft (needs implementation)
Related: `docs/ui_canvas_render_spec.md`, `src/render_orchestrator/orchestrator.rs`, `src/render_orchestrator/payload.rs`, `south_north/docs/synth_multiresolution_bloom.md`

## Overview
Goal: power the multiresolution bloom experience. WASM exists to deliver progressive, dyadic frames in a worker while the backend remains the source for final downloads. No user-facing mode dropdown.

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
- New module `src/wasm_render.rs` exporting worker-facing entry points to drive progressive bloom:
    - `render_wasm_progressive(doc: CanvasDocument, size_px: (u32, u32), include_label: bool, req_id: u64, hash: String)`.
- Worker message contract:
    - Frame: `{ req_id, pass, width, height, rgba }` (RGBA length = width*height*4), latest-wins on req_id.
    - Complete: `{ req_id, complete: true }` when the final pass matches backend fidelity.
    - Error: `{ req_id, error }`.
- Implementation steps (no deviation):
    1) Convert `CanvasDocument` -> `south_north::canvas::Canvas` with `global_size = size_px`; apply `placement.output_size` and provided theta (no resample).
    2) Run dyadic progressive sampling (see synth_multiresolution_bloom) with preallocated buffers; fill only missing indices per pass.
    3) After each pass, paint into a reusable RGBA surface and post a Frame message.
    4) On final pass, post Complete; the final frame must be pixel-identical to backend render for the same payload.
    5) Planner: clone per request to avoid contention and ensure determinism.
    6) Buffer reuse: reuse RGBA/frame buffers, span scratch, and mask buffers across passes and across requests when `(width,height)` match; keep a reusable backend PNG decode scratch to avoid repeated allocations.

## 3. Orchestrator Refactor: From State-Pulling to Payload-Driven

### Current Limitations (observed in code)
- `RenderOrchestrator::snapshot_payload` rewrites only the first entry args.v and filters entries by `LayerMeta.visible`; it then always calls `api::render_png_params` (backend).
- Cache key currently equals (hash, pixels, include_label); hash excludes style/blend because the payload builder uses a single-entry doc.
- There is no WASM path and no preview badge/state in the UI; the Render button triggers backend only (see `RenderExportCluster`).

### New Architecture: Payload-Driven Orchestrator

#### Core change (must implement)
- `RenderOrchestrator::request` must accept a fully assembled `RenderPayload` (doc + size + include_label), not pull args from UI handles. `CanvasStore` is responsible for updating the doc before calling request.
- Extend hash to include: doc (all entries, theta, style, placement), canvas_size, include_label. This makes cache invalidation respond to style/blend/visibility/z-order changes.
- Hashing fast path: maintain incremental doc hashing with separate geometry-hash (placement + theta + geometry-affecting args) and style-hash (stroke/fill/blend/z/visibility/background). Style-only changes reuse geometry-hash to skip resample and full hash recompute.
- Add render mode enum inside orchestrator: `RenderMode::WasmBloom`, `RenderMode::BackendOnly` (force backend). Bloom mode always runs in a worker.

#### Render Routing (bloom-focused)
- Default: always run bloom in WASM worker; complexity can choose k (max depth) but does not skip bloom.
- Force backend toggle: bypass bloom; run backend only.

### Auto Render Policy (fixed behaviors)
- Debounce remains 250 ms. Explicit render bypasses debounce but still runs latest-wins.
- No mode dropdown; routing is internal:
    - Bloom → WASM worker progressive frames.
    - Force backend setting → backend-only.
- UI badges follow the bloom experience doc.

### New State Machine (must match code)

Phase 1: payload assembly
- CanvasStore updates `CanvasDocument` and applies `LayerMeta.visible` before dispatch.
- Caller passes `RenderPayload { doc, size, include_label }` to `RenderOrchestrator::request(trigger, payload)`.

Phase 2: routing
- Orchestrator assigns req_id and computes hash (doc + size + include_label).
- Decide mode: Force backend → BackendOnly; else Bloom.
    - Backend gating: when bloom and backend are both enabled, defer backend dispatch until bloom completes 7 passes (1 + 2 + 4 + 8 + 16 + 32 + 64 samples) to reduce redundant backend cancels.

Phase 3: execution
- Bloom path: post payload to WASM worker; worker streams frames. Main thread paints frames to canvas; no object URLs per pass.
- Backend path: call existing `api::render_png_params` with full doc/params + theta_min/max; reuse retry/backoff.
    - Style-only changes (stroke/fill/blend/z/visibility/background): reuse cached geometry per entry and re-compose in worker without resampling PF Synth.

Phase 4: result handling (latest-wins)
- If result.req_id < current, drop frames; revoke any URLs if used.
- If accepted bloom frame, paint canvas and update history pointer; if backend later arrives, swap to backend image and cache it.
- Clear loading when bloom completes and, if applicable, backend has either completed or been bypassed.

Phase 5: cache
- Cache key stays (hash, pixels, include_label). Store bloom final and backend final separately; prefer backend when present. Cache hits reuse decoded images.

Phase 6: object URL hygiene
- Per-pass frames avoid URLs; final backend PNG uses URL and must revoke when superseded.
- Audit: keep a small LRU of decoded backend images keyed by payload hash; revoke URLs on eviction/supersede. Ensure worker-to-main transfers never create Blob URLs for bloom frames.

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
