Panels Overview
===============

This editor’s sidebar is decomposed into small, focused panels with consistent chrome and accessible roles. Each panel uses the shared CSS class `pfse-panel` and a vertical stack utility `stack-12` for internal spacing.

Panel Classes
-------------
- `pfse-panel`: Container providing surface background, border, rounded corners, internal padding, and a vertical flex layout.
- `stack-12`: Utility applying a 12px gap between direct children in a vertical column.
- Heading style: Panels use an `h3` element styled by `.pfse-panel h3` and may additionally include the utility class `h6` for consistent font sizing.

Utilities introduced for panels:
- `.truncate` – single-line ellipsis overflow (used by filename preview).
- `.gap-2` – 8px gap for small inline control groups.
- `.m-0`, `.mt-2` – margin helpers for dense layouts.

Panel List (Left Sidebar)
------------------------
1. Interactive Panel (`data-testid="panel-interactive"`)
   - Hosts synth parameter controls, activations grid, label editor, and size selector.
   - Emits render triggers on size changes (`RenderTrigger::SettingsChanged`).
2. Config Panel (`data-testid="panel-config"`)
   - Contains render policy selector and live filename preview (exposed via `role="status"`).
   - Filename preview auto-updates when label or size changes.
3. Export Panel (`data-testid="panel-export"`)
   - Provides manual render button (visible only in Manual mode) and download button (enabled when an image object URL is present).
4. Info Panel (`data-testid="panel-info"`)
   - Lists keyboard shortcuts and quick references. Purely informational.

Accessibility Notes
-------------------
- Each panel sets `role="region"` with an `aria-label` for landmark navigation.
- Live status content (filename preview) uses `role="status"` to announce updates to assistive tech without interrupting the user.
- Buttons include `aria-label` where the visible text may change (e.g., Render vs Rendering...).

Styling Contract
----------------
- Panels are spacing‑neutral relative to each other; the first panel removes its top margin.
- Internal controls rely on spacing utilities instead of bespoke per-panel CSS.
- Truncation on filename preview ensures long labels do not expand layout horizontally.

Usage Summary
-------------
To add a new sidebar panel, implement a Yew function component returning a root `div` with class `pfse-panel stack-12`, assign a unique `data-testid`, and provide `role="region"` + `aria-label` describing its purpose. Compose child controls with existing utilities and ensure any dynamic status text uses `role="status"` if it should be announced.
