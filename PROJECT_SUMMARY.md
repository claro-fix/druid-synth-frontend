# PF Synth Preset Editor — Project Summary (LLM Context Seed)

Date: 2025-11-12
Branch Context: hotfix-history-preview-restore-retention-tests (latest work), various completed task branches merged.

Related docs: see `AGENTS.md` and `TASK_OPENING_CLOSING_WORKFLOW.md` for contributor workflow.

## 1. High-Level State
The PF Synth Preset Editor has transitioned from a historical, earlier UI to a deterministic, componentized SplitLayout shell. Note: there is no legacy runtime remaining; any "legacy" mentions in older docs refer to historical notes only. Core pillars now established:
- **Layout & Navigation**: SplitLayout (30/70 left/right with top/bottom workspace division) and PipNav tabs (Gallery, Easel, Info) provide stable mounting points for feature growth.
- **Rendering Orchestration**: A policy-aware `RenderOrchestrator` with trailing debounce, max-wait flush, stale-drop, hash skip, Hybrid policy refinement, and live metrics snapshots.
- **History & Snapshots**: Ring-buffered snapshot model with Current/Previous canvas logic, thumbnail strip (K vs K−1 visibility), preview selection, restore-on-thumbnail, persistent `history_k`, and retained object URLs.
- **Activations Grid Evolution**: Multi-selection, batch ops, hybrid undo (per-cell + batch), filters, Binary/Counts mode, virtualization for large datasets, consistent rendering triggers.
- **Accessibility (A11y)**: Progressive layering of ARIA roles/labels, live regions for status, keyboard navigation semantics, snapshot thumbnails discoverability (tooltips & aria), and an emerging standardization effort (Task N2).
- **Settings & Persistence**: Flat-key LocalStorage persistence with migration scaffolding and settings provider; history_k and show_recent_in_canvas persisted when feature enabled.
- **Metrics & Diagnostics**: Runtime header and overlay components surface execution metrics (counts, latency window, average latency, trigger kinds), enabling policy validation and performance tuning.

## 2. Determinism & Invariants
Across subsystems the following invariants are enforced:
- **Deterministic Identifiers**: Snapshots use structural hash prefixes (SHA-256) and monotonic IDs (no timestamps).
- **Stable Rendering Semantics**: Hash-based skip prevents redundant executions; stale completions dropped using monotonic request IDs.
- **Bounded Memory**: Ring buffers (history), capped undo stacks (per-cell 16, batch 64), retention set sized ≤K (snapshot buffer capacity).
- **Pure Computation Where Practical**: Viewport math (zoom snaps, wheel smoothing), virtualization windowing, filter calculations, hash formation.
- **Safe URL Lifecycle**: Object URLs retained while snapshots in buffer; LRU cache revokes only when not retained; eviction deterministically revokes.
- **Accessibility Consistency (Emerging)**: Roles, aria-label patterns, tooltip usage, and keyboard interactions avoid randomness and strive for consistent naming.

