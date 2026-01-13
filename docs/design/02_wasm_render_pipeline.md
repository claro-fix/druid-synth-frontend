# WASM Render Pipeline & Architecture

Status: Backend-only renders (bloom/preview path retired). This file now documents the remaining backend flow; previous WASM progressive details are historical.
Related: `src/render_orchestrator/orchestrator.rs`, `src/render_orchestrator/payload.rs`

## Overview
- All renders route directly to the backend renderer; there is no WASM preview or bloom mode.
- `CanvasDocument` (from `pf-synth-shared`) remains the source of truth; `LayerMeta.visible` is applied before hashing/dispatch.
- Determinism contract stays the same: debounce 250 ms, retry/backoff 500/1000 ms for backend, latest-wins by `req_id`, cache key = (geom_hash, style_hash, size_px, include_label).

## Orchestrator Behavior (current)
- `RenderOrchestrator::request` hashes the payload, skips duplicates when the cache key matches the last completed render, and schedules a backend render via `OrchestratorCore`'s debounce window.
- Cache/LRU: only `BackendFinal` URLs are cached; decoded image cache remains bounded and revokes object URLs on eviction.
- History: backend completions push a single history entry; canceled/stale responses are ignored via monotonic `req_id`.
- Errors surface inline when idle with no URL; toasts are reserved for request/complete signals.

## Historical (removed)
- `wasm_render.rs`, bloom passes, `BloomStatus`, and the render mode toggle have been removed. Any references to bloom preview in older docs or tasks are deprecated.
