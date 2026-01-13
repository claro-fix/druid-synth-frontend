Creator Sidebar Design
======================

Scope
-----
Design spec for the creator sidebar (desktop left; mobile bottom dock). The sidebar houses layer authoring, traces, effect chain, placement, style, canvas settings, and export surfaces. No code here—layout and sizing only.

- Global layout
---------------
- Desktop: min-width 360 px (hide if viewport <360); expandable with no max. Internal content assumes ~320 px usable after padding. Padding: 16 px sides, 24 px top/bottom. Section gap 16 px. Cards use subtle bg, 1 px divider, 8 px radius.
- Mobile: sidebar docks bottom, full width; same content in a single column; 16 px padding all sides; cards stack; effect rail is a horizontal scroll strip.
- Typography: headings 14–15 px semibold; labels 12–13 px medium; body inputs 13–14 px regular; line-height ~1.4.
- Spacing tokens: section gap 16 px; intra-group gap 12 px; label-to-control gap 6–8 px; chip/button gaps 8–10 px.

Rail UI system (cards/rails)
----------------------------
- Purpose: shared card/rail aesthetic for sidebar panes (Gallery/Creator/Export/Info) and their nested panels (Presets, Settings, Layers, Active Layer, Info, Evolyarn, PF Synth Controls, Layer Inspector, Effect Rail container).
- CSS source: style/components/gallery_rail.css (`.rail-card`, `.rail-header`, `.rail-actions`, `.rail-btn`, `.rail-list`, `.rail-section`, `.rail-chip`, focus-visible rules). Tokens reuse the global spacing, radius, and focus vars.
- Anatomy per rail card:
   - Header: `.rail-header` row with title `.rail-title`, optional `.rail-meta`, actions cluster `.rail-actions` (buttons/chips). Wraps on narrow widths; 8–12 px gaps.
   - Body: grouped into `.rail-section` blocks; first section has no top border; others have 1 px divider and top padding. Use sections for forms, lists, and sub-areas instead of nested cards.
   - Lists: `.rail-list` + `.rail-list-item` (role=listbox/option) with selected state via `aria-selected=true` (accent border + subtle bg mix); item text `.rail-item-name`, right-aligned pill `.rail-pill` for hashes/meta.
   - Buttons: `.rail-btn` (ghost) and `.rail-btn--primary` (accent) share sizing, radius, and focus ring; disabled lowers opacity and uses not-allowed cursor.
   - Chips: `.rail-chip` toggles with `aria-pressed`; uses focus-visible outline; checkbox inside keeps zero margin.
- Spacing: card padding ~12–16 px (spacing-3), card gap spacing-3; header gap spacing-2; section gap spacing-2; section padding-top spacing-2; list max-height ~320 px with vertical scroll only.
- Accessibility: every rail card uses `role="region"` + `aria-label`; lists use `role="listbox"` and options `role="option"` with `aria-selected`; icon-only or stateful buttons carry `aria-label`; focus-visible outline is required on chips/buttons/list items.
- Responsive: cards are full-width of the sidebar column; header/actions wrap; lists scroll vertically with no horizontal overflow. Use a compact grid helper when needed to prevent input overflow (e.g., `.rail-form-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(120px,1fr)); gap: var(--pfse-spacing-2); }`).
- Application notes: Presets/Settings already use rails; Creator panes should wrap Layers list, Active Layer (PF Synth + Layer Inspector), and Evolyarn in rail cards with headers and sections; Effect Rail stays inside the Active Layer card but follows the padding/gap tokens. Info/Config panels also use rail cards for textual/config content.

Section order (desktop open state)
----------------------------------
1) Header bar
   - Row: title ("Edit / Export" toggle on right). 14–15 px text. 16 px top padding, 12 px bottom.
2) Layer rail (topmost)
   - Tabs-as-chips L1, L2, L3… (L1 bottommost). Optional group chips above (small pills). Horizontal strip; overflow scroll with arrow nudges. Eye icon on chips; other actions deferred to active card.
3) Active layer card (only one expanded per selection)
   - Header row: layer name, group selector pill, visibility toggle, kebab (duplicate/delete/move). 12 px padding; 8 px between items.
   - Stacked sub-cards (12–16 px padding, 12 px vertical gaps):
     a) PfSynthArgs: V grid launch, C, Yarn α/β, Evol α/β, r_scale_px, stroke type & width (authoritative stroke). r_bias_px is not exposed (always 0). 2-col grid when width ≥480 px; 1-col otherwise.
     b) Traces/Slices: list of traces; each trace is a sub-card with theta start/stop, preset chips, stroke usage (points/line), shading preset, fill toggle, infinite policy. Add trace button at bottom.
     c) Style & Shading: stroke (linked display from Args), fill toggle/color or palette, blend dropdown, join/cap.
     d) Cartesian Xform: translate X/Y, scale X/Y (uniform toggle), rotate, flip. 2-col grid for paired controls.
     e) Effect Toolbar rail: horizontal boxes with fixed Replicator head and add/reorder buttons (no drag/drop) as specified below.

Creator view excludes Canvas/Render/Export settings (those live under Export mode). 

Mobile stacking
---------------
- Same order, single column. effect rail is a horizontal scroll strip at the top of the layer area. Grids collapse to 1-col; keep 12 px vertical gaps.

effect toolbar box anatomy
--------------------
- Box padding 12 px; 8 px gap between label and controls; 8 px between controls.
- Title row: effect name, clone, close (Replicator: no close; has toggle for off/ghost/material). Focused box surfaces inline <= / => reposition buttons before the close.
- Controls row(s): compact inputs; prefer dials/sliders for continuous values (e.g., rotation, mutX/mutY), steppers for K. Inline bypass/off toggle keeps the box in place without deletion.
- Focused titlebar layout callout: [title text] · ["<="] ["=>"] · [close] · [bypass/off]. Replicator omits close but keeps bypass/off.

State/visibility rules
----------------------
- Only the active layer’s card is open. Layer tabs always visible. effect rail visible when sidebar open (desktop) and in the dock (mobile). No drag/drop.

Color/contrast
--------------
- Cards subtly elevated from sidebar bg; inputs high-contrast; selection states clearly indicated (active tab, active effect box, active layer card border). Status texts use hint color; headings tinted slightly brighter.

Interactions (design intent)
----------------------------
- When an effect box has focus, the title bar gains inline reposition buttons. The top-row layout of a focused effect becomes: title text, button["<="], button["=>"], button["close"], button["off/bypass"]. No drag/drop.
- Trace add/duplicate inline buttons per trace card; delete per-trace in kebab.
- Labels always visible; no floating labels. Helpers beneath controls in 12 px hint text.

Notes on API compilation
------------------------
- Sidebar authoring data (traces, single Replicator + effect boxes, args, style, placement) compiles into the shared `CanvasDocument`/`south_north` types before render/export. The rail’s first box is always the sole Replicator.