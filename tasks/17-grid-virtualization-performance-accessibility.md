# 17 — Grid virtualization, performance & accessibility
Status: planned
Milestone: R1 (performance & a11y)
Owner: single-agent
Related: Frontend spec → Performance & Accessibility
Depends on: activations grid component in SplitLayout, selection/focus model, filters (Task 16)

## Purpose
Achieve smooth scrolling and large-dataset responsiveness while preserving keyboard navigation and ARIA semantics.

## Scope
- Virtualize grid rendering with stable item keys (prime index) and a pure viewport window calculator.
- Threshold to enable virtualization: when visible cells > 800 (configurable constant).
- Maintain an independent `focused_index` and `selection` state so focus survives unmount/remount.
- ARIA: role grid; cells role button (binary) or spinbutton (counts); aria-label with prime and value; visible focus ring.
- Keyboard navigation: arrows, Home/End, PgUp/PgDn, Ctrl+A (visible only), Esc to clear selection.
- Scroll-into-view when focus moves outside viewport window.

## Deliverables
- Virtualization helper and integration into grid component.
- Focus anchoring logic and scroll-into-view helper.
- Performance budget: ~60fps on desktop for 2000+ visible cells.

## Acceptance
- With >1000 primes, scrolling remains smooth; CPU spikes limited; no jank on selection.
- Keyboard navigation remains consistent; focus never disappears; ARIA roles validated.
- Selection + batch ops work identically with and without virtualization.

## Tasks
- [ ] Implement viewport window calc (row/column strategy or absolute positioning; choose simplest that meets perf).
- [ ] Wire virtualization on threshold; add dev-only overlay to show window/debug.
- [ ] Implement `scroll_into_view(index)` respecting current layout and padding.
- [ ] A11y roles/labels; ensure focus ring styling.
- [ ] Perf test harness (bench-like wasm test or manual metrics) and document results.

## Tests
- [ ] Wasm: focus survives virtualization window changes.
- [ ] Wasm: Ctrl+A selects only visible; Esc clears.
- [ ] Manual perf notes attached to outcomes.

## Edge Cases
- Filter changes shifting indices; ensure focus re-anchors to nearest visible neighbor.
- Rapid resize of container; window recomputed without flicker.

## Docs impact
- README: performance tips & thresholds.
- IMPLEMENTATION.md: virtualization design notes.
- CHANGELOG: Unreleased.

## Quality gates
- Build/tests PASS.
