# 110 — Dead UI Removal: Consolidate Settings/Creator/Export to Creator-only view

Status: in-review
Milestone: R1
Owner: claro-fix (implementation: principal engineer)
Related: AGENTS.md → UI/layout rules; SplitLayout shell guidance; CHANGELOG.md
Depends on: none

Branch: 110-dead-ui-removal
Task file: tasks/110-dead-ui-removal.md
Outcome file (on completion): task-outcomes/110-dead-ui-removal.md

Next:
- Manual UI review pass in browser for spacing/focus order at desktop and narrow widths.
- Decide whether to retire `tests/pip_nav.rs` filename in a follow-up cleanup (test semantics now target creator top controls).
- Schedule separate task for keyboard shortcuts/history/audio cues backend/frontend cleanup.

## Purpose

Simplify the web app UI for publication by removing deprecated/redundant menu tabs. The current sidebar menu offers three tabs (`Settings`, `Creator`, `Export`), but only `Creator` should be the permanent default view for release. The `Settings` tab contains minimal functionality (only light/dark theme toggle, which is not tied to preset workflow). The `Export` tab duplicates image size and export controls already present in the `Creator` sidebar. By consolidating to Creator-only, centralizing theme selection in the top bar alongside other chrome controls (Hide button, canvas background toggle, shape selector, download button), we reduce cognitive load and prepare the UI for publication.

## Scope

**In-scope:**
- Remove `PageKind::Settings`, `PageKind::Export` enum variants and all related state management in `src/components/split_layout.rs`.
- Refactor `PipNav` component or eliminate it; simplify top navigation to show only minimal chrome: Hide button, theme selector, canvas background toggle, shape selector, download button.
- Move light/dark UI theme selector from `settings_panel.rs` (deprecated) to top navigation bar in `split_layout.rs`.
- Ensure Download button, image size select, and canvas controls remain accessible and functional in the Creator panel.
- Update related CSS (`style/components/splitlayout.css`, `style/components/pip_nav.css` if applicable) to reflect new layout with condensed top bar.
- Add data-testids for new and retained controls for test automation.
- Update README "UI Architecture" or similar if it references the three-tab model.
- Update CHANGELOG.md under Unreleased to note UI consolidation.

**Out-of-scope:**
- Removing code for audio cues, keyboard shortcuts, or history features (separate task); add comments but do not actively seek out these implementations.
- Removing backend endpoints or API changes related to Settings/Export tabs; only UI removal for now.
- Refactoring SettingsPanel internals beyond theme selector extraction.
- New feature development; this is cleanup only.

## Assumptions & Constraints

- **Permanent Creator view:** Once this task completes, there is no runtime toggle to switch pages; Creator is hardcoded as the only view.
- **Theme selector relocation:** The light/dark UI theme toggle (currently in SettingsPanel) moves to the top bar as a standalone control, separate from canvas background toggle.
- **Canvas background toggle:** Already exists in Creator panel (light/dark canvas background); remains unchanged but may be mirrored/moved to top bar if desired.
- **All existing controls in Creator remain:** Download button (added in task 103), image size select, shape toggle, layer list, activations grid, controls panel.
- **No persistence changes:** Theme selection (UI vs. canvas background) persistence stays as-is; if already persisted it remains so; if not, stay that way.
- **Determinism:** No render outputs change; only UI chrome simplification.

## Invariants & Contracts

- **Determinism:** Rendering, preset serialization, and all computation remain unchanged. UI state machine simplification does not affect data or orchestrator.
- **Memory hygiene:** No new object URL leaks from sidebar state removal; Download button callback logic unchanged.
- **Accessibility:** All retained controls have `data-testid`, `aria-label`, and `role` attributes; keyboard navigation remains fluent.
- **Public API surface:** `PageKind` enum is internal to `split_layout.rs` and not exported; safe to remove variants.
- **Test coverage:** No breaking changes to unit tests; existing snapshots/assertions remain valid (PipNav removal may obsolete a few tab selection tests, which is expected).

## Deliverables

- **Code:**
  - `src/components/split_layout.rs` — remove `PageKind::Settings` and `PageKind::Export` variants; set `let page = use_state(|| PageKind::Creator)` as immutable default; remove page selection callback.
  - `src/components/pip_nav.rs` — either eliminate or repurpose as a minimal chrome-control bar (defer full refactor if complex; minimal: remove Settings/Export buttons or alias to Creator).
  - `src/components/settings_panel.rs` — extract theme selector widget (public helper function that returns the UI HTML fragment with callbacks); keep SettingsPanel wrapper for now with deprecation note.
  - Part of `split_layout.rs` top bar — integrate theme selector widget into top navigation alongside Hide, shape toggle, canvas background toggle, image size, download button.
  - CSS (`style/components/splitlayout.css`, others as needed) — adjust top bar layout to accommodate consolidated controls; ensure three-column or row layout fits without overflow on typical widths.

- **Tests:**
  - Existing tests that reference `PageKind::Settings` state transitions: remove or update to expect no-op.
  - New mini test: verify theme toggle is present in top bar with correct `data-testid` and `aria-label`.
  - Snapshot/integration: manual WASM preview to confirm all controls visible and responsive.

