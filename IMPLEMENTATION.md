Related docs
- `PLAN.md` — product and engineering plan.
- `AGENTS.md` — scope, invariants, and quality gates.
- `TASK_OPENING_CLOSING_WORKFLOW.md` — task intake/close workflow (strategy approval).

## Metrics notes for Hybrid (Task 18)

The overlay consumes a snapshot from the orchestrator core. With Hybrid enabled:
- executed: increments when a render actually runs (debounced, forced by max-wait, or immediate explicit).
- dropped_stale: counts stale completions that arrived after a newer pending/executing request existed.
- skipped_hash_match: increments when a request with identical hash is skipped while idle (no in-flight, no pending).
- last_trigger_kind: the most recent trigger that kicked off an execution (e.g., "ViewChanged", "SettingsChanged", "ExplicitUserRequest").

Deferred: richer counters to distinguish debounced vs forced vs immediate are out-of-scope here; the current counters remain accurate and sufficient for verifying Hybrid semantics.

## Render request payload and mute handling

The backend server does not implement a mute concept. To keep the contract simple and deterministic, the editor applies the mute mask to activations before computing the request hash and before sending the HTTP request. Concretely, muted indices are zeroed client-side and then serialized as `v` (params path) or `v_values` (legacy path). No separate `muted` array is transmitted.

Helpers:
- `apply_mute(values: &[f32], muted: &[bool]) -> Vec<f32>`
- `render_request_payload_with_mute(preset, size, include_label, v_values, muted)` for the legacy preset-path.

The orchestrator already builds `effective_acts` by zeroing muted values prior to hashing and request emission on the params path.

## Task 14 interaction details

- Bounds: zoom ∈ [0.25, 6.0].
- Wheel smoothing: factor = exp(sign*0.18*min(|delta_y|, 4.0)); negative delta zooms in (>1), positive zooms out (<1).
- Snaps: default [0.5, 1.0, 2.0, 3.0]; '+'/'=' to next, '-' to previous.
- Fit toggle: '0' or double-click toggles fit; leaving fit restores `pre_fit_zoom`.
- Idle rounding: after 250 ms without input, if not in fit mode and within 3% of a snap, round to that snap.
- Precise anchoring: on Ctrl+wheel, compute anchor using `Element.getBoundingClientRect()` and `clientX/clientY`; clamp anchor to element bounds; fallback to center if geometry unavailable.

## Undo model for Activations Grid (Task 15)

Goals
- Low-surprise editing: single-cell edits undo independently; multi-select batches undo atomically.
- Deterministic and bounded memory: circular per-cell history (16), capped batch stack (64).

Data structures
- Per-cell history: `CellHistory { undo: Vec<f32>, redo: Vec<f32> }` with CAP=16. Push on value commit (blur), increment/decrement, and clear.
- Batch history: `BatchDiff { indices: Vec<usize>, prev_values: Vec<f32>, change: BatchChange }` with cap=64 (drop oldest).
	- `BatchChange` enum: `Set(f32)`, `Toggle`, `Scale(f32)`, `Add(f32)`, `Clamp{min,max}`, `ToBinary`.
	- Redo re-applies `change` via `apply_change`; undo restores `prev_values` and records redo baseline.

Routing & shortcuts
- Ctrl/Cmd+Z: If last change was Batch → batch undo; otherwise if selection size = 1 → per-cell undo; else → batch undo.
- Ctrl/Cmd+Shift+Z (and Ctrl/Cmd+Y): same routing for redo.
- Toolbar Undo/Redo buttons mirror routing and enablement logic.

Render orchestration
- Batch operations emit exactly one refresh event; per-cell edits also emit a refresh but remain coalesced by debouncer.

Toasts & a11y
- Destructive `ToBinary` action shows a one-line toast with aria-live="polite" and an Undo button that triggers batch undo; dismiss button provided.

