## Unreleased
### Changed (Task 110 – dead UI removal)
- SplitLayout sidebar is now creator-only: removed Settings/Creator/Export tab navigation (PipNav) and retired Settings/Export panel rendering from the active UI.
- Moved top controls into the sidebar header: Hide, UI theme selector, canvas shape toggle, canvas background toggle, and Download.
- Updated wasm harness/tests that referenced pip tabs to target creator-only top controls.

### Added (Task 109 – OKLCH color picker harmonies)
- Color picker refactored to an OKLCH-first workflow with a lightness/chroma plane, hue slider, and explicit OKLCH numeric fields.
- Added OKLCH-native harmony modes: Tonal, Saturation, Perceptual Ramp, Contrast Pair, Orbit, and Spiral; kept classic hue harmonies available.
- Harmony preview strip now applies generated swatches directly and can append picks into global swatch memory.
- Global 12-slot swatch memory (`ColorStripStore`) surfaced directly in the picker with store/apply/remove actions.
- Added deterministic parser path for pasted HEX/RGB color text as convenience input while keeping the UI OKLCH-only.

### Added (Task 69 – render_doc style propagation)
- Frontend now targets `/api/render_doc` exclusively and serializes per-trace stroke/fill/blend from `LayerMeta.traces`; payload hashing remains deterministic with style inputs included.
- Backend render_doc integration test ensures distinct trace styles survive to PNG output (channel dominance check), locking the schema and rendering behaviour.

### Deferred / Not Shipped
- Bloom live preview was pulled from release. Code remains in tree for future experiments but is not supported, enabled, or part of the current surface.

### Added (Task 63 – Scale Section Componentization)
- Refactored render scale controls into semantic `RenderScaleSection` panel section with preset & custom groups, accessible labels, live error region (`data-testid=scale-error`), centralized validation via new module `scale_validation` (`validate_scale`, `ScaleValidationError`).
- Added token-driven styles: `.scale-section`, `.controls-group`, `.input--numeric`, `.input--select`, `.input--invalid`, `.field-error` in `render-controls.css` / `forms.css` aligned to spacing rhythm and error color tokens.
- Introduced WASM tests `scale_section_wasm.rs` verifying preset selection update and invalid input error visibility.
- Task 62 – Pointer & Interaction Consistency: Normalized pointer cursors across interactive controls (pips, activation inc/dec/mute/zero, pager prev/next, history prev/next, prime banner); added utility classes `.cursor-pointer` & `.cursor-text`; governance script `scripts/check_pointer_affordances.sh` enforces presence of pointer affordance; added WASM test `cursor_affordance_wasm.rs`.
- Layout consolidation: Inline render & download buttons integrated into `RenderScaleSection` (unified grouping `aria-label="Render size & export"`); original `RenderExportCluster` retained for status line but aria-label narrowed to `Render status` to avoid redundancy.
- Task: persist-ui-indicators — Inline status + minimal metadata (size_px, policy, debounc_ms, snapshot) with optional persistence; accessible details disclosure; no changes to render outputs.
 - Task 60 – Theta Domain Validation & Styling: Added `validation.rs` with `validate_theta_domain`; integrated strict min<max validation into `ThetaWindowSection` with inline error `.field-error` and invalid border `.input-invalid`; render triggers gated (no SettingsChanged fired on invalid); panel file renamed to `pf_synth_controls_panel.rs`; README updated with validation notes; wasm + unit tests added.
 - Unified numeric formatting: Introduced `formatting.rs` with `DISPLAY_PRECISION_MAX=4` and `format_compact_f32` (trims trailing zeros & decimal point, normalizes -0). Applied to Theta Window bounds and Activations Grid displays/ARIA values for consistent precision (previously fixed 3 decimals).
 - Task 61 – Evol/Yarn Slider Granularity & Manual Override: Added `granularity.rs` with `GranularityUnits`, `compute_breakpoints`, and `snap`; integrated presets + Custom granularity dropdown (`granularity-select`), custom N input (`granularity-custom-input`), snapping on pointerup/blur, manual inline override editors for Eα/Eβ/Yα/Yβ (Enter commit / Esc cancel) with `aria-invalid` and numeric validation; persisted selection under flat key `pfse:granularity_units`; README updated.
	- Task 61 Extension – Added 10000 preset (four decimal places), raised clamp to 10000, immediate snapping during drag (oninput), dynamic slider step (1/N), and binary search optimization for large breakpoint sets (>256).