- **Docs:**
  - README.md — update UI overview section if it mentions three tabs; clarify that Creator is the only view.
  - CHANGELOG.md — Unreleased: "UI: Consolidated Settings/Creator/Export tabs to Creator-only view; moved UI theme selector to top navigation."
  - Task outcome file — rationale for deprecation and what was removed.

## Acceptance (Verifier Checklist)

- [ ] **No Settings/Export tabs visible** in the sidebar. PipNav or chrome bar shows only core controls: Hide, theme selector, canvas background toggle, shape selector, download button.
- [ ] **Creator view is default and permanent.** Reloading the app or navigating sidebar does not expose other tabs; the page never switches away from Creator unless a manual code change is made.
- [ ] **Theme selector** (light/dark UI) is visible in the top navigation bar near the Hide button with `data-testid="ui-theme-toggle"` and `aria-label="Toggle UI theme"`.
- [ ] **Download button** remains functional and visible in the "Synthesizer Controls" header within Creator panel.
- [ ] **Canvas background toggle** (light/dark) remains visible in the "Synthesizer Controls" header within Creator panel (or moved to top bar if desired).
- [ ] **Shape selector** (square/circle) remains visible in the "Synthesizer Controls" header.
- [ ] **Image size select** remains functional and accessible in Creator panel.
- [ ] **All controls focus and interact correctly** in browser; no console errors or warnings on startup.
- [ ] **Keyboard navigation** flows naturally through remaining controls; Tab order is logical.
- [ ] **Build passes**: `cargo check --quiet` with no new warnings.
- [ ] **Tests pass**: `cargo test` (unit/integration tests); any test that relied on PageKind::Settings or PageKind::Export transitions has been updated or removed.
- [ ] **Manual WASM preview** confirms visual layout, responsiveness, and all controls work.

## Implementation Traces by File

### File 1: `src/components/split_layout.rs`

**Current State (lines 29–47):**
- Defines `pub enum PageKind { Settings, Creator, Export }` with three variants.
- Initializes state with `let page = use_state(|| PageKind::Creator);`.
- Maintains mutable page state for tab switching.

**Outcome:**
- `PageKind` enum contains only `Creator` variant (all else removed).
- `page` state is replaced with a const assertion or comment indicating Creator-only behavior (no need for mutable state).
- Page selection callback `on_sel` (around line 400–404) is removed entirely; no dispatch on page change.

**Input Required:**
- Locate the `pub enum PageKind` definition (line 29–32).
- Locate the `let page = use_state(|| PageKind::Creator);` statement (line 47).
- Locate the `on_sel` callback function definition (around line 400–404) that matches and sets PageKind.
- Locate all match expressions on `*page` that generate `left_content` (line 686 onwards).
- Locate the `PipNav` instantiation and the callback passed to it (line 1359–1360).

**Specific Changes:**
1. Remove the three-line enum definition; replace with `const CURRENT_PAGE: PageKind = PageKind::Creator;` (or add a comment `// Creator is the only view; no page switching supported`).
2. Delete the `let page = use_state(...)` line entirely.
3. Delete the entire `on_sel` callback definition (approximately 5–8 lines starting at line 400).
4. Replace all references to `*page` with `PageKind::Creator` in match expressions and conditionals (e.g., `match *page { PageKind::Settings => ..., PageKind::Creator => ..., PageKind::Export => ... }` becomes `match PageKind::Creator { PageKind::Creator => ... }`).
5. Delete the conditional rendering of Creator vs. Settings vs. Export branches; keep only the Creator branch (`PageKind::Creator => html!{ ... }`).
6. Locate the `PipNav` component call (around line 1359) and remove or update to pass a no-op callback.

**Data-testid & aria-label Impact:**
- Existing testids in Creator panel remain unchanged: `panel-creator`, `canvas-shape-toggle`, `canvas-bg-toggle`, `download-button-top`, `image-size-select`.
- Remove testids: `pip-settings`, `pip-creator`, `pip-export`, `panel-settings` (Settings panel), `panel-export` (if present).

---

### File 2: `src/components/pip_nav.rs`

**Current State (entire file, ~50 lines):**
- Accepts `PipNavProps { current: PageKind, on_change: Callback<PageKind> }`.
- Renders three buttons (`pip-settings`, `pip-creator`, `pip-export`) with emoji labels and role="tab".
- Each button emits a different PageKind on click.

**Outcome:**
- Component is **eliminated entirely** (no longer needed since only Creator exists).
- Alternatively, if retaining for future extensibility, render it as an empty no-op or convert to a simple style placeholder.

**Input Required:**
- The entire `src/components/pip_nav.rs` file (all ~50 lines).
- The import of `PipNav` in `split_layout.rs` (line 11 or similar in use statements).
- Any mod declaration for `pip_nav` in `src/components/mod.rs`.

**Specific Changes:**
1. Delete `src/components/pip_nav.rs` file entirely.
2. Remove the import `use crate::components::pip_nav::PipNav;` from `split_layout.rs`.
3. Remove the mod declaration line `pub mod pip_nav;` from `src/components/mod.rs` (if present).
4. Remove the instantiation of `<PipNav ... />` in the splitlayout-left-header toolbar (line ~1359).

