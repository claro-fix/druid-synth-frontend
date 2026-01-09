# n8 — Split components.css into per-component files — Outcome

Status: completed

## Summary
We modularized the CSS by splitting the monolithic `style/components.css` into per-component files and a clear utilities taxonomy, keeping the app tooling-free and the cascade deterministic. Utilities (grid/spacing/a11y/forms/typography/theme) now live under `style/utilities/`, component styles under `style/components/`, and `index.html` loads them explicitly in order. The old `style/components.css` was removed.

Goals met
- Single owner per selector (utilities vs components).
- No CSS tooling; explicit `<link>` order in `index.html`.
- SplitLayout scroll/variant contracts preserved; `.sr-only` retained as standard pattern.
- Deterministic, token-first styling maintained.

## Changes

Added (utilities)
- `style/utilities/grid.css` — `.row`, `.row-between`, `.column`, `.col`, `.wrap`, `.align-*`, `.cols-center`, `.inline`, `.flex-1`, `.minw-0`, `.push-right`, `.grid-2`, `.grid-6`, `.grid-auto`, `.list-vert`, `.scroll-viewport`.
- `style/utilities/spacing.css` — `.gap-1/2/3`, `.mt-*`, `.mb-*`, `.ml-3`, `.my-2`.
- `style/utilities/a11y.css` — `.sr-only`.
- `style/utilities/forms.css` — `.scale-input`.
- `style/utilities/typography.css` — `.text-muted`, `.text-sm`, `.text-xs`, `.label-xs`, `.monospace`, `.fw-600`.
- `style/utilities/theme.css` — `.dim`, `.hint`, `.hint-warn`.

Added (components)
- `style/components/cards.css` — `.panel`.
- `style/components/toolbar.css` — `.toolbar`.
- `style/components/buttons.css` — `.btn`, `.btn--ghost`.
- `style/components/tabs-pips.css` — `.pip-nav`, `.pip`.
- `style/components/history.css` — history strip/thumb.
- `style/components/canvas.css` — primary canvas row/slots, recent chip.
- `style/components/render-controls.css` — spinner, preview/placeholder, postbox, args.
- `style/components/metrics.css` — metrics overlay + row labels.
- `style/components/activations.css` — `.cell` visuals and states.

Edited
- `index.html` — load utilities first, then per-component CSS files; removed link to `style/components.css`.
- `style/splitlayout.css` — added shell-owned SplitLayout variant toggle and right-pane variant rules.

Removed
- `style/components.css` — deleted after full split (no shim retained).

Docs updated (minimal)
- `docs/UI_STYLE_GUIDE.md` — ownership bullets now reference `style/components/*.css` and `style/utilities/*.css`; acceptance checklist and example updated to require utilities-before-components via multiple `<link>` tags.

## Verification
Static checks
- Confirmed single owners for key utilities via grep (e.g., `.row`, `.column`, `.gap-*`, `.sr-only`, `.scale-input`) — only under `style/utilities/`.
- Searched for old gallery/thumb/skeleton selectors — no matches remained.
- No inline styles were introduced.

Runtime considerations
- Visual parity expected; explicit ordering preserved in `index.html` (utilities → components). SplitLayout contracts unchanged.

## Quality gates
- Build (cargo check): PASS (no Rust code changes; workspace builds cleanly).
- Tests: N/A (no code/test changes in this task).
- Lint: N/A (CSS only; no new Rust warnings introduced).

## Risks & mitigations
- Ordering regressions — mitigated by explicit `<link>` ordering matching the prior cascade.
- Hidden dependencies on removed monolithic file — mitigated by searching references to `components.css` (none) and progressively splitting with clear mapping.

## Follow-ups
- Style Guide: optional richer appendices for “Per-component CSS files” and “Utilities taxonomy” (we added minimal ownership updates; a full appendix could include more examples).
- Optional: `style/README.md` documenting ownership and how to add new component/utility files.
- Optional: lightweight CI check/grep to detect duplicate selectors and `!important` usage.

## Determinism & a11y notes
- No wall-clock or runtime-dependent behaviour added; CSS is static and token-driven.
- `.sr-only` remains a single, standard visually-hidden pattern; live regions and announcers retain their prior behaviour.
