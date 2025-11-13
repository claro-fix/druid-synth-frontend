# 18 — Export metadata and DPI
Status: planned
Milestone: R1 (export polish)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 18; src/export.rs; README.md (Export)
See also (completed): tasks/completed/24-settings-panel-ui.md — settings wiring conventions for export options
Depends on: 17-export-filename-resolver

Branch: 18-export-metadata-and-dpi
Task file: tasks/18-export-metadata-and-dpi.md
Outcome file (on completion): task-outcomes/18-export-metadata-and-dpi.md
Next:
- Add optional metadata embedding and DPI hinting for PNG exports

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
- [ ] PNG exports include the selected metadata fields
- [ ] DPI chunk present and correct per mapping
- [ ] No impact on rendered pixels or hash

## Tasks
- [ ] Implement metadata and DPI mapping
- [ ] Integrate into download path behind toggle(s)
- [ ] Tests (unit)
- [ ] Docs

## Tests
- Unit: `writes_text_chunks_and_phys`

## Edge cases
- Encoder lacks feature: gracefully no-op with toast

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Cross-viewer DPI inconsistencies: document clearly

## Rollback / roll‑forward
- Rollback: disable metadata/DPI options
- Roll‑forward: add more fields later

## Docs impact
- README.md — Export metadata and DPI
- CHANGELOG.md — Unreleased: “PNG export metadata and DPI hints”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: Toggle and settings wiring conventions for export-related options.
