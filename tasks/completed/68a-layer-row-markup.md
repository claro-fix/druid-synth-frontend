# 68a — Layer row markup & badge
Purpose: Add explicit active markers in layer list markup without changing selection logic.

Style drivers (why it works)
- Active state must be obvious and token-driven: badge + left rail conveys selection; focus ring remains distinct (per UI_STYLE_GUIDE states, tokens in design_tokens.css).
- Markup supplies deterministic hooks (`data-state="active"`, `.layer-badge--active`) so CSS can style without extra JS.

Steps
- In src/components/layer_list.rs, keep selection driven by selected_layer_id; do not alter selection logic or data.
- Wrap the layer title row so you can render a small “Active” chip when is_selected. Place the badge adjacent to the layer name; reuse existing rail chip class if present, otherwise add class layer-badge--active (check CSS to avoid duplicates first).
- On the <li>, add a data-state="active" (or reuse .selected) when is_selected to anchor the left-rail pseudo-element in CSS. Keep class layer-item.
- Keep aria-selected on the <li> and aria-pressed on the title button; ensure they reflect is_selected.
- Leave visibility/duplicate/delete callbacks unchanged.

Selectors/hooks to use
- li.layer-item[data-state="active"] (or .selected) → for rail styling. This hook is consumed in CSS task 68b; do not leave it unused.
- span or div.layer-badge--active (or existing rail-chip) adjacent to the layer name. If rail-chip exists, reuse it; if not, 68b will define .layer-badge--active.

Acceptance
- Selected layer renders “Active” badge in title row and exposes a hook for the left rail.
- ARIA states remain correct: aria-selected on row, aria-pressed on title button.
- No changes to selection data flow or layer ordering.
