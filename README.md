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
- Hybrid undo model: per-cell circular history (depth 16) and batch history (depth 64) with shortcut routing (Ctrl/Cmd+Z / Ctrl+Shift+Z / Ctrl+Y) prioritizing last change kind. Batch changes use the `BatchChange` enum (`Set`, `Toggle`, `Scale`, `Add`, `Clamp`, `ToBinary`). Destructive Counts→Binary publishes a toast with Undo.
- Pan & zoom: wheel (Ctrl+scroll), drag (Space+drag or direct if mode), keyboard nudges, double-click fit.
	- Viewport specifics: Smooth Ctrl+wheel zoom factor = exp(sign*0.18*min(|delta_y|, 4)); snaps at [0.5, 1.0, 2.0, 3.0] via '+'/'-' keys; '0' or double-click toggles fit; idle rounding to nearest snap after 250 ms when within 3%.
- Debounced rendering (250 ms) with request id monotonic “latest wins” semantics.
- Object URL LRU cache (revokes on eviction) to avoid accumulating blobs.
- Toast notifications for size limit violations (non-blocking) and destructive operations. Global toast system (`ToastHost` + `ToastApi`) provides accessible (aria-live="polite") messages with optional action buttons (e.g., Undo for Counts→Binary).
- Optional persistence (`--features persist`) for view state & activation edits.
- Creator-first shell: top sidebar toolbar includes Hide, UI theme toggle, canvas shape toggle, canvas background toggle, and Download. Image size and authoring controls remain in the Creator panel.


### Sidebar Panels

The left sidebar is organized into discrete panels sharing a common visual chrome and accessibility contract:

| Panel | Test ID | Purpose |
|-------|---------|---------|
| Creator | `panel-creator` | Presets, layers, active layer controls, inspector (authoring stack) |

Settings and Export tabs were removed from the sidebar UI. The top sidebar toolbar now hosts Hide, UI theme toggle, canvas shape toggle, canvas background toggle, and Download.

Panels use class `pfse-panel`; internal vertical spacing uses `stack-12`. Render & export actions (Render button when Manual, Download, status line) are now unified inside the PF Synth Controls panel via the `RenderExportCluster` component. Theta/domain (window) controls migrated here from the deprecated Settings panel for tighter composition feedback.


### Color Picker (Task 109)
The editor now uses an OKLCH-first color picker workflow to reduce multi-format UI noise and improve artist iteration speed:
- Primary controls: Lightness/Chroma plane (X=C, Y=L), separate Hue slider, and explicit OKLCH numeric fields (L/C/H).
- Harmony modes: classic hue harmonies (Complementary, Split, Triadic, Tetradic, Analogous, Monochrome) plus OKLCH-native harmonies (Tonal, Saturation, Perceptual Ramp, Contrast Pair, Orbit, Spiral).
- Harmony preview strip: click any generated swatch to apply it immediately.
- Global swatch memory: 12 shared slots from `ColorStripStore`, available to all picker instances. Store current color, apply stored colors, and remove individual slots.
- Persistence: with `--features persist`, swatch memory survives reload using the existing flat-key persistence path.
- Paste convenience: HEX/RGB text can be pasted into OKLCH fields and is parsed as a convenience input path; the UI remains OKLCH-only.

### Snapshots consolidation and accessibility

### Export Status & Live Update
Bloom live preview runs in a WASM worker and streams dyadic passes before the backend final frame. UI signals:
- Status line prefixes: "Blooming" while passes stream, "Finalizing" while backend replaces bloom, "Ready" when a URL is available.
- Badges: bloom pass (1–7) or "Bloom complete", backend state (rendering/finalizing), backend swap indicator when backend overtakes a completed bloom frame, and the active render mode badge (Bloom preview vs Backend only). Data test ids: `bloom-badge`, `backend-badge`, `backend-swap`, `render-mode-badge`.
- Render mode toggle: switches between Bloom preview and Backend only (force backend). Bloom path delays backend dispatch until pass 7 completes to avoid redundant cancels; latest-wins request ids guard against stale swaps.
- Errors: inline message appears only when idle and no render URL exists, keeping the toast surface free for actionable success/error toasts.
## Accessibility (A11y) Norm Reference
The project maintains a deterministic accessibility standard documented in `docs/a11y/norm.md`.
Key guarantees:
- Stable landmark roles: root `role="application"`, main content `role="main"`, panels `role="region"`.
- Snapshot labels built via helpers (`label_snapshot_current`, `label_snapshot_previous`, `label_snapshot_generic`).
- Escape (plain) clears transient selection; Cmd/Ctrl+Escape triggers discard confirmation.
- History thumbnails use `role="option"` within `role="listbox"`; canvases use `role="img"`.
- Live status announcements are polite and deduped.
See the norm and checklist (`docs/a11y/checklist.md`) before adding new interactive regions.

