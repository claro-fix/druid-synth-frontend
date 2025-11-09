# Outcome: 03 — CSS Design Tokens

Date: 2025-11-08
Branch: 03-css-tokens-design-tokens
Status: complete

## Summary
Introduced a design tokens stylesheet providing dark and light theme variable sets to enable consistent theming and future component styling. Wired the tokens into the app and defaulted the page to dark theme.

## Changes
- Added `style/design_tokens.css` with variables for colors, spacing, radii, and font stacks under `.theme-dark` and `.theme-light`.
- Linked tokens in `index.html` before `style.css` and set `<body class="theme-dark">` to activate dark theme by default.
- README updated with a Design Tokens section (how to switch themes, usage guidance).
- CHANGELOG updated under Unreleased.
- Added `tests/design_tokens.rs` (wasm-bindgen-test) asserting that a token-backed class (`.pfse-panel`) resolves to a background color when the dark theme is applied.

## Rationale
Centralizing theme values as CSS variables supports deterministic visuals, easy theme switching, and consistent styling across components. Linking it early unblocks tasks 04+ to reference variables rather than hard-coded values.

## Acceptance Met
- Tokens file exists and loads without console/lint errors.
- App references tokens (README guidance) and default theme applied.
- Test ensures at least one token resolves in the DOM.
- Build and tests pass.

## Files Touched
- `style/design_tokens.css`
- `index.html`
- `README.md`
- `CHANGELOG.md`
- `tests/design_tokens.rs`

## Notes & Next
- Begin applying tokens in `style.css` and component classes (Task 04: base and components) to see immediate UI changes.
- Consider adding a runtime theme toggle later (settings/persistence) when task 05 arrives.