Toast infrastructure
- `components/toast.rs` defines `ToastHost` (provider + renderer), a `ToastApi` context with `add`, `dismiss`, `clear`, and `ToastRequest` to describe messages and optional action callbacks.
- The app root wraps `SplitLayout` in `ToastHost` to expose the API globally. Components call `use_context::<ToastApi>()` to publish messages.

Tests
- Unit tests cover: selection helpers, batch apply/undo/redo (including toggle), mixed multi-batch sequences, per-cell history push/undo/redo and cap eviction.
- Wasm tests for shortcut routing and single-render per batch are planned (gated behind feature like other DOM tests).

## Virtualization design notes (Task 17)

Goals
- Keep scroll smooth for large activation counts while preserving deterministic DOM and accessible navigation.

Approach
- Pure window math in `src/virtualization.rs`: `compute_row_window`, `window_indices`, `page_stride`, `total_rows`.
- Spacer-based rendering: compute `(row_start,row_end)` and mount only that slice; add top/bottom spacers sized as `row_start * EST_ROW_HEIGHT_PX` and `(total_rows - row_end) * EST_ROW_HEIGHT_PX` to preserve scroll extent.
- Independent focus index (`focused_pos`) survives window recalc; if focused underlying index isn’t in the window subset, we scroll to center it.

Keyboard & selection
- Arrow/Home/End/PageUp/PageDown wired against `focused_pos` with `page_stride(viewport_h, EST_ROW_HEIGHT_PX)`.
- Ctrl+A selects only visible indices; Esc clears selection.

Accessibility
- Container `role="grid"`; cells `role="button|spinbutton"`; 1-based `aria-rowindex`/`aria-colindex`; improved `aria-label` strings.

Tuning levers
- `VIRTUALIZE_THRESHOLD` (>800): activation threshold for virtualization.
- `EST_ROW_HEIGHT_PX` (150.0): row height heuristic; consider dynamic measurement on mount.
- `OVERSCAN_ROWS` (2): trade pop-in vs. DOM size.

Validation
- Unit tests cover core math; integration wasm tests cover focus persistence and selection semantics (execution deferred until WebDriver is present).
- Example `examples/virtualization_perf.rs` logs timings for sizes `[200, 800, 1600, 3200]`.

# PF Synth Preset Editor — Implementation Guide

This guide maps PLAN.md into concrete, sequential branches for a single developer. Each branch has:
- Scope & files
- TODOs (small, verifiable steps)
- Acceptance (from PLAN)
- Tests (unit/integration)
- Dependencies & rollback

Conventions
- One branch per section below. Create matching `tasks/<branch>.md` with Next steps; add `outcomes/<branch>.md` on merge.
- Keep the new UI behind a runtime flag until R3: localStorage key `ui:new=true`.
- Prefer additive changes; delete legacy only in the removal branch.

Status snapshot (in repo)
- Completed and recorded outcomes (moved under `task-outcomes/`):
	- 01-ui-scaffolding-splitlayout → `task-outcomes/01-ui-scaffolding-splitlayout.md`
	- 03-css-tokens-design-tokens → `task-outcomes/03-css-tokens-design-tokens.md`
	- 04-css-base-and-components → `task-outcomes/04-css-base-and-components.md`
	- 05-settings-persistence-flat-keys → `task-outcomes/05-settings-persistence-flat-keys.md`
	- Wasm test harness stabilization + completion sentinel → `task-outcomes/32a-wasm-tests-and-sentinel.md`
	- 07-render-orchestrator-debounce-and-stale-drop → `task-outcomes/07-render-orchestrator-debounce-and-stale-drop.md`
	- 08-render-trigger-policy-and-user-controls → `task-outcomes/08-render-trigger-policy-and-user-controls.md`

Notes
- The wasm tests stabilization is an auxiliary task that landed out of numeric order. It’s tracked as `32a` under the testing/polish umbrella (see section 32) while section 06 (settings migrations/backups) remains planned but not yet implemented.