## 3. Completed Task Contributions (Condensed)
- **01 SplitLayout Scaffolding**: Introduced gated new shell; deterministic region test IDs.
- **02 PipNav Shell Pages**: Navigation component with ARIA (tablist/tab) semantics.
- **03 Design Tokens**: Dark/light theme tokens; foundation for consistent styling.
- **04 CSS Base & Components**: Structural classes (`.panel`, `.toolbar`, `.btn`) with token usage.
- **05 Settings Persistence (Flat Keys)**: Namespaced accessors, typed getters, corruption fallback, wasm tests.
- **06 Migration & Backups (Scaffolding)**: Versioning, backup/quarantine logic (current version 1 placeholder).
- **07 Render Orchestrator (Debounce/Stale-Drop)**: Core state machine; metrics; deterministic request coalescing.
- **08 Render Trigger Policy**: Policy enumeration; gating; manual/hybrid semantics; skip unchanged.
- **09 Easel Header & Labels**: Deterministic label sanitization; Save/Discard integration.
- **10 Activations Grid Lightweight History**: Multi-selection, batch diff ops, preliminary undo design (superseded by Task 15 refinement).
- **11 Easel Runtime Header Controls**: Unified header with render policy control & metrics integration.
- **12 Metrics Overlay & Diagnostics**: Rolling latency window (cap 20), average latency, overlay component.
- **12b Legacy UI Removal**: Eliminated gating & legacy code; minimalist `App` mount; introduced mini `LruCache` & `log` wrappers.
- **13 SplitLayout Content Skeleton**: Layout variant persistence (`show_recent_in_canvas`), SettingsProvider introduction, test coverage for variant toggling.
- **14 Viewport Interactions**: Zoom snaps, fit toggle, idle rounding, cursor-centric zoom with smoothing.
- **15 Hybrid Undo Model + Toasts**: Per-cell and batch undo stacks; destructive transform with toast & aria-live; accessible messaging infrastructure.
- **16 Activations Filters & Binary/Counts Mode**: Filtering indices, mode toggling, mute pre-mask in render payloads.
- **17 Virtualization Performance & Accessibility**: Large grid windowing; focus persistence; advanced grid roles & keyboard semantics.
- **18 Hybrid Policy Refinement**: Balanced auto vs manual triggers; recompute max-wait; explicit trigger path improvements.
- **19 Accessibility & Keyboard Navigation Enhancements**: Rich ARIA attributes for cells; live regions for render/zoom; keyboard announcements.
- **20 History Strip & Current/Previous Canvas**: Snapshot ring, K/K−1 logic, Save/Restore Previous, structural hashing, persisted `history_k`, real object URL capture.
- **Hotfix (Post-20)**: Thumbnail preview selection, restore-on-thumbnail, URL retention pool, tooltip & aria improvements, WASM coverage.

## 4. Subsystem Overview
- **Rendering Pipeline**: `RenderOrchestrator` handles debounced requests, max-wait flush, stale-drop, metrics emission. Policy gating ensures user-controlled frequency (Manual/Hybrid vs Auto). Metrics surfaced via header + overlay.
- **Snapshot/History**: `SnapshotBuffer` manages capacity & eviction, retention map + global registry prevent premature URL revokes. UI consumed by `PrimaryCanvasRow` and `HistoryStrip`; selection previews propagate through SplitLayout.
- **Activations & Editing**: Grid supports selection strategies, batch transformations, filters, and undo/redo. Virtualization ensures scalability; a11y semantics adapt by mode (Counts vs Binary).
- **Accessibility Framework**: Live regions (render & zoom), ARIA roles for navigation, grid cells, thumbnails; tooltips for actionable elements like Previous restore; emerging norm to unify patterns.
- **Persistence**: Flat key system with migration scaffolding; settings provider context; planned version bump for future schema evolution.
- **Viewport**: Deterministic zoom & fit logic, idle rounding for snap fidelity, wheel smoothing factor.

## 5. Testing & Quality Gates
- **Unit Tests**: Cover orchestrator core, hashing, filters, undo logic, virtualization math, label sanitization, snapshot ring eviction.
- **WASM Tests (Gated)**: Interaction tests for SplitLayout variant toggling, history layout (save/restore), viewport interactions, accessibility attributes and live regions, virtualization focus, pip navigation, design tokens. Conditional execution via feature flags and WebDriver presence.
- **Metrics Validation**: Latency window capping & average calculations tested; future extension for execution mode counters pending.

## 6. Accessibility (A11y) Status & Next Steps (Task N2 Alignment)
Current coverage includes roles (application/grid/tablist/tabs/button/spinbutton/checkbox), aria labels for dynamic content (snapshots, cells), live regions for status updates, keyboard semantics (Esc clearing, navigation announcements), tooltips for discoverable actions (Previous restore). Fragmented conventions necessitate consolidation: defining canonical label builders, region role mapping, keyboard interaction table, and test assertions. Task N2 will inventory, codify a norm (`docs/a11y/norm.md`), add helper utilities (`src/a11y.rs`), refactor components to adhere, and extend tests for consistency.

