Reviewer checklist (A11y)

- [ ] Landmarks present and labeled
- [ ] Roles/aria consistent with norm
- [ ] Snapshot and thumbnail labels match helpers
- [ ] Generic snapshot labels use `label_snapshot_generic`
- [ ] Live regions polite and deduped
- [ ] Keyboard flows (Tab clears selection, Cmd/Ctrl+Esc confirm discard, Enter/Space activate)
- [ ] Deterministic attribute values (tests can assert)
- [ ] History Escape clears selection without side effects
- [ ] No time-based or random label content
Grid-specific
- [ ] ActivationsGrid container role="grid" with correct aria-rowcount/aria-colcount and aria-busy
- [ ] Cells expose 1-based aria-rowindex/aria-colindex; aria-selected reflects selection
- [ ] Counts mode uses spinbutton valuemin/valuemax/valuenow; Binary mode uses checkbox aria-checked
- [ ] Esc clears all selection; Ctrl/Cmd+A selects only visible subset
- [ ] Virtualization spacers present when threshold exceeded; indices remain stable
