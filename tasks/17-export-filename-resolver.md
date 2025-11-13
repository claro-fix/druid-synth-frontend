# 17 — Export filename resolver
Status: planned
Milestone: R1 (export determinism)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 17; src/export.rs; src/settings.rs; README.md (Determinism)
See also (completed): tasks/completed/24-settings-panel-ui.md — export filename pattern hint and deterministic defaults
Depends on: 10-easel-render-controls, 24-settings-panel-ui

Branch: 17-export-filename-resolver
Task file: tasks/17-export-filename-resolver.md
Outcome file (on completion): task-outcomes/17-export-filename-resolver.md
Next:
- Implement deterministic filename resolver with pattern support and hints

## Purpose
Provide a deterministic filename resolver for exports using a pattern language with explicit non-deterministic placeholders flagged in UI.

## Scope
- In-scope:
  - Resolver function that takes preset name, include_label flag, and pattern
  - Supported placeholders: {preset}, {size}, {label?}, {hash}
  - Non-deterministic placeholders allowed but warned: {date}, {time}
- Out-of-scope:
  - Directory selection or OS dialogs

## Assumptions & constraints
- Assumption: Hash is stable for identical render inputs
- Constraint: Defaults avoid {date}/{time}; SettingsPanel surfaces hint

## Invariants & contracts
- Determinism: Default pattern uses only deterministic tokens
- Performance budget: trivial string formatting
- Public API surface: `resolve_filename(pattern, inputs) -> String`

## Deliverables
- Code: resolver module and integration with download
- Tests: unit for token expansion and warnings; wasm hint rendering
- Docs: README determinism section

## Acceptance (verifier checklist)
- [ ] Default pattern yields deterministic filename
- [ ] Using {date}/{time} triggers inline hint in Settings Panel
- [ ] Download uses resolver output exactly

## Tasks
- [ ] Implement `export.rs` resolver
- [ ] Wire into Easel download path
- [ ] Settings hint integration already present
- [ ] Tests (unit + wasm)
- [ ] Docs

## Tests
- Unit: `resolves_tokens_and_flags_deterministically`
- Integration/WASM: `export_hint_shows_for_nondeterministic_tokens`

## Edge cases
- Unknown tokens: leave as literal; no panic

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Users expect date/time: provide clear hint and defaults

## Rollback / roll‑forward
- Rollback: fallback to preset-name-only download
- Roll‑forward: add directories and counters

## Docs impact
- README.md — Deterministic exports
- CHANGELOG.md — Unreleased: “Export filename resolver with deterministic defaults”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: Non-deterministic token hinting ({date}/{time}) and default patterns.
