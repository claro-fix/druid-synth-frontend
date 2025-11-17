PFSE A11y Norm (draft)

- Landmarks: root role=application; regions role=main|navigation|complementary|region with aria-label.
- Lists/strips: role=list or listbox; children role=listitem or option; aria-selected if applicable.
- Data grids: role=grid; 1-based aria-rowindex/aria-colindex; mode-specific roles (checkbox/spinbutton).
- Snapshot labels: "Current snapshot <hash8>", "Previous snapshot <hash8>"; suffix " – Restore to Easel" when actionable.
- Live regions: role=status, aria-live=polite; dedupe noisy messages.
- Keyboard: Esc clears previews; Tab left→right/top→bottom; Enter/Space activate.
- Determinism: No time-based labels; stable attribute values for tests.