## 7. Remaining Tasks (20–32 & N-Series Focus)
Future items should leverage established subsystems rather than reinvent mechanics:
- **Gallery Enhancements (27–28)**: b-hash computation, grouping, snapshot management actions using existing snapshot buffer & hashing patterns.
- **Info Page (29)**: Integrate documentation & shortcuts referencing established a11y & interaction norms.
- **Settings Migration (06 full)**: Version bump with transform & backup purge workflow.
- **A11y Refactor (N2)**: Norm consolidation; test expansion.
- **History & Gallery Extensions (23–26)**: Build atop snapshot retention & preview logic; ensure consistent ARIA and deterministic ID usage.
- **Export Features (17–18)**: Extend file name patterns and DPI metadata using sanitized label + hash tail conventions.
- **Legacy Removal Finalization (31)**: Confirm no remaining legacy artifacts after flips (partially addressed by 12b).
- **Tests & Polish (32)**: Fill coverage gaps (batch render counts, hybrid policy edge cases, a11y norm enforcement).

## 8. Risks & Mitigations
- **A11y Drift**: Without a norm, labels may diverge → address via Task N2 helpers & checklist.
- **URL Lifecycle Complexity**: Retention vs LRU revokes could regress if not consistently checked → centralize revoke guard logic.
- **Policy Expansion**: Hybrid classification could become ad hoc → define a table mapping trigger kinds → execution modes.
- **Performance Regressions**: Virtualization tuning constants may stale → add lightweight measurement hooks & periodic profiling task.

## 9. Suggested Immediate Next Actions
1. Start branch `n2-a11y-overview-and-refactor`; produce inventory + norm.
2. Author outcome summaries for any partially delivered tasks missing final docs (e.g., Task 10 follow-ups, ensure Task 15/16 docs completeness).
3. Prepare migration plan for settings version bump (collect potential schema changes before increment).
4. Define Hybrid policy trigger classification matrix (light vs heavy) for future extension.
5. Add missing WASM tests: batch undo/redo render count, snapshot restore-on-thumbnail with label verification aligning to norm.

## 10. Reference Pointers
- Layout: `src/components/split_layout.rs`
- Snapshots: `src/snapshots.rs`
- History Strip: `src/components/history_strip.rs`
- Primary Canvas Row: `src/components/primary_canvas_row.rs`
- Render Orchestrator: `src/render_orchestrator.rs`
- Activations Grid: `src/components/activations_grid.rs`
- Filters: `src/filters.rs`
- Settings: `src/settings.rs`, `src/persistence.rs`
- Metrics Overlay: `src/components/render_metrics_overlay.rs`
- Easel Header / Runtime Header: `src/components/easel_header.rs`, `src/components/easel_runtime_header.rs`
- Virtualization: `src/virtualization.rs`
- Accessibility Tests: `tests/accessibility_wasm.rs`
- History Tests: `tests/history_layout_wasm.rs`
- Viewport Tests: `tests/viewport_interactions_wasm.rs`

## 11. Glossary
- **Snapshot**: Immutable captured render state (params + image URL + hash + id).
- **History K**: Capacity of snapshot ring buffer (default 8, clamp [2,64]). When recent canvas shown, visible thumbnails = K−1.
- **Hybrid Policy**: Trigger model allowing light (view/setting) auto renders while requiring manual action for heavy structural changes.
- **Stale-Drop**: Discarding async render completion when a newer request supersedes it.
- **Retention Registry**: Global set of object URLs retained until snapshot eviction.
- **Virtualization Window**: Subset of activations rows rendered with top/bottom spacers preserving scroll geometry.

---
This summary is designed as a seed context for subsequent LLM sessions: it captures essential architecture decisions, task outcomes, invariants, and concrete next steps without requiring re-ingestion of all historical task files.

## 12. Outcome Facts (Condensed Full Import)

Below each outcome task is summarized in a compressed fact list. Goal: import every factual statement (features, constraints, metrics, tests, constants, persistence behaviors, contracts) from outcome documents 01–20, 12b, 32a. Hotfix details are separate (already summarized above) and not part of formal outcome files yet.

01 UI Scaffolding (SplitLayout)
- Gated by runtime flag `localStorage['ui:new']='true'` (now removed later). Layout: left 30% controls, right 70% workspace; right workspace split 50%/50% top (Primary Canvas Row placeholder) / bottom (History Strip placeholder).
- Added `split_layout.rs`, page stubs gallery/easel/info, exports in `components/mod.rs`.
- Smoke tests `splitlayout_flag.rs` verify presence/absence by flag; crate-type `rlib` added for wasm tests.
- Deterministic; temporary nav buttons slated for replacement by PipNav.