Forward strategy (to realign order)
- [ ] Add/verify outcome for Task 02 (PipNav shell pages) after merging branch `02-pipnav-shell-pages`.
- [ ] Implement Task 06 (settings migrations & backups): version check, backup `pfse:backup:vX:*`, quarantine `pfse:corrupt:*`, purge backups on next launch.
- [ ] Continue in plan order (07→11, etc.), updating `task-outcomes/` per branch merge.
- [ ] Keep browser wasm tests visible; use sentinels for suite and per-binary runs.

---

## 01-ui-scaffolding-splitlayout
Scope & files
- Add `SplitLayout` and empty shells for Gallery/Easel/Info under `src/`.
- Add runtime flag gate in `src/lib.rs` to mount new shell.
- Minimal routes/state wires; no behavior change to legacy.

TODOs
- `src/components/split_layout.rs`: 30/70 left/right; right split 50/50 (placeholder divs).
- `src/pages/{gallery,easel,info}.rs`: placeholder components.
- `src/lib.rs`: read `ui:new` from localStorage; conditional render.

Acceptance
- New shell mounts behind the flag; legacy still works.

Tests
- Smoke: mount new shell with flag; no panics.

Dependencies
- None
Rollback
- Remove feature check and new components.

---

## 02-pipnav-shell-pages
Scope & files
- Add `PipNav` (Gallery/Easel/Info) and wire selection state.

TODOs
- `src/components/pip_nav.rs`: three pips, active state.
- Integrate into split layout left header.

Acceptance
- Switching pips updates the left column content.

Tests
- Unit: active pip state toggles.

Dependencies
- 01
Rollback
- Revert pip component.

---

## 03-css-tokens-design-tokens
Scope & files
- Add `style/design_tokens.css` per PLAN (Dark/Light blocks, --pfse-* tokens).

TODOs
- Create file; connect in `index.html` via Trunk link.

Acceptance
- Tokens load; no console errors.

Tests
- Manual: check computed variables on body.

Dependencies
- None
Rollback
- Remove link/file.

---

## 04-css-base-and-components
Scope & files
- Add `style/base.css` and `style/components.css` with `.panel`, `.btn`, `.toolbar`, layout utilities.

TODOs
- Author minimal versions and reference tokens.

Acceptance
- New shell uses classes; focus ring visible.

Tests
- Visual smoke.

Dependencies
- 03
Rollback
- Remove links/files.

---

## 05-settings-persistence-flat-keys
Scope & files
- Implement pfse:* flat key persistence with defaults.

TODOs
- `src/persistence.rs`: get/set helpers; defaults; JSON parse with fallback.
- Keys: theme, render_trigger_policy, render_debounce_ms, show_recent_in_canvas, history_k, max_history, default_render_px, default_theta_mode, custom_theta_min/max, zoom_snaps, enable_shortcut_hints, export_include_label, export_format, export_filename_pattern, export_dpi, audio_cues_enabled, version.

Acceptance
- Fresh load uses defaults; values persist across reloads.

Tests
- Unit: round-trip each key; corruption fallback to defaults.

Dependencies
- None
Rollback
- Stub out persistence calls.

---

## 06-settings-migration-and-backups
Scope & files
- Add migration policy (Option A): write transformed values back to flat keys; backup to `pfse:backup:vX:*`; purge on next launch; `pfse:corrupt:*` quarantine.

TODOs
- `src/persistence.rs`: version check; migration runner; backup/quarantine helpers.

Acceptance
- Backup keys created on bump; purged on next launch.

Tests
- Unit: simulate v1→v2 transform; ensure backups then purge.

Dependencies
- 05
Rollback
- Set version back; disable migration call.

---

## 07-render-policy-core-debounce (implemented)
Scope & files
- Implement Debounced (trailing, maxWait=1200), shared debouncer, latest-wins id, skip unchanged.

TODOs
- `src/render_orchestrator.rs`: debounce helper, monotonic id, param hashing.

Acceptance
- 2s drag → ≤2 renders; stale responses dropped.

Tests
- Unit: fake timers for debounce; stale-drop check.

Dependencies
- 05
Rollback
- Disable debounce path, keep legacy triggers.

