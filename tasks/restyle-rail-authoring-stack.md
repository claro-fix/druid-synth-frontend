# restyle-rail-authoring-stack — Rail shells for authoring stack
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: PLAN.md → UI polish; AGENTS.md → SplitLayout shell defaults
Depends on: none

Branch: restyle-rail-authoring-stack
Task file: tasks/restyle-rail-authoring-stack.md
Outcome file (on completion): task-outcomes/restyle-rail-authoring-stack.md
Next:
- Migrate LayerList to rail header/sections with padded body and contained controls.
- Add rail-section grouping to embedded PF Synth Controls and Layer Inspector inside Active Layer rail.
- Convert Evolyarn panel shell to rail-card + sections; align control grid to rail rhythm.
- Add small rail form helper (if needed) to prevent input spill/overflow.

## Purpose
Bring the Creator/Info authoring stack (Layers, Active Layer, Evolyarn) into the new rail-card aesthetic so controls sit inside clear borders with consistent padding, focus treatment, and button hierarchy, eliminating the current overflow/bleed seen in the layer list and legacy panels.

## Scope
- In-scope: LayerList chrome/layout, PF Synth Controls (embedded mode) section spacing, Layer Inspector (embedded) section spacing, Evolyarn panel shell; minor CSS helpers in gallery_rail.css or a small rail form helper.
- Out-of-scope: underlying PF synth logic, activations math, render orchestration, export cluster, persistence schema changes.

## Assumptions & constraints
- Assumption: gallery_rail.css remains the source of rail tokens; reuse existing variables (spacing, radius, focus ring).
- Assumption: data-testids/aria labels in LayerList, PF Synth Controls, Layer Inspector remain required for tests.
- Constraint: Do not regress focus-visible outlines; keep layout deterministic and responsive.

## Invariants & contracts
- Determinism: UI layout must not depend on time/random; state persists via existing handles only.
- Performance budget: No additional async or heavy computation; CSS-only or markup grouping changes.
- Error handling: Preserve existing empty-state renders for missing stores.
- Public API surface: None; component props unchanged.

## Deliverables
- Code: `src/components/layer_list.rs`, `src/components/pf_synth_controls_panel.rs`, `src/components/layer_inspector.rs`, `src/components/evolyarn_panel.rs`, `src/components/split_layout.rs` (wiring only), `style/components/gallery_rail.css` (and/or new helper in `style/components` or `style/utilities`).
- Tests: reuse existing UI tests; add/adjust only if structure changes require new data-testids.
- Docs: none expected (UI polish only).

## Acceptance (verifier checklist)
- [ ] Layers rail shows title + Add layer button inside a rail header; list/echo controls padded within rail-section; no input overflow beyond card width.
- [ ] Active Layer rail content (PF Synth Controls + Layer Inspector embedded) renders with rail-section grouping and padding; headings aligned to rail rhythm.
- [ ] Evolyarn panel uses rail-card framing with consistent padding and spacing; no legacy panel chrome remains for that block.
- [ ] Focus-visible rings still appear on interactive elements (buttons/inputs) within these rails.

## Tasks
- [ ] LayerList: wrap in rail header (title + Add) and rail-section for list/body; constrain control grid to prevent overflow (`src/components/layer_list.rs`).
- [ ] PF Synth Controls (embedded): add rail-section wrappers around Args/Activations/Theta sections (`src/components/pf_synth_controls_panel.rs`).
- [ ] Layer Inspector (embedded): add rail-section wrappers for Args/Traces/Style/Placement/Effect rail (`src/components/layer_inspector.rs`).
- [ ] Evolyarn panel: convert outer shell to rail-card + rail-header; group controls in rail-section(s); ensure spacing tokens align (`src/components/evolyarn_panel.rs`).
- [ ] Add/adjust rail form helper if needed (compact grid/padding) in `style/components/gallery_rail.css` (or a new helper file) to keep inputs within card bounds.
- [ ] Ensure SplitLayout still composes rails correctly (Creator/Info panes) without duplicate padding (`src/components/split_layout.rs`).
- [ ] Run fmt/check; spot-check UI visually.

## Tests
- Unit: none expected (layout-only).
- Integration/WASM (if needed): reuse existing data-testids; add new ones only if structure changes demand.
- Benches: n/a.

## Edge cases
- Missing canvas store → fallback rail-card still displays message without overflow.
- Long layer names or many layers → list scrolls within padded rail-section without clipping.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples: cargo check --examples — n/a unless touched
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Over-constraining widths may break responsive layouts → use minmax grid and existing spacing tokens.
- Risk: Changing markup could break tests/data-testids → retain IDs/aria-labels; update tests only if necessary.

## Rollback / roll-forward
- Rollback: revert rail markup/CSS changes in the listed files to previous panel structure.
- Roll-forward: add per-section padding tweaks if minor spacing regressions remain.

## Docs impact
- README.md — none
- Specs — none
- CHANGELOG.md — none (UI polish)

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests green (or unchanged) and data-testids preserved/updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or follow-ups filed
- [ ] `cargo test` completes within 3 minutes; <2 ignored