### Added (Task 58 – Activations Grid & Coefficient UX)
- Zero coefficient button (`coeff-zero-btn`) replacing ambiguous clear ❌ icon; numeric 0 label with idempotent action (no duplicate history when already zero).
- Differentiation classes: `.cell-prime--primary` (prime emphasis) and `.cell-index--util` (index deemphasis) plus `.coeff-input--editable` affordance for editable inputs (hover/focus styles).
- WASM tests: `activations_zero_and_styles_wasm.rs` verifying zero button presence/idempotence and differentiation class rendering.

### Changed (Task 58)
- Label rename: "Intensity C" → "Angular Intensity" (panel heading, aria-labels, README docs) retaining same validation range [1..12].
- Help text updated: Clear action now described as Zero with idempotent semantics.

### Fixed (Task 58)
- Prevent redundant history entries & persistence writes on repeated zeroing of an already-zero coefficient.

### Added (Task 57 – Navigation & Panel Consolidation)
- Unified `RenderExportCluster` component consolidating Render (Manual policy only), Download, and deterministic status line (size/policy/debounce with Ready/Rendering prefix).
- Modular `ThetaWindowSection` migrated into PF Synth Controls panel (formerly Interactive), deprecating legacy `theta_section.rs`.
- Public re-export `PublicRenderExportCluster` for external consumers/tests.
- WASM tests for cluster visibility (Manual vs Auto policy) and status line content; unit tests for status line formatting.

### Changed (Task 57)
- Panel rename: "Interactive" panel now displayed as "PF Synth Controls"; README panel table updated.
- Removed legacy `render_controls.rs` and `export_panel.rs` components; their functionality replaced by cluster.
- Pip navigation hover/focus affordances improved (pointer cursor, token-based hover background, focus ring) with `aria-selected` semantics clarified.

### Removed (Task 57)
- Legacy `settings/theta_section.rs` fully removed; theta window editing lives exclusively in `ThetaWindowSection` inside PF Synth Controls panel.

### Changed
- Snapshots module consolidated to a directory module. Removed legacy `src/snapshots.rs` to prevent drift and keep `snapshots::baseline` available via `snapshots/mod.rs`.
- SplitLayout tokens normalized; small stylistic cleanup (no behavior change).

### Added
- StatusAnnouncer: a single polite aria-live status region at app root announcing "Rendering…" and "Render complete in {ms} ms." with short dedupe.
- Baseline snapshot: typed capture/apply helper (deterministic JSON). Unit test covers JSON roundtrip.
- Parameters & Render Controls: consolidated panel; added Intensity C input with strict validation, debounce, and persistence key (feature-gated).
- Wasm tests: `status_announcer_wasm.rs` and `activations_reset.rs` verifying live region announcements and reset token behavior.

### Fixed
- Parameters panel onclick typing/braces corrected (MouseEvent→unit mapping) to satisfy Yew event types.
- Render orchestrator clears in_flight on error to ensure completion announcements fire and UI returns to idle.

## Unreleased

### Added
- Task: Render Controls & Live Update — Delivered per spec without scope additions:
	- Render Now button with in-flight disabled state and spinner.
	- Debounced auto renders aligned with policy (Auto/Debounced/Hybrid); Manual blocks auto.
	- Image preview swaps placeholder→image on first render.
	- Render Args postbox (max 20, newest first) with request id, hash8, size, scale, Eα/Eβ, Yα/Yβ, policy, label flag.
	- Accessible labels and role="log" for postbox.