**Alternative (if retaining for future use):**
- Mark the file as deprecated; convert all button emissions to no-ops.
- Replace the entire component body with a comment: `// Deprecated: page switching removed as of task 110. Only Creator view is active.`
- Keep the file for now but render an empty fragment `html!{}`.

---

### File 3: `src/components/settings_panel.rs`

**Current State:**
- Renders a full Settings UI panel with theme toggle (light/dark UI buttons or controls).
- Theme selector is embedded somewhere in the panel layout (exact line location to be determined by grep search for "theme" or "light" | "dark" keywords).

**Outcome:**
- The theme toggle UI fragment remains functional but is **extracted** into a reusable scope accessible from `split_layout.rs`.
- The SettingsPanel itself is **marked deprecated** with a note but left in place (to avoid cascade removals per task scope).

**Input Required:**
- Identify the exact HTML structure for the UI theme toggle (buttons, labels, classes, testids).
- Identify the callback function that handles theme state updates (likely `on_theme_change` or similar that updates an `AppSettingsContext`).
- Identify the `use_context::<AppSettingsContext>()` line that accesses the theme context.

**Specific Changes:**
1. In `settings_panel.rs`, add a **public helper comment** at the top: `// DEPRECATED: SettingsPanel is no longer rendered in the UI; theme selector has been moved to the top navigation bar. This file is retained for reference but should be removed in a future cleanup task.`
2. Do **not** refactor the internal code of SettingsPanel or extract it into a new function; instead, note exactly how the theme toggle is wired so split_layout.rs can replicate the pattern.
3. If the theme context logic is simple (e.g., `let app_settings = use_context::<AppSettingsContext>(); let on_theme_toggle = Callback::from(move |_| app_settings.set_theme(!*theme))`), document this pattern in a comment for the implementor.

**Data-testid Impact:**
- If SettingsPanel had `data-testid="panel-settings"`, this will be removed (panel is not rendered).
- The theme toggle testid (if it exists in SettingsPanel, e.g., `data-testid="ui-theme-toggle-settings"`) will be moved to split_layout.rs top bar.

---

### File 4: `src/components/split_layout.rs` — Theme Toggle Integration

**Location:** In the `splitlayout-left-header` toolbar section, currently around line 1358–1361.

**Current State:**
- Contains `<PipNav current={*page} on_change={on_sel} />` button group and a `Hide` button.
- Does NOT contain a theme selector.

**Outcome:**
- Replace PipNav with a new theme toggle button/control.
- New control renders next to the Hide button.
- Theme toggle has `data-testid="ui-theme-toggle"` and `aria-label="Toggle UI theme"`.
- Control is wired to the same context callback that currently updates theme in SettingsPanel.

**Input Required:**
- The exact HTML structure of the theme toggle from settings_panel.rs (buttons, icons, labels).
- The context import and wiring pattern: `use crate::settings::AppSettingsContext;` (or similar).
- The callback function signature for theme changes (e.g., `Callback::from(move |_| { /* toggle theme */ })`).

**Specific Changes:**
1. Add a `use_context::<AppSettingsContext>()` call near the top of the component function (after orchestrator and other context hooks, around line 100–120).
2. Create a theme toggle callback that accesses the context and flips the theme state (declaratively: "create a callback that accesses AppSettingsContext and calls a toggle or set function on the theme").
3. In the `splitlayout-left-header` toolbar div (around line 1358), after or before the Hide button, add a new inline button group with two buttons (Light/Dark icons) or a radio control that toggles theme.
4. Assign testid `ui-theme-toggle` to the container or control.
5. Assign `aria-label="Toggle UI theme"` to the control.
6. Wire the callback to the button click handler (`onclick={theme_toggle_cb.clone()}`).

**CSS Classes Used:**
- The control should use the same `.icon-btn` class as adjacent buttons (shape toggle, canvas background toggle) for visual consistency.
- Apply `.theme-control` or similar grouping class if needed for layout spacing.

---

### File 5: `style/components/splitlayout.css`

**Current State:**
- Defines `.splitlayout-left-header` styling with flex or grid layout for the toolbar.
- Currently accommodates PipNav buttons and a Hide button.

**Outcome:**
- `.splitlayout-left-header` adjusted to accommodate theme toggle button alongside Hide button.
- Layout remains responsive and does not overflow on narrow viewports (>= 360px).

**Input Required:**
- Current flex/grid properties of `.splitlayout-left-header`.
- Current width, gap, or margin values.
- Any responsive media queries affecting the toolbar layout.

**Specific Changes:**
1. Locate the `.splitlayout-left-header` rule in the file.
2. If the toolbar uses `display: flex`, ensure the flex direction and wrap behavior accommodate an additional control; no hard width constraints that prevent wrapping.
3. Adjust `gap` or `margin` between controls if needed; document the new layout as "Hide button (left), theme toggle group (center or right), [Hide label if present]".
4. If PipNav had specific width allocations, remove those; the new layout is simpler and naturally constrained.
5. Add a responsive rule for screens <= 640px (if not already present) to ensure the theme toggle remains accessible on small screens (may require icon-only rendering or a collapsible menu).

**CSS Classes Modified:**
- No new CSS classes introduced; reuse `.icon-btn` for theme toggle buttons.

---

### File 6: `src/components/mod.rs`

