# Auto Render Policy — RFC

Date: 2026-02-04

Summary
-------
This document captures the current auto-render behavior, contracts, and operational recommendations for the PF Synth Preset Editor. It is written for principal engineers and staff who will maintain, extend, or operate the render pipeline (UI → orchestrator → backend). It consolidates the activation-grid integration, HTTP emission contract, and render orchestration semantics observed in the codebase.

Goals
-----
- Provide a single authoritative description of how renders are requested, debounced, de-duplicated, and cached.
- Record invariants and failure modes the team must preserve.
- Give operational recommendations and clear places to change behaviour (debounce, retries, caching, telemetry).

Scope
-----
Applies to frontend UI components that can trigger renders (activation grid edits, visibility toggles, size changes, explicit user requests), the `RenderDispatcher`/`RenderOrchestrator` code that schedules and performs requests, and the backend `/api/render_doc` endpoint in `pf-synth-backend` which returns PNG bytes.

Background (short)
------------------
- Activation grid UI: `src/components/activations_grid.rs` and helpers in `src/components/activations_grid_helpers.rs` implement editing, per-cell undo/redo (depth 16), paging (6 cells/page), mute flags, keyboard nav, accessibility live regions, and integration points that trigger renders when the composition changes.
- HTTP emission: frontend helper `src/api2/mod.rs::render_doc` POSTs JSON to `/api/render_doc` and returns raw PNG bytes (or a stubbed 1×1 PNG in wasm test mode). The backend endpoint is implemented at `pf-synth-backend/src/lib.rs` and validates the payload before calling `south_north::canvas` to rasterize PNG bytes.
- Render orchestration: the render subsystem is in `src/render_orchestrator/*`:
	- `core.rs`: pure state-machine `OrchestratorCore` (debounce, pending hash, in-flight id, metrics).
	- `orchestrator.rs`: `RenderOrchestrator` builds pending payloads, computes hashes, consults caches, calls the backend via `api::render_doc`, and manages object URLs and decoded-image caches.
	- `service.rs`: `OrchestratorService` trait + `OrchestratorServiceRc` adapter used by UI via `use_render_orchestrator()` and `use_orchestrator_snapshot()` hooks.

Architecture and responsibilities
--------------------------------
- UI layer (Activation grid, Render controls)
	- Produces or updates `CanvasDocument` and activation vectors.
	- Calls `RenderDispatcher` to dispatch semantic render requests (explicit vs auto).
	- Reads `OrchestratorService::snapshot()` for `object_url`, `loading`, and metrics to present status and accessibility messages.

- RenderDispatcher (`src/render_dispatcher.rs`)
	- Maps higher-level UI intent → `RenderTrigger` and enforces policy gating (manual vs auto).

- OrchestratorCore (`src/render_orchestrator/core.rs`)
	- Deterministic state machine for debouncing and execution gating. Tracks `pending_hash`, `in_flight_req_id`, `last_render_hash`, and metrics. `mark_executing()` assigns a monotonic `req_id`.

- RenderOrchestrator (`src/render_orchestrator/orchestrator.rs`)
	- Produces `PendingRender` with separate geometry/style/full hashes and a cache key.
	- Fast-paths: checks decoded-image cache and final-URL cache before making HTTP requests.
	- Avoids backend calls if any entry in the document has an empty or all-zero activation vector.
	- Async backend call flow (spawn_local): POST JSON payload `{document, size, include_label}` to `/api/render_doc`, create a `Blob` + `Url::create_object_url_with_blob`, cache URL, then decode `HtmlImageElement` in a further async task before exposing the URL to UI.

Request lifecycle (sequence)
---------------------------
1. UI mutation occurs (activation edit, visibility toggle, size change) → UI builds a `RenderPayload`.
2. UI calls `RenderDispatcher::dispatch()` with a `RenderRequest` (explicit or auto).
3. `RenderDispatcher` verifies policy (manual blocks autos), maps kind→`RenderTrigger`, and calls `OrchestratorService::request()`.
4. `RenderOrchestrator::request()` computes a pending `PendingRender` (hashing), and either:
	 - Dedupe/skip: if explicit and last_render_hash equals cache key and nothing in-flight, increment `skipped_hash_match` metric and skip; or
	 - Schedule: update `OrchestratorCore` pending state and set a debounce deadline.
5. When the core decides to execute (`should_execute()`), `mark_executing()` returns a monotonic `req_id`. The orchestrator sets `loading=true` and checks caches.
6. If not cached: perform POST to `/api/render_doc` (with retries and exponential backoff). On success build a Blob + object URL and cache it.
7. Decode `HtmlImageElement::decode()` asynchronously before swapping the URL into UI state and marking `img_decoding=false`.
8. Core `complete()` updates `last_render_hash` and metrics; stale completions are recorded and ignored (`dropped_stale`).