- Editor: Presets panel (Gallery) — list, Save (optional strict conflict), and Delete, wired to backend CRUD. Added typed WASM client (`api2::presets_client`) and error mapping. Docs updated.
- Task 18 — Export metadata and DPI: Settings to request embedding deterministic tEXt metadata (preset, hash, size_px, include_label) and a DPI hint (pHYs). Download path builds metadata and shows a polite no-op toast when embedding is unavailable in the current build.
 - Task 20 — Recent-in-canvas split view: Deterministic layout switches to two-up (Current + Previous) when width ≥ 1100 px; below threshold it shows a single canvas with a subtle “Recent” overlay chip. No extra renders triggered by layout changes.
 - Task 21 — ARIA live and toasts: Toasts now explicitly include `aria-atomic="true"` and retain a 1s dedupe window to prevent repeat announcements; StatusAnnouncer already uses a 500 ms dedupe window.
	- Task 22 — Audio cues (in progress): Optional WebAudio tones for render start/complete/error/manual events with deterministic envelope and polyphony (≤7 voices), gated by user setting and feature/environment; provider `NotificationBoundary` wires orchestrator metrics and Alt+A toggle.
	- Task 23 — History ring core: Introduced `HistoryRing` (fixed-capacity, O(1) push/select) with URL revocation on overwrite and integration into the render orchestrator; capacity synced from Settings at app mount. README documents the history internals.
	- Task 24 — History window K UI: History Strip renders a K-item window (K-1 when Recent is shown alongside Current). Keyboard (Alt+[ / Alt+]) and Prev/Next navigation are confined to the visible slice; selection focus is preserved. Added wasm test `history_k_window_wasm.rs`.
	- Task 11 — Evol/Yarn panel: Added four sliders (Eα/Eβ, Yα/Yβ) constrained to [0,1] with strict validation (no clamping). Changes are debounced (250 ms) into a single SettingsChanged render trigger.
	- Task 11 — Evol/Yarn controls: Added Easel panel with Eα/Eβ/Yα/Yβ sliders constrained to [0,1] (no clamping; invalid inputs rejected). Changes coalesce into a single debounced SettingsChanged render.

## Unreleased
- Task 15 – History strip foundation: Prev/Next controls, ARIA roles (listbox/option), K/K-1 thumbnail logic, and selection wiring to canvas labels. Added wasm test `history_select_and_navigate_wasm.rs`.
 - Task 16 – History cap & eviction: Added `max_history` setting with persistence; SnapshotBuffer now supports up to 256 entries, FIFO eviction with immediate object URL revocation; selection fallback when an evicted item was selected; SplitLayout wired to cap vs K.
 - Task 17 – Export filename resolver: Deterministic pattern-based filenames with tokens {preset},{size},{label?},{hash},{hash8}; non-deterministic tokens {date}/{time} are recognized for hints; Download uses resolver output.
# Changelog

## Unreleased
- Task 14: Viewport pan/zoom/snaps — Ctrl+wheel zoom-at-cursor with smoothing; bounds [0.25, 6.0]; snaps [0.5, 1.0, 2.0, 3.0] via '+'/'-'; fit toggle with '0' or double-click (restores pre-fit when leaving); idle rounding to nearest snap within 3% after 250 ms; test hooks via data-center-x/y and data-zoom on the canvas element.
- Task 13: Toast host and notifications — Root-mounted `ToastHost` with `ToastApi` context; `role=status` + `aria-live=polite`; dedupe identical messages within 1s; auto-hide (4s no-action / 8s with action). Added wasm test for dedupe.
- SplitLayout shell: added resizable left/right gutter with keyboard accessibility (role=separator, ArrowLeft/Right resize, Home/End to bounds) and responsive collapse at ≤720px. Linked new stylesheet `style/splitlayout.css`. Wasm smoke test added for gutter presence and ARIA attributes.
- Task 10: Easel render controls — toolbar now includes Download (saves latest PNG with filename `<label>_<size>.png`) and Zoom controls (+/−, 100%, Fit). Zoom updates view state only; render size unaffected.
 - Task 11: Gallery grid and states — responsive grid with deterministic sort by name, selection highlighting, empty/loading states, keyboard Left/Right navigation with focus persistence, and Enter/Space to select focused thumbnail. Added wasm tests for click selection, Enter-to-select, and grid presence.
