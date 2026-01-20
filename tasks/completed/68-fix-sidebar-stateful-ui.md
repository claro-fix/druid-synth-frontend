# 68 — Fix sidebar stateful UI
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → frontend rails; UI_STYLE_GUIDE.md → states; UI_LAYOUT_SPEC.md → shell/rails; docs/design/03_ui_interaction_model.md → sidebar interactions
Depends on: none

Branch: 68-fix-sidebar-stateful-ui
Task file: tasks/68-fix-sidebar-stateful-ui.md
Outcome file (on completion): task-outcomes/68-fix-sidebar-stateful-ui.md
Next:
- Add an “Active” badge + left rail indicator to the selected layer row per UI layout/state rules; keep selection vs focus distinct.
- Define active/hover/focus CSS states for trace pills (selected vs hovered vs idle) and wire `aria-selected` alongside `aria-pressed`.
- Add keyboard focus rings for layer rows and trace pills (use tokens from UI_STYLE_GUIDE/ tokens catalog); ensure hover/disabled deltas are readable.
- Validate with keyboard and mouse per UI interaction model: active layer, active trace, activation tiles retain clear cues without ambiguity.

## Purpose
Make sidebar state cues unambiguous: the active layer and active trace should be visually and accessibly distinct from hover/idle/disabled states, using badges/rails and proper focus/selection styling.

## Scope
- In-scope: Layer list UI (selection/focus/hover), trace tabs in LayerInspector, related CSS tokens and small markup tweaks, activation card state alignment; ensure conformance to UI layout/state specs.
- Out-of-scope: Render orchestrator logic, persistence, backend APIs, canvas behavior; no shell/grid changes beyond styling.

## Assumptions & constraints
- Assumption: Selection source of truth remains `selected_layer_id` and per-inspector `selected_trace` state.
- Constraint: No new data fields on LayerMeta/TraceState; styling-only plus ARIA hooks.

## Invariants & contracts
- Determinism: Visual-only changes; no data or render payload changes.
- Performance budget: Pure CSS/markup; no additional renders beyond existing state changes.
- Error handling: N/A (no new fallible logic).
- Public API surface: none.
- Style conformance: Use existing tokens (UI_TOKENS_CATALOG/design_tokens) and state rules from UI_STYLE_GUIDE (no hard-coded colors).

## Deliverables
- Code: `src/components/layer_list.rs`, `src/components/layer_inspector.rs` (markup hooks); `style/components/layer_list.css`, `style/components/gallery_rail.css` (new states); optional `style/components/activation_card.css` alignment.
- Tests: manual/visual acceptance; add ARIA assertions if feasible in existing tests.
- Docs: Note in CHANGELOG if user-visible; brief mention/update in UI_STYLE_GUIDE or UI_LAYOUT_SPEC if patterns change.

## Acceptance (verifier checklist)
- [ ] Selected layer shows both left accent rail and “Active” badge; hover/focus distinct from selected (keyboard focus ring visible) per UI_STYLE_GUIDE state rules.
- [ ] Trace tabs show clear active vs hover vs idle styling; `aria-selected` present on active tab; focus ring visible on keyboard navigation.
- [ ] Disabled/inactive controls remain legible; hover states do not mimic selected state; contrast meets Style Guide.
- [ ] No new console warnings/errors while interacting with layer/trace UI.

## Tasks
- [ ] Update layer list markup to render Active badge and apply left-rail indicator on selected layer.
- [ ] Add/adjust CSS for layer selection, hover, and focus (rail, elevation, badge styling) using tokenized colors/radii/shadows.
- [ ] Style trace pills for active/hover/focus/ghost; add `aria-selected` wiring in LayerInspector tabs; ensure focus-visible ring.
- [ ] Align activation card selection/focus tokens with new outline/rail values (optional if already consistent).
- [ ] Update docs/CHANGELOG (and UI_STYLE_GUIDE/UI_LAYOUT_SPEC if patterns change) if UX-facing change is notable.

