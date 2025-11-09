# PF Synth Preset Editor

Front door to an interactive Rust + WASM application for creating, editing, and rendering PF Synth presets, with a roadmap toward snapshot management and animation authoring (powered downstream by the `south_north` toolkit).

## Why this exists
PF Synth exploration requires quick iteration on parameter sets (activations, evolution, yarn, resolution) and immediate visual feedback. This editor provides:
- Deterministic renders (cacheable by structural hash).
- Fast UI feedback (debounced, latest-wins orchestration, decode-before-swap to prevent flicker).
- Structured preset lifecycle (create, rename, delete, import/export SDIF, future: timeline + animation).
- A maintainable codebase (modular view math, extracted render orchestrator, feature-gated persistence).

## High-level architecture
Backend (`pf-synth-backend`): Axum service exposing JSON + PNG endpoints.
Frontend (`pf-synth-preset-editor` root crate): Yew app compiled to WASM via Trunk.
Shared (`pf-synth-shared`): Common types (preset struct, hashing, activation representations).

Key modules (frontend):
- `render_orchestrator.rs` – debounce & latest-wins request pipeline (+ exponential retry, image decode-before-swap).
- `view.rs` (and imported helpers) – pure pan/zoom math (`ViewBox`, `zoom_at`, `clamp`).
- `persistence.rs` – LocalStorage (feature-gated: `persist`).
- `events.rs` – typed wheel/mouse/key payload adapters (wasm-only; shims for tests).
- `components/activations_grid.rs` – activation editing UI.

## Current feature set
- Preset CRUD (list/load/save/delete/rename) with deterministic SHA-256 identity (canonical JSON hash).
- PNG rendering sizes (512, 700, 1400, 2100, 2800, 5600) with auto-fit option.
- Activation grid (binary or counts), per-cell edits, mute toggles, step adjustments.
- Pan & zoom: wheel (Ctrl+scroll), drag (Space+drag or direct if mode), keyboard nudges, double-click fit.
- Debounced rendering (250 ms) with request id monotonic “latest wins” semantics.
- Object URL LRU cache (revokes on eviction) to avoid accumulating blobs.
- Toast notifications for size limit violations (non-blocking).
- Optional persistence (`--features persist`) for view state & activation edits.
- SDIF import/export stubs (toward deeper integration with `south_north`).

## Quick start (development)
```bash
rustup target add wasm32-unknown-unknown
# Backend
cargo run -p pf-synth-backend
# Frontend (no persistence)
trunk serve --open
```
Visit: http://127.0.0.1:8081

Enable persistence:
```bash
trunk serve --features persist --open
```

Production build:
```bash
trunk build --release --features persist
```

## New UI Preview (SplitLayout)
Task `01-ui-scaffolding-splitlayout` introduces a next-generation shell (30% left controls / 70% right workspace; right side split 50% top canvas row / 50% bottom history) behind a runtime flag. This allows iterative development without disrupting the legacy interface.

Enable the preview by setting the LocalStorage key and refreshing:
```js
localStorage.setItem('ui:new', 'true'); // open dev tools console then refresh
```
Disable by removing the key:
```js
localStorage.removeItem('ui:new');
```

When enabled you will see placeholder regions:
```
| Controls (Gallery/Easel/Info placeholder) |  | Primary Canvas Row |
|-------------------------------------------|  |--------------------|
| (scrollable)                              |  | History Strip      |
```
Navigation now uses `PipNav` (Gallery / Easel / Info) rather than temporary buttons. Future tasks will populate real panels per PLAN.md. Until milestone R3 the flag stays opt-in; please report layout or mounting issues before we flip the default.

## Design Tokens
The app now ships a tokens file `style/design_tokens.css` that defines CSS variables under `.theme-dark` and `.theme-light` for colors, spacing, radii, and fonts. The default page sets `class="theme-dark"` on `<body>`. To preview the light theme, toggle the class at runtime (e.g., via dev tools) or adjust the HTML. `style.css` should reference variables (e.g., `var(--pfse-surface-primary)`) instead of hard-coded values going forward.

### Base & Components CSS
Two thin layers now provide default structure using tokens:
- `style/base.css`  page background, text color, grid for `SplitLayout`, and scroll/container basics.
- `style/components.css`  primitives like `.panel`, `.toolbar`, `.btn`, and `.pip-nav` styles.
These are linked after `design_tokens.css` in `index.html`. Feel free to extend these or override in `style.css` as needed.


## Render orchestration details
- Debounce: A single Timeout (250 ms) resets on new edits.
- MaxWait: Hard cap at 1200 ms to flush long bursts.
- Latest-wins: Monotonic `req_id`; stale responses ignored if `< last_completed_id`.
- Retry: Up to 2 exponential backoff attempts (500, 1000 ms...).
- Cache key: `(hash, size_px, include_label)` derived from structural preset + options.
- Metrics snapshot: `{ total_requests, executed, dropped_stale, skipped_hash_match, last_latency_ms, last_trigger_kind, in_flight }`.
- Flicker avoidance: Image decoded off-screen before swap; loading flag exposed for future spinner.

