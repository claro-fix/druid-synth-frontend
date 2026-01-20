# 68d — Trace tabs CSS states
Purpose: Give trace tabs unmistakable active/hover/idle/focus visuals using tokens only.

Style motivators
- Trace selection must be obvious (active strongest), while hover/focus remain distinct. All colors/radii/shadows come from tokens (design_tokens.css, UI_TOKENS_CATALOG) to respect themes and accessibility overlays.

Steps
- In style/components/layer_list.css (or a dedicated block), define base .layer-pill, active .layer-pill--active/.layer-pill--solid, ghost .layer-pill--ghost, and :focus-visible.
- Active: accent border and background tint using --pfse-accent-primary with color-mix against surfaces; semibold text; optional inset border (1px) in accent. This is the strongest state.
- Hover: lighter tint using surface/accent mix and border lift; must not equal active intensity.
- Focus-visible: outline using --pfse-focus-ring-color and --pfse-focus-ring-width; outline sits outside the pill and remains distinct from the active tint.
- Disabled (if used): reduce opacity and use dashed/weak border; avoid active colors; keep text legible.
- Use only token vars for color, radius (--pfse-radius-sm), spacing; no hard-coded hex. Before adding new selectors, confirm no existing pill state selectors cover this to avoid duplication.

Selectors to apply
- .layer-pill (base), .layer-pill--active, .layer-pill--solid (active styling), .layer-pill--ghost (add tab neutral), .layer-pill:focus-visible (ring), .layer-pill[disabled] (muted). These must align with class hooks added in 68c—do not introduce unused variants.

Acceptance
- Active vs hover vs idle vs focus-visible are visually distinct and tokenized.
- Ghost/add tab stays dashed/neutral and does not look selected.