- Add Settings Panel (App Config): grouped controls (General, Rendering, Canvas & Navigation, History, Theta & Domain, Export, Audio), on-blur normalization (zoom snaps, clamps), per-section Reset with Undo toasts, flat-key persistence integration. Debounce updates applied immediately to orchestrator.
 - Task 05: Flat-key persistence finalized with feature-gated LocalStorage wrappers and typed helpers using flat `pfse:*` keys. No legacy formats are supported.

- Task 07: Render orchestrator – trailing debounce with max-wait and latest-wins stale-drop. Added metrics snapshot (in_flight, last_latency_ms) and core unit tests for monotonic ids and stale completion dropping.

- Task 08 (in progress): Render trigger policy controls (Manual, Debounced, Hybrid) with immediate effect and debounce setting in Settings/Easel.

## Unreleased

- Task 23: Keyboard shortcuts and region navigation
	- Global handler: Render (Ctrl/Cmd+Enter), Save (Ctrl/Cmd+S, Easel), Discard (Esc, confirm)
	- Toggle recent (Ctrl/Cmd+Shift+R), History nav (Alt+[ / Alt+])
	- Region focus jumps (Alt+1..4) and Settings panel list

## Unreleased
### Added
- Task 22 (in progress): Optional WebAudio cues for render lifecycle events (start/complete/error/manual), feature-gated via settings; provider `NotificationBoundary` with Alt+A toggle and help fallback.
- Task 21: Polite aria-live status announcements for render lifecycle via `StatusAnnouncer` (single live region at app root, role=status, aria-live=polite, aria-atomic=true). Messages: "Rendering…" on start and "Render complete in {ms} ms." on completion; deduped within a 500 ms window to avoid screen-reader spam.
- Task 17: Grid virtualization (spacer-based) with focus persistence, PageUp/PageDown stride navigation, Ctrl+A visible-only selection, Esc clear, ARIA row/col indices, and perf harness example (`virtualization_perf.rs`).
- Task 18: Hybrid render trigger policy refinement (SettingsChanged + ViewChanged debounced with max-wait flush; immediate ExplicitUserRequest path; max-wait clamp recompute; tests for Hybrid scenarios).
- Task 19 (in progress): Accessibility enhancements – richer ARIA semantics (checkbox/spinbutton roles, dynamic valuemin/max/now/text), live regions for render + navigation announcements, keyboard announcements (Home/End/PageUp/PageDown/Ctrl+Home/Ctrl+End), and initial wasm accessibility tests.
- Task 20: Snapshot comparison (Current/Previous canvases) and History Strip with ring buffer (capacity `history_k`), Save & Restore Previous actions, K vs K-1 visibility logic, wasm layout tests. Persisted `history_k` setting (flat key) and replaced placeholder snapshot URLs with real last render object URL (falls back to about:blank when none rendered yet).
### Changed
- README & IMPLEMENTATION updated with virtualization design and tuning notes.
- IMPLEMENTATION: Added Hybrid policy table & metrics interpretation blurb.
### Deferred
- Browser perf measurements & constant tuning pending WebDriver/OS upgrade; wasm virtualization tests compile but not executed in current environment.
# Changelog

All notable changes to this project will be documented in this file.

