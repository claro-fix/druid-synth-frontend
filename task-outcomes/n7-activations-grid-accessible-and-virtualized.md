# N7 — Activations Grid Accessible & Virtualized — Outcome

Status: partial (code + tests integrated; docs updated)
Branch: n7-activations-grid-accessible-and-virtualized
Owner: claro-fix

## Summary
Completed the Activations Grid UI integration with accessible semantics and virtualization. Implemented ARIA-correct radiogroup for mode toggle, container `role="grid"` with total rowcount, cells with mode-specific roles and 1-based indices, keyboard interactions (Esc, Ctrl+A, arrows, Home/End, PageUp/PageDown), live regions, and spacer-based virtualization. Added WASM tests for basic grid ARIA, Esc/Ctrl+A behavior, and spacer presence. Updated a11y norm and checklist with grid semantics; inventory now reflects implemented grid.

## Changes
- `src/components/activations_grid.rs`: radiogroup for Binary/Counts, corrected `aria-rowcount` to total rows, maintained live regions and virtualization.
- `src/components/split_layout.rs`: mounted `<ActivationsGrid />` under PF Synth Parameters region with stable hooks.
- `tests_wasm/activations_grid_wasm.rs`: new wasm tests (basic ARIA, Esc/Ctrl+A, virtualization spacers).
- Docs: `docs/a11y/norm.md` extended; `docs/a11y/checklist.md` updated; `docs/a11y/inventory.md` updated to mark grid present.

## Tests
- WASM: 
  - `grid_renders_and_has_basic_aria`
  - `esc_clears_selection_and_ctrl_a_selects_visible`
  - `virtualization_spacers_present_for_large_grid`
- Native unit tests for virtualization helpers remain green.

## Quality Gates
- Build: cargo check — PASS
- Tests: cargo test (workspace) — PASS
- Lint: No new warnings introduced (stays at baseline allows).

## Determinism & A11y Notes
- No time-based or random labels; ARIA attributes derived from stable state.
- Virtualization indices and aria-rowcount/colcount deterministic by content size and constants.
- Live regions are polite and minimal.

## Risks / Mitigations
- Radiogroup keyboard handling is minimal (click and focus via tabindex). If richer keyboard interaction (arrow to switch) is desired, implement in a follow-up.
- Virtualization spacer detection in tests uses a style heuristic; can be strengthened by explicit data-testid on spacers.

## Follow-ups
- Optional: Enhance radiogroup keyboard support (Left/Right toggle).
- Optional: Add explicit `data-testid` for top/bottom spacers and aria-colcount on container.
- Optional: Expand wasm tests to force virtualization threshold by bumping resolution via state.
