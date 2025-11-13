# 11 — Gallery grid and states
Status: planned
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 11; src/pages/gallery.rs; src/components/{activations_grid.rs,thumbnail.rs}
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — region anchors and focus patterns; tasks/completed/24-settings-panel-ui.md — settings conventions used in Gallery toggles
Depends on: 02-initial-routing-and-shell, 03-preset-loading

Branch: 11-gallery-grid-and-states
Task file: tasks/11-gallery-grid-and-states.md
Outcome file (on completion): task-outcomes/11-gallery-grid-and-states.md
Next:
- Render a responsive grid of presets with selection state and empty/loading states

## Purpose
Provide a responsive Gallery page that lists available presets, shows selection, and handles empty or loading states deterministically.

## Scope
- In-scope:
  - Responsive grid with consistent thumbnail sizes
  - Selected item highlighting and keyboard focusability
  - Empty state message and loading skeletons
- Out-of-scope:
  - Infinite scroll; remote fetch (local only)

## Assumptions & constraints
- Assumption: Presets list provided via local data source
- Constraint: Deterministic sort (by name); no time-based ordering by default

## Invariants & contracts
- Determinism: Order stable by name; keys stable across reloads
- Performance budget: O(n) layout; thumbnails reused; no leaks
- Public API surface: none

## Deliverables
- Code: Gallery page grid with states and selection
- Tests: wasm selection/focus; rendering with empty/loading
- Docs: README Gallery section

## Acceptance (verifier checklist)
- [ ] Grid renders presets sorted by name
- [ ] Selection visible and keyboard reachable
- [ ] Empty and loading states render deterministically

## Tasks
- [ ] Build grid component; size thumbnails
- [ ] Wire selection state and keyboard navigation basics
- [ ] Add empty/loading views
- [ ] Tests (wasm): selection and states
- [ ] Docs: README

## Tests
- Integration/WASM:
  - `gallery_selects_item_by_click`
  - `gallery_keyboard_navigation`
  - `empty_and_loading_states`

## Edge cases
- No presets available: display helpful message and link to docs
- Very long names: ellipsize with title tooltip

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Layout thrash on resize: use CSS grid with minmax

## Rollback / roll‑forward
- Rollback: keep existing stub page
- Roll‑forward: add filters/sorting UI later

## Docs impact
- README.md — Gallery overview
- CHANGELOG.md — Unreleased: “Gallery grid with selection and states”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Region anchors and focus management patterns useful for Gallery selection and jumps.
- Task 24 — Settings Panel UI: Conventions for any Gallery-related toggles or persisted preferences.
