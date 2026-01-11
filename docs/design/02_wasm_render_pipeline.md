# WASM Render Pipeline & Architecture

Status: Draft
Related: `docs/ui_canvas_render_spec.md`

## Overview
To achieve "Desmos-like" responsiveness, we must move the render loop to the client (WASM). However, complete client-side rendering is risky for heavy parameters (`c > 1`, high sample counts). We implement a **Hybrid Pipeline**: fast WASM previews for interaction, asynchronous backend renders for final quality. The UI builds its own authoring models (layers, traces, single-Replicator FX chain) and compiles them into the shared `CanvasDocument` payload before the orchestrator routes to WASM or backend.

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

## 2. WasmRenderer Module
New frontend module: `src/wasm_render.rs`.

### bridge.rs
Exposes a safe Rust API to the Yew components.
```rust
pub struct WasmPreviewResult {
    pub blob_url: String, // Object URL
    pub metrics: RenderMetrics,
}

pub fn render_preview_wasm(doc: &CanvasDocument) -> Result<WasmPreviewResult, String> {
    // 1. Convert CanvasDocument -> south_north::Canvas
    // 2. Set sampling overrides (reduce samples if doc is heavy)
    // 3. Render frame -> RGBA buffer
    // 4. Encode to PNG/Blob (via image crate or canvas API)
}
```

## 3. Orchestrator Refactor: From State-Pulling to Payload-Driven

### Current Limitations (Why We Must Refactor)
Based on the implementation audit, the existing `RenderOrchestrator`:
- **State-Coupled:** Holds `UseStateHandle` references to `v`, `y_alpha`, etc. It can *only* render the currently active preset by cloning values from these handles.
- **Single-Entry Only:** Cannot render multi-layer `CanvasDocument`s; the entire system assumes one preset at a time.
- **No Preview Strategy:** All renders go to the backend; no client-side WASM path exists.

**Result:** Adding layers would require mounting each one as "active state" and rendering sequentially, which breaks the Desmos-like instant feedback loop.

### New Architecture: Payload-Driven Orchestrator

#### Core Change
The orchestrator's `request_render()` method will no longer pull from state handles. Instead, it will accept a `RenderPayload` with no user-facing mode selection:

```rust
pub struct RenderPayload {
    pub doc: CanvasDocument,
    pub size_px: (usize, usize),
}
```

Mode selection is automatic. Users do not choose render paths; the orchestrator decides based on complexity (see below) and always kicks off rendering after a debounce.

#### Render Crunch Analysis (Binary Model)
We identify render compute intensity by examining the contour complexity parameter `c` in `PfSynthArgs`.
Before rendering, compute a `CrunchMetric` based on this property:

```rust
fn analyze_complexity(doc: &CanvasDocument) -> CrunchMetric {
    let max_c = doc.entries.iter().map(|e| e.args.c).max().unwrap_or(1);
    
    // Binary crunch thresholds based on contour complexity (c):
    // - c=1 → Light (WASM only, fast path)
    // - c>1 → Heavy (WASM preview [512 samples] + backend full render)
    
    if max_c > 1 {
        CrunchMetric::Heavy { preview_samples: 512 }
    } else {
        CrunchMetric::Light
    }
}
```

No further complexity scoring is needed for the initial implementation. This binary model is sufficient and can be expanded later if needed.

### Auto Render Policy (No Mode Dropdown)

- Renders auto-trigger on document changes after a debounce (250 ms; matches render orchestration contract).
- Users cannot pick a render mode; the system routes automatically:
    - Light: WASM-only, full resolution.
    - Heavy: WASM preview (downsampled) followed by backend full render; preview swaps to full when ready.
- A download/export button may exist, but there is no "Render" or "Mode" control.
- Layer payloads already reflect FX-chain output: the single Replicator plus downstream effects are applied per replica (effect[k][j]) to produce the trace list that the orchestrator renders. If the chain is identity, traces render literally.

