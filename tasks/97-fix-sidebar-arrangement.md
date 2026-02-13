# 97-fix-sidebar-arrangement — Source Channels layout: 2x3 → 3x2 (UI only)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Related: tasks/TASK_TEMPLATE.md → format; AGENTS.md → UI/layout rules
Depends on: none

Branch: 97-fix-sidebar-arrangement
Task file: tasks/97-fix-sidebar-arrangement.md
Outcome file (on completion): task-outcomes/97-fix-sidebar-arrangement.md
Next:
- Implement minimal code patches to switch layout from 2×3 → 3×2 (non-functional change).
- Tweak styles so three cells fit per row without altering visuals or tokens.
- Run build & tests, then manual WASM preview verification.

## Purpose
Convert the Synthesizer "Source Channels" UI layout from a 2 columns × 3 rows (2×3) presentation to a 3 columns × 2 rows (3×2) presentation. This is an interface-only change: no behaviour, persistence, or API changes are allowed.

## Scope
- In-scope: small edits to UI rendering code, ARIA metadata values (row/col), and component styles only. Specifically: `src/components/activation_card.rs`, `src/components/activations_grid.rs`, `style/components/activation_card.css`, and `style/components/activations.css` (and a utility in `style/utilities/grid.css` if helpful).
- Out-of-scope: any runtime logic changes to activation semantics, persistence keys, render payloads, or backend code.

## Assumptions & constraints
- No functional behaviour changes — all event handlers, state updates, and persistence calls must remain exactly as-is.
- Keyboard navigation and ARIA roles must continue to work and map to the new visual layout.
- Minimal, token-first CSS changes only; prefer adjusting `min-width`/gaps or a new `.grid-3` helper token over introducing new hard-coded values.

## Invariants & contracts
- Determinism: UI change must not affect any render or hashing behavior.
- Accessibility: `role`, `aria-rowindex`, and `aria-colindex` must remain accurate (1-based) for assistive tech.
- Test hooks: Keep existing `data-testid` keys except where explicitly requested (see below).

## Discovery / Touchpoints (from repo scan)
- `src/components/activation_card.rs` — renders the pill elements and currently includes `data-testid={format!("activation-pill-index-{}", props.header_index)}` and `activation-pill--meta`. Requirement: omit the `activation-pill-index-2` test id while keeping the meta pill unchanged.
- `src/components/activations_grid.rs` — currently uses an inline `grid_css` of `repeat(2, minmax(160px, 1fr))`, `rows_per_page = 3`, `page_size = 6`, and hard-coded navigation offsets (several uses of `6usize`). Key edits:
  - Update `grid_css` to `repeat(3, minmax(120px, 1fr))` (or move to `.grid-3`), set `rows_per_page = 2`, `columns = 3`, and keep `page_size = rows_per_page * columns` (6).
  - Replace hard-coded 6s in keyboard navigation (ArrowUp/Down/PageUp/PageDown logic) with derived values (`columns` / `page_size`).
  - Ensure ARIA `rowindex` and `colindex` math uses the new `columns` value.
- `style/components/activation_card.css` — contains `.activation-card--grid`, `.activation-pill`, `.activation-pill--meta`, and `.activation-actions-row`. Touches: decrease pill min-widths and/or input `min-width` so three cards per row fit comfortably.
- `style/components/activations.css` — contains `.cell` and related grid/card styling; ensure any `min-width`/grid rules don't block three-across layouts.
- `style/utilities/grid.css` — consider adding a `.grid-3` helper (`grid-template-columns: repeat(3, minmax(120px, 1fr));`) rather than leaving layout as inline style.
- `src/components/activation_grid_viewport.rs` and `src/components/activations_grid_helpers.rs` — verify row/col ARIA and helper math still valid after columns change.
- Tests: no explicit `activation-pill-index-2` references were found in tests, but run full `cargo test` and wasm previews to be safe.

## Deliverables
- Patch `src/components/activation_card.rs` to conditionally omit `data-testid` for header index 2 (leave visual label present).
- Patch `src/components/activations_grid.rs` to use `columns = 3`, `rows_per_page = 2`, `page_size = columns * rows_per_page`, and replace hard-coded navigation constants.
- CSS edits: adjust `.activation-pill`, `.activation-pill--meta`, `.activation-value-input` min-widths and gap to support three-per-row; optionally add `.grid-3` in `style/utilities/grid.css` and migrate inline `grid_css` to that class.
- Run `cargo fmt`, `cargo check`, and `cargo test -p pf-synth-preset-editor`.
- Manual WASM preview to confirm visual layout and keyboard/ARIA parity.

