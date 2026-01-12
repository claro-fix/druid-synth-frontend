# Activation Grid Design Spec

_Last updated: 2026-01-11_

## Purpose
Defines the authoritative visual + interaction specification for the activation grid Yew components (`ActivationsGrid`, `ActivationCard`). Six cells per page (2 columns × 3 rows). Index is strictly monotonic (+1 per slot), value is the prime-at-index (including literal 1 at index 1).

## Layout Summary (v4 compact)
- Page layout: fixed slice of 6 activation cards (2 columns × 3 rows) — paging instead of scroll.
- Grid container: `grid-template-columns: repeat(2, minmax(160px, 1fr)); gap: var(--pfse-spacing-3);` (class: `.activation-grid-container`).
- Card layout (three zones):
  1) Identity row: two equal pills — left `#<index>` (monotonic), right `p=<value>` (prime-at-index including 1). Mute tint applies to both.
  2) Value row (primary): centered numeric input chip with inline +/- buttons. Input uses the Theta Window style (`tw-input` family) for rounded/material feel. Optional text “Value” caption above on focus. No dedicated “0” button; clamping/typing covers reset.
  3) Controls row: single speaker toggle (mute/unmute) aligned right; no tile-click-to-mute, no clear button.

## Spacing & Sizing
- Card padding: `var(--pfse-spacing-3)` outer; internal gap `var(--pfse-spacing-2)`.
- Pills: height ~32–36px; equal flex width; radius `var(--pfse-radius-md)`; padding `6px 10px`.
- Value row: input min-width 120px; +/- buttons compact (min-height 34px) and share height with input. Inline gap `var(--pfse-spacing-2)`.
- Controls row: single icon button sized to match +/- height; align end.

## Selector & Token Map (v4)
| Selector | Role | Key Properties |
|----------|------|----------------|
| `.activation-card.activation-card--grid` | Card root | Flex column, gap `var(--pfse-spacing-2)`, padding `var(--pfse-spacing-3)`, radius `var(--pfse-radius-lg)`, subtle outline on selection |
| `.activation-card-head` | Identity row | `display:flex; gap:var(--pfse-spacing-2); align-items:center` |
| `.activation-pill` | Base pill | Surface primary, border, radius md, padding `6px 10px`, semi-bold text |
| `.activation-pill--index` | Index pill | Text “#<index>”; optional neutral hue |
| `.activation-pill--prime` | Prime pill | Text `p=<value>`; optional mild hue by group |
| `.activation-value-row` | Value row container | `display:flex; gap:var(--pfse-spacing-2); align-items:center; justify-content:center` |
| `.activation-value-input` | Numeric input chip | Uses `tw-input` visual rules (rounded, primary surface, accent focus ring) |
| `.activation-btn` | Icon/text buttons (+/–/mute) | Shared padding, radius md, focus ring consistent with app accent |
| `.activation-btn--inc`, `.activation-btn--dec` | Inc/dec buttons | Compact width; align to input height |
| `.activation-btn--mute` | Mute toggle | Right-aligned control with `aria-pressed` styling |
| `.activation-card-body` | Optional container wrapping value + controls | Column with gap if needed |
| `.cell--muted` | Muted state | Desaturate pills/input/buttons; reduce opacity ~0.55 |
| `.cell--selected` | Selection | Outline/glow using accent primary |
| `.cell--focused` | Keyboard focus ring | Inset ring using accent primary |
| `.pager-shell` / `.pager-row-main` | Pager container & row | Unchanged |
| `.pager-input` / `.pager-caption` | Pager fields | Unchanged |

Deprecated (remove in code + CSS): `.row-top`, `.row-coeff`, `.row-incdec`, `.row-mute-clear`, `.cell-index`, `.cell-prime`, `.coeff-input`, `.btn-activ`, `.btn-clear-grey`, emoji-specific styling.

## Typography
- Pills: 14–15px, semi-bold, slight letter-spacing (~0.3–0.4px) for numeric stability.
- Value input: monospace 15–16px, right-aligned or centered; formatted upstream (3 decimals). Labels/captions use `caption text-dim` style.
- Buttons: 15–16px icon/text size; avoid emoji dependency — use SVG/icon font if available; otherwise keep emoji wrapped in `aria-hidden` spans.
- Pager: unchanged (15px input, 12px caption).

