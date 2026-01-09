# Activation Grid Design Spec

_Last updated: 2025-11-22_

## Purpose
Defines the authoritative visual + interaction specification for the activation grid Yew components (`ActivationsGrid`, `ActivationCard`). Six cells per page (2 columns × 3 rows), minimalist spacious design emphasizing per-cell weight.

## Layout Summary
Current implementation (four-row design, enforced 6-card page):
- Page layout: fixed slice of 6 activation cards (2 columns × 3 rows) – paging replaces any scroll virtualization.
- Grid container: inline style `grid-template-columns: repeat(2, minmax(160px, 1fr)); gap:10px;` (TODO migrate to a class `.activation-grid-container`).
- Card internal layout v3 (Four Rows):
  1. Row Top: Index box + Prime box (two equal flex items).
  2. Row Coeff: Single coefficient numeric input.
  3. Row Inc/Dec: Two large emoji buttons (➕, ➖).
  4. Row Mute/Clear: Two large emoji buttons (🔊/🔇 toggling mute, ❌ clear).

```
+--------------------------------------------------+
| [ 12 ] [ 37 ]                                    |  row-top (index / prime)
| [  1.234  ]                                      |  row-coeff (input)
| [  ➕  ] [  ➖  ]                                  |  row-incdec
| [ 🔊 / 🔇 ] [  ❌  ]                               |  row-mute-clear
+--------------------------------------------------+
```

## Spacing & Sizing
- Card padding: 10px (outer), 8–12px internal element padding.
- Index box: 56×44 px, centered text.
- Buttons: min-height 34 px, flex: 1 1 0 to distribute evenly.
- Gaps: 8px between top-row elements; 12px between action clusters; 8px between buttons in cluster.

## Selector & Token Map (Current v3)
| Selector | Role | Key Properties |
|----------|------|----------------|
| `.activations-grid-card` | Outer region container | Card surface, border, padding, column flex stack |
| `.activation-card.activation-card--grid` | Card root (value state classes applied here) | `display:flex; flex-direction:column; gap:8px; padding:4px; border-radius:10px` |
| `.activation-grid-rows` | Internal vertical stack | `display:flex; flex-direction:column; gap:8px` |
| `.row-top` | Index + prime | `display:flex; gap:8px; align-items:center` |
| `.cell-index`, `.cell-prime` | Index / prime boxes | Shared: background primary surface, border, radius 6px, padding `10px 0`, center text, font-size 15px, font-weight 600 |
| `.row-coeff` | Coefficient input row | `display:flex` |
| `.coeff-input` | Numeric input | Monospace font, 16px, padding `10px 14px`, background primary surface |
| `.row-incdec`, `.row-mute-clear` | Action button rows | `display:flex; gap:10px` |
| `.btn-activ` | Action button | Flex grow 1, min-height 46px, font-size 20px, emoji content centered |
| `.btn-activ[aria-pressed="true"]` | Active mute state | Danger-tinted background mix |
| `.cell--active` | Nonzero value state | Success-tinted background |
| `.cell--inactive` | Zero value state | Neutral background |
| `.cell--muted` | Muted state | Dimmed + opacity 0.55 |
| `.cell--focused` | Keyboard focus ring | Inset 2px accent primary ring |
| `.cell--selected` | Selection highlight | Outline accent primary |
| `.pager-shell` / `.pager-row-main` | Pager container & row | Centered layout for page controls |
| `.pager-input` / `.pager-caption` | Page entry + caption | Input width 60px, monospace sizing, caption 12px muted |
| `.activations-grid-help` | Collapsible help `<details>` | Text-shadow, muted color, bullet list styling |
| `.btn-clear-grey` | Clear button variant | Grayscale filter for neutral emphasis |

Deprecated (previous spec, now removed in code): `.top-row`, `.prime-row`, `.actions-row`, `.actions-left`, `.actions-right`, `.value-input`, `.card-grid--v2`.

## Typography
- Coefficient input: monospace, 16px, 3-decimal formatting enforced upstream via `format_weight` (display layer uses `.coeff-input`).
- Index / prime boxes: 15px, semi-bold numeric text, letter-spacing 0.4px for stability.
- Action buttons: Emoji content only (semantic labels via `aria-label`); font-size 20px for touch/clarity.
- Pager input: 15px; caption: 12px.

## Color Tokens (refer to `UI_TOKENS_CATALOG.md`)
- Background: `--surface-2` card, `--surface` element boxes.
- Border: `--border-2` card outer, `--border` inner elements.
- Focus ring: `--ring` (outline 2px, offset 2px).
- Value state coloring (applied to card weight or future indicators):
  - Positive: `--success`
  - Negative: `--danger`
  - Muted: reduced opacity (.45) + `filter: saturate(.3)`.