## Subtasks (procedural)
68a — Layer row markup & badge
- In `src/components/layer_list.rs`, wrap the layer title row so it can render a small “Active” chip when `is_selected`; reuse rail chip styles (or add a `layer-badge--active` class). Place the badge adjacent to the layer name.
- Add a container class or data attribute on the selected row to support a left rail pseudo-element (e.g., `data-state="active"`). Do not change selection logic (still `selected_layer_id`).
- Ensure `aria-selected` stays on the row; keep the title button’s `aria-pressed` in sync.

68b — Layer row CSS (rail, hover, focus)
- In `style/components/layer_list.css`, define a left accent rail for the active row via pseudo-element (4–6px, `--pfse-accent-primary`), add slight elevation, and adjust padding so content aligns after the rail.
- Add hover and focus-visible states that do NOT mimic selected: hover = light tint; focus-visible = tokenized ring (`--pfse-focus-ring-color`/`--pfse-focus-ring-width`). Selected must remain the strongest with rail + border/outline.
- Add styling for the “Active” badge (pill) using tokens; ensure contrast on dark theme and accessibility overlays.

68c — Trace tabs markup & ARIA
- In `src/components/layer_inspector.rs`, add `aria-selected={is_active}` to trace tab buttons (they already have `role="tab"` and `aria-pressed`).
- Add a stable class for active tabs (e.g., `layer-pill--active layer-pill--solid`) and keep a ghost class for the “+ Add trace” pill.
- Keep keyboard handling: selection via click remains; focus-visible must be visible via CSS (no logic change).

68d — Trace tabs CSS states
- In `style/components/layer_list.css` (or a new trace-specific block), define active/hover/idle/focus-visible states for `.layer-pill`, `.layer-pill--active`, `.layer-pill--ghost` using tokens only. Active: stronger background + border-color accent + semibold text; hover: lighter tint; focus-visible: ring using focus token.
- Ensure disabled buttons (if present) use reduced opacity and dashed border; avoid matching the active tint.

68e — Activation card alignment (optional but recommended)
- In `style/components/activation_card.css`, align `.cell--selected` and `.cell--focused` to the same outline/rail thickness and accent token used above; keep focus ring distinct from selected.
- Verify activation tiles still meet contrast; adjust box-shadow/outline to token values.

68f — Docs, tests, and acceptance checks
- Update `CHANGELOG.md` (Unreleased) with a one-line note about explicit sidebar active/focus states.
- If patterns change materially, add a short note to `docs/UI_STYLE_GUIDE.md` or `docs/UI_LAYOUT_SPEC.md` describing the new rail/badge/trace tab states.
- Add or adjust tests (if feasible) to assert `aria-selected` on active trace tab and `aria-selected` on layer rows; otherwise, plan manual checks.
- Run `cargo check` and `cargo test`; capture status in Quality gates section.

## Tests
- Unit: none planned (CSS/markup only).
- Integration/WASM (if feasible): add ARIA/selection assertions for layer list and trace tabs.
- Benches: none.

## Edge cases
- Layer deletion or reorder keeps selection rail/badge on the new current layer (clamped selection).
- Trace deletion/reorder keeps active tab styling on the clamped current trace.

## Quality gates (to be filled before merge)
- Build: cargo check — TODO
- Examples (only when touched): cargo check --examples — TODO
- Tests: cargo test — TODO
- Lint: clippy new warnings? — TODO

## Risks & mitigations
- Low contrast or overbearing accents → verify tokens against dark theme and accessibility overlays; keep focus ring distinct from selection rail.
- CSS regression on other rail cards → isolate selectors to layer/trace classes and test hover/focus manually.

## Rollback / roll‑forward
- Rollback: revert layer list/trace pill markup and CSS files to prior state.
- Roll‑forward: tune token values (rail width, badge color) in CSS if contrast/readability issues are found.

## Docs impact
- README.md — none
- UI_STYLE_GUIDE.md — add note on layer/trace active/focus styling if changed
- CHANGELOG.md — Unreleased: “Sidebar layers/traces now show explicit active/focus states.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
