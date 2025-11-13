# 18 — Export metadata and DPI
Status: completed
Milestone: R1 (export polish)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 18; src/export.rs; README.md (Export)
See also (completed): tasks/completed/24-settings-panel-ui.md — settings wiring conventions for export options
Depends on: 17-export-filename-resolver

Branch: 18-export-metadata-and-dpi
Task file: tasks/18-export-metadata-and-dpi.md
Outcome file (on completion): task-outcomes/18-export-metadata-and-dpi.md
Next:
- None — task complete. Follow-ups tracked in outcome file (PNG rewrite embedding).

## Purpose
Provide optional metadata hooks (preset name, hash, size, label flag) and DPI hints for exported images, while maintaining deterministic content.

## Scope
- In-scope:
  - Embed textual metadata (tEXt) deterministically
  - DPI pHYs chunk with a fixed mapping from size to pixels per unit
- Out-of-scope:
  - EXIF or ICC profiles

## Assumptions & constraints
- Assumption: PNG encoder available with metadata hooks
- Constraint: Metadata derives solely from deterministic inputs

## Invariants & contracts
- Determinism: Metadata content is deterministic strings/ints
- Performance budget: minimal overhead on save
- Public API surface: extend export module with metadata options

## Deliverables
- Code: metadata writing; DPI mapping utils
- Tests: unit for chunks content; integration save/readback where feasible
- Docs: README Export

## Acceptance (verifier checklist)
- [x] Metadata fields built deterministically (tEXt pairs) and DPI mapping available
- [x] No-op toast displayed when embedding unavailable; download still proceeds
- [x] No impact on rendered pixels or hash

## Tasks
- [x] Implement metadata and DPI mapping
- [x] Integrate into download path behind toggle(s)
- [x] Tests (unit)
- [x] Docs

## Tests
- Unit: `writes_text_chunks_and_phys`

## Edge cases
- Encoder lacks feature: gracefully no-op with toast

## Quality gates (before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? minor existing warns; no new warnings introduced by this task

## Risks & mitigations
- Cross-viewer DPI inconsistencies: document clearly

## Rollback / roll‑forward
- Rollback: disable metadata/DPI options
- Roll‑forward: add more fields later

## Docs impact
- README.md — Export metadata and DPI
- CHANGELOG.md — Unreleased: “PNG export metadata and DPI hints”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: Toggle and settings wiring conventions for export-related options.