## Interaction & Accessibility
- Card: role `spinbutton`; ARIA: `aria-valuemin=-12`, `aria-valuemax=12`, `aria-valuenow`, `aria-valuetext` (3 decimals), plus dynamic `aria-label` combining prime, index, value, muted/selected state.
- Selection: `aria-selected` on root; single selection enables undo/redo (toolbar controls, keyboard shortcuts: Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y).
- Focus: Managed via `tabindex` (0 on focused, -1 others). Navigation keys: Arrow (horizontal/vertical), PageUp/PageDown (page navigation), Home/End (bounds), Ctrl+Home/End (first/last page).
- Emoji buttons: Each now has descriptive `aria-label` and wraps emoji in `<span aria-hidden="true">` for assistive tech clarity.
- Mute toggle: `aria-pressed` reflects state; label switches between “Mute coefficient N” and “Unmute coefficient N”.
- Help details: `<details>` with `open={true}` initial state; summary provides accessible heading; list items succinct.
- Live regions: `aria-live=polite` containers (`#aria-status-render`, `#aria-status-zoom`) for render status and paging announcements; hidden visually via `.sr-only`.
- Clear button: Announces reset action and target index/value.
- Future: Add `.visually-hidden` utility if richer hidden labels required (currently `.sr-only` exists in `a11y.css`).

## States & Variants
- Active (nonzero) vs inactive (zero) vs muted mapped to `.cell--active`, `.cell--inactive`, `.cell--muted` (value sign no longer styled separately; negative values allowed but color uniform for simplicity). Future sign-based styling can reintroduce `.cell--pos`/`.cell--neg` if needed.
- Focused vs selected separated: `.cell--focused` (inset ring), `.cell--selected` (outline). Solo state merges both when only one cell visible (optional future refinement).
- Input disabled state not used (all cells editable; modes removed).

## Minimalist Principles Applied
- Reduction of visual noise: removed batch action clusters and mode toggles.
- Hierarchy: Index + Value aligned horizontally for rapid scanning; prime moved to secondary row.
- White space: Increased gaps and padding while preserving compact page density (6 cells).
- Typography clarity: monospace for numeric stability; slight letter-spacing for meta labels.

## Performance Considerations
- No virtualization for the 6-card page; deterministic slice reduces layout thrash.
- Avoid unnecessary re-renders: input changes trigger parent callback (debounce externally if needed).

## Future Extensions (Non-blocking)
- Optional state indicator badge (e.g., muted icon) adjacent to index box.
- Hover tooltips for prime details (factorization, etc.).
- Feature flag gating for experimental overlays (metrics) inside actions row.

## Dev-only Elements
- Any instructional tips (e.g., keyboard shortcut hints like Alt+A for audio cues) must be wrapped:
  - Rust conditional: `if cfg!(debug_assertions) { html!{ <div class="dev-tip">{"Tip: Alt+A toggles cues"}</div> } }`.
  - Or a Cargo feature `dev_overlay` to compile out of release builds.

## Test IDs (Current v3)
- `activation-row-top-<index>` (row-top container)
- `activation-index-<index>` (index box)
- `activation-prime-<index>` (prime box)
- `activation-coeff-<index>` (coefficient input row)
- `activation-incdec-<index>` (inc/dec row)
- `activation-muteclear-<index>` (mute/clear row)
- `cell-inc-<prime>` / `cell-dec-<prime>` / `cell-mute-<prime>` / `cell-clear-<prime>` (buttons)
- Pager: `pager-prev`, `pager-input`, `pager-label`, `pager-next`

## Accessibility Checklist
- [x] Proper roles/value ranges on cards.
- [x] Descriptive `aria-label` per button & dynamic mute label.
- [x] Emoji wrapped in `aria-hidden` spans to avoid redundancy.
- [x] Focus and selection visually distinct.
- [x] Live regions present & isolated.
- [x] Paging feedback surfaced via live region.
- [x] Clear action descriptive (reset wording).
- [ ] Future: Sign-based styling revalidation for contrast if reintroduced.

## Source of Truth
Implementation lives in:
- `src/components/activation_card.rs`
- `src/components/activations_grid.rs`
- `style/components/activation_card.css`

Changes to any of the above affecting public layout must update this spec.

## Migration Notes
- Inline grid style → introduce `.activation-grid-container` class (pending).
- Tokenize any raw pixel gaps (current rows use 8px / 10px in CSS; convert to `var(--pfse-spacing-*)`).
- Consider re-adding sign-state classes for negative values with accessible color contrast.
- Verify light theme contrast for success-tint and danger-tint backgrounds.
- Provide `.visually-hidden` utility alias if needed (currently `.sr-only` defined).
- Document page size constant (6) and test for any accidental drift.
- Ensure undo/redo tests align with new test IDs.
