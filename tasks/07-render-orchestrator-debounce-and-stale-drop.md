# 07 — Render orchestrator: debounce & stale-drop
Status: implemented
Milestone: R1 (render reliability)
Owner: single-agent
Related: PLAN.md → Rendering Pipeline; IMPLEMENTATION.md → 07; AGENTS.md → Render orchestration contract
Depends on: 01–06

## Purpose
Provide a deterministic, well‑specified debounced render request pipeline that:
- Coalesces rapid successive change events.
- Enforces trailing execution with a max wait ("maxWait") cap.
- Cancels / drops stale in‑flight responses (latest wins) using monotonic request ids.
- Hashes effective render inputs to short‑circuit redundant renders (idempotent skip).

## Scope
In `src/render_orchestrator.rs` (or new submodule) implement a struct `RenderOrchestrator` responsible for:
- Accepting `RenderTrigger` events (enum variants: SettingsChanged, ViewChanged, ExplicitUserRequest, AutoIntervalTick (future), Other(String)).
- Maintaining internal state: `pending_hash`, `last_render_hash`, `debounce_deadline`, `max_wait_deadline`, `next_req_id`, `in_flight_req_id`.
- Scheduling a debounced task via `gloo_timers::callback::Timeout` (or equivalent) with deterministic fake‑timer testability.
- Emitting metrics (counts + last durations) through a lightweight immutable snapshot struct.
Out of scope: actual image decode pipeline (already existing), metrics overlay UI (Task 12), trigger policy config UI (Task 08).

## Deliverables
- `RenderOrchestrator` implementation + trait/interface if helpful (`RendererBackend` abstraction for test stubbing).
- Updated existing code to route all ad‑hoc render calls through orchestrator.
- Hashing helper (deterministic, stable ordering): based on serialized subset (preset structural data + view size + zoom + label flag + trigger policy id).
- Basic metrics snapshot: `{ total_requests, dropped_stale, skipped_hash_match, executed, last_latency_ms, last_trigger_kind }`.

## Acceptance
- Rapid N (≥5) successive triggers within debounce window result in exactly 1 actual render unless maxWait threshold exceeded.
- A forced long burst exceeding `maxWait` executes at most ceil(duration / maxWait) renders.
- Stale responses never overwrite a newer completed render (validated via request id ordering in tests).
- Redundant triggers with identical effective hash and no in‑flight work perform 0 new renders (skipped count increments).
- No wall‑clock dependent randomness; fake timers fully control timing in tests.

Implemented notes:
- Core state machine (`OrchestratorCore`) provides deterministic debounce/maxWait and stale-drop with unit tests.
- Latency is captured via async completion and propagated to `core.complete` to update `last_latency_ms`.

## Parameters (configurable, with defaults)
- `debounce_ms` (default 250; persisted key already exists: `render_debounce_ms`).
- `max_wait_ms` (default 1200; NOT persisted yet – local constant; may become configurable later).

## Tasks
- [ ] Define `RenderTrigger` enum (if not present) with Display/Debug.
- [ ] Implement stable input hashing (e.g., blake3 -> 64-bit hex) over ordered tuple.
- [ ] Add orchestrator struct with constructor injecting backend closure/trait object performing async render returning future latency.
- [ ] Implement `request_render(trigger, inputs_ref)` accumulating latest hash & scheduling.
- [ ] Manage timeout handles: reset debounce timer on new trigger; set/create maxWait timer on first trigger of a burst; executing render clears both.
- [ ] Issue render with incremented `next_req_id`; store as `in_flight_req_id`.
- [ ] On render future resolve: if req_id != in_flight_req_id (stale) increment stale counter & discard.
- [ ] If hash unchanged vs `last_render_hash` after scheduling (and no in-flight) increment skip counter and avoid scheduling.
- [ ] Expose `metrics_snapshot()` returning copy.
- [ ] Wire existing UI trigger points (e.g., settings change, view change) to call orchestrator.
- [ ] Update IMPLEMENTATION.md section 07 skeleton with rationale & design notes.

## Tests
Use `wasm_bindgen_test` + fake timers (enable by gating orchestrator timers via an injectable clock/test harness). Provide:
- [ ] Debounce coalescing: 5 triggers within < debounce_ms execute 1 render.
- [ ] MaxWait: triggers every 100ms for 1500ms => executes 2 renders (at ~1200ms and final flush) under controlled timers.
- [ ] Stale drop: Simulate slow first render (delay) + fast second; ensure stale count increments and final state reflects second.
- [ ] Hash skip: Two identical triggers with no state change produce 0 renders (skip increments) while a third with change renders.
- [ ] Metrics snapshot invariants: executed + skipped_hash_match + dropped_stale == total_requests - (pending not yet executed) within test scenario.

## Edge Cases
- Trigger arrives while a render is executing and hash differs: Should queue via debounce (not interrupt current) and execute afterward.
- MaxWait shorter than debounce (misconfiguration) – document: treat maxWait >= debounce; assert/log if violated.
- Zero debounce (future) not supported yet; reject with panic in debug or clamp to 1.

## Dependencies
- Persistence keys (render_debounce_ms) from Task 05.

## Rollback
- Revert module & call sites to previous direct render calls; remove orchestrator references.

## Notes
- Keep orchestrator pure in state transitions (side effects only at explicit render boundary) to aid testability.
- Provide feature flag guard if needed (not required initially) but keep API stable.

## Docs impact
- README.md: Short paragraph "Render orchestration" referencing debounce & latest-wins semantics.
- pf_synth_preset_editor_spec.md: Add section detailing the orchestrator state machine, hash formula, and timing diagram.
- AGENTS.md: Update Render orchestration contract with maxWait semantics + metrics fields.
- CHANGELOG.md: Unreleased: "Added deterministic render orchestrator with debounce, maxWait, stale response dropping, and metrics." 