**Current State:**
- Contains a line `pub mod pip_nav;` (if file is organized this way) or similar module declaration.

**Outcome:**
- Module declaration for `pip_nav` is removed.
- Module export is removed if it exists (`pub use pip_nav::*;` or similar).

**Input Required:**
- Locate the `pub mod pip_nav;` line in `src/components/mod.rs`.

**Specific Changes:**
1. Delete the `pub mod pip_nav;` line.
2. Remove any `pub use pip_nav::*;` line if present.

---

### File 7: `README.md`

**Current State:**
- Contains a section describing the UI as having three tabs: Settings, Creator, Export (exact wording and section name to be determined).

**Outcome:**
- UI overview section updated to state that Creator is the only view.
- Remove or update any user-facing documentation referencing tab switching.

**Input Required:**
- Locate the section header mentioning "UI Architecture", "Sidebar", "Panels", or "Navigation" in README.md.
- Identify the paragraph describing the three tabs.

**Specific Changes:**
1. Find the section (e.g., "## UI Architecture" or similar).
2. Remove text like "The sidebar offers three tabs: Settings (for theme selection), Creator (for editing), and Export (for rendering options)."
3. Replace with: "The Creator view is the primary UI. It includes layer editing, synthesizer controls, image size selection, and export/download functionality. The light/dark UI theme can be toggled in the top navigation bar."
4. Ensure no references to "Settings tab" or "Export tab" remain in user-facing sections.

---

### File 8: `tests/` or integration test files

**Current State:**
- Tests may assert state transitions like `page.is(PageKind::Settings)` or verify that PipNav buttons are clickable.

**Outcome:**
- Any tests asserting old PageKind variants are removed or updated.
- Tests that verify the three tabs exist are removed.
- A new smoke test is added verifying the theme toggle is present in the top bar.

**Input Required:**
- Grep for test assertions containing `PageKind::Settings`, `PageKind::Export`, `pip-settings`, `pip-creator`, `pip-export`, `pip_nav` references.