02 PipNav Shell Pages
- `PipNav` with 3 pips (Gallery, Easel, Info); active pip class `pip--active`.
- Accessibility: `role=tablist` container, each pip `role=tab` with `aria-selected`.
- Integrated in SplitLayout; tests: `pip_nav.rs` (click toggles active) + design tokens test queries pip.

03 CSS Design Tokens
- `design_tokens.css` defines `.theme-dark` & `.theme-light` variables (colors, spacing, radii, font stacks).
- Default body class `theme-dark`; README documents usage; test ensures a token resolves on `.pfse-panel`.
- Enables consistent theming for later tasks.

04 CSS Base & Components
- `base.css` implements SplitLayout grid (30/70, 50/50) + surfaces, scroll regions, borders.
- `components.css` adds primitives: `.panel`, `.toolbar`, `.btn`, `.pip-nav` + active styling.
- Linked after tokens; prepares ground for component styling; notes future focus-visible/reduced-motion.

05 Settings Persistence (Flat Keys)
- Added flat namespaced LocalStorage keys (e.g. `pfse:theme`, `pfse:render_debounce_ms`, `pfse:zoom_snaps`, export settings, etc.).
- Typed helpers (bool, u32, f32, string, f32 array) with safe JSON parsing + defaults; corruption fallback stores raw under `pfse:corrupt:<key>`.
- Module made `pub`; wasm-bindgen tests (feature `persist`) round-trip & corruption recovery.
- `.cargo/config.toml` Node runner configured; dev-deps gated by target; deterministic.

06 Settings Migration & Backups (Scaffolding)
- `CURRENT_VERSION=1`; `run_migrations()` reads `pfse:version`; on bump backs up keys to `pfse:backup:v{old}:<key>` then writes new version.
- `purge_backups_if_ready()` removes backups after successful launch at current version.
- Quarantine path: invalid JSON copied to `pfse:corrupt:<key>`.
- Called on startup (wasm + persist); no version change yet (partial status).

07 Render Orchestrator (Debounce & Stale-Drop)
- Introduced `RenderOrchestrator` + pure `OrchestratorCore`.
- Trailing debounce 250 ms; maxWait 1200 ms; stale-drop latest-wins; hash-based skip of identical presets.
- Metrics: `total_requests`, `executed`, `dropped_stale`, `skipped_hash_match`, `last_latency_ms`, `last_trigger_kind`, `in_flight`.
- Image decode-before-swap; guarded stale result; LRU blob cache retained.
- Unit tests cover debounce, maxWait, stale completion, hash skip, latency recording.

08 Render Trigger Policy & User Controls
- Enum `RenderTriggerPolicy`: `AutoOnChange`, `AutoDebounced` (alias), `Manual`, `Hybrid`.
- Policy persisted (string codes) with fallback unknown → `AutoDebounced` + console warning.
- `should_trigger(policy, trigger)` gating; `RenderTrigger` kinds differentiate events.
- UI `RenderPolicyControl`; manual Render button disabled for auto policies.
- Hybrid initial mapping: view changes auto; structural preset changes heavy/manual.
- Tests for policy persistence & gating behavior.

09 Easel Header & Labels
- `EaselHeader` with label input; live sanitized preview; Save/Discard actions.
- Sanitization rules: trim/collapse whitespace; remove control chars; whitelist A–Z a–z 0–9 space _ - ( ) . + &; replace others with `_`; clamp length ≤64; empty → "Untitled".
- Save triggers render per current policy; Discard restores original label.
- Deterministic `sanitize_label` function with public test access; unit tests cover all rules.

10 Activations Grid Evolution & Lightweight History (Partial)
- Multi-selection: click (single), Ctrl/Cmd-click toggle, Shift-click anchored range; class `.cell--selected`.
- `CellState`: Inactive, Active, Muted, SoloCandidate (visual only); CSS classes `.cell--inactive`, `.cell--active`, `.cell--muted`, `.cell--solo`.
- Batch toolbar: Activate, Deactivate, Toggle; single orchestrator trigger per batch.
- Undo/Redo shortcuts Ctrl+Z / Ctrl+Shift+Z; selection helper unit tests exist; batch undo tests planned.

