# Task: persist-ui-indicators

Status: Open
Branch: persist-ui-indicators
Owner: (unassigned)

Purpose
Add a small, deterministic UI status + metadata block that shows the latest successful render’s minimal EXIF-like info and persists it when the `persist` feature is enabled.

Placement & UX
- Inline, under Render Controls inside the Easel panel (no overlays, no hover only interactions).
- Always-visible status line with a compact summary.
- A <details> disclosure labeled “Render metadata” revealing a concise field list.
- Accessibility: static (no aria-live); details/summary keyboard accessible; labels for fields.

Fields (strictly limited)
- size_px (u32)
- policy (Manual | Auto | Debounced | Hybrid)
- debounc_ms (u32)  // spelling per request
- snapshot (object): { e_alpha, e_beta, y_alpha, y_beta, c, scale }

Persistence (feature-gated)
- Keys:
  - pfse:ui:indicators:show_status_line (bool; default true)
  - pfse:last_render:size_px (u32)
  - pfse:last_render:policy (string)
  - pfse:last_render:debounc_ms (u32)
  - pfse:last_render:snapshot (json string)
- Behavior:
  - On successful decode, update in-memory and write keys when `persist` is enabled.
  - On init, hydrate from keys when `persist` is enabled; otherwise start empty.

Contract
- Inputs: latest successful render completion + args (policy/size/params) and orchestrator debounce setting.
- Outputs: status line string + details panel fields.
- No changes to hashing, rendering, or networking.
- If persisted values are malformed, ignore and reset to empty.

Acceptance Criteria
- Status line shows size_px + policy + debounc_ms in a compact format.
- Details panel lists the four required fields; snapshot renders as a small JSON block.
- With `persist` enabled, values survive reload; without, values reset on reload.
- No aria-live usage; Screen-reader friendly labels present.

Tests
- Unit: format helpers for status line and snapshot JSON structure.
- Unit: persistence getters/setters noop when `persist` is disabled.
- Unit: with `persist` enabled, roundtrip values.
- Optional wasm: smoke check that the DOM shows the status line after a simulated success.

Notes / Out of Scope
- No timestamps, hashes, or label flags.
- No modal dialog; the details/summary is sufficient.
- No south_north or sdif-crate edits.

Next
- Wire UI in `components/render_controls.rs`.
- Add persistence glue in `persistence.rs` (feature-gated) for above keys.
- Hook update on successful render completion.
- Add small unit tests under existing test modules.
