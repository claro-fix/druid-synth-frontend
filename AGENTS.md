PF Synth Preset Editor – Agents Guide
====================================

Purpose
-------
Front-door operational guide for automated contributors (LLMs/agents) working on the PF Synth Preset Editor. Defines scope, invariants, workflows, quality gates, and roadmap branch naming.

Related docs
- `TASK_OPENING_CLOSING_WORKFLOW.md` — step-by-step task opening/closing process (strategy approval, agentic execution, commit/merge).
- `LLM_CONTEXT.md` — one-file onboarding brief (APIs, data shapes, flows).
- `USER_STORIES.md` — user-facing acceptance criteria and E2E flows.

Scope
-----
In-scope:
- Frontend (Yew + WASM) code under this crate.
- Backend service crate `pf-synth-backend` for preset CRUD & PNG render.
- Shared types in `pf-synth-shared` when needed for new fields.
- Docs in root (README, specs) and small assets.
Out-of-scope for this agent unless explicitly requested:
- Deep `south_north` integration beyond bridge stubs.
- Cloud sync or multi-user auth.
- Network calls other than local dev backend.

Core invariants
---------------
1. Determinism: Rendering outputs depend only on preset structural data + size + label flag; avoid wall-clock/time-based values.
2. Memory hygiene: Revoke object URLs on eviction (do not leak Blob references).
3. Modular view math: Pan/zoom logic must route through `ViewBox` + helpers (`zoom_at`, `clamp`).
4. Feature gating: Persistence only active with `persist` feature; no hidden side effects when disabled.
5. API stability: Keep existing endpoint shapes unless a spec doc is updated.