Implementation Notes (updated):
- Replaced legacy `make_refresh` one-off function with `RenderOrchestrator` struct (see `src/render_orchestrator.rs`).
- Added hashing + debounce + max-wait scaffolding; latency metrics now recorded via callback (completed).
- Transitional `make_refresh` adapts to orchestrator; future tasks will route specific trigger kinds instead of always `ExplicitUserRequest`.

---

## 08-render-trigger-policy-and-user-controls (implemented)
Scope & files
- Add `RenderTriggerPolicy` (AutoOnChange, AutoDebounced, Manual, Hybrid) with persistence and UI control; gate orchestrator triggers based on policy.

TODOs
- Implemented: enum + codes, persistence getters/setters, `should_trigger` helper, UI dropdown, manual render button gating, wiring of trigger sites to use policy.
- Pending: Expand Hybrid mapping table (heavy vs light triggers) with examples; keep conservative default (unclassified → heavy/manual).

Acceptance
- Policy persists across reload; UI reflects selection.
- Manual policy: no automatic renders; only explicit button triggers.
- Hybrid: view/pan triggers renders; structural edits require manual (documented stub for classification; implementation starts with view as light).

Tests
- Unit: enum code round-trip + fallback; `should_trigger` matrix.
- Integration (wasm): placeholder set for Manual persistence; full render count assertions deferred to Task 12 metrics overlay.

---

## 10-activations-grid-evolution-and-lightweight-history (in-progress)
Scope & files
- Enhance `src/components/activations_grid.rs` with multi-selection, batch operations, and lightweight undo/redo.
- Extend `style/components.css` with cell state classes and selected outline.

TODOs (current status)
- [x] Selection model (click, Ctrl/Cmd+click toggle, Shift+range)
- [x] Batch ops (Activate/Deactivate/Toggle) with single orchestrator trigger per batch
- [x] Undo/Redo stacks and keyboard shortcuts (Ctrl+Z / Ctrl+Shift+Z)
- [x] Unit tests for selection helpers; batch/undo tests added for pure helpers
- [ ] Wasm integration tests asserting single render per batch via orchestrator metrics
- [ ] Docs pass (README/spec) and CHANGELOG entry

Acceptance
- Range selection inclusive and deterministic; undo/redo revert/apply last batch; single render per batch (debounced); SoloCandidate is visual-only.

Dependencies
- 05 persistence (values), 07 orchestrator (render triggers)

Rollback
- Remove selection/history; revert to per-cell activation.

Implementation Notes (history diff rationale)
- BatchDiff carries: `indices: Vec<usize>`, `prev_values: Vec<f32>`, and `to_value: f32`.
- For Activate/Deactivate, `to_value` is 1.0 or 0.0, respectively. For Toggle, `to_value = NaN` and redo computes flips by inspecting current values; undo uses `prev_values` to restore prior state.
- Undo operation constructs a `next_prev` by capturing current values before applying the revert; this becomes the Redo’s `prev_values` when pushing onto the redo stack.
- Redo mirrors Activate/Deactivate using `to_value`, or flips for Toggle when `to_value.is_nan()`.
- Each batch triggers exactly one orchestrator emission; UI buttons and keyboard shortcuts route through a singular `apply_batch` path ensuring coalescing.

Future generalization
- Generalize `BatchDiff` into a typed enum supporting additional grid-level transforms (e.g., scale, add, clamp) with invertible semantics.
- Add optional history cap (e.g., 100 entries) to bound memory; drop oldest when pushing beyond cap.
- Extend history to a global view/preset history (separate task), building on the same diff storage pattern and coalescing rules.

Dependencies
- 07, 05
Rollback
- Remove enum/UI; restore unconditional triggers.

---

## 09-easel-header-and-labels (implemented)
Scope & files
- Added `EaselHeader` with Label field, live sanitization preview, and Save/Discard actions.
- Wired to orchestrator via a single cloneable render trigger callback.

Acceptance
- Label edits persist in Easel state and trigger renders per policy on save.

