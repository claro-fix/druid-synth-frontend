# Typography & Fonts — PF Synth Preset Editor

This document describes how custom fonts are included and used in the app, what tokens exist today, what font files are present, and recommended conventions for adding and using fonts.

## How fonts are included today

- Trunk copies font asset folders into the build using `data-trunk` copy-dir links in `index.html`.
  - See the existing entries: [index.html](index.html#L34-L35)
- Fonts are made available to the browser with `@font-face` declarations in CSS.
  - `@font-face` declarations are centralized in `style/fonts.css` (EB Garamond variable + static fallbacks, and Imperial Script).
- App-wide font stacks are provided as CSS custom properties (tokens) in `style/design_tokens.css`.
  - Tokens present today:
    - `--pfse-font-sans` — system sans stack
    - `--pfse-font-mono` — monospace stack

## Files discovered (summary)

- Local font assets under `style/`:
  - `style/Imperial_Script/ImperialScript-Regular.ttf` (1 file)
  - `style/EB_Garamond/` contains:
    - 2 variable-font files: `EBGaramond-VariableFont_wght.ttf`, `EBGaramond-Italic-VariableFont_wght.ttf`
    - `static/` with these static TTFs: `EBGaramond-Regular.ttf`, `EBGaramond-Italic.ttf`, `EBGaramond-Medium.ttf`, `EBGaramond-MediumItalic.ttf`, `EBGaramond-SemiBold.ttf`, `EBGaramond-SemiBoldItalic.ttf`, `EBGaramond-Bold.ttf`, `EBGaramond-BoldItalic.ttf`, `EBGaramond-ExtraBold.ttf`, `EBGaramond-ExtraBoldItalic.ttf` (9 files)
  - Totals: Imperial Script = 1 file; EB Garamond = 11 files (2 variable + 9 static)

- CSS `@font-face` declarations found: multiple (now centralized in `style/fonts.css`: EB Garamond variable + static fallbacks; Imperial Script).

- Font families referenced in CSS (explicit):
  - `Imperial Script` (custom @font-face)
  - `Space Grotesk` (used as a fallback in activation_card.css, but not provided locally)
  - `monospace` / `var(--pfse-font-mono)` / `var(--pfse-font-sans)` (tokens or stacks)

- Weight usages observed in styles:
  - `font-weight: 600` used in multiple UI places (headings, pills)
  - Imperial Script @font-face declared at `font-weight: 400`
  - EB Garamond local files include variable fonts and multiple static weights (so a large range is available once declared)

## Gaps & immediate actions recommended

- EB Garamond assets are present but not yet declared with `@font-face`. Add declarations (prefer a single central CSS file for fonts).
- `Imperial Script`'s `@font-face` is declared inside a component CSS file. Move all `@font-face` rules to a single `style/fonts.css` (or `style/utilities/fonts.css`) for clarity and single-point management.
- There is no token for a serif family or a display family. Add tokens for these so components use tokens rather than hard-coded family names.
- `Space Grotesk` is referenced as a fallback but not provided; either include it (via `copy-dir` + `@font-face`) or remove it from stacks.

## Recommended tokens (add to `style/design_tokens.css`)

Add these tokens to centralize usage and make future swaps trivial:

```css
:root {
  /* Serif (content / editorial) */
  --pfse-font-serif: "EB Garamond", Georgia, "Times New Roman", serif;

  /* Display / brand (decorative) */
  --pfse-font-display: "Imperial Script", "Space Grotesk", system-ui, sans-serif;
}
```

Keep existing tokens `--pfse-font-sans` and `--pfse-font-mono` as-is.

## Example: central `@font-face` declarations (put in `style/fonts.css`)

```css
@font-face {
  font-family: "EB Garamond";
  src: url("../EB_Garamond/EBGaramond-VariableFont_wght.ttf") format("truetype");
  font-weight: 100 900;
  font-style: normal;
  font-display: swap;
}

@font-face {
  font-family: "EB Garamond";
  src: url("../EB_Garamond/EBGaramond-Italic-VariableFont_wght.ttf") format("truetype");
  font-weight: 100 900;
  font-style: italic;
  font-display: swap;
}

@font-face {
  font-family: "Imperial Script";
  src: url("../Imperial_Script/ImperialScript-Regular.ttf") format("truetype");
  font-weight: 400;
  font-style: normal;
  font-display: swap;
}
```

Notes:
- Use `font-display: swap` for UX (already used for Imperial Script).
- Prefer variable-font declarations when a variable file exists (single `@font-face` with `font-weight: 100 900`).
- If you prefer static files, declare one `@font-face` per weight/style.

## Usage examples (prefer tokens)

- Body (UI):
```css
body { font-family: var(--pfse-font-sans); }
```

- Monospace code / inputs:
```css
input, .monospace { font-family: var(--pfse-font-mono); }
```

- Serif editorial text:
```css
.article { font-family: var(--pfse-font-serif); font-weight: 400; }
```

- Decorative / small labels:
```css
.brand-label { font-family: var(--pfse-font-display); font-weight: 400; }
```

## Allowed styles & guidelines

- UI main text: use `--pfse-font-sans`, weights 400 (body) and 600 (emphasis/headings).
- Monospace: `--pfse-font-mono` only for code, inputs, and fixed-width data.
- Serif (EB Garamond): use for editorial content, larger headings, and places where richer typographic expressiveness is desired. Limit use of heavy weights to headings and emphasised elements.
- Display (Imperial Script): decorative only — do not use for long passages or UI elements that require high legibility.
- Avoid mixing multiple decorative fonts in a single control. Always include sensible fallback stacks.

## How to add a new font (checklist)

1. Add the font files to `style/<FolderName>`.
2. Add a `data-trunk` copy directive in `index.html`:
   ```html
   <link data-trunk rel="copy-dir" href="style/<FolderName>" />
   ```
3. Add `@font-face` declarations in a central CSS file (recommended: `style/fonts.css`).
4. Add or update tokens in `style/design_tokens.css` (for example, `--pfse-font-serif` or `--pfse-font-display`).
5. Use tokens in components (do not hard-code family names inside components). Replace any literal family strings with `font-family: var(--pfse-font-*)`.
6. Build and test with Trunk (or local dev server) and verify fallbacks.

## Counts & quick summary

- Local font files found: 12 total (Imperial Script: 1 file; EB Garamond: 11 files)
- `@font-face` declarations found in repo: 1 (Imperial Script, declared in `style/components/activation_card.css`)
- Font family tokens present: 2 (`--pfse-font-sans`, `--pfse-font-mono`)
- Explicit families referenced in CSS: `Imperial Script`, `Space Grotesk`, `monospace`, plus token usages
- Font weights used in CSS: `400` (Imperial Script), `600` used across UI components

## Next steps I can take for you

- Add a central `style/fonts.css` with the `@font-face` rules (I can create this and the token updates).
- Move the existing Imperial Script `@font-face` into that file and add EB Garamond declarations.
- Update `style/design_tokens.css` to include the recommended tokens.

If you want, I can implement the central `style/fonts.css` and update `style/design_tokens.css` and `index.html` (if it needs a `copy-dir`), then run the formatter check.

---
Generated by an automated repo scan; please review the suggested `@font-face` paths to confirm relative paths based on where you place `fonts.css`.
