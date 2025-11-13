# Hotfix — History UX & robustness

Status: planned
Owner: single-agent
Related: Task 20 (delivered), PLAN.md (Primary Canvas Row & History Strip)
Supersedes: Draft tasks 21–24 (merged here)

## Goals (combined)
1) Thumbnail preview: Selecting a thumbnail previews that snapshot in the Primary Canvas Row (non-destructive).
2) Thumbnail restore: In Easel mode, clicking the Previous thumbnail restores parameters (same as the button).
3) Snapshot URL retention: Keep K snapshot image URLs valid independent of orchestrator LRU; revoke deterministically on buffer eviction.
4) Tests expansion: Add wasm assertions for preview and thumbnail-restore; ensure K/K−1 holds under these flows.

## Implementation details (near-ready)

### 1) Thumbnail preview wiring
- Files:
  - `src/components/split_layout.rs`
  - `src/components/primary_canvas_row.rs`
  - `src/components/history_strip.rs` (selection already emits `on_select`)
- Steps:
  1. In `split_layout.rs`, after computing `current_snapshot` and `previous_snapshot`, compute:
     - `let selected = (*selected_id).and_then(|id| (*buffer).as_slice().iter().cloned().find(|e| e.id == id));`
     - `let preview_current = selected.clone().or(current_snapshot.clone());`
     - `let preview_previous = if let Some(sel) = &selected {
            // previous = the immediate older snapshot relative to selection
            let items = (*buffer).as_slice();
            let pos = items.iter().position(|e| e.id == sel.id).unwrap_or(items.len());
            if pos >= 1 { Some(items[pos - 1].clone()) } else { None }
         } else { previous_snapshot.clone() };`
  2. Pass `preview_current` and `preview_previous` to `PrimaryCanvasRow` instead of the raw newest/previous values.
  3. Optional: Add a key handler in `split_layout.rs` (same `onkeydown` block) that clears selection on `Escape`:
     - `if key == "Escape" { selected_id.set(None); return; }`
  4. Accessibility: `PrimaryCanvasRow` already constructs aria-labels from hash prefixes; those will now reflect previewed entries automatically.
- Edge cases:
  - If selection is the newest, `preview_previous` should still resolve to the immediately older snapshot if present.
  - If selection is the only snapshot (no previous), the two-up layout will render the Previous slot with “Previous (none)”. Acceptable.

### 2) Thumbnail-based restore of Previous (Easel)
- Files:
  - `src/components/history_strip.rs`
  - `src/components/split_layout.rs`
- Steps:
  1. Extend `HistoryStripProps` with an optional `on_restore_previous: Option<Callback<()>>`.
  2. In the thumbnail `onclick` closure, when `props.show_recent` is true and `Some(id) == props.previous_id`, then:
     - If `on_restore_previous` is Some, call it and return; else fall back to selection.
     - Otherwise, keep existing `on_select.emit(id)` behavior.
  3. In `split_layout.rs`, pass the existing `on_restore_previous` callback (already defined) into `HistoryStrip` when page is Easel; pass `None` for Gallery/Info.
- Acceptance nuance:
  - Button remains as a secondary affordance; thumbnail click is the primary gesture per plan wording.
  - This only triggers in two-up (show_recent) mode by spec intent; for single-canvas mode, thumbnails continue to preview only.

### 3) Snapshot URL retention pool
- Files:
  - `src/snapshots.rs`
  - `src/lib.rs` (reference revoke behavior)
- Data shape additions (minimal):
  - In `SnapshotBuffer`, add a private `urls: std::collections::HashMap<u32, String>` map (id→url).
  - Update `push_new`: after assigning `entry.id`, if `!entry.url.is_empty()`, insert `(entry.id, entry.url.clone())` into `urls`.
  - On eviction (inside `while self.items.len() > self.cap` loop): capture the evicted entry’s `id`, look up `urls.remove(&id)`, and (wasm-only) call `web_sys::Url::revoke_object_url(&url)`.
  - Keep `urls.len() <= self.cap` by construction; no additional clamp required.
- Notes:
  - Consumers (HistoryStrip/PrimaryCanvasRow) continue to read `SnapshotEntry.url`; retention is internal and ensures the underlying URL string remains valid.
  - This mirrors the orchestrator’s LRU policy deterministically, but at the snapshot layer (K-bound), preventing premature revocation for history views.
- Tests:
  - Add a unit test under cfg(wasm32) that:
    - Push K+1 entries with unique fake URLs (you can simulate `Url::create_object_url_with_blob` by stubbing value strings in tests; the revoke call can be behind a feature flag or no-op shim if needed).
    - Assert that after eviction, `urls` no longer contains the evicted id and remaining ids still exist.

### 4) Tests: preview and restore-on-thumbnail
- File: `tests/history_layout_wasm.rs`
- Steps:
  1. Preview assertions:
     - Create ≥3 snapshots via the Save button.
     - Click a non-head `.history-thumb` (use `data-snapshot-id` to target an older id).
     - Query `div[data-testid=primary-canvas-row-two] .canvas-slot.current` and read `aria-label`; assert it contains the clicked hash prefix.
     - Ensure the clicked thumbnail has class `history-thumb--selected`.
  2. Restore-on-thumbnail:
     - Ensure Easel page active and `show_recent=true`.
     - Identify the Previous thumbnail by matching `data-snapshot-id` to `previous_id` (could expose a small test-only getter or compute from DOM order if predictable).
     - Click the Previous thumbnail; assert no panic and optionally assert a visible state change (e.g., label or preset field) if a test hook is exposed.
  3. K/K−1 under preview/restore:
     - Count `.history-thumb` elements before/after enabling recent; ensure `len_after + 1 >= len_before` still holds after preview/restore interactions.
- Harness utilities:
  - Reuse the existing `wait()` helper; add a small helper to extract hash prefix from an `aria-label` string.

## Acceptance

## Acceptance
- Thumbnail preview updates the canvas view without reordering snapshots; clearing selection reverts to newest/previous.
- Clicking Previous thumbnail restores parameters in Easel (same as button).
- Snapshot thumbnails remain valid (K retained); evicted snapshot URLs are revoked at eviction.
- Build/tests PASS.

## References
- split layout & state: `src/components/split_layout.rs` (selected_id, current/previous derivations)
- thumbnails: `src/components/history_strip.rs` (on_select & new on_restore_previous)
- canvas row: `src/components/primary_canvas_row.rs` (aria-labels from hash)
- retention: `src/snapshots.rs` (buffer eviction), `src/lib.rs` (LRU revoke sites)
- tests: `tests/history_layout_wasm.rs`

## Risks & mitigations
- URL revoke on wasm: guard with `#[cfg(target_arch = "wasm32")]` to avoid native panic.
- Performance: additional HashMap in `SnapshotBuffer` is small (≤64 entries); no hot path impact.
- UX clarity: consider a small tooltip on the Previous thumbnail (“Restore to Easel”) to make the action discoverable.

## Out-of-scope (for hotfix)
- Gallery grouping by activation signature “b”.
- Persisted preview selection across reloads.
