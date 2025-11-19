# 33 — Render image delivery (frontend) + backend debug save
Status: planned
Milestone: R1 (productivity & determinism)
Owner: claro-fix (implementation: agentic-llm)
Related: AGENTS.md (quality gates), PROJECT_SUMMARY.md (§Rendering, §History), tasks/27-split-layout-decomposition.md, tasks/29-render-orchestrator-moduleization.md
Depends on: AppProvider/OrchestratorService (Task 31), Settings Panel (Task 24), SplitLayout (Task 27)

Branch: 33-render-image-delivery-and-backend-save
Task file: tasks/33-render-image-delivery-and-backend-save.md
Outcome file (on completion): task-outcomes/33-render-image-delivery-and-backend-save.md
Next:
- Wire PrimaryCanvasRow to display the current render image deterministically.
- Add backend env‑gated PNG save to tmp dir and log paths per request.
- Add minimal README to pf-synth-backend describing run, env, and endpoints.

## Purpose
Close the loop on the first full‑stack render: ensure the frontend visibly displays the latest rendered image in the primary canvas area and provide a backend switch to write the returned PNG to disk for inspection, logging the deterministic filename with the request id/hash.

## Scope
- In‑scope (frontend, pf-synth-preset-editor):
  - PrimaryCanvasRow: render the current snapshot image (and previous when two‑up) using the object URL produced by the orchestrator.
  - Orchestrator: set Blob MIME type to image/png; preserve decode‑before‑swap behavior; keep history ring push on success.
  - Split orchestrator usage: use a single orchestrator service instance (via AppProvider) for render, preview, and download to avoid state drift.
- In‑scope (backend, pf-synth-backend):
  - Env‑gated debug save of rendered PNG to a tmp directory with deterministic filename (includes req id/hash + size).
  - Log file path along with request summary; include request id/hash for traceability.
  - If repo lacks a backend README, add a concise one covering run instructions and the debug envs below.
- Out‑of‑scope:
  - PNG metadata/DPI embedding (kept as future work in Export).
  - Changing render math or payload schema.

## Assumptions & constraints
- Assumption: Trunk proxy maps /api/* to backend at 127.0.0.1:8080; CORS is configured via existing Config.
- Constraint: Deterministic filenames; avoid wall‑clock timestamps in filenames. Paths must be relative or derived from configured dir.
- Constraint: Do not introduce memory leaks; revoke object URLs on eviction (existing history ring & LRU behavior preserved).

## Invariants & contracts
- Determinism: IDs/hash are structural; filenames derive only from (hash,size,theta window). No time dependence.
- Performance: No additional allocations on render hot path beyond Blob creation; debug save is optional and off by default.
- Error handling: If image.decode() fails, surface a toast and don’t set the preview URL; backend save failures are logged as warnings and never break the HTTP response.
- Public API surface: No breaking changes to `/api/render` shape; only server‑side side effects when env is enabled.

## Deliverables
- Code (frontend):
  - `src/components/primary_canvas_row.rs` — display current/previous snapshot images using object URLs; simple `<img>` first.
  - `src/render_orchestrator/orchestrator.rs` — create Blob with type image/png.
  - `src/components/split_layout.rs` — switch to the context orchestrator (remove duplicate local instance) for render/download.
- Code (backend):
  - `pf-synth-backend/src/lib.rs` — env‑gated PNG write to disk; log deterministic file path with request context.
  - `pf-synth-backend/README.md` — minimal usage, endpoints, and env flags documentation.
- Tests:
  - Wasm: verify that after a successful render the left preview `<img>` and primary canvas area both show a non‑empty `src` (object URL).
  - Backend: existing tests should still pass; add a unit/integration test for Content‑Type image/png (already present) and guard path writing under a feature or env gated manual test.
- Docs: CHANGELOG entry and brief README snippet in backend.

## Acceptance (verifier checklist)
- [ ] Frontend primary canvas displays the current render image; when two‑up, previous slot displays previous image.
- [ ] Blob constructed with MIME `image/png`; image.decode() awaited; failed decode shows toast and does not update preview.
- [ ] Single orchestrator service instance drives render, preview, and download (no “No image to download yet” when a render exists).
- [ ] Backend writes PNG to a tmp dir when env enabled; logs file path and request hash/id; filenames deterministic and collision‑safe.
- [ ] Backend README exists and documents run, proxy expectations, and debug save envs.
- [ ] No new console errors on happy path; history thumbnails continue to populate and revoke on eviction.

## Tasks
- [ ] Frontend: add `<img src>` binding(s) in `PrimaryCanvasRow` for current/previous.
- [ ] Frontend: set Blob type to image/png when creating the Blob.
- [ ] Frontend: unify orchestrator usage in `SplitLayout` to use the context service (remove duplicate orchestrator).
- [ ] Backend: implement env‑gated save:
  - Env: `PFSE_DEBUG_SAVE=1` enables save; `PFSE_DEBUG_SAVE_DIR` overrides dir; default to OS temp + `pfse-renders`.
  - Filename: `render_{hash8}_{size}px.png` (optionally include theta window short tag when present).
  - Log line includes: request id (monotonic per process), short hash, size, and file path.
- [ ] Backend: write README.md with usage (cargo run, expected Trunk proxy, curl example for /api/render, env flags).
- [ ] Docs: update CHANGELOG.md with a concise Unreleased entry.
- [ ] Tests: add a wasm test ensuring primary canvas `<img>` src is non‑empty after render; backend test continues to assert Content‑Type image/png.

## Tests
- Unit (frontend): none required beyond existing pure helpers.
- Integration/WASM:
  - `render_preview_shows_in_canvas` — trigger a render; assert `.render-preview` and primary canvas `<img>` have non‑empty `src`; thumbnails populated.
- Backend:
  - Keep `render_png` content‑type test (already present). Optional manual check: run with `PFSE_DEBUG_SAVE=1` and observe log + file.

## Edge cases
- Image decode failure — toast displayed; preview unchanged; history not pushed.
- Zero‑alpha raw layer (fully black composite) — still shows opaque black image; this is expected with current params.
- Large sizes — save path enforced; max size limit respected; save off by default to avoid disk churn.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples: n/a
- Tests: cargo test (host) — PASS/FAIL; wasm tests compile; manual browser check acceptable for UI.
- Lint: clippy new warnings? yes/no (justify allows if any).

## Risks & mitigations
- Double orchestrators causing drift → unify via context; remove duplicate instance in SplitLayout.
- Blob without MIME leading to decode oddities → set `image/png` explicitly.
- Disk write failures → warn and proceed; never break response.

## Rollback / roll‑forward
- Rollback: revert PrimaryCanvasRow `<img>` changes and orchestrator Blob type; drop backend save block.
- Roll‑forward: add `<canvas>` draw + zoomed pan later; add PNG metadata embedding during export.

## Docs impact
- Backend README.md: new file.
- CHANGELOG.md: Unreleased — “Frontend shows rendered image in primary canvas; backend can save renders to disk when PFSE_DEBUG_SAVE=1.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within expected time; wasm tests compile
