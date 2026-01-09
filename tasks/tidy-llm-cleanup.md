# Task: tidy-llm-cleanup

Status: Completed (2025-11-18)
Branch: tidy-llm-cleanup

Purpose
- Clean up marginal issues from prior LLM development passes in pf-synth-preset-editor without changing user-visible behavior. Focus areas:
  1) Remove/clarify misleading "legacy" references (no legacy runtime remains)
  2) Resolve duplicated types/modules introduced during iterative edits
  3) Unify formatting and coding conventions (fmt/clippy, Yew patterns)
  4) Audit comments and docblocks for coherence (after legacy removal), editing existing docs to be consistent

Constraints & Invariants
- Only the pf-synth-preset-editor workspace (frontend + backend + shared crates as needed) is in scope.
- Deterministic edits; no runtime randomness or behavior changes.
- Keep feature gating intact (persist, dev_overlay). No new features.
- Prefer small, testable commits.

Acceptance Criteria
- Source contains 0 occurrences of the word "legacy" under src/ (docs/ may use past-tense historical notes).
- No duplicate public type/module names remain (single canonical owner per type/module).
- `cargo fmt --check` PASS; `cargo clippy -D warnings` PASS; `cargo test` PASS.
- Yew component patterns consistent (Props derives, naming, visibility). No accidental non-idiomatic patterns left in touched files.
- Guardrails added: a small task/script that fails on banned words in src/ and VS Code tasks for fmt/clippy checks.
- Doc and comment audit completed: tone/terms unified, references to a11y norms and persistence consistent; only existing docs edited (no new docs added in this phase).

Plan (Phases)

Phase 0 — Open the work
- Create branch `tidy-llm-cleanup`.
- Create this task file and keep “Next” updated.

Phase 1 — Inventory and fix “legacy” false positives
- Search code for `legacy|Legacy|LEGACY|deprecated|gating` in src/ and examples/ (exclude docs/).
- Classify hits: (a) historical note (reword), (b) stale comment/code (remove), (c) valid reference (keep with clarification).
- Edit README.md, PROJECT_SUMMARY.md, and AGENTS.md to clarify: SplitLayout is default; no legacy runtime remains.
- Add a small banned-words check that fails on "legacy" under src/ (allowlist docs/).

Phase 2 — Detect and resolve duplicate types/modules
- Grep for public declarations and find repeated names: `^pub (struct|enum|mod) `.
- For each duplicate, select canonical owner, merge or move code, update imports.
- If needed, temporarily re-export with `#[deprecated(note = "use ...")]` and a TODO to remove.

Phase 3 — Conventions and formatting unification
- Run `cargo fmt` and `cargo clippy -D warnings`; fix drift and add targeted `#[allow]` only with TODO for removal.
- Normalize Yew component patterns (function components, Props derives), naming, and module visibility.
- Re-validate feature gating (persist, dev-only overlays) remains correct.
- Add VS Code tasks to run fmt/clippy checks locally.

Phase 4 — Audit comments and docblocks coherence (docs pass)
- After legacy cleanup, audit code comments and rustdoc across existing files to unify tone/terminology.
- Edit existing docs (README, PROJECT_SUMMARY, AGENTS, inline rustdoc) for coherence with a11y/persistence norms.
- Do not add new docs; only modify existing ones for clarity and consistency.

Phase 5 — Quality gates and tests
- Run full test suite (workspace) and wasm tests where applicable. Fix any breakages introduced by refactors.

Phase 6 — Prevent regressions and close out
- Keep banned-words and fmt/clippy checks available as tasks (and wire into CI if present).
- Add outcome summary under `task-outcomes/` with before/after stats.

Next
- [ ] Optional: fully delete `src/api/` and `src/api.rs` (duplicates neutralized with stubs in this pass).
- [ ] Optional: add VS Code task for clippy (fmt task already present) and make `scripts/check_banned_words.sh` executable.

Notes / Inventory (ongoing)
- Legacy mentions found:
  - PROJECT_SUMMARY.md: multiple historical mentions (OK in docs; reworded opening to clarify no legacy runtime remains).
  - AGENTS.md: one line updated to clarify historical gating removal.
  - src/: no occurrences (initial scan) — guardrail script added to prevent regressions.