## View & interaction math
All viewport calculations funnel through `ViewBox`, `VState`, and `clamp_helper` for consistency. Wheel zoom preserves cursor world position; double-click toggles fit. Centers/zoom normalized and clamped to avoid drift and NaNs.

## Activations grid: batch operations & undo
- Cell states: Inactive, Active, Muted, SoloCandidate (visual-only).
- Selection gestures:
	- Click: select single.
	- Ctrl/Cmd+Click: toggle membership in selection.
	- Shift+Click: range-select between last anchor and clicked index (inclusive).
- Batch operations (toolbar or shortcuts):
	- Activate: sets selected cells to 1.0 (shortcut: +/=)
	- Deactivate: sets selected cells to 0.0 (shortcut: -)
	- Toggle: flips selected cells between 0.0 and 1.0
- History (lightweight, in-memory): Undo (Ctrl+Z) and Redo (Ctrl+Shift+Z). Not persisted. Optionally capped in the future.
- Render orchestration: a single orchestrated render is triggered per batch; debounced per current policy. Individual per-cell renders are coalesced.

## Persistence (feature gated)
`persist` feature activates LocalStorage usage; without it, functions are inert and keys become empty constants (compile-safe). Gate heavy browser-specific logic to keep test builds lean.

Wasm tests & persist: In CI or local environments without WebDriver binaries you can compile wasm tests only:
```bash
cargo test -p pf-synth-preset-editor --features persist --target wasm32-unknown-unknown --no-run
```
Headless execution with a browser requires a WebDriver (geckodriver/chromedriver). A Node runner is configured for future scripted execution; interactive debugging remains via `trunk serve`.

## API & errors (backend)
Uniform error JSON: `{"code":"...","message":"...","trace_id"?}`.
Codes: `not_found`, `name_conflict`, `invalid_preset`, `internal`.
`trace_id` only on 500; CORS via `ALLOW_ORIGIN` env (unset = permissive dev, `*` wildcard, or explicit comma list).

## Testing & quality gates
Local quick checks:
```bash
cargo check --quiet
cargo test --quiet
```
Run backend tests specifically:
```bash
cargo test -p pf-synth-backend --quiet
```

## Proposed roadmap (branch naming)
Branches map to discrete tasks; each should have a matching task file. Suggested near-future branches:
1. `persist-ui-indicators` – Add visible state (spinner, last render time) leveraging existing loading flag.
2. `activations-presets-evolution` – Extend activation types (e.g., multi-range intensities) & evolve grid UI.
3. `animation-timeline-foundation` – Introduce timeline data structure (snapshots + keyframes) for future south_north integration.
4. `sdif-enhanced-import` – Robust SDIF parsing (validate frames, channel completion rules) + richer error surfacing.
5. `export-batch-renders` – Batch snapshot rendering to a deterministic folder manifest.
6. `view-state-history` – Undo/redo for pan/zoom & size changes.
7. `render-metrics-overlay` – FPS / request latency overlay.
8. `preset-diff-and-merge` – Visual diff between two presets; apply selective merges.
9. `animation-preview-player` – Scrubbable preview (basic) using cached frames.
10. `south-north-bridge` – Initial integration piping parameters into `south_north` scenes for animated path renders.

Longer-term exploration branches:
- `typst-math-labels` – Render math annotations via Typst→SVG pipeline.
- `pf-synth-hq-mode` – High quality rendering toggles (more samples, alternative stroke styling).
- `cloud-sync-adapter` – Abstract storage for multi-user or remote sync.

## Contributing workflow
1. Create branch named after a task (e.g., `animation-timeline-foundation`).
2. Add/Update a task file describing scope & next steps.
3. Implement feature with small, testable commits; keep public API additions documented.
4. Update README sections if public behaviour changes.
5. On completion, write an outcome summary (mirroring style in other repos).

## LLM / agent hints
Read in order for deeper context: `pf_synth_preset_editor_spec.md` → `pf_synth_preset_editor_frontend_spec.md` → `USER_STORIES.md`.
Keep rendering deterministic (no wall-clock in hashes). Avoid unnecessary allocations in hot loops. Prefer pure functions and small modules.

## License
TBD (add when ready). Until then, treat as internal project code.

## FAQ (starter)
Q: Why gate persistence? A: Keeps tests and non-browser builds minimal & warning-free; explicit opt-in clarifies data durability.
Q: Why decode-before-swap? A: Prevents flicker and preserves perceived stability during rapid edits.
Q: Why a custom LRU for object URLs? A: Ensures we revoke blobs promptly (avoids memory growth in long sessions).

---
For deeper feature rationale, see the style & system spec documents referenced above.
