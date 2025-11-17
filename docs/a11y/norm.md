PFSE A11y Norm (draft)

- Landmarks: root role=application; regions role=main|navigation|complementary|region with aria-label.
- Lists/strips: role=list or listbox; children role=listitem or option; aria-selected if applicable.
- Data grids: role=grid; 1-based aria-rowindex/aria-colindex; mode-specific roles (checkbox/spinbutton).
	- Grid container attributes: role="grid", aria-rowcount (total rows), aria-colcount, aria-busy during renders.
	- Cell roles: Counts → role="spinbutton" with aria-valuemin/max/now/text; Binary → role="checkbox" with aria-checked.
	- Selection: aria-selected on cells; Esc clears selection; Ctrl/Cmd+A selects only visible cells.
	- Virtualization: spacer divs above/below rowgroup when item count > threshold; indices remain 1-based and stable.
- Snapshot labels: "Current snapshot <hash8>", "Previous snapshot <hash8>"; suffix " – Restore to Easel" when actionable.
- Live regions: role=status, aria-live=polite; dedupe noisy messages.
- Keyboard: Esc clears previews; Tab left→right/top→bottom; Enter/Space activate.
	- Grid navigation: Arrow keys move focus; Home/End to first/last cell; PageUp/PageDown stride by viewport rows.
- Determinism: No time-based labels; stable attribute values for tests.
