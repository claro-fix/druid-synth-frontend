# 15 — History strip foundation
Status: complete
Milestone: R1 (iteration loop)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 15; src/components/history_strip.rs; src/render_orchestrator.rs
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — Alt+[ / Alt+] navigation; tasks/completed/24-settings-panel-ui.md — History K and max history controls
Depends on: 13-toast-host-and-notifications

Branch: 15-history-strip-foundation
Task file: tasks/15-history-strip-foundation.md
Outcome file (on completion): task-outcomes/15-history-strip-foundation.md
Next:
- None (delivered). Optional follow-ups: roving keyboard focus within strip; persist last selected id.

## Purpose
Provide a visual strip of recent renders to support fast iteration and comparison.

## Scope
- In-scope:
  - Thumbnail list with selection, hover, and click-to-activate
  - Configurable visible count K; deterministic ordering (newest last)
  - Basic navigation buttons (prev/next)
- Out-of-scope:
  - Persistence of history beyond memory cap (Task 16)

## Assumptions & constraints
- Assumption: Orchestrator exposes completed renders as objects with URLs/hashes
- Constraint: Deterministic eviction policy (FIFO when exceeding max)

## Invariants & contracts
- Determinism: Ordering and eviction rules fixed
- Performance budget: Thumb generation deferred to orchestrator
- Public API surface: none

## Deliverables
- Code: `history_strip.rs` and wiring
- Tests: wasm selection and navigation
- Docs: README History

## Acceptance (verifier checklist)
- [x] Thumbnails render in deterministic order
- [x] Selection is visible and updates main canvas
- [x] Prev/Next navigate within bounds without panics

## Tasks
- [x] Build strip component
- [x] Wire to orchestrator snapshots
- [x] Add navigation and selection behavior
- [x] Tests (wasm)
- [x] Docs

## Tests
- Integration/WASM: `history_select_and_navigate`

## Edge cases
- Empty history: disabled controls; helpful hint

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? no (none observed locally)

## Risks & mitigations
- Large memory use: keep only URLs and metadata; no blobs retained unnecessarily

## Rollback / roll‑forward
- Rollback: hide strip; keep orchestrator data structure
- Roll‑forward: keyboard shortcuts and ring buffer

## Docs impact
- README.md — History strip
- CHANGELOG.md — Unreleased: “History strip foundation”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Prev/Next shortcuts and focus model for thumbnails.
- Task 24 — Settings Panel UI: History K and max history persistence and validation behaviours.
