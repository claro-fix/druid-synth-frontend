# 68c — Trace tabs markup & ARIA
Purpose: Make trace tab selection explicit via markup/ARIA without changing logic.

Style/ARIA drivers
- Tabs must expose both visual and programmatic state: aria-selected + active classes drive CSS.
- Keep roles aligned with UI spec (role="tab", tablist parent) for keyboard/screen readers.

Steps
- In src/components/layer_inspector.rs, add aria-selected={is_active} to each trace tab button (already role="tab" and aria-pressed). Parent retains role="tablist".
- Assign stable classes for active tabs (e.g., layer-pill--active layer-pill--solid) and keep layer-pill--ghost on the add tab. Verify these class names are defined or will be added in CSS before introducing new ones.
- Do not alter selection computation; keep selected_trace state and click handling as-is.
- Ensure focus-visible can be styled (no JS change): class hooks remain on the button; :focus-visible will be handled in CSS task 68d.

Selectors/hooks to rely on
- .layer-pill (base), .layer-pill--active/.layer-pill--solid (active), .layer-pill--ghost (add tab), aria-selected true for active tabs. CSS for these states is defined/updated in 68d—ensure class names match to avoid dead selectors.

Acceptance
- Active tab emits aria-selected="true" and carries the active classes; ghost/add tab stays non-selected.
- Selection logic remains unchanged; only markup/ARIA/class hooks added.
