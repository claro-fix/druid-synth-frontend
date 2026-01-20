# 68b — Layer row CSS (rail, hover, focus)
Purpose: Style the active layer row with a left rail, badge, and clear hover/focus distinctions using tokens only.

Style motivators
- Active vs hover vs focus must be visually distinct; selection gets rail + outline, focus gets ring, hover gets light tint.
- All colors/radii/shadows must come from tokens (see design_tokens.css, UI_TOKENS_CATALOG) to preserve theme/overlay compatibility.

Steps
- In style/components/layer_list.css, target li.layer-item.selected and/or [data-state="active"]: add a ::before pseudo-element left rail 4–6px using --pfse-accent-primary; increase left padding to keep text aligned.
- Add accent border/outline to active row using existing border tokens; small elevation if needed (tokenized shadow) without double borders.
- Define hover: light background tint using surface/accent mix; no rail added. Define :focus-visible ring using --pfse-focus-ring-color and --pfse-focus-ring-width; ring must sit outside the rail/outline.
- Style .layer-badge--active (or reused rail-chip) with tokenized background/border/radius; ensure contrast on dark + accessibility overlays. Check if a badge selector already exists before adding a new one.
- Keep disabled/inactive readability: reduce opacity and prevent active tint reuse.

Selectors to use
- .layer-item.selected, .layer-item[data-state="active"] for rail/outline (paired with hooks added in 68a; remove if hook unused).
- .layer-item:hover:not(.selected) for hover tint.
- .layer-item:focus-visible for focus ring (or focus within if needed).
- .layer-badge--active for badge styling (reuse rail-chip if already defined; only add a new selector if not present elsewhere to avoid dead code).

Acceptance
- Active row shows rail + accent outline; hover/focus are distinct from selected.
- Badge uses tokenized colors/radii and meets contrast.
- No hard-coded hex; no regression to other rail cards.