### New State Machine (Expanded)

#### Phase 1: User Action → Request Generation
1.  User modifies a slider (e.g., `Eα` on Layer 2).
2.  `CanvasStore` updates `entries[1].args.e_alpha`.
3.  `CanvasStore` emits a change event.
4.  UI component calls `orchestrator.request_render(CanvasStore.to_payload())`; the orchestrator enforces the debounce before issuing work.

#### Phase 2: Complexity-Based Routing
5.  Orchestrator assigns monotonic `req_id: k`.
6.  Orchestrator analyzes complexity:
    - **Light:** `render_wasm_only(payload, req_id)` → UI shows result immediately, no backend call.
    - **Heavy:** `render_wasm_downsampled(payload_with_512_samples, req_id)` → Show "Preview (512 samples)" badge; `schedule_backend_full(payload, req_id)` in parallel.

#### Phase 3: Render Execution
7.  **WASM Path:** Synchronous (Phase A) or Web Worker (Phase B). Converts `CanvasDocument` → `south_north::canvas::Canvas` → `Frame` → PNG Blob → Object URL. Returns `WasmPreviewResult { blob_url, metrics, req_id }`.
8.  **Backend Path:** Async fetch to `/render_canvas` with JSON payload. Backend deserializes `CanvasDocument`, renders via `south_north`, returns PNG bytes.

#### Phase 4: Result Handling (Latest-Wins)
9.  When WASM completes:
    - Check `result.req_id >= orchestrator.current_req_id`.
    - If stale (`result.req_id < current`), drop and revoke blob URL.
    - If valid, update UI with `blob_url` and show "Preview" badge if backend is still in-flight.
10. When Backend completes:
    - Same stale check.
    - If valid, **swap** the image source (revoke old WASM blob) and hide "Preview" badge.

#### Phase 5: UI State Updates
11. The canvas displays the latest valid render.
12. Status line shows: "Rendering…" (in-flight), "Preview (512 samples)" (WASM shown for Heavy), or "Ready" (Light complete or backend complete for Heavy).

### Why This Is an Improvement
- **Decoupling:** Orchestrator is now a pure function `(Payload, Complexity) → (WasmResult, BackendRequest)`. It doesn't need to know about `UseStateHandle` or which layer is "active."
- **Multi-Layer Support:** A `CanvasDocument` with 4 entries renders as a single composed frame, not 4 sequential renders.
- **Progressive Feedback:** Users see *something* within <100ms (WASM preview), then get the full-quality upgrade asynchronously.
- **Future-Proof:** Adding Web Workers (Phase B) or GPU acceleration requires only swapping the WASM execution path, not redesigning state management.

### Monotonic Request ID
Crucial for the "SWAP" phase.
*   Frontend generates `req_id: k`.
*   WASM render is tied to `req_id: k`.
*   Backend request includes `req_id: k`.
*   Result handling: Ignore any result where `result.req_id < current_req_id`.

## 4. Performance & Workers
Running WASM on the main thread blocks UI interactions.
*   **Phase A:** Run on main thread (simpler wiring) but strictly cap runtime (e.g., max 512 samples/entry).
*   **Phase B (Optimization):** Move `south_north` WASM workload to a Web Worker (`gloo-worker`).

## 5. Backend Fallback
We keep the Axum backend (`pf-synth-backend`) as the "Gold Standard" renderer.
*   **Axum** is a Rust web framework (HTTP routing/middleware); it has no dependency on `rug`.
*   The backend imports `south_north` (which optionally uses `rug` via `prime_lut` feature) to perform renders.
*   Backend compilation continues to use `--features prime_lut` for native builds, enabling `rug`-accelerated math.
*   It supports large-scale exports (4K+ pngs) which might OOM a browser tab.
*   A user toggle "Force Backend Render" in Settings bypasses WASM entirely for debugging.