11 Easel Runtime Header Controls & Status
- Composite header (`EaselRuntimeHeader`): embeds label editor + policy selector + manual render button (shows "Rendering…" if in-flight) + metrics strip.
- Poll interval 300 ms; thread-local core pointer for `global_metrics_snapshot()`; metrics updated with `in_flight` tracking.
- Placeholder orchestrator wiring pending full SplitLayout integration.

12 Render Metrics Overlay & Diagnostics
- Overlay component `render_metrics_overlay` polling every ~300 ms.
- Metrics extended: rolling `latency_window` (cap 20) + average latency computation.
- Toggle visibility keyboard `M`; deterministic updates.
- Tests for window cap & average; overlay visibility.

12b Remove Legacy UI
- Removed gating flag & legacy paths; lib mounts SplitLayout directly.
- Deleted legacy toolbar, keyboard listeners, refresh adapter.
- Added minimal `log` wrapper & small `LruCache` to satisfy orchestrator dependencies.
- Tests green (38); noted warnings (unused exports, inner tests) for cleanup; recommended future context provider.

13 SplitLayout Content Skeleton & Gating Removal
- Default SplitLayout active (legacy removed); `SettingsProvider` with `AppSettings { show_recent_in_canvas, version }`.
- Persisted flat key `pfse:show_recent_in_canvas`; one-time migration from legacy blob `pfse:settings:ui` (removal after migration).
- Variant classes: `right-pane--current-only` / `right-pane--with-recent`; toggle control `data-testid="toggle-recent"`.
- Data testids: `splitlayout-root`, `panel-gallery`, `panel-easel`, `panel-info`, `workspace-top`, `workspace-bottom`.
- ARIA roles added (application, navigation, complementary, main, region groupings).
- Wasm test `splitlayout_variant_wasm.rs`; gating via `force-webdriver` feature; warning mitigations: LruCache public, `_url` names.

14 Viewport Zoom, Fit & Snaps
- Zoom bounds [0.25, 6.0]; snaps [0.5, 1.0, 2.0, 3.0]; +/- keys cycle snaps.
- Fit toggle: '0' key + double-click; leaving fit restores previous zoom.
- Ctrl+wheel smoothing factor: `exp(sign*0.18*min(|delta_y|,4.0))`; idle rounding after 250 ms if within 3% of a snap.
- Precise cursor anchor from bounding rect, clamped; test anchor drift ≤2px.
- Pure math in `view.rs`; DomRect feature enabled; wasm tests gated.

15 Hybrid Undo Model (Per-Cell + Batch) & Toast Infra
- Per-cell history ring depth 16; batch history stack cap 64.
- `BatchChange` enum variants: Set(f32), Toggle, Scale(f32), Add(f32), Clamp{min,max}, ToBinary.
- Unified `apply_change`; routing: last change kind & selection size decide cell vs batch undo.
- Counts→Binary destructive transform shows toast with Undo (restores prior values) — toast `role=status` `aria-live=polite`.
- Toast infrastructure: `ToastHost` + queue ops (add/dismiss/clear); ephemeral histories (not persisted).
- Tests: cell history push/undo/redo; batch apply/undo; toast queue operations; wasm test for destructive transform + Undo.
- Web-sys init dict features added; async polling helpers mitigate mount races.

16 Activations Filters & Binary/Counts Mode
- `FilterState`, `compute_visible_indices`, `shrink_selection` (deterministic shrink order).
- Binary/Counts mode toggle; payload pre-masked (muted cells zeroed) client-side before hash & request; backend mute-agnostic.
- `ToBinary` skips muted cells; selection shrink after filter updates.
- Mode switch triggers render only if hash changes; tests for filters, transform, payload zeroing.

