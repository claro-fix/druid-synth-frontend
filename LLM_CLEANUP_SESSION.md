# LLM Cleanup Session — Deprecation/Removal Prompt

## Context
- Repository: pf-synth-preset-editor-webapp (frontend only). Do **not** touch backend server (`pf-synth-backend`) or other crates.
- Mission: remove deprecated/unused UI elements and dead components from the frontend codebase. Prefer deleting unused code/props/styles over leaving stubs.
- Determinism + contracts: keep existing rendering/persistence contracts intact (see `AGENTS.md`). No new features; only removals and tidy-ups.

## Must-read before editing
- `AGENTS.md` and `TASK_OPENING_CLOSING_WORKFLOW.md` for process/quality gates.
- Relevant task file (e.g., `tasks/<id>.md`) to confirm the removal list and “Next” steps.
- UI specs as needed: `docs/UI_LAYOUT_SPEC.md`, `docs/UI_STYLE_GUIDE.md`.

## Scope & constraints
- In-scope: Yew/WASM frontend under `src/`, component styles under `style/`, related docs in this crate.
- Out-of-scope: backend crate, shared crate, persistence shape changes, new features, or unrelated refactors.
- Keep data-testids/ARIA intact for surviving elements; remove only the ones tied to deleted UI.
- Favor deletion over leaving commented code. Remove unused imports, props, styles, and tests tied to the deprecated items.

## Workflow (each removal pass)
1) Identify target(s) to remove (UI components, props, styles, tests). Note the files/paths.
2) Delete the code and styles; clean imports/usages. Avoid breaking remaining flows.
3) Update docs/specs if they reference the removed elements.
4) Run formatting then tests: `cargo fmt`, `cargo check`, `cargo test -p pf-synth-preset-editor` (frontend crate). Capture outcomes.
5) Record the pass (see Reporting) with explicit list of removed items and any test coverage impacted.

## Reporting template (append per pass)
- Pass N:
	- Removed: <components/props/styles/docs>
	- Files touched: <paths>
	- Tests removed/updated: <list or “none”>
	- Commands run: cargo fmt / cargo check / cargo test -p pf-synth-preset-editor (results)
	- Notes/risks: <short>

## Guardrails
- Do not alter backend/shared crates. Do not change persistence keys/contracts.
- Keep behavior deterministic; no new animations or randomness.
- Preserve existing functional surfaces; only delete what’s listed as deprecated.
- If encountering unexpected existing changes, stop and ask for guidance before overwriting.

## Exit criteria
- All specified deprecated elements removed (code + styles + docs).
- Unused imports/props eliminated; no dead CSS selectors left.
- Quality gates pass; reporting section updated for each pass.
