# PF Synth Preset Editor
### Sidebar Panels
### History Strip Navigation

The history strip shows recent snapshots with keyboard and button navigation.

Key details:
- Sizes: 32, 48, 72, 128, 360 px (inspection mode).
- Shortcuts: Alt+[ previous, Alt+] next (ignored when an input/textarea is focused).
- Active snapshot has outline and `aria-selected="true"`.
- Size slider (`thumbnail-size-slider`) exposes `role="slider"` with `aria-valuenow` reflecting pixel size.

See `docs/history_strip.md` for full contract and accessibility notes.


The left sidebar is organized into discrete panels sharing a common visual chrome and accessibility contract:

| Panel | Test ID | Purpose |
|-------|---------|---------|
| Settings | `panel-settings` | Presets list plus app settings (theme, render policy, history, export defaults, shortcuts) |
| Creator | `panel-creator` | Layers, active layer controls, inspector (authoring stack) |
| Export | `panel-export` | Canvas sizing plus render/export cluster |

Panels use class `pfse-panel`; internal vertical spacing uses `stack-12`. Render & export actions (Render button when Manual, Download, status line) are now unified inside the PF Synth Controls panel via the `RenderExportCluster` component. Theta/domain (window) controls migrated here from the Settings panel for tighter composition feedback.

### Theta Domain Validation (Task 60)
The Theta Window section validates custom bounds before committing:
- Rule: min < max (strict). Equal or inverted entries rejected with inline error.
- Parse: non-numeric interim text marks inputs invalid until corrected.
- Period: normalization (swap + clamp) maps to canonical Shadow Domain [-SD, SD] where SD = 8·π; validation focuses on ordering not magnitude.
- Gating: SettingsChanged render triggers only fire when validation passes; invalid edits never queue renders.
Styles: `.input-invalid` (danger border) and `.field-error` (inline message) use token colors (no raw hex). Any real theta value conceptually allowed; clamping is a UI affordance.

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
- Settings Panel (App Config): theme; render policy + debounce; history K/max; canvas recent toggle; zoom snaps (normalized to [0.25, 6.0]); theta window defaults + custom min/max (interactive editing now lives in PF Synth Controls); export defaults; audio cues toggle. Deterministic persistence to flat pfse:* keys with on-blur normalization and polite toasts.
- SDIF import/export stubs (toward deeper integration with `south_north`).
 - Presets panel (Gallery): list presets, Save current (optional strict conflict handling), and Delete selected; integrates with backend CRUD.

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

The PF Synth Controls panel embeds the unified `RenderExportCluster`:
	- Render button only visible under Manual policy; always disabled while in-flight.
	- Download button enabled when latest object URL available and not rendering.
	- Status line deterministic: "<size_px> px • <policy> • <debounce_ms> ms" with optional prefix "Rendering —" or "Ready —".
	- Debounced auto renders (250 ms) on parameter edits when policy permits.
	- Accessibility: cluster has role="group" and a polite `role="status"` span; activations grid and theta controls reuse existing ARIA contracts.

	Angular Intensity (formerly Intensity C)
	- The consolidated parameters panel includes an "Angular Intensity" input (1–12) with strict range validation (same underlying field as prior Intensity C) and 250 ms debounce. When persistence is enabled, the value is stored at a flat key.
	- Baseline snapshot functionality was removed (Task 54) to simplify state.

### History internals (Task 23)
A new fixed-capacity ring buffer backs snapshot history in memory:
- Data structure: `HistoryRing { cap, len, head, sel, buf }` with O(1) push/select operations.
- Selection: logical index 0 is newest; `select_prev/next` are bounded.
- Visibility: `get_visible(K)` returns newest→older entries for UI strips.
- URL lifecycle: when overwriting the oldest entry, any object URL is revoked immediately (wasm) unless marked as retained via `is_url_retained`.
- Integration: the render orchestrator pushes a snapshot into the global ring on each successful decode. Capacity is aligned with settings at app mount.

Contract:
- Deterministic: no wall-clock usage; ids are monotonic per session.
- Performance: no reallocations on the hot path; small constant-time operations only.
- Safety: URLs are revoked on eviction to avoid leaks.

### History window K (Task 24)
The History Strip now renders a window of K thumbnails sourced from the ring buffer:
- K comes from Settings → History (default 8; clamped to [2, 64]).
- When "Show Recent in Canvas" is ON, the strip shows K-1 items (the most recent is already visible as Previous in the canvas row).
- When OFF, the strip shows K items.
- Navigation (Prev/Next buttons or Alt+[ / Alt+]) is confined to the currently displayed slice so focus and selection remain stable.
- Focus management: when selection changes, the corresponding thumbnail receives focus to support keyboard users.