## Color Tokens (refer to `UI_TOKENS_CATALOG.md`)
- Card surface: `--pfse-surface-secondary`; outline uses `--pfse-accent-primary` on selection.
- Pills/input/buttons: `--pfse-surface-primary` + `--pfse-border-secondary`; focus ring `--pfse-accent-primary` (2px shadow).
- Muted: apply `opacity: 0.55` + `filter: saturate(.35)`.
- Optional prime hue: light tint per prime group; keep WCAG contrast on text.

## Interaction & Accessibility
- Card role: `spinbutton`; ARIA: `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext` (formatted string), `aria-label` combining prime, index, value, muted/selected state.
- Selection: `aria-selected` on root; outline only, not used for mute.
- Focus: `tabindex=0` on focused card, -1 others; arrow keys navigate grid; PageUp/PageDown page the grid; Home/End to bounds; Ctrl+Home/End first/last page.
- Value edit: input supports click-to-type; focus ring shows; optional `aria-label="Activation value for prime <value> at index <index>"`.
- Increment/decrement: buttons fire single-step changes; long-press/auto-repeat allowed if implemented; clamp to zero (no dedicated clear/zero button).
- Mute: single speaker toggle with `aria-pressed`; label “Mute activation <index> (prime <value>)” / “Unmute …”. No other surface toggles mute.
- Help details, live regions, pager ARIA: unchanged. Keep `.sr-only` for live regions.

## States & Variants
- Active vs zero: visual emphasis may remain neutral; state conveyed via value itself and selection. Muted uses `.cell--muted` desaturation.
- Focused vs selected: keep distinct — inset ring for focus, outline for selection; combine only when both apply.
- Disabled state: not used; all cells editable.

## Minimalist Principles Applied
- Hierarchy: Identity pills pair index (monotonic) with prime-at-index to reinforce mapping; value edit sits center stage as primary control.
- Reduced redundancy: Removed dedicated zero/clear button and tile-click mute; single mute control only.
- Consistency: Inputs/buttons follow Theta Window form language (rounded/material, accent focus).

## Performance Considerations
- Still no virtualization for 6-card page; deterministic slice to avoid thrash.
- Debounce external to card; card emits value changes immediately.

## Future Extensions (Non-blocking)
- Optional badge for “Muted” beside pills.
- Tooltip for prime details (factorization) on the prime pill.
- Long-press repeat for +/- if not yet implemented.

## Dev-only Elements
- Any instructional tips must remain debug-only (`cfg!(debug_assertions)` or `dev_overlay` feature) and absent in release.

## Test IDs (v4)
- `activation-pill-index-<index>` (index pill)
- `activation-pill-prime-<index>` (prime pill)
- `activation-value-row-<index>` (value row container)
- `activation-value-input-<index>` (numeric input)
- `activation-inc-<index>` / `activation-dec-<index>` (buttons)
- `activation-mute-<index>` (mute toggle)
- Pager: `pager-prev`, `pager-input`, `pager-label`, `pager-next`

## Accessibility Checklist
- [x] Proper roles/value ranges on cards.
- [x] Descriptive `aria-label` per control; `aria-pressed` on mute.
- [x] Non-emoji labels or emoji wrapped in `aria-hidden` spans.
- [x] Focus and selection visually distinct.
- [x] Live regions present & isolated.
- [x] Paging feedback surfaced via live region.
- [x] No tile-click side effects (mute/clear removed).
- [ ] Revalidate contrast if prime hue tints are applied.

## Source of Truth
Implementation lives in:
- `src/components/activation_card.rs`
- `src/components/activations_grid.rs`
- `style/components/activation_card.css`

Changes to any of the above affecting public layout must update this spec.

## Migration Notes
- Remove legacy rows/actions (`row-incdec`, `row-mute-clear`, clear/zero buttons) from code and CSS; adopt v4 selectors above.
- Ensure grid container class is applied (`.activation-grid-container`).
- Tokenize gaps with `var(--pfse-spacing-*)`; radius and focus ring match Theta Window inputs.
- Update ARIA/test IDs per v4 list.
