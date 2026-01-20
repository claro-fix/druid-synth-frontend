# 68e — Activation card alignment
Purpose: Align activation tile selection/focus visuals with the new sidebar accent/focus patterns.

Style motivators
- Activation tiles should mirror the same accent/focus language as layers/traces: selection strongest, focus ring distinct, all token-driven.

Steps
- In style/components/activation_card.css, update .cell--selected and .cell--focused to use the same outline/rail thickness and accent token (e.g., --pfse-accent-primary) as layer/trace states; keep focus ring distinct (use --pfse-focus-ring-color/width).
- Ensure backgrounds/shadows avoid nested borders; prefer single outline with subtle shadow if needed (tokenized).
- Check contrast on dark theme and accessibility overlays; adjust token usage if needed to keep text/icon legible.

Selectors to use
- .cell--selected.activation-card, .cell--focused.activation-card; consider :focus-visible if present. These selectors already exist; do not add new unused variants.

Acceptance
- Selected vs focused activation tiles are distinct yet consistent with layer/trace accents.
- Uses tokens (no hard-coded hex); contrast remains readable.
