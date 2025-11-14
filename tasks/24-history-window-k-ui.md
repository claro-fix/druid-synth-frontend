# 24 — History window K UI
Status: completed
Milestone: R1 (iteration loop)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 24; src/components/history_strip.rs; src/settings.rs
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — history shortcuts; tasks/completed/24-settings-panel-ui.md — K control and validation
Depends on: 23-history-ring-core, 24-settings-panel-ui

Branch: 24-history-window-k-ui
Task file: tasks/24-history-window-k-ui.md
Outcome file (on completion): task-outcomes/24-history-window-k-ui.md
Next:
- (done) Wire the ring buffer to the History strip with a visible K window and controls

## Purpose
Make the number of visible history thumbnails configurable (K) and wire the selection/navigation UI.

## Scope
- In-scope:
  - Read K from settings; render subset from ring buffer
  - Prev/Next buttons and keyboard shortcuts integrate with selection cursor
  - A11y focus management for thumbnail items
- Out-of-scope:
  - Drag-to-reorder

## Assumptions & constraints
- Assumption: Ring buffer exposes get_visible(K) and selection index
- Constraint: K ≥ 1; clamp to capacity

## Invariants & contracts
- Determinism: Visible window selection rules stable
- Performance budget: O(K) render; diff-friendly keys
- Public API surface: none

## Deliverables
- Code: History strip rendering window and controls
- Tests: wasm for rendering K items and navigation
- Docs: README History

## Acceptance (verifier checklist)
- [x] Exactly K items render when history length ≥ K; fewer when smaller
- [x] Prev/Next update selection and focus without jitter
- [x] Keyboard shortcuts (Alt+[ / Alt+]) work when strip focused

## Tasks
- [ ] Read settings K and clamp
- [ ] Wire strip to ring buffer slice
- [ ] Implement navigation controls and focus handling
- [ ] Tests (wasm)
- [ ] Docs

## Tests
- Integration/WASM: `renders_k_items_and_navigates`

## Edge cases
- K > capacity: clamp and show hint in Settings

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? no (existing minor warnings unchanged)

## Risks & mitigations
- Focus loss during updates: keep focus on selected item

## Rollback / roll‑forward
- Rollback: fix K to default; keep ring buffer
- Roll‑forward: add mouse wheel navigation

## Docs impact
- README.md — History window K
- CHANGELOG.md — Unreleased: “Configurable History window (K)”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Prev/Next and focus behavior.
- Task 24 — Settings Panel UI: K control and validation that drive the windowing.
