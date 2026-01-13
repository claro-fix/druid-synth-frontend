# bloom-live-preview — Bloom + backend live previews
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → render pipeline; docs/design/02_wasm_render_pipeline.md; south_north/docs/synth_multiresolution_bloom.md; docs/design/05_frontend_gapfill.md
Depends on: none

Branch: bloom-live-preview
Task file: tasks/bloom-live-preview.md
Outcome file (on completion): task-outcomes/bloom-live-preview.md
Next:
- Finalize orchestrator payload+hash split (geometry-hash vs style-hash) and cache policy using existing hashing entry points.
- Implement WASM worker progressive bloom path with buffer reuse and backend gating (7 passes) before backend dispatch.
- Wire UI badges/state for bloom → backend swap and latest-wins handling in the Yew surface.
- Add tests (unit + wasm) covering style-only reuse, buffer reuse, backend gating, and object URL hygiene.
- Document rollout in README/CHANGELOG and add outcome summary.

## Purpose
Deliver live previews via WASM bloom progressive frames while keeping backend as the final source. Ensure style-only updates reuse cached geometry, avoid redundant backend renders, and maintain deterministic latest-wins orchestration.

## Scope
- In-scope: render orchestrator refactor, WASM worker pipeline, caching/hashing, UI state/badges, object URL hygiene, tests/docs.
- Out-of-scope: new render features beyond bloom path; persistence changes; south_north API shape changes.

## Assumptions & constraints
- Debounce 250 ms; retry/backoff 500/1000 ms; latest-wins by req_id.
- Deterministic outputs; no wall-clock in payloads.
- Backend remains gold standard; bloom final must match backend pixels for same payload.

## Invariants & contracts
- Determinism: req_id monotonic; stale frames dropped; hashes stable for identical payloads.
- Performance budget: reuse buffers when dimensions match; defer backend until 7 bloom passes.
- Error handling: worker/backend errors surfaced without crashing UI; retries only on backend path.
- Public API surface: none beyond internal orchestrator/worker interfaces.

