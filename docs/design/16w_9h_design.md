# 16:9 UI — Declarative Design Specification

**Purpose**
- Provide a short, declarative specification for the editor UI built around a 16:9 unit system.
- Make the right-hand canvas strictly square (visual, export, and editing surface) while the left area is a predictable 7-unit sidebar composed of three narrow spines plus an active content window.

**Scope**
- Desktop-first layout (16:9 baseline). Also documents how to fall back to 16:10 and narrow/tall views.
- Visual rules, interaction outcomes, accessibility, CSS token guidance, and acceptance criteria.

**Design Principles (outcomes-oriented)**
- Outcome: The right-hand canvas remains square and dominant — always 9 units wide × 9 units high.
- Outcome: Sidebar left area is 7 units wide (3 × 1u spines + 1 × 4u active content) and 9 units high.
- Outcome: Spines act like book spines — compact, iconic, and selectable; opening one replaces the active content window without changing the canvas size.
- Outcome: A single consistent unit system drives spacing, sizing and rhythm across the UI so layout changes are deterministic and testable.

**Unit system (declarative)**
- Grid: 16 columns × 9 rows (units). All layout decisions are expressed in multiples of this unit.
- Unit definition: ui-unit = min(viewportWidth / 16, viewportHeight / 9)
	- Container width = calc(var(--ui-unit) * 16)
	- Container height = calc(var(--ui-unit) * 9)
- Sidebar breakdown (left → right):
	- Spine 1: 1u (leftmost)
	- Spine 2: 1u
	- Spine 3: 1u
	- Active content: 4u (the opened spine content)
	- Canvas: 9u (square)

**Example CSS snippet (illustrative)**
```css
:root {
	/* ui-unit maps the smaller axis so canvas is square */
	--ui-unit: min(calc(100vw / 16), calc(100vh / 9));
}
.app-root {
	width: calc(var(--ui-unit) * 16);
	height: calc(var(--ui-unit) * 9);
	display: grid;
	grid-template-columns: 
		calc(var(--ui-unit) * 1) /* spine-1 */
		calc(var(--ui-unit) * 1) /* spine-2 */
		calc(var(--ui-unit) * 1) /* spine-3 */
		calc(var(--ui-unit) * 4) /* active sidebar content */
		calc(var(--ui-unit) * 9) /* canvas (square) */;
	grid-template-rows: 1fr;
}
```

**Spine model (visual + interaction outcomes)**
- Visuals
	- Each spine is vertical, 1u wide, full height (9u).
	- The spine shows a small publisher-style icon duplicated at the top and bottom and the title is rendered along the spine (rotated) near the bottom as a horizontal glyph along the 1u width.
	- Spines are lightly separated (1–2px divider) and provide a visible focus ring on hover/keyboard focus.
- Interaction
	- Selecting a spine opens its content into the 4u active panel; the previously open panel is closed.
	- Only one panel is open at a time.
	- Selecting the already-open spine may keep it open (no auto-collapse) — this avoids accidental closure; a small close affordance inside the active content can collapse if desired.
	- Outcome: Switching spines does not change canvas size or position.

**Active sidebar (4u) — rules**
- Content inside the panel does not scroll. Instead, scrolling is exposed by inner panels on focused data tables or grids.
- Panels must not cause layout shifts that change the canvas geometry — reserved widths exist for conditional controls.

**Canvas (9u × 9u)**
- The canvas is always rendered at exactly 9u width.
- Scaling rules: content inside canvas should center and scale using flex system to fit the 9u square. The bounding square remains fixed in layout.

**Row and column responsibilities (specific to the sidebar)**
- Topography of spine and panel content should adhere to the unit grid (margins/padding are multiples of 1u/5, 1u/3, 1u/2, or u; tokens derived from --ui-unit).

**Interaction & keyboard accessibility**
- Spines: expose role="tablist" on the spine container; each spine is role="tab" with aria-selected true/false. The active panel is role="tabpanel" and is associated with the active tab via aria-controls/aria-labelledby.
- Keyboard: left/right or up/down moves between spines; Enter/Space activates a spine; Esc from a panel returns focus to the spine.
- Focus-visible styles must be present and follow the product style tokens.

**Motion & transitions**
- Motion & transitions
- Use the shared animation tokens defined in the design token catalog (`docs/UI_TOKENS_CATALOG.md`) for all durations and easings. This keeps motion consistent across the product and aligns with the existing microinteraction rules in `docs/ux/applied_animations.md`.
- Recommended token mapping (concrete choices):
	- Panel open/close (sidebar width transitions): `--pfse-anim-swift` (160ms) with easing `--pfse-ease-out`.
		- Rationale: snappy yet perceptible; matches existing microinteraction durations in the app.
	- Micro interactions (hover/highlight, quick affordance fades): `--pfse-anim-micro` (100ms) with `--pfse-ease-standard`.
	- Tactile/instant responses (press scale, quick feedback): `--pfse-anim-instant` (40ms).
	- Longer overlay/content transitions (backdrops, modal content): `--pfse-anim-standard` (240ms) or `--pfse-anim-deliberate` (375ms) where a slower motion is desirable.
- Implementation notes:
	- Do not animate canvas geometry or viewport bounds; animate sidebar width, content opacity/transform, and micro-highlight states only.
	- Respect `prefers-reduced-motion` by removing or drastically reducing these transitions (e.g., `transition: none` or scale durations by 0.25x).
	- Use the easing tokens in `docs/UI_TOKENS_CATALOG.md` (e.g., `--pfse-ease-standard`, `--pfse-ease-out`) rather than literal cubic-beziers in component CSS.
	- Reference: `docs/ux/applied_animations.md` documents current site durations and informed these choices.

