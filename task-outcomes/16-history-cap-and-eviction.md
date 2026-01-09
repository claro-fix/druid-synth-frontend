# Outcome — Task 16: History cap and eviction

Status: complete
Date: 2025-11-13
Branch: 16-history-cap-and-eviction

## Summary
- Introduced `max_history` setting (persisted when feature enabled), clamped to [2, 256] and >= `history_k`.
- Extended `SnapshotBuffer` to support up to 256 entries, added `set_capacity` and `push_new_with_evicted` to report evictions.
- Wired `SplitLayout` to initialize buffer with cap and slice visible window to K/K-1; added selection fallback on eviction.
- Updated README (History limits) and CHANGELOG (Unreleased).

## Quality gates
- Build: PASS
- Tests: PASS (existing unit tests + new buffer eviction test). Wasm tests compile; integration revocation check can be added later.
- Lint: No new warnings observed locally.

## Next
- Optional: add wasm test asserting URL revocation in a browser context (`url_revoked_on_eviction`).
- UI setting exposure for `max_history` if not already in Settings Panel.