### Accessibility (Task 19/21)
The activation grid and related UI now expose richer ARIA semantics:
- Grid container: `role="grid"`, `aria-rowcount` of visible cells, `aria-busy` reflects in-flight render state.
- Cells: `role="checkbox"` in Binary mode (with `aria-checked`), `role="spinbutton"` in Counts mode (with dynamic `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext`). Always include `aria-rowindex`, `aria-colindex`, `aria-selected` and descriptive `aria-label` (prime index, value, selection/mute status).
- Live regions: A polite status region for render announcements is mounted at app root via `StatusAnnouncer` (visually hidden via `.sr-only`) and a zoom/navigation region used by viewport interactions. The render status region announces "Rendering…" on start and "Render complete in {ms} ms." on completion; messages are deduped within a short window to avoid chatter.
- Keyboard navigation: Home/End (first/last), Ctrl+Home/Ctrl+End (also supported), PageUp/PageDown (window stride), Arrow keys (single-cell moves), Ctrl+A (select rendered subset only), Esc (clear selection).
- Focus persistence: Virtualization retains focused cell across window shifts and scroll adjustments.
Tests (`tests/accessibility_wasm.rs`) assert presence of key ARIA attributes and live region updates in a browser/WebDriver context.

### Paging (Task 17 updated)
The Activations Grid now uses a simple, accessible paging model instead of scroll virtualization. This keeps layout stable inside the narrow sidebar and avoids large DOM mounts.

Paging model:
- Fixed rows per page: 2 (12 cells at 6 columns) — chosen for comfortable vertical scanning and reduced scrolling.
- Controls: Prev / Next buttons and a 1-based page number input (blur to commit). Label shows `Page X of Y`.
- Dataset changes (filters, activation length) clamp the current page automatically; focus resets to the first cell on the page.

Keyboard & focus semantics under paging:
- Arrow keys move focus by single cell (wrap prevented; stays in bounds).
- PageUp/PageDown switch to previous/next page and move focus to the first cell of that page.
- Ctrl+Home / Ctrl+End jump to first / last page (focus set appropriately).
- Ctrl+A selects all currently visible cells (the page subset), not the entire dataset.
- Esc clears selection without altering focus position.


## Quick start (development)
```bash
rustup target add wasm32-unknown-unknown
# Backend
cargo run -p pf-synth-backend
# Frontend (no persistence)
trunk serve --open
```


## Contributing (LLM/operators)
- Start with `AGENTS.md` for scope, invariants, and quality gates.
- Follow `TASK_OPENING_CLOSING_WORKFLOW.md` to open a task (strategy approval), work agentically, and close with an outcome file.
- Skim `LLM_CONTEXT.md` for a compact API and flow reference.
 - UI and Accessibility: see `docs/UI_STYLE_GUIDE.md` for the dark-first style guide, theme toggle, and accessibility rules.
 - Layout: see `docs/UI_LAYOUT_SPEC.md` for shell appearance, interaction, and composition contracts.

Production build:
```bash
trunk build --release --features persist
```



### Resizable gutter and accessibility
- The left/right panes are separated by a focusable vertical separator (role="separator", aria-orientation="vertical").
- Mouse: drag the gutter to resize the left pane. Width is clamped to [240px, 50% of container].
- Keyboard: when the gutter is focused, use ArrowLeft/ArrowRight to resize in 12px steps (Shift = 24px). Home jumps to minimum; End to maximum.
- Narrow viewports (≤720px): the left panel and gutter collapse; the workspace fills the width.

## Design Tokens
The app now ships a tokens file `style/design_tokens.css` that defines CSS variables under `.theme-dark` and `.theme-light` for colors, spacing, radii, and fonts. The default page sets `class="theme-dark"` on `<body>`. To preview the light theme, toggle the class at runtime (e.g., via dev tools) or adjust the HTML. `style.css` should reference variables (e.g., `var(--pfse-surface-primary)`) instead of hard-coded values going forward.

### Base & Components CSS
Two thin layers now provide default structure using tokens:
- `style/base.css`  page background, text color, grid for `SplitLayout`, and scroll/container basics.
- `style/components.css`  primitives like `.panel`, `.toolbar`, `.btn`, and `.pip-nav` styles.
These are linked after `design_tokens.css` in `index.html`. Feel free to extend these or override in `style.css` as needed.


## Render orchestration details

### Mute handling
The backend does not model mute state. The editor zeroes muted activations client-side before computing render hashes and sending payloads. No separate `muted` array is transmitted; this keeps the request shape stable and deterministic.

## View & interaction math

## Persistence (feature gated)
`persist` feature activates LocalStorage usage; without it, functions are inert and keys become empty constants (compile-safe). Gate heavy browser-specific logic to keep test builds lean.

Flat-key scheme (Task 05): All settings/state use flat, namespaced keys `pfse:*` for deterministic storage. There is no legacy support; only current flat keys are written/read when the `persist` feature is enabled.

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
## Contributing workflow
1. Create branch named after a task (e.g., `animation-timeline-foundation`).
2. Add/Update a task file describing scope & next steps.
3. Implement feature with small, testable commits; keep public API additions documented.
4. Update README sections if public behaviour changes.
5. On completion, write an outcome summary (mirroring style in other repos).

## FAQ (starter)
Q: Why gate persistence? A: Keeps tests and non-browser builds minimal & warning-free; explicit opt-in clarifies data durability.
Q: Why decode-before-swap? A: Prevents flicker and preserves perceived stability during rapid edits.
Q: Why a custom LRU for object URLs? A: Ensures we revoke blobs promptly (avoids memory growth in long sessions).

---
For deeper feature rationale, see the style & system spec documents referenced above.
