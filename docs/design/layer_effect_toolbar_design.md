Layer Effect Toolbar Design
===========================

Scope
-----
Design spec for the FX toolbar living inside a layer card. Defines minimum width, scrolling, required Replicator box, add/insert affordances, and effect box anatomy (titlebar + body controls) for desktop and mobile.

Placement and sizing
--------------------
- Lives directly above the layer card’s trace/args sections when the layer is active. Always visible while the card is expanded.
- Minimum usable width 320 px; scales with the parent card. When parent <320 px, the toolbar becomes a horizontal scroll strip (desktop + mobile).
- Padding: 12 px top/bottom, 16 px side gutters matching the card. Box-to-box gap 8 px; rail-to-content gap 12 px.

Scrolling mechanics
-------------------
- Desktop: horizontal scroll with inertial feel; subtle fade edges indicate overflow. Arrow nudge buttons appear at rail ends on hover/focus.
- Mobile: always horizontal scroll (thumb-friendly). Add-slot pills remain visible at least at head and tail; mid inserts appear in-flow.

Rail composition
----------------
- Fixed first box: Replicator (mandatory, non-removable). Always rendered at index 0.
- Following boxes: FX boxes in order of application. All boxes share consistent height driven by their tallest control row.
- Add-slot pills: + buttons at head, between boxes, and tail. Pills are 28–32 px wide, 20–24 px tall, with dashed outline and hover tint.

Replicator box
--------------
- Titlebar: Replicator label, icon, inline bypass/off toggle. No close button; no drag handle.
- Body: compact controls (e.g., K, mutX, mutY, jitter, rotation). 8 px vertical rhythm between rows, 8 px between controls in-row. Use steppers or sliders; avoid full-width selects unless needed.

Effect box anatomy
------------------
- Container: 12 px padding; 8 px corner radius; subtle elevation on hover/focus; active border when selected.
- Titlebar: effect name, icon, clone, close, bypass/off toggle. When focused, surfaces inline reposition buttons ["<=", "=>"] ahead of close. 6–8 px spacing between icons; no drag handle.
- Body: stacked rows of compact controls; prefer two-up grids for paired values. 8 px row gap; 8 px control gap.
- Focused state: titlebar gains emphasized background; keyboard focus rings on buttons/handles.
- Focused titlebar layout callout: [title text] · ["<="] ["=>"] · [close] · [bypass/off]. Replicator omits close but keeps bypass/off.

Insert and reorder interactions
-------------------------------
- Add-slot pill inserts a new box at that position; confirmation via brief highlight.
- Reorder via inline buttons on the focused box: "<=" moves the box left if possible; "=>" moves it right. No drag/drop.
- Keyboard: left/right moves focus across boxes; Enter on a pill opens effect picker; Enter on a focused box arrow triggers the move.

Visual language and contrast
----------------------------
- Boxes match sidebar cards: subtle bg, 1 px divider, clear label contrast. Active box outlined; disabled/bypassed box desaturated but readable.
- Icons: simple strokes, 14–16 px. Text: 13–14 px regular; titlebar labels 14–15 px semibold.

States and visibility rules
---------------------------
- Toolbar visible only when the layer card is open. Replicator always present; if effects list is empty, the rail shows head/tail add pills plus the Replicator.
- Bypass/off states keep layout stable (no collapse). Errors/invalid fields surface as inline hint text below the affected control (12 px hint color).

Authoring to API note
---------------------
- The toolbar’s authoring order (Replicator first, then FX boxes) compiles directly into the layer’s FX chain for `CanvasDocument` payloads; a single Replicator is enforced at the rail head.