Tests
- Unit: comprehensive sanitize function coverage (trim/collapse, control removal, whitelist/substitution, length clamp, empty → "Untitled").
- Harness: wasm-only DOM tests gated behind `wasm32`; host-only CSS token test maintained.

Dependencies
- 05, 07, 08
Rollback
- Hide header component.

---

## 10-easel-render-controls
Scope & files
- Add Render/Download/Zoom controls; hook to orchestrator.

TODOs
- Component + shortcuts.

Acceptance
- Render and Download work; zoom affects view only.

Tests
- Integration: click render/download path.

Dependencies
- 07, 08
Rollback
- Hide controls.

---

## 11-evolyarn-panel-wire
Scope & files
- Wire Eα/Eβ, Yα/Yβ controls.

TODOs
- Sliders/inputs; bind to Easel params.

Acceptance
- Changes reflect in next render.

Tests
- Unit: value bounds.

Dependencies
- 07, 08
Rollback
- Disable panel.

---

## 12-c-param-integer-wire
Scope & files
- Add C integer 1..12.

TODOs
- Input with clamp; OnRelease commit.

Acceptance
- Clamp and render per policy.

Tests
- Unit: clamp logic.

Dependencies
- 07, 08
Rollback
- Disable control.

---

## 13-domain-size-panel-theta-size-radius
Scope & files
- Theta window (enum/custom), render size, radius bias/scale.

TODOs
- Selects and inputs, validations.

Acceptance
- Custom min/max guard; size applied.

Tests
- Unit: validation rules.

Dependencies
- 07, 08
Rollback
- Hide panel.

---

## 14-activations-grid-basics
Scope & files
- Grid UI for activations values/mute flags.

TODOs
- Render per resolution; edit cells; muted styles.

Acceptance
- Edits update Easel state; muted respected.

Tests
- Unit: grid state update.

Dependencies
- 05, 07
Rollback
- Disable grid.

---

## 15-activations-clear-and-resolution-mute
Scope & files
- Clear action and resolution 1..100 with mute-on-downsize; init new indices to 0.0 muted=true.

TODOs
- Implement Clear; downsize logic; increase init.

Acceptance
- Clear → [1.0] at res=1; downsize mutes out-of-range.

Tests
- Unit: resolution transitions.

Dependencies
- 14
Rollback
- Disable Clear button.

---

## 16-canvas-frame-and-single-row
Scope & files
- `.easel-canvas-frame` and `.canvas-row--single` with pixel alignment.

TODOs
- Style and image mount; fit logic.

Acceptance
- No overflow/flicker.

Tests
- Visual smoke; URL count stays at 1 for current.

Dependencies
- 04, 10
Rollback
- Revert canvas row code.

---

## 17-export-filename-patterns-preview
Scope & files
- Token resolver and live filename preview.

TODOs
- Implement resolver; sanitize label; hash tail fallback.

Acceptance
- Patterns produce expected strings.

- Unit: resolver cases from PLAN.

- 05
Rollback

---
## 18-export-dpi-setting-and-phys
Scope & files

- Setting UI; encoder path; fallback toast if unsupported.
Acceptance
- in → ~300 DPI metadata by default.

- Integration: inspect metadata when supported.

- 17
Rollback

---
## 19-a11y-focus-order-and-region-jumps
Scope & files

- Landmarks and tabindex ordering; key handlers.
Acceptance
- Keyboard navigation reaches all regions quickly.

- Integration: focus sequence.

- 01, 02
Rollback
- Remove handlers.
---

## 20-a11y-thumbnails-tab-and-target-sizes
- All thumbnails tabbable; 44×44 targets; 12 px spacing.

- CSS and tabindex for thumbs.
Acceptance
- Tabbing traverses all thumbs; targets meet size.

Tests
- A11y checks (computed size/spacing).

Dependencies
- 04, 16
Rollback
- Revert CSS and tabindex.

---

## 21-aria-live-and-toasts
- Toast component live region; render start/finish announcements.

Tests
- Integration: role/aria-live assertions.
Rollback
- Remove live attributes.

