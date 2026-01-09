# 12 — SplitLayout shell
Status: completed
Milestone: R1 (UI shell)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 12; src/components/split_layout.rs; src/pages/{gallery,easel}.rs
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — region jump ids and anchors
Depends on: 02-initial-routing-and-shell

Branch: 12-split-layout-shell
Task file: tasks/12-split-layout-shell.md
Outcome file (on completion): task-outcomes/12-split-layout-shell.md
Next:
- Follow-up: Persist panel sizes (optional, feature-gated) and add keyboard resize tests.

## Purpose
Provide the application shell with a left panel and a main content area, establishing a consistent structure for settings and canvas.

## Scope
- In-scope:
  - SplitLayout component with resizable gutter
  - Left column hosts Settings/Navigation; right hosts main page content
  - Responsive behavior with min/max widths
- Out-of-scope:
  - Persisted panel sizes; advanced docking

## Assumptions & constraints
- Assumption: SplitLayout is mounted by default and replaces legacy shell
- Constraint: Keyboard accessibility for gutter resize via buttons or handles

## Invariants & contracts
- Determinism: Initial sizes and breakpoints are constants
- Performance budget: Lightweight; no heavy listeners when idle
- Public API surface: `SplitLayoutProps { left: Html, right: Html }`

## Deliverables
- Code: `SplitLayout` component and mounting on pages
- Tests: wasm smoke for layout and aria labels
- Docs: README shell section

## Acceptance (verifier checklist)
- [x] SplitLayout renders with accessible labels and resize handle
- [x] Left panel hosts settings/nav; right hosts content
- [x] Resizing within bounds updates layout without jitter

## Tasks
- [ ] Implement component; add a11y attributes
- [ ] Mount on pages; remove legacy gating
- [ ] Tests (wasm) for presence and roles
- [ ] Docs: README, CHANGELOG

## Tests
- Integration/WASM: `split_layout_renders_and_resizes`

## Edge cases
- Very narrow viewports: collapse left panel gracefully

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Resize performance: throttle and CSS-driven layout

## Rollback / roll‑forward
- Rollback: revert mount; keep old shell
- Roll‑forward: persist sizes later

## Docs impact
- README.md — Shell
- CHANGELOG.md — Unreleased: “SplitLayout shell as default”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Region jump ids and anchors that the shell should expose consistently.