Quality gates
-------------
- Build: `cargo check --quiet` (workspace).
- Tests: `cargo test --quiet` (editor + shared + backend).
- WASM tests: currently non-authoritative/experimental; do not add new wasm-bindgen tests until scaffolding is defined. Unit tests are the acceptance gate.
- WASM preview (manual): `trunk serve` (optionally `--features persist`).
- Lint: rely on CI or manual `cargo clippy` (add #[allow] only with a TODO removal note).
 - Guardrail: run `scripts/check_banned_words.sh` to ensure banned terms (e.g., "legacy") don’t appear under src/.

Workflow
--------
1. Branch naming: One branch per active task. Name MUST match a file in `tasks/` minus the `.md` extension (e.g., branch `23-keyboard-shortcuts-and-region-nav` ↔ `tasks/23-keyboard-shortcuts-and-region-nav.md`).
2. Task file: A Markdown file under `tasks/` is required and must list “Next” steps. If missing, create it from `tasks/TASK_TEMPLATE.md` before coding.
3. Implementation: Keep changes small and testable. Extract pure helpers early. Maintain a single size control (RenderScaleSection) and a single consolidated render/export/status surface (`RenderExportCluster`) — avoid duplicating render or size inputs.
4. Docs: Update README if feature/user-facing behaviour changes. Update AGENTS.md if workflow rules evolve.
5. Completion: Add summary under `task-outcomes/` describing what changed and rationale (filename must match branch name).
6. SplitLayout shell: The SplitLayout shell is now the default UI (historical gating removed). Do not reintroduce the old runtime flag. There is no legacy runtime; any "legacy" mentions in older docs are historical notes only.
7. Settings context: `SettingsProvider` supplies UI settings (currently `show_recent_in_canvas`). Under feature `persist`, value is stored at flat key `pfse:show_recent_in_canvas`.

Render orchestration contract
-----------------------------
- Debounce interval: 250 ms.
- Retry attempts: Up to 2 with exponential backoff (500, 1000 ms...).
- Latest wins: Monotonic request id; stale responses ignored.
- Image decode: Must attempt decode before swapping object URL to UI state.

- Viewport interaction contract (editor canvas)
---------------------------------------------
- Zoom bounds: [0.25, 6.0].
- Ctrl + mouse wheel: Smooth zoom using factor = exp(sign*0.18*min(|delta_y|, 4.0)); negative delta zooms in (>1), positive zooms out (<1).
- Snaps: Default [0.5, 1.0, 2.0, 3.0]; keyboard '+'/'=' jumps to next, '-' to previous.
- Fit toggle: '0' or double-click toggles fit mode; leaving fit restores pre-fit zoom.
- Idle rounding: After 250 ms of no input and when not in fit mode, if zoom is within 3% of a snap, round to that snap.
- Test hooks: The canvas exposes data-center-x, data-center-y, data-zoom attributes for wasm tests.

- Pan/zoom contract
-------------------
- Zoom bounds: [0.25, 6.0].
- Fit logic: Auto-fit when size > 1400 unless user toggles out.
- Double-click: Toggle fit (reset to 100% zoom when leaving fit mode).
- Wheel with Ctrl: Cursor-centric zoom using `zoom_at_helper`.

Persistence contract
--------------------
- Feature flag: Only store/retrieve when compiled with `persist`.
- Keys: Namespaced (`pfse:` prefix inside persistence module; empty when disabled).
- Safe no-op fallback: All getters return None; setters do nothing without feature.

Roadmap (suggested branches)
---------------------------
Near-term branches:
1. `persist-ui-indicators` – Loading spinner + last render timestamp.
2. `activations-presets-evolution` – Extended activation modes & UI enhancements.
3. `animation-timeline-foundation` – Data model + basic timeline skeleton.
4. `sdif-enhanced-import` – Robust SDIF frame/matrix validation + error surfacing.
5. `export-batch-renders` – Batch snapshot PNG export with manifest.
6. `view-state-history` – Undo/redo for viewport and size changes.
7. `render-metrics-overlay` – On-canvas metrics overlay (latency, zoom, size).
	- Note: dev-only; must be compile-time gated (e.g., `dev_overlay`) and excluded from release builds.
8. `preset-diff-and-merge` – Compare two presets; selective merge UI.
9. `animation-preview-player` – Frame scrubber using cached renders.
10. `south-north-bridge` – Hook into south_north for animated path sequences.

Exploratory / longer-term:
- `typst-math-labels` – Math annotation rendering pipeline.
- `pf-synth-hq-mode` – High-quality render path toggle.
- `cloud-sync-adapter` – Remote storage abstraction.

Agent hints
-----------
- Read: `README.md`, `pf_synth_preset_editor_spec.md`, frontend spec, `USER_STORIES.md`.
- Prefer: pure functions, small modules, deterministic outputs.
- Validate: Build + tests before proposing completion. Follow the Task Opening & Closing Workflow.
- Avoid: Adding persistence side effects when feature off; large unreviewed refactors touching multiple crates simultaneously.

See also: `TASK_OPENING_CLOSING_WORKFLOW.md` for the step-by-step task opening/closing process (strategy approval, agentic execution, commit/merge policy).

Checklist before finishing a task
---------------------------------
- [ ] Build passes (no new warnings unless justified).
- [ ] Tests pass / new tests added for new logic.
- [ ] Docs updated (README or AGENTS if workflow change).
- [ ] Task file updated with remaining Next or outcome file created under `task-outcomes/`.
- [ ] No leaked object URLs / memory growth hotspots.
 - [ ] If settings touched: verify flat key persistence (`pfse:*`) only (no legacy migration).

Dev-only features
-----------------
- Must be compile-time gated (Cargo features default OFF) and excluded from release builds when specified. For example, the render metrics overlay uses feature `dev_overlay` guarded with a compile-time error in release builds.

Appendix: Key file map
----------------------
- Frontend entry: `src/lib.rs` (component wiring)
- Orchestrator: `src/render_orchestrator.rs`
- View math: `src/view.rs`
- Events: `src/events.rs`
- Persistence: `src/persistence.rs`
- Activations grid: `src/components/activations_grid.rs`

End.