## 22-audio-cues-web-audio
Scope & files
- WebAudio tones (100/200/300/400/500 Hz, 1s, envelope e^-5t); gated by `audio_cues_enabled`.

TODOs
- Synth helper; event hooks; opt-in toggle.

Acceptance
- Tones fire per event; none when disabled.

Tests
- Unit: envelope math; integration: mocked AudioContext.

Dependencies
- 05
Rollback
- No-op hooks.

---

## 23-history-ring-core
Scope & files
- RAM ring, Trim Oldest, URL revoke.

TODOs
- Core data structure & hooks.

Acceptance
- URL count bounded; eviction immediate.

Tests
- Integration: fill to N+1 and check revoke.

Dependencies
- 16
Rollback
- Bypass history.

---

## 24-history-window-k-ui
Scope & files
- K windowing controls and UI.

TODOs
- Slider/input; window reset-to-latest.

Acceptance
- K adjusts strip without layout shift.

Tests
- Unit: window math; integration: DOM count.

Dependencies
- 23
Rollback
- Fix K to default.

---

## 25-previous-in-canvas
Scope & files
- Previous showing last committed.

TODOs
- Wire selection; restore to new Easel on click.

Acceptance
- Previous behaves as spec.

Tests
- Integration: restore path.

Dependencies
- 23
Rollback
- Hide Previous.

---

## 26-primary-canvas-dual-toggle
Scope & files
- Show Recent toggle; `.canvas-row--dual` equal sizing; K vs K-1 logic.

TODOs
- Class swap and layout.

Acceptance
- Instant swap; pixel equality vs single renders.

Tests
- Integration: swap 5× focus preserved.

Dependencies
- 16, 25
Rollback
- Keep single.

---

## 27-gallery-b-hash-compute
Scope & files
- Compute/store b_signature_bits/hash on save.

TODOs
- Hash function; persist on snapshot.

Acceptance
- Stable across runs; fast compute.

Tests
- Unit: known vectors.

Dependencies
- 05
Rollback
- Stub hash.

---

## 28-gallery-ui-group-open-duplicate-download
Scope & files
- Grouped list UI; actions Open, Duplicate (label increment), Download.

TODOs
- List, group headers, actions.

Acceptance
- Actions work; grouping correct.

Tests
- Integration: group correctness.

Dependencies
- 27
Rollback
- Hide Gallery.

---

## 29-info-page-content
Scope & files
- Fill Quick Start, Snapshots/History, Shortcuts, Determinism/Exports, Troubleshooting.

TODOs
- Static content; link to shortcuts.

Acceptance
- First-run task achievable < 1 minute.

Tests
- None (manual review acceptable).

Dependencies
- 02
Rollback
- Placeholder page.

---

## 30-switch-default-new-ui
Scope & files
- Default to new UI; keep hidden legacy toggle for soak.

TODOs
- Flip flag default; add hidden override.

Acceptance
- R3 metrics pass.

Tests
- Smoke.

Dependencies
- 01–29
Rollback
- Revert default.

---

## 31-remove-legacy-ui
Scope & files
- Delete legacy toolbar, HalvesDebugBox, old selectors, gate; docs update.

TODOs
- Remove code; grep cleanup; update README/PLAN outcomes.

Acceptance
- No legacy refs; build/tests green.

Tests
- Build/test only.

Dependencies
- 30
Rollback
- Git history only.

---

## 32-tests-and-polish
Scope & files
- Add remaining tests; minor UX polish; flake fixes.

TODOs
- Finalize unit/integration from Testing plan.
 - Browser wasm tests: stabilize async mounts; add end-of-suite and per-binary completion sentinels (DONE; see `outcomes/06-wasm-tests-and-sentinel.md`).

Acceptance
- All tests pass; acceptance metrics for R4–R5 validated.
 - Visible completion signal in browser harness: console info and `#wasm-tests-status[data-status="completed"]` element present at end of run.

Tests
- As above.

Dependencies
- All
Rollback
- N/A