## Acceptance (verifier checklist)
- [ ] Visual: Source Channels render as 3 columns × 2 rows on the same page size previously used for 2×3 (no overlap or overflow).
- [ ] Behaviour: All clicks, keyboard navigation, inc/dec/mute operations behave identically.
- [ ] Accessibility: `aria-rowindex` / `aria-colindex` reflect the new grid mapping and are still 1-based.
- [ ] Tests: `cargo check` and `cargo test` pass (no changes expected to unit tests); no failing wasm sanity checks.
- [ ] Test hooks: `activation-pill-index-2` is omitted; `activation-pill--meta` remains present and unchanged.

## Tasks (implementation steps)
1. Add a conditional around the index pill test-id in `src/components/activation_card.rs` so that when `props.header_index == 2` the `data-testid` attribute is not emitted (visual element still rendered).
2. Update `src/components/activations_grid.rs`:
   - Replace inline `grid_css` with either a `.grid-3` utility or a 3-column `minmax(...)` string.
   - Change `rows_per_page` → `2`, `columns` → `3`, `page_size = columns * rows_per_page` (keeps page_size = 6).
   - Replace all hard-coded uses of `6usize` (ArrowUp/Down jump amounts and scroll math) with `columns` or `page_size` variables.
   - Ensure row/col ARIA indices are computed as `(pos_in_visible / columns) + 1` and `(pos_in_visible % columns) + 1` respectively.
3. Adjust CSS in `style/components/activation_card.css` and `style/components/activations.css`:
   - Reduce `.activation-pill--meta` min-width (e.g., from 72px → 56–64px) and `.activation-pill` flex/grow rules so pills compress nicely.
   - Reduce input `.activation-value-input` min-width (e.g., 120px → 96px) or make it flexible via tokens.
   - Optionally add `.grid-3` in `style/utilities/grid.css` and remove the inline `grid_css` string from the component.
4. Run formatting & checks: `cargo fmt`, `cargo check`, `cargo test -p pf-synth-preset-editor`.
5. Manual verification: run `trunk serve`/WASM preview (or `cargo run -p pf-synth-backend` + local preview) and confirm layout + keyboard/ARIA.
6. If everything passes, create `task-outcomes/97-fix-sidebar-arrangement.md` summarizing the changes and mark task as ready-to-close.

## Tests
- Unit: none strictly required for this cosmetic change, but update or add a small unit test for ARIA index calculation if helpful in `activations_grid_helpers.rs`.
- Integration/WASM: manual visual smoke check; consider a tiny wasm test asserting that the DOM contains three grid items in the first row for a canonical dataset.

## Edge cases
- Very narrow container widths: layout should gracefully wrap per existing responsive rules; ensure the `@media (max-width:640px)` fallbacks in `activation_card.css` still produce usable controls.
- Screen readers: ensure that removing the `activation-pill-index-2` test id does not remove any accessible name or label for that cell.

## Quality gates
- Build: `cargo check --quiet` — PASS
- Tests: `cargo test` — PASS
- Visual: manual WASM preview — PASS

## Risks & mitigations
- Risk: keyboard navigation math still references the old 2-column layout and causes unexpected jumps — mitigate by replacing all hard-coded `6`/`2` occurrences with named `columns`/`rows_per_page` variables and adding a small unit test for navigation offsets.
- Risk: CSS minimum widths prevent three cards fitting on smaller panels — mitigate by reducing min-widths using tokens and adding a `.grid-3` helper with `minmax(120px, 1fr)`.

## Rollback / roll-forward
- Rollback: revert the three edited files and run `cargo test` to restore prior layout.
- Roll-forward: if additional spacing issues appear, follow up with a tiny CSS-only patch to adjust tokenized spacing or promote a module-scoped token into `style/design_tokens.css`.

## Docs impact
- Update README or CHANGELOG with a single-line note under Unreleased: "UI: Source Channels layout updated to 3×2 (non-functional)."

## Definition of Done
- [ ] All implementation tasks complete and green CI locally.
- [ ] Visual verification done in WASM preview.
- [ ] `task-outcomes/97-fix-sidebar-arrangement.md` created with summary and rationale.