17 Grid Virtualization, Performance & Accessibility
- Virtualization helpers: `compute_row_window`, `window_indices`, `total_rows`, `page_stride` + unit tests.
- Spacer-based rendering (top/bottom) with overscan (value documented conceptually; tuning deferred) reducing DOM nodes.
- Focus model: Arrow/Home/End/PageUp/PageDown; Ctrl+A selects visible only; Esc clears selection; centered `scroll_into_view`.
- ARIA: container `role=grid`; cells `role=button` or `role=spinbutton`, `aria-rowindex`, `aria-colindex`, enriched `aria-label`.
- Virtualization dev metrics overlay: start/end rows, window size, overscan, stride, focus index.
- Example `virtualization_perf.rs` logs alloc/apply times for sizes 200, 800, 1600, 3200; EST_ROW_HEIGHT_PX=150.0.
- Wasm tests defined (focus persistence, Ctrl+A subset, Esc clear, page navigation); execution deferred pending environment; performance target <16ms steady frames.

18 Hybrid Render Trigger Policy Refinement
- Hybrid: `SettingsChanged` & `ViewChanged` schedule debounced renders; `ExplicitUserRequest` immediate (bypass debounce/max-wait) still hash-skip capable.
- `AutoIntervalTick` ignored under Hybrid (future opt-in). `max_wait_ms = clamp(2*debounce_ms, 400, 3000)`; `set_debounce_ms` API added.
- Tests confirm idle vs continuous interaction behavior and immediate explicit path.
- Metrics semantics clarified; richer counters deferred.

19 Accessibility & Keyboard Navigation Enhancements
- Binary mode: cells `role=checkbox` + `aria-checked`; Counts mode: `role=spinbutton` with dynamic `aria-valuemin/max/now/text`.
- Added `aria-selected`, detailed `aria-label` (prime index, value, muted, selected states), `aria-rowindex`, `aria-colindex`.
- Container `aria-busy` mirrors in-flight render; live regions: `#aria-status-render` (start/completion + latency), `#aria-status-zoom` (navigation events: first/last/page transitions).
- Navigation announcements for Home/End/Ctrl+Home/Ctrl+End/PageUp/PageDown; Esc clears selection; Ctrl+A selects visible; space toggles Binary value.
- Counts dynamic min/max derive from data; degenerate range fallback [0,1]; latency announced only busy→idle.
- Wasm accessibility tests assert attributes & live region update.

20 History Strip & Current/Previous Canvas
- Snapshot ring buffer capacity `history_k` default 8 clamp [2,64]; K vs K−1 thumbnails (previous excluded when displayed alongside current).
- Snapshot identity: SHA-256 structural hash prefix + monotonic id (no timestamps); deterministic eviction oldest.
- Actions: Save creates snapshot; Restore Previous applies parameters (non-destructive).
- Real object URL retrieval from latest render; fallback `about:blank` if none rendered.
- `history_k` persisted at `pfse:history_k` (feature `persist`). Unit tests: eviction, visible_count.

32a WASM Tests Stabilization & Completion Sentinel
- Converted design tokens mount test to async with bounded 20×25 ms (≈500 ms) retry loop using `gloo::timers::future::sleep` for Yew mount stability.
- Completion sentinel test logs constant `wasm-tests: ALL COMPLETED SUCCESSFULLY` and injects DOM marker `#wasm-tests-status[data-status="completed"]`.
- Deterministic retry bounds; no production logic changes; compile-only validation PASS.
- Future: optional START sentinel, light theme parity tests.

Notes on Partials & Deferred Items
- Task 06 migration logic ready (version bump pending real schema change).
- Task 10 batch undo tests pending (superseded by Task 15 full hybrid undo implementation).
- Virtualization perf measurements & constant tuning deferred (Task 17).
- Expanded Hybrid metrics counters deferred (Task 18).
- Additional accessibility spinbutton increment/decrement tests deferred (Task 19).

Cross-Cutting Constants & Limits (Collected)
- Debounce 250 ms; initial maxWait 1200 ms; Hybrid recompute rule clamp(2*debounce, 400, 3000).
- Zoom bounds [0.25, 6.0]; snaps [0.5, 1.0, 2.0, 3.0]; idle rounding window 250 ms; snap tolerance 3%.
- Per-cell history depth 16; batch history cap 64.
- Latency window cap 20.
- Snapshot ring `history_k` clamp [2,64]; label length clamp 64 chars.
- Async mount stabilization loop: 20 iterations × 25 ms.
- EST_ROW_HEIGHT_PX virtualization heuristic: 150.0.