Hashing and caching
-------------------
- Hash split: geometry hash (shape), style hash (visuals), full hash (payload). Cache key = fn(geom_hash, style_hash, size_px, include_label).
- Two caches:
	- `cache` (backend final): stores object URLs keyed by cache tuple to avoid repeat POSTs.
	- `decoded_cache`: stores decoded `HtmlImageElement` objects per key for faster swaps.

Policy, debounce, retries
-------------------------
- Policy: `persistence::get_render_trigger_policy()` returns one of {AutoOnChange, AutoDebounced, AutoImmediate, Manual}. `RenderDispatcher` enforces the policy.
- Debounce: configured via `persistence::keys::RENDER_DEBOUNCE_MS` and fallback `DEFAULT_RENDER_DEBOUNCE_MS` (currently 400 ms). The orchestrator core is constructed with the persisted debounce value. Note: the repo doc (AGENTS.md) mentions 250 ms as the debounce guardrail; code currently defaults to 400 ms — pick one and align.
- Retries: orchestrator attempts backend POST up to 3 tries in total (initial + up to 2 retries) with exponential backoff via `next_delay_ms(attempt)` and `gloo::timers::future::sleep` between attempts.

Staleness & concurrency
-----------------------
- Monotonic `req_id` + `in_flight_req_id` ensure latest-wins semantics: completions whose `req_id` does not match current `in_flight_req_id` are treated as stale and recorded in metrics as `dropped_stale`.
- If `pending_hash` is present at completion time, `core.complete()` treats the completion as stale (it increments dropped_stale and clears `in_flight_req_id`). This prevents races between a long-running completion and a newer pending request.

Error handling
--------------
- Backend non-200 returns are surfaced as a string error from `api2::render_doc` and converted to `error.set(Some(...))` by the orchestrator.
- Orchestrator increments `last_error_count` and records `last_error_message` in metrics.
- UI surfaces the error when there is no `object_url` and `loading` is false (see `RenderExportCluster::should_show_error`).

Invariants and guarantees
-------------------------
- Determinism: render outputs must depend only on the `CanvasDocument`, `size`, and `include_label` flag; hashing preserves separation of geometry vs style.
- No backend calls for empty/all-zero activation vectors (short-circuit behavior in `orchestrator.rs`).
- Latest-wins: monotonic `req_id` ensures stale responses do not overwrite newer renders.
- Image decode-before-swap: the UI only swaps a decoded image after `HtmlImageElement::decode()` completes to avoid rendering half-baked frames.

Operational notes & recommendations
----------------------------------
1. Align debounce guardrail: decide whether interactive feel prefers 250 ms (more responsive) or 400 ms (less backend load). Update `persistence::keys::DEFAULT_RENDER_DEBOUNCE_MS` and AGENTS.md accordingly.
2. Ensure object URL revocation on eviction: the code currently caches object URLs; add `Url.revoke_object_url()` in the cache-eviction path to avoid leaking Blob memory (verify `DecodedImageCache` and `LruCache` evict callbacks revoke URLs).
3. Add metrics/events for: explicit skip (skipped_hash_match), backend retries, and URL revoke counts — expose via `global_metrics_snapshot()`.
4. Consider a lightweight preview path: keep the existing progressive `PreviewSurface` usage for immediate small previews (already present in `preview_surface.rs`) and keep backend calls for final high-quality renders.
5. Testing: add wasm tests that stub `api2::render_doc` (already supported under `test-api`) to validate dedupe, debouncing, and stale-response handling deterministically.

Next actions
------------
- If the team agrees on the recommended debounce change, I can update `persistence::keys::DEFAULT_RENDER_DEBOUNCE_MS` and `AGENTS.md` to match, and add a test that verifies `OrchestratorCore` behavior at the new debounce value.
- Optional: run a `cargo check` and `cargo test` to validate the doc change does not affect the build (docs-only change should be safe).

Files referenced
----------------
- UI and activation grid: [src/components/activations_grid.rs](src/components/activations_grid.rs)
- Dispatcher: [src/render_dispatcher.rs](src/render_dispatcher.rs)
- Orchestrator core & orchestrator: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs), [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs)
- Service & hooks: [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs)
- Backend render endpoint: [pf-synth-backend/src/lib.rs](pf-synth-backend/src/lib.rs)
- Frontend HTTP helper: [src/api2/mod.rs](src/api2/mod.rs)

-- end --

