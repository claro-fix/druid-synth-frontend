Inventory (updated)

List of current ARIA roles, labels, and helper usage. Update whenever components change.

SplitLayout:
- Root wrapper: role="application" aria-label="PF Synth Preset Editor".
- Right pane: role="main" aria-label="Canvas and History".
- Left panels: role="region" (Presets, Render Controls, Settings).
- Nav pane: role="navigation" (via PipNav wrapper id region-nav).

PrimaryCanvasRow:
- Current canvas: role="img" aria-label via `label_snapshot_current`.
- Previous canvas (when present): role="img" aria-label via `label_snapshot_previous`.
- Snapshot labels deterministic (#id + hash8); no time-based values.

HistoryStrip:
- Container: role="listbox" aria-label="Snapshots history".
- Thumbnails: role="option", aria-selected, aria-label via `label_snapshot_previous` (previous) or `label_snapshot_generic` (others).
- Prev/Next buttons: aria-label present; disabled reflects edge bounds.
- Escape clears selection (global shortcut yields ClearSelection).

PipNav:
- Container: role="tablist".
- Tabs: role="tab" with aria-selected (IDs used for region focus jumps).

RenderControls:
- Spinner (loading): implicit status; ensure aria-live region present (spinner or separate status element).
- Postbox: role="log" listing recent render args.

ToastHost / StatusAnnouncer:
- ToastHost messages: role="status" aria-live="polite" (dedupe logic in API).
- StatusAnnouncer: polite live region for render start/completion.

SettingsPanel:
- Inputs rely on visible labels; toggle buttons have aria-label where text insufficient.

Snapshot Label Helpers:
- `label_snapshot_current`, `label_snapshot_previous`, `label_snapshot_generic` centralize canvas and history semantics.

Escape Semantics:
- Plain Escape: ClearSelection (history thumbnails & transient states).
- Cmd/Ctrl+Escape: Discard confirmation (Easel only).

ActivationsGrid:
- Container: role="grid" aria-rowcount (total rows), aria-busy during renders; rowgroup wraps visible cells.
- Mode toggle: role="radiogroup" (Counts/Binary) with two role="radio" options.
- Cells: Counts → role="spinbutton" with valuemin/valuemax/valuenow/text; Binary → role="checkbox" with aria-checked; all cells have aria-selected, 1-based aria-rowindex/aria-colindex and deterministic aria-label.
- Keyboard: Arrow keys, Home/End, PageUp/PageDown supported; Esc clears selection; Ctrl/Cmd+A selects only visible.
- Virtualization: Spacer divs above/below rowgroup when visible count > threshold; aria indices remain stable.

Testing Targets (WASM):
- Current/Previous canvas aria-label prefixes.
- History previous thumbnail restore suffix.
- ClearSelection via Escape.
- Prev/Next buttons focus & disabled state.
