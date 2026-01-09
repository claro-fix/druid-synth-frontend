# Outcome — Task 23: History ring core

Status: completed
Branch: 23-history-ring-core

## Summary
- Added `src/history_ring.rs` implementing a fixed-capacity ring buffer with:
  - O(1) `push`, bounded `select_prev/next`, and `get_visible(k)` ordered newest→older.
  - Immediate object URL revocation when overwriting the oldest entry (wasm; guarded by `is_url_retained`).
  - Unit tests for wrap-around, overwrite, and selection bounds.
- Integrated with the render orchestrator: on successful render completion we push a snapshot containing the structural hash and the created object URL.
- Provided a minimal global accessor API: `set_global_capacity`, `push_snapshot`, `get_visible_owned` to allow UI consumption without refactoring existing components yet.
- Aligned history capacity from `AppSettings` on app mount.
- Documented internals in README and updated CHANGELOG.
 - Migrated History Strip UI to use the ring globally (no more `SnapshotBuffer` coupling for strip display and navigation). Alt+[/Alt+] navigation now reads ids directly from the ring.
 - Added wasm test `tests_wasm/history_strip_wasm.rs` covering Alt+[ navigation moving selection left from the newest item.

## Rationale
The history strip and keyboard navigation need a deterministic, allocation-light backing store that avoids URL leaks. A ring buffer meets the performance and memory goals while keeping semantics simple and predictable (newest at index 0; bounded selection moves).

## Files changed
- `src/history_ring.rs` — new module with implementation and tests.
- `src/render_orchestrator.rs` — push to ring after a successful decode; pass URL and hash; metrics untouched.
- `src/lib.rs` — expose `history_ring`; added `is_url_retained` helper (used by URL revocation); align capacity from settings.
- `README.md` — added "History internals" section.
- `CHANGELOG.md` — added Task 23 entry.

## Tests
- Unit tests:
  - `wraps_and_overwrites_with_revocation` — validates overwrite order (d,c,b after pushing d into [a,b,c]) and selection reset to newest, plus bounds on prev/next.
  - `capacity_one_bounds` — capacity=1 always overwrites; selection remains at 0 and cannot move.
- All existing tests compile and pass locally.
 - Frontend suite including the new wasm test passes.

## Quality gates
- Build: PASS (cargo check)
- Tests: PASS (cargo test; frontend suite)
- Lint: No new warnings beyond existing informational warnings; added a targeted `#[allow(unused_variables)]` with a TODO around non-wasm URL variable capture.

## Follow-ups
- UI: switch History Strip consumer to the ring API (`get_visible_owned`) when ready.
- Add wasm integration tests for selection navigation once the strip binds to the ring.
- Consider persisting a shallow history index for session restore under the `persist` feature.
