# N2 — A11y overview and refactor

Status: completed
Owner: claro-fix
Branch: n2-a11y-overview-and-refactor
Related: Tasks 15, 17, 19, 20, 21; SplitLayout/History/PrimaryCanvasRow

## Goal
Catalog all accessibility (a11y) implementations across the app, define a consistent and extensible standard (norm), and refactor to enforce it across components. Ensure deterministic roles/labels, keyboard support, and test coverage.

## Why now
- Multiple areas already implement a11y (toasts, thumbnails, grid roles, focus order), but conventions are scattered.
- Recent history/preview work added new aria labels, titles, and discoverability affordances; this is a good baseline to standardize.

## Scope
- Inventory all current a11y usage (roles, aria-*, keyboard handlers, focus order, tooltips/titles, tab stops).
- Define a11y norms: naming, roles, label patterns, keyboard interaction, and testing guidelines.
- Extract helpers/utilities for consistent application.
- Refactor components to conform; add/adjust tests.
- Update docs (README + docs/a11y/*) and add a small checklist for future features. (IMPLEMENTATION.md was deprecated during execution; references removed.)

Concrete code touchpoints (from source audit):
- SplitLayout (`src/components/split_layout.rs`)
  - Left panels already wrap sections with `role="region"` and aria-labels (Presets/Render Controls/Settings). Ensure outer container landmark (`role="main"`) and consistent labels.
  - Wire Esc to clear transient selection when applicable (align with norm’s universal keyboard rule).
- PrimaryCanvasRow (`src/components/primary_canvas_row.rs`)
  - Current canvas uses `role="img"` with aria-label; previous canvas also `role="img"`. Standardize labels via helpers.
  - Single vs two-up layout: ensure the recent chip uses `aria-hidden="true"` and container has a sensible label.
- HistoryStrip (`src/components/history_strip.rs`)
  - Container `role="listbox"`, items `role="option"` with `aria-selected`. Thumbs include `title` and `alt` on `<img>`; previous carries action suffix.
  - Adopt helper-built labels; confirm Prev/Next buttons have aria-labels and disabled state conveyed.
- PipNav (`src/components/pip_nav.rs`)
  - `role="tablist"` and `role="tab"` with `aria-selected`. Add `aria-controls` linkage if IDs are stable, else document rationale.
- RenderControls (`src/components/render_controls.rs`)
  - Spinner `aria-live="polite"`; postbox `role="log"`. Ensure the live region `#postbox-live` behavior matches the norm (off by default; set by events).
- ToastHost (`src/components/toast.rs`) and StatusAnnouncer (`src/components/status_announcer.rs`)
  - Both use `role="status"`/`aria-live="polite"`; verify dedupe semantics and polite announcements per norm, leave markup stable.
- SettingsPanel (`src/components/settings_panel.rs`)
  - Inputs should include labels; ensure implicit labels are discoverable; add aria-labels where necessary for toggle buttons.

## Deliverables
- docs/a11y/norm.md — The authoritative a11y standard for this app.
- src/a11y.rs — Small helper module for building aria labels, setting roles, and composing attributes (Yew-friendly); minimal, no macro unless needed.
- Refactors to components: SplitLayout, HistoryStrip, PrimaryCanvasRow, ActivationsGrid, ToastHost, PipNav; plus any pages using roles/labels.
- Tests: WASM integration assertions for roles/labels/tab order; unit tests for any pure helpers.
- Lint hooks: a few targeted clippy allows/reminders plus a checklist in PR templates (docs-only in this task).

## Norms to define (first draft)
- Roles & landmarks
  - Application shell: role="application" on root; regions use role="main|complementary|region|navigation" with aria-label.
  - Lists/strips: role="list" | grid-style if keyboard navigation needed; children role="listitem" or button-like.
  - Data grids/controls: role="grid" with 1-based aria-rowindex/aria-colindex where applicable.
- Labels
  - aria-label strings start with subject, then a short descriptor; hash prefixes allowed in parentheses.
  - For dynamic canvas snapshots: "Current snapshot <hash8>"; previous: "Previous snapshot <hash8>"; add action suffix when interactive (e.g., " – Restore to Easel").
- Keyboard
  - Universal: Esc clears transient selection/previews; Tab order follows left→right, top→bottom; Enter/Space activate focused buttons.
  - Pips and thumbnails: Arrow key navigation optional later; Tab alone acceptable for now.
- Tooltips/titles
  - Use title for simple hints; if essential, pair with aria-describedby to a visually-hidden element.
- Determinism
  - No time-based labels; stable order; attribute values deterministic in tests.

## Plan
1) Inventory (read-only)
   - Grep roles/aria across src; list findings in docs/a11y/inventory.md.
   - Cross-check with IMPLEMENTATION.md sections: 15 (toasts), 17 (grid roles), 19 (focus/regions), 20 (thumbs), 21 (aria-live).
2) Norm drafting
   - Author docs/a11y/norm.md with concrete patterns, examples, and anti-patterns.
   - Add testing guidance (what to assert and how).
3) Utilities
   - Create src/a11y.rs with small helpers:
     - label_snapshot_current(hash8: &str) -> String
     - label_snapshot_previous(hash8: &str, with_action: bool) -> String
     - set_region_attrs(el, role, label) — only if needed; otherwise rely on component props.
   - Keep it simple and dependency-free.
4) Refactors (incremental, safe)
  - HistoryStrip (`src/components/history_strip.rs`): DONE (helpers adopted, label standardization, Escape behavior verified).
  - PrimaryCanvasRow (`src/components/primary_canvas_row.rs`): DONE (helpers adopted, deterministic labels).
  - SplitLayout (`src/components/split_layout.rs`): DONE (application + main landmarks, Escape normalization).
  - ToastHost: left unchanged (already conforms; verification logged in inventory).
  - ActivationsGrid: DEFERRED to Task N7 (`n7-activations-grid-accessible-and-virtualized`).
5) Tests
   - Expand tests/history_layout_wasm.rs to assert:
     - aria-label format for current/previous matches norm.
     - title on Previous thumbnail present and correct.
     - Tab order reaches thumbnails; Esc clears selection.
   - Unit tests for a11y helpers in src/a11y.rs.
6) Docs & enforcement
  - Add docs/a11y/checklist.md for reviewers (DONE).
  - README updated with a11y norm reference (IMPLEMENTATION.md deprecated) (DONE).
  - Optional CI grep note captured in outcome file (DEFERRED follow-up).

## Acceptance
- A written a11y norm exists under docs/a11y/ and is referenced from README. (MET)
- Components touched use standardized roles/labels per the norm. (MET)
- WASM tests include: label format checks, restore suffix on Previous, Esc clearing selection, focusable navigation buttons. (MET)
- Unit tests for a11y helpers pass. (MET)
- Build/tests PASS. (MET)
- ActivationsGrid grid semantics explicitly deferred to N7. (DOCUMENTED)

## Risks & mitigations
- Over-constraining labels may reduce flexibility: keep helpers opt-in and allow custom tails.
- Surfacing too many attributes can clutter components: prefer helpers and localized props.
- Browser differences for title/tooltip: assert attribute presence, not native tooltip display.

## Next
- (Deferred) ActivationsGrid semantics and virtualization polish → Task N7.
- Optional: Add Tab traversal order wasm test.
- Optional: CI grep for forbidden aria patterns.

All primary N2 objectives are complete; no further action under this task.