Tests: a wasm test asserts exactly K items render when history length ≥ K and recent-in-canvas is OFF, and that Alt+[ updates selection within the window.

### Evolution & Yarn controls (Task 11 — evolyarn)
The Easel panel exposes four sliders for evolution and yarn pairs: Eα, Eβ, Yα, Yβ.
- Range: each value must be within [0, infinity).
- No clamping: attempting to set an out-of-range value results in an error and the value is rejected.
- Debounced renders: changes are coalesced across all four sliders with a 250 ms debounce and trigger a SettingsChanged render (policy-respecting).

Render policy and debounce
- Policies: Manual (only explicit requests render), Auto (on change), Debounced (trailing debounce), and Hybrid (view/settings debounced; explicit always immediate). Changing the policy applies immediately; orchestration consults the current policy on each trigger.
- Debounce: adjustable in [30, 2000] ms; clamped on blur and applied instantly to the orchestrator (max-wait recomputed deterministically).

### Settings: Audio Cues (Task 22)
Optional WebAudio cues can play short tones on render start/complete/error/manual events when enabled. Toggle with Alt+A (polite toast confirms). The provider `NotificationBoundary` reads settings from `SettingsProvider`; audio is wasm-only and respects browser autoplay policies. Defaults: disabled; decay ≈ e^{-5 t}.

### Evol/Yarn panel (Task 11)
The Easel left panel exposes four parameters in [0,infinity). The maximum value can be edited to anything and defaults to 1. 
- Evolution: Eα (e_alpha), Eβ (e_beta)
- Yarn: Yα (y_alpha), Yβ (y_beta)

Rules
- Defaults: all four are 1.0.
- Validation: values must be in [0, infinity). No clamping; out-of-range edits are rejected with an error toast and state is unchanged.
- Rendering: edits are debounced (250 ms); moving across multiple sliders coalesces into a single SettingsChanged render trigger.

### Slider Granularity & Manual Override (Task 61)
Granularity presets allow precise snapping of Eα/Eβ/Yα/Yβ after interaction end (pointerup or blur) without restricting continuous drag movement.

Controls:
- Dropdown `granularity-select` lists preset division counts: 2,3,5,6,7,11,15,35,77,10000 plus `Custom`.
- Breakpoints: for N divisions the snap set is { i/N | i = 0..N } (length N+1). Ties (exact midpoint) round upward deterministically.
- Custom: choosing `Custom` reveals an integer input (`granularity-custom-input`). Positive N accepted and persisted; large N soft-clamped to 10000 (supports four decimal places).

Snapping:
- Values are snapped immediately on slider input (continuous drag) and again on pointer release/blur to ensure stable breakpoint alignment; ties go to the higher breakpoint.
- For large breakpoint sets (>256) a binary search accelerates snapping.

Persistence:
- Stored under flat key `pfse:granularity_units` (feature `persist`). Preset values are serialized as their numeric division count; `Custom` entries persist the entered N.

Manual Override:
- Clicking a value cell opens an inline text box (one per parameter) pre-filled with the formatted value.
- Enter commits if the parsed value is a valid f32 in [0,infinity); Esc cancels (reverts) with no change.
- Invalid interim text sets `aria-invalid="true"` and `data-invalid="true"` on the textbox; committing invalid values emits an error toast and ignores the change.
- Formatting uses the global `format_compact_f32` (max 4 decimals; trims trailing zeros, normalizes -0).

Accessibility:
- Dropdown has `aria-label="Slider granularity"`.
- Override inputs have distinct `aria-label` ("Edit Eα", etc.) and reflect validity via `aria-invalid`.

Tests:
- Unit tests cover breakpoint generation, tie-up snapping, just-above/below midpoint behavior, and large custom clamp.
- Large-N tests verify binary-search path correctness at 10000 divisions.
- WASM tests (planned) will assert dropdown default selection, Custom input visibility, immediate snapping during drag, and manual override commit semantics.

### Accessibility (Task 19/21)
The activation grid and related UI now expose richer ARIA semantics:
- Grid container: `role="grid"`, `aria-rowcount` of visible cells, `aria-busy` reflects in-flight render state.
- Cells: `role="checkbox"` in Binary mode (with `aria-checked`), `role="spinbutton"` in Counts mode (with dynamic `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext`). Always include `aria-rowindex`, `aria-colindex`, `aria-selected` and descriptive `aria-label` (prime index, value, selection/mute status).
- Live regions: A polite status region for render announcements is mounted at app root via `StatusAnnouncer` (visually hidden via `.sr-only`) and a zoom/navigation region used by viewport interactions. The render status region announces "Rendering…" on start and "Render complete in {ms} ms." on completion; messages are deduped within a short window to avoid chatter.
- Keyboard navigation: Home/End (first/last), Ctrl+Home/Ctrl+End (also supported), PageUp/PageDown (window stride), Arrow keys (single-cell moves), Ctrl+A (select rendered subset only), Esc (clear selection).
- Focus persistence: Virtualization retains focused cell across window shifts and scroll adjustments.
Tests (`tests/accessibility_wasm.rs`) assert presence of key ARIA attributes and live region updates in a browser/WebDriver context.

### Current / Previous & History Strip (Task 20/15)
The right pane now supports snapshot comparison and recent history:
- Saving creates a snapshot (structural hash of preset serialized) stored in a ring buffer of capacity `history_k` (default 8; clamped [2,64]). When the `persist` feature is enabled the `history_k` value is stored under flat key `pfse:history_k` and restored on reload (deterministic clamp applied).
- When `show_recent_in_canvas=true` the Primary Canvas Row renders both Current and Previous side-by-side when the available container width is ≥ 1100 px; otherwise it stays single-canvas and shows a small “Recent” overlay chip as a reminder. The History Strip shows `K-1` thumbnails (excluding the Previous) when Recent is visible alongside Current.
- When `show_recent_in_canvas=false`, only Current is shown and the History Strip shows full `K` thumbnails.
- Restore Previous (Easel mode): applies parameters from the previous snapshot without creating a new one (non-destructive). A new snapshot is only added on explicit Save.
- Determinism: No timestamps; snapshot ids are monotonic counters per session, hash from serialized preset (sha256 hex prefix). Oldest evicted first. Snapshot image URLs now reference the latest successful render object URL (decode-complete) rather than a placeholder; falls back to `about:blank` if no render has occurred.
 - History limits (Task 16): Two knobs — visible K (default 8) and max history cap (default 32). Eviction is FIFO (oldest first). If the selected snapshot is evicted, selection falls back to the newest remaining. Object URLs are revoked immediately on eviction to prevent leaks.
- Navigation: click a thumbnail to select and preview it as Current; use Prev/Next buttons or Alt+[ / Alt+] to move the selection within bounds. Disabled state reflects edges.
- Accessibility: thumbnails use `role="option"` inside a `role="listbox"` strip with `aria-selected`; canvases use `role="img"` with descriptive labels that include the snapshot id and short hash.
Wasm tests (`tests/history_layout_wasm.rs`) cover layout toggle and basic restore semantics.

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

Accessibility:
- Grid container: `role="grid"`, `aria-rowcount` = total number of rows across all pages (not just current page). Rows are computed from total cells / columns.
- Cells: `role="checkbox"` (Binary mode) or `role="spinbutton"` (Counts mode); `aria-rowindex` / `aria-colindex` are 1-based within the total visible filtered set (consistent across pages).
- Paging controls expose `data-testid` hooks (`pager-prev`, `pager-next`, `pager-input`, `pager-label`) for WASM tests.

Selection & undo:
- Batch actions operate only on the selected indices (current page subset unless navigated).
- Per-cell undo history maintained per cell; page switches do not clear history.

Performance considerations:
- Deterministic page slicing avoids scroll measurement or viewport height effects.
- No spacer `<div>`s; DOM size per page remains bounded and predictable.

Tests:
- `tests_wasm/activations_grid_wasm.rs` covers basic ARIA presence, paging absence of spacers, and pager navigation.
- Additional tests can be added for Ctrl+Home/End and PageUp/PageDown focus transitions if paging evolves.

Migration notes:
- Virtualization constants (`VIRTUALIZE_THRESHOLD`, `EST_ROW_HEIGHT_PX`, `OVERSCAN_ROWS`) were removed from runtime use; references remain in historical docs only.
- Scroll-based centering logic (`scroll_into_view`) is now a no-op placeholder.

## Deterministic exports

Export filenames are resolved by a small deterministic pattern language. Supported tokens:
- {preset} — sanitized preset label
- {size} — render size in pixels (e.g., 1400)
- {label?} — preset label only when “Include label in export” is enabled, otherwise empty
- {hash} — full hex hash of render inputs
- {hash8} — first 8 hex chars of the hash

Notes:
- Unknown tokens are left as-is (useful for literal braces or future extension).
- Patterns containing {date} or {time} are allowed but non-deterministic; the Settings panel shows a hint.
- Default pattern: {label?}--{hash8}.png.

Metadata and DPI (Task 18):
- Optional tEXt metadata fields can be requested: preset, hash, size_px, include_label.
- Optional DPI hint can be requested and is mapped to PNG pHYs (pixels-per-meter).
- Current build note: when enabled, the app shows a polite toast if byte rewriting is unavailable; pixels are unchanged, and the original image is downloaded. Future builds may embed these fields.

## Quick start (development)
```bash
rustup target add wasm32-unknown-unknown
# Backend
cargo run -p pf-synth-backend
# Frontend (no persistence)
trunk serve --open
```

## Keyboard Shortcuts (Task 23)

- Ctrl/Cmd+Enter — Render now
- Ctrl/Cmd+S — Save snapshot (Easel)
- Esc — Discard (Easel, confirm)
- Ctrl/Cmd+Shift+R — Toggle "Show Recent in Canvas"
- Alt+[ / Alt+] — History selection previous/next
- Alt+1..4 — Focus anchors: Navigation, Left Panels, Canvas Row, History Strip
Visit: http://127.0.0.1:8081

Enable persistence:
```bash
trunk serve --features persist --open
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

## Toasts (Task 13)
- The app mounts a single `ToastHost` at the root. Child components obtain a `ToastApi` via context to enqueue messages.
- Accessibility: each toast uses `role="status"` and `aria-live="polite"` to announce content via assistive tech.
- Variants: `Info`, `Success`, `Warn`, `Error` (affect colors only; semantics come from content).
- Deduplication: identical messages are coalesced within 1s to avoid spam during bursts.
- Auto-dismiss: 4s without actions; 8s if an action button is present. Override with `duration_ms`.

Usage (within a Yew component):
```rust
let api = use_context::<pf_synth_preset_editor::components::toast::ToastApi>().expect("toast api");
api.add.emit(pf_synth_preset_editor::components::toast::ToastRequest {
	message: "Saved preset".into(),
	action_label: None,
	on_action: None,
	kind: Some(pf_synth_preset_editor::components::toast::ToastKind::Success),
	duration_ms: None, // or Some(6000)
});
```

## Viewport (Task 14)
- Ctrl+wheel zoom-at-cursor with smoothing factor = exp(sign*0.18*min(|delta_y|, 4)).
- Zoom bounds: [0.25, 6.0]. Snaps: [0.5, 1.0, 2.0, 3.0] via '+'/'-' keys.
- Fit toggle with '0' or double-click. Leaving fit restores the pre-fit zoom.
- Idle rounding: after 250 ms of inactivity, if zoom is within 3% of a snap, round to it.
- Data hooks for tests: the canvas element exposes data-center-x, data-center-y, data-zoom attributes.

## SplitLayout shell (default)
The next‑generation SplitLayout shell is now the default UI (legacy gating removed). The layout is 30% left controls and 70% right workspace; the right side is split into a Primary Canvas Row (top) and a History Strip (bottom).

Left panels with stable test hooks:
```
| Controls (Settings / Creator / Export)    |  | Primary Canvas Row |
|-------------------------------------------|  |--------------------|
| (scrollable)                              |  | History Strip      |
```
Navigation uses `PipNav` (Settings / Creator / Export) and panels expose data‑testids for QA.

### Resizable gutter and accessibility
- The left/right panes are separated by a focusable vertical separator (role="separator", aria-orientation="vertical").
- Mouse: drag the gutter to resize the left pane. Width is clamped to [240px, 50% of container].
- Keyboard: when the gutter is focused, use ArrowLeft/ArrowRight to resize in 12px steps (Shift = 24px). Home jumps to minimum; End to maximum.
- Narrow viewports (≤720px): the left panel and gutter collapse; the workspace fills the width.

### SettingsProvider & "Show recent in canvas" (Task 13)
The app root wraps content in a `SettingsProvider` exposing `AppSettings`. The `show_recent_in_canvas` flag (default true) drives the SplitLayout right‑pane variant:
- `right-pane--current-only` for single canvas
- `right-pane--with-recent` for current + recent (visual placeholder until history tasks land)

Persistence is feature‑gated:
- With `--features persist` (wasm), the flag is stored under flat key `pfse:show_recent_in_canvas` (Task 05).
- Without `persist`, changes are session‑only.

Wasm tests include a browser case that toggles the flag and verifies both the class flip and, when `persist` is enabled, the flat‑key value.

Interactive browser test harness (manual):
```bash
NO_HEADLESS=1 cargo test -p pf-synth-preset-editor \
	--target wasm32-unknown-unknown \
	--features force-webdriver \
	-- --nocapture
```
This serves a local page; open it in your browser to run the wasm tests. Without `--features force-webdriver` the DOM/browser tests are compiled out by design.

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