**Fill, icons, and titles on spine**
- Icon duplication: the same glyph appears in the top and bottom of the spine to help visual recognition when the spine is vertical.
- Title treatment: use a rotated glyph (or vertical text) sized to fit within 1u width legibly. Short titles only; long titles must ellipsize.

**Tokens & implementation notes**
- Tokens to expose in CSS:
	- --ui-unit (px)
	- --spine-gap (0.25 * --ui-unit)
	- --spine-icon-size (0.9 * --ui-unit)
	- --panel-padding (0.5 * --ui-unit)

**Module-scoped CSS variables (recommended)**
- Prefer component-scoped (module) CSS variables for component-only constants to avoid embedding magic numbers directly in styles.
- Naming convention: `--pfse-mod-<component>-<name>` (example: `--pfse-mod-layer-inspector-gap` or `--pfse-mod-sidebar-panel-padding`).
- Rules:
	- Declare these variables in the component's scoped stylesheet (CSS Module, `:local`, or component-scoped `<style>` block) and add a short header comment documenting intent.
	- Do not add module-scoped variables to the global token file (`style/design_tokens.css`) unless the value is promoted for reuse across multiple components.
	- Promote to a global token only after convincing reuse is demonstrated.

Example (component-scoped CSS Module):
```css
/* components/sidebar/sidebar.module.css */
.sidebar {
	/* component-local layout tokens derived from the global ui-unit */
	--pfse-mod-sidebar-panel-padding: calc(var(--ui-unit) * 0.5);
	--pfse-mod-sidebar-spine-gap: calc(var(--ui-unit) * 0.25);
	padding: var(--pfse-mod-sidebar-panel-padding);
	gap: var(--pfse-mod-sidebar-spine-gap);
}
.sidebar .spine {
	width: calc(var(--ui-unit) * 1); /* keeps the 1u spine width, computed from the global token */
}
```

	- Implementation sketch: the `layer_inspector` or `sidebar` component provides the spine list and active panel. See the existing component at [src/components/layer_inspector.rs](src/components/layer_inspector.rs) for mapping points and color controls; adapt it to render a spine list + panel content.

**Animation tokens (recommended additions & mapping)**
- Use the existing tokens from `docs/UI_TOKENS_CATALOG.md` where possible. The following is a concise mapping and a small set of proposed tokens for the 16:9 spine/panel system:
	- Use: `--pfse-anim-instant` (40ms) for tactile press feedback.
	- Use: `--pfse-anim-micro` (100ms) for hover/highlight fades and quick feedback.
	- Use: `--pfse-anim-swift` (160ms) for the default panel open/close transition.
	- Use: `--pfse-anim-standard` (240ms) or `--pfse-anim-deliberate` (375ms) for longer overlay transitions.
	- Easing: prefer `--pfse-ease-standard` for most motion and `--pfse-ease-out` for open/close transitions.

Proposed (optional) new tokens to add to the canonical token file if you want a more explicit surface mapping:
	- `--pfse-anim-panel-open: 200ms` — a mid-speed open/close duration (optional; falls back to `--pfse-anim-swift` if not present).

If you'd like, I can also apply these two proposed tokens directly into `docs/UI_TOKENS_CATALOG.md` (or the canonical `style/design_tokens.css`) so they are available to components.

**Responsive behavior (edge rules)**
- 16:10 and similar: follow the same unit definition — `--ui-unit = min(viewportWidth/16, viewportHeight/9)` so the square canvas continues to use the smaller constraint.
- Narrow/tall screens (mobile): when the container cannot fit an ergonomic layout (--ui-unit becomes too small, e.g. < 28px), switch to a stacked layout:
	- Header: small toolbar with spine icons (or a collapsible menu)
	- Canvas becomes the primary surface; sidebar accessible via drawer.

**Acceptance criteria (testable)**
- Given viewport 1600×900: --ui-unit = min(1600/16=100, 900/9=100) → unit=100px:
	- Canvas width = 900px (9u), sidebar = 700px (7u); spines = 100px each; active panel = 400px.
- Given viewport 1280×800 (16:10): --ui-unit = min(1280/16=80, 800/9≈88.9) → unit=80px: canvas=720px; sidebar=560px.
- Outcome: canvas remains square and visually aligned with pixel-perfect unit math.

**Acceptance tests (manual / visual)**
- Pixel-check test for the three example sizes (1600×900, 1280×800, narrow fallback) and verify the computed unit matches expectations.
- Interaction test: arrow-key navigation across spines; Enter activates; panel content loads and canvas does not shift.
- Visual: spine icon top/bottom and rotated title legible at 1u width.

**Notes & next steps**
- Implement tokens in CSS and wire unit calculation into a small helper (JS or Rust/Yew) to set `--ui-unit` on resize.
- Create storybook / sandbox page rendering the 3-spine + active panel + canvas composition for visual QA.

——

Document authored as a declarative, outcome-oriented specification. If you want, I can:
- Generate the reference CSS + small JS/Yew helper to set `--ui-unit` on window resize.
- Produce a static preview page (HTML/CSS) that visualizes the 16u × 9u grid and the spine interactions.

File: [docs/design/16w_9h_design.md](docs/design/16w_9h_design.md)