## Key references (read before coding)
- Orchestrator state machine and execution path: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs#L136-L353) (`snapshot_payload`, `execute`, cache hit flow).
- Core debounce/max-wait, req_id, metrics: [src/render_orchestrator/core.rs](src/render_orchestrator/core.rs#L5-L116).
- Payload shape + hashing: [RenderPayload](src/render_orchestrator/payload.rs#L11-L17), [params_from_document](src/render_orchestrator/payload.rs#L45-L64), [hash_render_payload](src/render_orchestrator/payload.rs#L71-L81).
- Render request builder for backend: [render_request_params_payload](src/core.rs#L167-L191) plus theta injection in orchestrator.
- Render size enum: [RenderSize](src/core.rs#L6-L34).
- LRU cache (object URL revoke on eviction): [LruCache](src/lib.rs#L121-L169).
- Design specs: [docs/design/02_wasm_render_pipeline.md](docs/design/02_wasm_render_pipeline.md), [south_north/docs/synth_multiresolution_bloom.md](south_north/docs/synth_multiresolution_bloom.md), [docs/design/05_frontend_gapfill.md](docs/design/05_frontend_gapfill.md).

## Implementation strategy (piecewise linear stages)
Stage 0 — Payload + hashing split (foundation)
- Refactor orchestrator to accept prebuilt `RenderPayload` (doc + size + include_label); remove single-entry rewrite in `snapshot_payload`; move doc assembly to caller/store.
- Add geometry-hash vs style-hash split: geometry-hash covers theta/placement/geometry-affecting args; style-hash covers stroke/fill/blend/z/visibility/background. Cache key = (geometry-hash, style-hash, size_px, include_label). Preserve `hash_render_payload` for the full hash; wrap/extend it to expose both parts.

Stage 1 — Worker bloom path
- Add `src/wasm_render.rs` with `render_wasm_progressive` entry. Run dyadic passes with buffer pool (RGBA/frame/mask) keyed by `(width,height)` and reusable PNG decode scratch.
- Message contract: Frame `{req_id, pass, width, height, rgba}`, Complete `{req_id, complete: true}`, Error `{req_id, error}`; latest-wins by req_id.
- Style-only edits reuse cached geometry buffers; re-compose without PF Synth resample; geometry cache keyed by geometry-hash.

Stage 2 — Orchestrator routing and backend gating
- Add render mode enum `RenderMode::{WasmBloom, BackendOnly}`; default Bloom unless force-backend toggle set.
- When bloom + backend enabled: defer backend dispatch until bloom completes 7 passes (1+2+4+8+16+32+64 samples); if bloom is canceled by a newer req, skip backend for that req.
- Enforce latest-wins: tag worker frames/backend responses with req_id; drop stale; maintain `last_completed_id` for UI state.

Stage 3 — Cache + object URL hygiene
- Extend LRU to store bloom final and backend final separately; add small LRU for decoded backend images; revoke URLs on supersede/evict; never create Blob URLs for bloom frames.
- Style-only hits reuse geometry buffers; full hits reuse decoded images. Keep buffer pool bounded per `(width,height)`.

Stage 4 — UI wiring and badges
- Update UI (RenderExportCluster/SplitLayout) to show bloom in-flight badge, backend swap indicator, and error surface; add data-testids for badges and swap event.
- Keep history snapshot push only on accepted backend frame; do not push bloom intermediates.

Stage 5 — Tests and validation
- Unit: geometry-hash stability across style-only edits; backend gating after 7 passes; cache hit returns without dispatch; URL revoke on eviction.
- WASM/integration: progressive frames stream and latest-wins; style-only edits reuse geometry buffers; bloom frames avoid object URLs; buf
fer reuse observed across passes.

## Deliverables
- Code: src/render_orchestrator/*, src/wasm_render.rs (worker entry), UI badges/state hooks.
- Tests: unit (hash/cache logic, backend gating), wasm (progressive frames, style-only reuse).
- Docs: docs/design/02_wasm_render_pipeline.md (kept in sync), README/CHANGELOG updates, outcome file.

## Acceptance (verifier checklist)
- [ ] Bloom progressive frames appear via worker path; badge/state reflects bloom → backend swap; req_id latest-wins enforced.
- [ ] Style-only changes (stroke/fill/blend/z/visibility/background) reuse geometry cache and buffers; no PF Synth resample triggered.
- [ ] Backend dispatch gated until bloom completes 7 passes; canceled bloom prevents backend start; redundant backend cancels avoided.
- [ ] Object URL hygiene: per-pass frames avoid URLs; backend URL revoked on supersede/evict; decoded image LRU bounded; no leaks.

## Tasks
- [ ] Implement wasm worker `render_wasm_progressive` (new file) with dyadic passes, buffer pool keyed by `(w,h)`, and geometry-cache reuse on style-only edits.
- [ ] Add geometry-hash vs style-hash incremental hashing; adjust cache key and lookup; add decoded-backend-image LRU; wire to [LruCache](src/lib.rs#L121-L169) or extend as needed.
- [ ] Refactor orchestrator: payload-driven input (no mutation), backend gating after 7 bloom passes, latest-wins across worker + backend, cache hits before dispatch. Touch [RenderOrchestrator::execute](src/render_orchestrator/orchestrator.rs#L217-L353) and [snapshot_payload](src/render_orchestrator/orchestrator.rs#L136-L210).
- [ ] Wire UI badges/state (bloom in-flight, backend swap) in SplitLayout/RenderExportCluster; add data-testids; surface errors from worker/backend.
- [ ] Add tests (unit + wasm) covering cache hits, style-only reuse, backend gating, URL revocation, latest-wins drop of stale frames.
- [ ] Update docs/README/CHANGELOG; add outcome summary.

## Tests
- Unit:
  - hash_split_preserves_geometry_cache — geometry-hash stable across style-only edits.
  - backend_gating_after_bloom_passes — backend dispatch waits for 7 passes.
- Integration/WASM:
  - bloom_progressive_frames_render — frames stream and latest-wins respected.
  - style_only_reuses_geometry — style tweak reuses geometry, no resample.
- Benches (optional):
  - buffer_reuse_vs_realloc — measures bloom pass allocation savings.

## Edge cases
- Rapid style toggles during bloom — expect reuse of geometry and no backend dispatch until gating satisfied.
- Resize mid-render — cancel in-flight, reuse buffers when size matches; otherwise reallocate once.
- Backend failure while bloom succeeds — keep bloom frame, surface error, allow retry.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Worker/main desync → enforce req_id and drop stale frames; add tests.
- Memory pressure from caches → LRU with explicit URL revoke; bounded buffer pools.
- Timing flaps in tests → use deterministic fixtures and mocked timers where possible.

## Rollback / roll-forward
- Rollback: revert orchestrator/worker changes; restore backend-only render path.
- Roll-forward: tune gating thresholds or cache sizing if instability observed.

## Docs impact
- README.md — note bloom live preview availability and backend fallback.
- docs/design/02_wasm_render_pipeline.md — keep state machine/caching in sync with code.
- CHANGELOG.md — Unreleased: "Add bloom live previews with worker gating/cache."

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
