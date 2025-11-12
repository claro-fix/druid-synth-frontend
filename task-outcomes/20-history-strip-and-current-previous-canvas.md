# Outcome: Task 20 – History Strip & Current/Previous Canvas

Status: delivered
Date: 2025-11-11
Branch: 20-history-strip-and-current-previous-canvas

## Summary
Implemented snapshot comparison UI and recent history management:
- Primary Canvas Row shows Current alone or Current + Previous side-by-side based on `show_recent_in_canvas`.
- History Strip presents recent snapshots as thumbnails with K/K−1 behavior (excludes Previous when recent is shown in canvas).
- Snapshot ring buffer with deterministic eviction (oldest) and capacity `history_k` (default 8; clamp [2,64]).
- Save creates a new snapshot; Restore Previous (Easel) applies parameters non-destructively.
- Deterministic snapshot identity: sha256 of serialized preset (hex prefix) and per-session monotonic id; no timestamps.
- Snapshot image URLs now sourced from the latest successful render (global object URL accessor) instead of a placeholder (`about:blank` fallback when none rendered yet).
- `history_k` persisted under flat key `pfse:history_k` when `persist` feature enabled; clamped on load/update.

## Files touched
- `src/snapshots.rs` – snapshot structs + ring buffer + unit tests.
- `src/components/primary_canvas_row.rs` – Current/Previous canvases component.
- `src/components/history_strip.rs` – thumbnails list with selection and K/K−1 visibility logic.
- `src/components/split_layout.rs` – integration, Save/Restore wiring, snapshot creation using real URL.
- `src/components/easel_runtime_header.rs` – Save button and callback.
- `src/render_orchestrator.rs` – added global last object URL thread-local accessor.
- `src/settings.rs` – added `history_k` persistence and setter.
- `README.md`, `CHANGELOG.md` – documentation updates.
- `tests/history_layout_wasm.rs` – wasm layout & restore test harness (runtime depends on WebDriver).

## Acceptance validation
- Layout toggles immediately when `show_recent_in_canvas` is switched (class changes; canvas row variant updates).
- Eviction trims oldest deterministically; unit tests confirm hash sequence after overflow.
- Restore Previous applies parameters without creating a snapshot; Save appends a new snapshot at head.
- K vs K−1 visibility respected in History Strip depending on recent canvas mode.
- No timestamps or wall-clock dependent identifiers introduced; deterministic structural hash and monotonic id only.

## Tests
- Unit: eviction + visible_count (PASS).
- Wasm: history layout test file present; compiled in test run (browser execution optional).

## Quality gates
- Build: PASS (`cargo check --quiet`).
- Tests: PASS (`cargo test --quiet`).
- Format/Lint: PASS (rustfmt; no new clippy warnings observed in quick pass).

## Notes / Follow-ups
- Snapshot URLs may be revoked when evicted from the LRU cache; consider a dedicated retention strategy if persistent historical previews are required.
- Potential future UI: control to adjust `history_k` live (setting already present with setter).
- Enhanced wasm tests could assert thumbnail counts and URL presence once WebDriver is integrated.

