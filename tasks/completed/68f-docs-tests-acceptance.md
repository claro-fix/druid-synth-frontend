# 68f — Docs, tests, and acceptance
Purpose: Document the UX change and verify ARIA/state behavior.

Steps
- Update CHANGELOG.md (Unreleased) with a one-line note about explicit sidebar active/focus states.
- If patterns change materially, add a brief note to docs/UI_STYLE_GUIDE.md or docs/UI_LAYOUT_SPEC.md describing rail/badge/trace tab states and their token reliance (cite design_tokens.css / UI_TOKENS_CATALOG).
- Add or adjust tests (if feasible) to assert aria-selected on active trace tab and aria-selected on layer rows; otherwise plan manual checks and list them in task notes.
- Run cargo check and cargo test; record results in the Quality gates section of the epic task file.

Acceptance
- Docs reflect the UX change; tests/notes cover ARIA expectations and token use.
- Build/tests recorded; no new warnings/errors related to this work.