**Specific Changes:**
1. Locate all test files under `tests/` or inline `#[cfg(test)]` modules that reference PageKind or pip_nav.
2. Remove or comment out tests that check "Settings tab can be active" or "Export tab shows canvas controls".
3. Update any remaining tests that expect `PageKind::Creator` to always be active (trivial change, no-op since it's now the only state).
4. Add a new test (or update an existing UI smoke test) to assert: `let html = render_split_layout(); assert!(html.contains("data-testid=\"ui-theme-toggle\""));` (conceptual; exact test framework TBD).

**Include in Test Output:**
- Verify that the theme toggle callback is called when the button is clicked (if using a component testing framework).
- Verify that no console errors appear when rendering the top bar without PipNav.

---

### File 9: `CHANGELOG.md`

**Current State:**
- Lists unreleased changes under an "## Unreleased" section.

**Outcome:**
- New entry added documenting the UI consolidation.

**Input Required:**
- Locate the "## Unreleased" section header.

**Specific Changes:**
1. Under "## Unreleased", add a new entry: `**UI:** Consolidated Settings/Creator/Export tabs to Creator-only view; UI theme selector moved to top navigation bar.`
2. Keep the entry concise; no need for implementation details.

---

### File 10: `AGENTS.md` (optional but recommended)

**Current State:**
- May contain guidance on SplitLayout or page/tab management.

**Outcome:**
- Add a note clarifying that Creator is the permanent default view and page switching is no longer supported.

**Input Required:**
- Locate any section mentioning "SplitLayout", "PageKind", "page selection", or "tabs".

**Specific Changes:**
1. If a section exists, append: "**Update (task 110):** SplitLayout now defaults to Creator view permanently; page switching has been removed. PageKind enum is internal and contains only the Creator variant."
2. If no SplitLayout section exists, add a new bullet under the "Render orchestration contract" or a new "SplitLayout configuration" subsection.

---

## Implementation Verification Sequence

**Step 1: Structural Changes** (split_layout.rs, pip_nav.rs, mod.rs)
- After completing: `cargo check` should report no undefined references to `PageKind::Settings` or `PageKind::Export`.
- Build must succeed with no "unused variable" warnings for old `page` state.

**Step 2: Theme Context Wiring** (split_layout.rs context integration)
- After completing: `cargo check` must verify that `AppSettingsContext` is correctly imported and used.
- Callback signature must match the established context update pattern.

**Step 3: CSS & Layout** (splitlayout.css, pip_nav.css removal)
- After completing: Visual inspection in WASM preview shows theme toggle visible and not overlapping with Hide button.
- Responsive layout is functional on 360px and 1200px widths.

**Step 4: Test Updates**
- After completing: `cargo test -p pf-synth-preset-editor --quiet` runs without failures.
- Old PageKind assertions are removed; no "undefined PageKind variant" errors.

**Step 5: Documentation** (README, CHANGELOG, AGENTS)
- After completing: grep for "Settings tab" or "Export tab" returns no results in user-facing docs.
- CHANGELOG mentions the consolidation.

**Final Validation:**
- Run `trunk serve` and manually verify: theme toggle works, all Creator controls visible, no console errors.
- Tab through controls; focus order is logical.

## Test Audit & Updates

### Test Search Targets

Use these grep patterns to locate tests that must be updated or removed:
- `grep -r "PageKind::Settings\|PageKind::Export" tests/ src/` — identifies hardcoded state assertions.
- `grep -r "pip-settings\|pip-creator\|pip-export" tests/` — identifies DOM testid checks for tab buttons.
- `grep -r "panel-settings\|panel-export" tests/` — identifies rendered panel assertions.
- `grep -r "\.page(" tests/` — identifies any page state access in test setup or assertions.

### Test Removal/Update Checklist

For each test found via the above patterns:
1. **Test asserts "Settings tab is active"** → Remove the test entirely; this state is no longer reachable.
2. **Test asserts "Export tab shows canvas"** → Remove the test; canvas is always visible in Creator view.
3. **Test clicks Settings/Export tab button and checks state change** → Remove the test; buttons don't exist.
4. **Test verifies all three tabs are rendered** → Remove the test; only Creator view exists.
5. **Test checks `page == PageKind::Creator` in setup** → This is trivial now (always true); keep but consider removing if it's boilerplate.

### New Test to Add

**Smoke Test: Theme Toggle Presence**
- **Location:** Add to `tests/integration_tests.rs` or the existing UI test module.
- **Test name:** `test_theme_toggle_in_top_bar` (or similar).
- **Assertion:** Render the SplitLayout component and verify that an element with `data-testid="ui-theme-toggle"` exists in the DOM.
- **Semantics:** Verify that pressing or clicking the theme toggle button invokes the theme context callback (if using a component-level test harness).
- **Success criteria:** The test passes without panics; the testid is found in the rendered HTML.

**Smoke Test: No PipNav Components**
- **Test name:** `test_pip_nav_removed_from_layout`.
- **Assertion:** Render the SplitLayout component and verify that no element with `data-testid` matching `"pip-settings"`, `"pip-creator"`, or `"pip-export"` exists.
- **Success criteria:** All three queries return no matches.

### Manual QA Checklist (WASM Preview)

Execute these steps after build completion (`trunk serve`):

1. **Page Load:**
   - Open the app in Firefox or Chrome.
   - Verify no console errors appear in DevTools (F12 → Console tab).
   - Confirm the layout is visible and responsive.

2. **Tab/Menu Verification:**
   - Visually inspect the sidebar header area (top-left toolbar).
   - Confirm no Settings (⚙️), Export (🖼️) buttons are visible.
   - Confirm only the Creator view is displayed on the left sidebar.

3. **Theme Toggle Inspection:**
   - Locate the theme toggle in the top navigation bar (near the Hide button).
   - Verify it has two or more clickable states (light/dark icons or buttons).
   - Click the toggle and observe that the UI background changes from light to dark (or vice versa).
   - Confirm the toggle has an observable label or tooltip when hovered (e.g., "Toggle UI theme").

4. **Control Accessibility:**
   - Verify all Creator controls are present and functional:
     - Shape toggle (□ and ◯ buttons) — click each and observe canvas shape changes.
     - Canvas background toggle (☀ and ☾ buttons) — click each and observe canvas background changes.
     - Download button (labeled "Download") — hover and verify not disabled (or disabled if no render present).
     - Image size select (dropdown) — click and select a size; verify canvas dimensions update.
   - Verify the layer list, activations grid, and synthesizer controls are visible and editable.

5. **Keyboard Navigation:**
   - Press Tab repeatedly starting from the top of the page.
   - Verify focus moves logically through: Hide button → Theme toggle → Canvas controls → Download button → Sidebar content.
   - Confirm no focus traps or illogical jumps.

6. **Responsive Testing (e.g., 360px narrow view):**
   - Resize the browser window to 360px width.
   - Verify the top bar does not overflow; controls remain clickable or gracefully wrap.
   - Verify no visual corruption or text overflow on the theme toggle or Hide button.

7. **Multi-Control Integration:**
   - Trigger a render (by modifying preset or manually requesting render).
   - Confirm that while rendering, the Download button becomes disabled (or shows loading state).
   - Confirm that the theme toggle, canvas background toggle, and shape toggle remain responsive and independent.

### Test Verification Command

After all test updates are complete, run:
```
cargo test -p pf-synth-preset-editor --quiet
```

Expected outcome: All tests pass; no "undefined PageKind variant" errors; no "unused import" warnings for pip_nav.

## Edge Cases & Handling

### 1. Narrow Viewports (< 360px Width)

**Scenario:** User resizes browser to a very narrow width or loads on a mobile device.

**Expected Behavior:** All controls remain accessible without horizontal scroll.

**Implementation Check:**
- Verify `.splitlayout-left-header` uses flexbox with `flex-wrap: wrap` or similar responsive strategy.
- Confirm that buttons in the toolbar (Hide, theme toggle) have relative sizing (em/rem or flex) rather than fixed pixel widths.
- If wrapping is not acceptable, add a media query (e.g., `@media (max-width: 360px)`) that switches theme toggle to icon-only or uses a collapsible menu (out of scope for this task; defer if needed).
- **Verification:** Manually resize to 360px in browser DevTools; confirm no horizontal scroll bar appears and all buttons remain clickable.

### 2. Existing localStorage/sessionStorage with Old Page Selection

**Scenario:** User had previously saved a preference to stay on the Settings or Export tab (if the app ever persisted page selection).

**Expected Behavior:** App loads without error; defaults to Creator view.

**Implementation Check:**
- Confirm that the app does **not** load page state from localStorage (grep for `localStorage.getItem("page")` or similar).
- If it does, verify that the initialization logic gracefully handles an unknown page kind (defaults to Creator).
- Verify that there is no URL routing like `?page=settings` that external bookmarks could follow (check for route parsing in app initialization).
- **Verification:** Manually check browser DevTools Storage tab; remove any stored page selection; reload app and confirm Creator loads as default.

### 3. Removed PageKind Variants in Conditionals

**Scenario:** Code elsewhere in the application references `PageKind::Settings` or `PageKind::Export` in a conditional that was missed during refactoring.

**Expected Behavior:** Code does not compile; error messages clearly indicate the undefined variant.

**Implementation Check:**
- After removing variants, run `cargo check` immediately.
- Address all compiler errors; they will point directly to unused references.
- If a conditional is unreachable (e.g., `match *page { PageKind::Creator => ..., PageKind::Settings => unreachable!() }`), remove the dead arm.
- **Verification:** `cargo check --quiet` produces zero errors and zero warnings about undefined PageKind variants.

### 4. AppSettingsContext Theme Updates in Top Bar

**Scenario:** Theme toggle in the top bar is wired to the AppSettingsContext but the context is not available in split_layout.rs or the callback is not invoked correctly.

**Expected Behavior:** Clicking theme toggle changes the UI theme (background colors, text colors, etc.).

**Implementation Check:**
- Verify `use_context::<AppSettingsContext>()` succeeds (does not return None).
- Verify the callback closure captures the context handle and calls the appropriate setter (e.g., `app_settings.toggle_theme()` or similar).
- If context is None, the component still renders but the callback does nothing; log a warning (crate::log) for debugging.
- **Verification:** Click theme toggle in WASM preview; observe UI light/dark mode changes; check browser console for any warnings.

### 5. CSS Class Conflicts with Theme Toggle

**Scenario:** The new theme toggle uses `.icon-btn` class, but that class has conflicting styles (e.g., hardcoded width that doesn't fit two adjacent buttons).

**Expected Behavior:** Theme toggle buttons are styled consistently with existing icon buttons (shape, canvas background toggles) and layout flows without overflow.

**Implementation Check:**
- Compare `.icon-btn` styling with the existing shape and canvas background toggles (already in use in Creator panel).
- If widths or gaps are conflicting, adjust `.splitlayout-left-header` flex gap or justify-content.
- Avoid adding new CSS classes; reuse existing tokens.
- **Verification:** Visually inspect top bar in WASM preview; confirm theme toggle is aligned and spaced consistently with Hide and shape toggle buttons.

### 6. Missing Test Coverage After Removal

**Scenario:** A test file references `pip_nav::PipNav` or a test setup creates a mock `PageKind` that no longer compiles.

**Expected Behavior:** All tests compile and pass.

**Implementation Check:**
- After removing pip_nav.rs and PageKind variants, run `cargo test --no-run` to attempt compilation without execution.
- Address all compiler errors in test code by removing or updating assertions.
- Ensure at least one smoke test verifies the theme toggle is rendered in the top bar.
- **Verification:** `cargo test -p pf-synth-preset-editor --quiet` runs and all tests pass.

### 7. Focus Management Without PipNav

**Scenario:** Keyboard navigation previously allowed user to Tab through three tab buttons before entering sidebar content; now those buttons are gone.

**Expected Behavior:** Tab order remains logical; focus moves from theme toggle (top bar) directly into sidebar content(first focusable element in Creator panel, typically the layer list or a search input).

**Implementation Check:**
- Review the focus order: Hide button → Theme toggle → [Enter sidebar] → First focusable in Creator panel.
- Verify no negative tabindex is used that would hide controls from keyboard navigation.
- Test with keyboard (Tab/Shift+Tab) in WASM preview.
- **Verification:** Press Tab starting from the top of the page and confirm the focus outline moves in logical order with no gaps or unexpected jumps.

### 8. PipNav CSS File Leftover

**Scenario:** `style/components/pip_nav.css` exists but is no longer imported or used.

**Expected Behavior:** File can be safely deleted or the import is removed from the main stylesheet.

**Implementation Check:**
- Check if `style/components/pip_nav.css` exists.
- If it does, search for imports of this file in the main stylesheet or component (e.g., `@import "components/pip_nav";`).
- Remove the import and optionally delete the file.
- **Verification:** `cargo check` and `trunk serve` build without warnings about missing stylesheets.

## Quality Gates

- Build: `cargo check --quiet` — PASS
- Tests: `cargo test -p pf-synth-preset-editor --quiet` — PASS
- Lint: `cargo clippy` — PASS (or justified #[allow] with TODO)
- Formatting: `cargo fmt` — no changes needed

## Risks & Mitigations

### Risk 1: Cascade Compilation Errors from PageKind Removal

**Risk:** Removing `PageKind::Settings` and `PageKind::Export` variants causes compiler errors throughout the codebase that are difficult to track and fix.

**Mitigation Strategy:**
1. After removing the enum variants, immediately run `cargo check --quiet` to generate a full error list.
2. Each error message will explicitly state the file and line number of the undefined reference.
3. Address errors in this order: (a) split_layout.rs references (primary file), (b) pip_nav.rs references, (c) test files, (d) any other module imports.
4. Use a systematic search: `grep -n "PageKind::Settings\|PageKind::Export" src/` and `grep -n "PageKind::Settings\|PageKind::Export" tests/` to validate completeness.

### Risk 2: Theme Callback Context Unavailable

**Risk:** The theme toggle callback in split_layout.rs attempts to access `AppSettingsContext` via `use_context()` but the context is not provided (returns None), causing the toggle to become a no-op.

**Mitigation Strategy:**
1. Verify that `AppSettingsContext` is provided by the app-level provider (e.g., in `app_provider.rs` or main component).
2. Add a fallback in the callback: if context is None, log a warning (crate::log) instead of panicking.
3. Test in WASM preview: click theme toggle and observe console output; if None is logged, investigate context provider hierarchy.
4. Confirm that the same context works in SettingsPanel (it currently does, per task precondition); if it does there, it will work in split_layout.rs.

### Risk 3: Responsive Layout Breaks on Narrow Screens

**Risk:** Adding the theme toggle button to the top bar causes the toolbar to overflow and become unusable on screens < 640px width.

**Mitigation Strategy:**
1. Use responsive CSS media queries: `@media (max-width: 640px)` to adjust layout or hide lower-priority controls.
2. Ensure flex layout uses `flex-wrap: wrap` rather than `overflow-x: scroll`.
3. Use icon-only rendering (no text labels) on narrow screens to save space.
4. Test manually in WASM preview by resizing to 360px, 480px, and 640px widths.
5. If controls still overflow, defer the icon-only refactor to a follow-up task; for now, accept multiline wrapping.

### Risk 4: Test Suite Contains Hardcoded PageKind Assumptions

**Risk:** Test files create mock states or assert `page == PageKind::Settings` and fail to compile after enum removal.

**Mitigation Strategy:**
1. Run `cargo test --no-run` after refactoring to compile tests without executing them; this will catch all compilation errors.
2. Systematically remove or update assertions that reference the deleted variants.
3. Replace setup code that forces page state (e.g., `page.set(PageKind::Export)`) with no-op since page is now immutable.
4. Add a new smoke test verifying the theme toggle is present (to replace the removed tab-switching tests).

### Risk 5: CSS Import Orphaned After pip_nav.rs Deletion

**Risk:** `style/components/pip_nav.css` is imported in the main stylesheet but the component is deleted, potentially causing CSS parsing errors or unused CSS bloat.

**Mitigation Strategy:**
1. Search for imports of pip_nav.css: `grep -n "pip_nav" style/**/*.css` or `grep -n "pip-nav" style/design_tokens.css`.
2. Remove the import line if found.
3. Optionally delete the orphaned CSS file.
4. Run `trunk serve` to verify no CSS parsing errors appear.

### Risk 6: PipNav Props Interface Change Not Propagated

**Risk:** PipNavProps references PageKind or the on_change callback is called from elsewhere in the codebase beyond split_layout.rs.

**Mitigation Strategy:**
1. If pip_nav.rs is deleted entirely (preferred), there are no downstream users to worry about.
2. If pip_nav.rs is retained as a stub or deprecated component, update its Props to accept immutable (Page-less) parameters.
3. Use `cargo check` to verify no other files instantiate PipNav.
4. If instances are found, update them to use the new (simplified) props or remove the component instance.

### Risk 7: Theme Selector Callback Wiring Incomplete

**Risk:** The theme toggle in the top bar is rendered but clicking it does nothing because the callback is not correctly wired to the context update function.

**Mitigation Strategy:**
1. Study the existing theme toggle implementation in SettingsPanel: replicate the exact callback pattern.
2. Test the callback in isolation: add a console.log or crate::log statement in the callback to confirm it fires on click.
3. Verify the context update function is called: test in WASM preview by clicking theme toggle and confirming UI colors change.
4. If UI does not change, inspect browser DevTools Console and Styles tab to confirm theme classes are being applied.

### Risk 8: Existing User Sessions Restore Old Page State

**Risk:** If the app persisted page state in localStorage, a user's saved preference for "Export" page would cause a mismatch if the enum variant is removed.

**Mitigation Strategy:**
1. Verify that the app does NOT persist page state (check split_layout.rs initialization; grep for `localStorage.get` or `sessionStorage.get`).
2. If it does, add migration logic: when restoring state, filter out invalid page kinds and default to Creator.
3. Test: open browser DevTools Storage tab, manually add a "page: export" entry to localStorage, reload the app, and confirm it loads Creator without error.

## Rollback / Roll-forward

- **Rollback:** Restore the original `PageKind` enum with all three variants, reinstate PipNav buttons, and restore the page selection callback in split_layout.rs. Revert theme selector to SettingsPanel only. Git revert the commit or manually restore files.
- **Roll-forward:** If issues found post-merge, a follow-up task can further refactor the top chrome bar layout or extract theme selector to a dedicated component for reusability.

## Docs Impact

- README.md — "UI Architecture" section: update to reflect Creator-only view; remove reference to Settings/Export tabs.
- docs/UI_LAYOUT_SPEC.md — update section on page/tab structure if it exists; clarify Creator is the canonical layout.
- CHANGELOG.md — Unreleased: "**UI:** Consolidated Settings/Creator/Export tabs to Creator-only view; UI theme selector moved to top navigation bar."
- AGENTS.md — Append note: "SplitLayout Default: as of task 110, PageKind is no longer exposed as runtime choice; Creator is the permanent view."

## Definition of Done

### Code Changes Complete
- [ ] `PageKind` enum in `src/components/split_layout.rs` contains only the `Creator` variant; `Settings` and `Export` variants are removed.
- [ ] The `let page = use_state(...)` state is removed or replaced with a const/comment indicating immutable Creator-only behavior (no more `page.set()` calls anywhere).
- [ ] The `on_sel` callback in `src/components/split_layout.rs` is deleted entirely; no function generates page change events.
- [ ] The `<PipNav ... />` component instantiation is removed from `src/components/split_layout.rs` (line ~1359).
- [ ] The file `src/components/pip_nav.rs` is deleted or marked as deprecated; module declaration is removed from `src/components/mod.rs`.
- [ ] Theme toggle button is present in the `.splitlayout-left-header` toolbar with `data-testid="ui-theme-toggle"` and `aria-label="Toggle UI theme"`.
- [ ] Theme toggle callback is wired to `AppSettingsContext` and correctly invokes the theme update function.
- [ ] All match expressions on `*page` in `split_layout.rs` are replaced with `PageKind::Creator` or removed if they become unreachable.
- [ ] The Creator panel left-content branch is the only rendered output; Settings and Export branches are deleted.

### CSS & Layout Adjustments Complete
- [ ] `.splitlayout-left-header` flex layout accommodates theme toggle alongside Hide button without overflow.
- [ ] Responsive CSS rule exists for screens <= 640px (if needed) to prevent horizontal scroll.
- [ ] Theme toggle buttons use `.icon-btn` class for visual consistency with existing toggles (shape, canvas background).
- [ ] No orphaned CSS files or unused imports (e.g., `pip_nav.css` is deleted or import is removed).

### Tests Updated
- [ ] All tests referencing `PageKind::Settings` or `PageKind::Export` are removed or updated.
- [ ] All tests searching for `data-testid="pip-settings"`, `"pip-creator"`, `"pip-export"` are removed.
- [ ] Any test that mocks or asserts page state change is removed or simplified to no-op (page is no longer mutable).
- [ ] New smoke test added: `test_theme_toggle_in_top_bar` verifies theme toggle is rendered with correct testid.
- [ ] New smoke test added: `test_pip_nav_removed_from_layout` verifies no Settings/Export buttons exist.
- [ ] `cargo test -p pf-synth-preset-editor --quiet` passes with zero failures and zero "undefined PageKind" errors.

### Documentation Updated
- [ ] README.md: removed all references to "Settings tab" and "Export tab"; clarified Creator is the only view.
- [ ] README.md: documented how to access theme toggle in the top navigation bar.
- [ ] CHANGELOG.md: added entry under Unreleased: "**UI:** Consolidated Settings/Creator/Export tabs to Creator-only view; UI theme selector moved to top navigation bar."
- [ ] AGENTS.md (if applicable): added note clarifying Creator-only behavior and PageKind removal.

### Build & Verification
- [ ] `cargo fmt` completes without warnings; code formatting is consistent.
- [ ] `cargo check --quiet` produces zero errors and zero new warnings about undefined PageKind variants.
- [ ] `cargo clippy` produces zero new warnings (existing warnings are expected; don't add new ones).
- [ ] `cargo test -p pf-synth-preset-editor --quiet` passes within 3 minutes; all tests green.
- [ ] Manual WASM preview (`trunk serve`) loads without console errors; theme toggle is visible and functional.

### Manual QA Checklist Complete
- [ ] Visual inspection confirms: no Settings (⚙️) or Export (🖼️) tabs visible in sidebar.
- [ ] Only Creator view is displayed after app load.
- [ ] Theme toggle is accessible in top navigation bar near the Hide button and functions correctly (UI colors change on click).
- [ ] All Creator controls remain functional and visible: shape toggle, canvas background toggle, download button, image size select, layer list, activations grid, synthesizer controls.
- [ ] Keyboard Tab navigation flows logically through top bar controls and into sidebar without focus traps.
- [ ] Responsive layout test passed at 360px, 640px, and 1200px widths (no horizontal scroll, all controls accessible).
- [ ] No console errors or warnings appear in DevTools Console tab during typical usage (render, toggle controls, navigate).

### Outcome Document
- [ ] File `task-outcomes/110-dead-ui-removal.md` is created with a summary of changes, file listing, rationale for deprecations, and any follow-up tasks identified.

### Ready for Merge
- [ ] All checks above are green (code, tests, docs, manual QA).
- [ ] Code review approved by principal engineer or senior reviewer.
- [ ] Branch name matches task file name: `110-dead-ui-removal` ↔ `tasks/110-dead-ui-removal.md`.
- [ ] Commit message clearly states: "Task 110: Remove Settings/Export tabs, consolidate to Creator-only view, move theme selector to top bar."