## Unreleased
- Frontend: UI scaffolding (SplitLayout) behind runtime flag `localStorage['ui:new']='true'` with placeholder Gallery/Easel/Info and 30/70 + 50/50 layout splits.
- Frontend: Yew preview posts `/api/render_doc` with caching and toggles; legacy `/api/render` removed.
- Frontend: Added `PipNav` component (Gallery/Easel/Info) replacing temporary buttons in SplitLayout.
- Frontend: Introduced `style/design_tokens.css` with `.theme-dark` and `.theme-light` variable sets; linked in `index.html` and defaulted to dark theme.
 - Frontend: Added `style/base.css` and `style/components.css` with token-based layout and primitive component styles (SplitLayout grid, toolbar, pip-nav, panel, buttons).
 - Frontend: Added persistence flat keys + typed helpers (`persistence::keys`, `set_u32`, `get_bool`, etc.) behind `persist` feature.
 - Build: Gated native dev-deps (tokio/axum/etc.) off wasm target to allow wasm feature test builds.
 - Tooling: Configured wasm test compilation (`--no-run`) and Node runner path for CI; pinned wasm-bindgen versions for schema compatibility.
 - Frontend: Added user-configurable render trigger policy (AutoOnChange / AutoDebounced / Manual / Hybrid) with persistence and UI control.
- Frontend: Activations grid multi-selection (Click / Ctrl+Click / Shift+Click), batch operations (Activate/Deactivate/Toggle), and lightweight undo/redo history (Ctrl+Z / Ctrl+Shift+Z) with single render trigger per batch.
 - Frontend: Viewport interaction wiring (Task 14):
	 - Zoom bounds [0.25, 6.0].
	 - Ctrl+wheel smoothing factor = exp(sign*0.18*min(|delta_y|, 4.0)).
	 - Snaps [0.5, 1.0, 2.0, 3.0] via '+'/'=' forward and '-' back.
	 - Fit toggle via '0' or double-click; leaving fit restores pre-fit zoom.
	 - Idle rounding: after 250 ms of inactivity, snap to nearest within 3% (not in fit mode).
	 - Precise cursor anchoring: use bounding client rect + clientX/Y; fallback center; anchor clamped to element bounds.
	 - Tests: unit tests for smoothing/snaps/fit; feature-gated wasm tests for keys, wheel, idle rounding, and anchor stability.

- Frontend: Activations grid hybrid undo model (Task 15): per-cell circular history (depth 16), batch stack cap (64), shortcut routing (Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl/Cmd+Y), and unit tests for history behavior and batch semantics.
 - Frontend: Batch history refactor to enum (`Set/Toggle/Scale/Add/Clamp/ToBinary`) with pure `apply_change` helper; Counts→Binary adds a toast with Undo.
 - Frontend: Added `ToastHost` and `ToastApi` for global toasts (aria-live=polite); Activations grid uses it for Counts→Binary Undo.
 - Frontend: Activation filters (value_min/value_max/prime_min/prime_max) with deterministic selection shrink and visible-only batch operations.
 - Frontend: Binary/Counts mode switching; destructive Counts→Binary transform with toast + Undo (muted indices preserved); spacebar toggling in Binary mode.
 - Frontend: Client-side mute handling clarified: backend mute-agnostic; muted activations zeroed before hashing and sending (no separate muted vector field).

## 0.2.0 - 2025-10-13
### Added
- Backend: POST /api/render_doc renders CanvasDocument payloads; replaces earlier params-based render surface.
- Backend: SDIF export `GET /api/presets/{hash}/sdif` (EENV/EOSC single-frame) and import `POST /api/presets/import/sdif`.
- Backend: Presets CRUD enhancements (rename/delete by name), improved error shaping.
- Docs: OpenAPI for backend endpoints; README updates and plans.

### Fixed
- Deterministic rendering and stable PNG encoder with tests verifying PNG signature and content-type.

