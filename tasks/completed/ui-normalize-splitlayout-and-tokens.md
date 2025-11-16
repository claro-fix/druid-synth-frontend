# Task: UI Normalize — SplitLayout, Tokens, Accessibility

Status: completed
Branch: ui-normalize-splitlayout-and-tokens
Owner: claro-fix; implemented by agentic llm
Created: 2025-11-14

## Goal
Normalize the Yew app to the new Style/Layout specs with a tight scope:
- Token-first visuals across the entire pf-synth-preset-editor crate (Rust + CSS), removing hard-coded colors/sizes.
- Shell layout only: deterministic three-column SplitLayout with focusable/keyboard gutter and left-width clamps; right pane overflow rules.

Out-of-scope for this task: canvas/zoom/history behavior, accessibility/ARIA/live regions, overlays, or any non-shell feature changes.

## Scope (in-scope / out-of-scope)
- In: Full token sweep across Rust UI code and all CSS in this crate; SplitLayout shell grid/gutter; toolbar/control sizing to tokenized values; introduce/align `style/splitlayout.css` as needed.
- Out: Canvas/history logic; accessibility and overlays; orchestrator or rendering semantics; non-shell feature additions.

## Alignment sources (must stay in sync)
- docs/UI_LAYOUT_SPEC.md — layout & interactions (normative)
- docs/UI_STYLE_GUIDE.md — tokens, spacing, states (normative)
- style/design_tokens.css — authoritative token values (binding)
- docs/UI_TOKENS_CATALOG.md — canonical literal token list (binding, mirrors CSS)

Alignment protocol
- Prior to edits, map usages to tokens from `style/design_tokens.css`; prefer existing tokens over introducing new ones.
- If a new token is deemed necessary for shell/spacing/toolbar, add it to `design_tokens.css` and mirror it in `docs/UI_TOKENS_CATALOG.md` with rationale referencing spec sections (L1/L2, SG-A4/A5/A6).
- Keep `docs/UI_LAYOUT_SPEC.md` references limited to L1/L2 (Shell + SplitLayout columns) in this task. Defer I-sections (interactions) to future tasks.
- Note any deltas in this task file under Notes and update the docs in the same commit when tokens are added/renamed.

## Phases
1) Token sweep (crate-wide)
- Inventory and replace hard-coded colors, border radii, spacing, control heights with tokens from `design_tokens.css`.
- Cover inline styles in Rust components and all files under `style/`.

2) Shell (SplitLayout) normalization
- Implement/verify three-column grid, with left width clamp [min 280–320 px; max 45–50%] and right `min-width:0`.
- Gutter: focusable, keyboard-friendly resize (Arrow≈12px, Shift≈24px, Home=min, End=max), and visible focus ring using tokens.
- Ensure no double scrollbars; right content scrolls naturally; left panel scrolls independently.

3) Toolbar/control sizing (tokenized)
- Enforce tokenized control heights (32–40 px) and spacing rhythm (8/12/16/24 px via spacing tokens) in the top toolbar and shell-level controls.

4) Docs sync (token/shell only)
- If any new shell tokens are needed, update `design_tokens.css` and mirror `docs/UI_TOKENS_CATALOG.md` with rationale; keep this task file Notes/Next current.

## Acceptance criteria
- No hard-coded hex/px outside tokens in shell-related styles (Rust inline styles and CSS).
- SplitLayout: left width clamps in range; right pane has `min-width:0`; no double scrollbars.
- Gutter is focusable and keyboard-resizable with visible focus ring using tokens.
- Toolbar and shell controls use tokenized sizes/gaps; panels use a single border and tokenized padding.
- Build is clean (`cargo check`), and UI compiles; minimal smoke via trunk is acceptable.

## Risks / mitigations
- Risk: CSS regressions. Mitigation: incremental changes; manual smoke via trunk; add minimal tests.
- Risk: Keyboard conflicts. Mitigation: scope key handlers and document.

## Notes
- Min left width: prefer 320 px default; allow clamp ≥ 280 px.
- Use tokens for gaps/paddings: spacing-3 (12 px) and spacing-4 (16 px) as defaults.
- No accessibility, overlays, canvas, or history changes in this task; defer to future tasks.

## Next
Done. See outcome: `task-outcomes/ui-normalize-splitlayout-and-tokens.md`.
