# Outcome — Task 18: Export metadata and DPI

Status: delivered (UI + plumbing), encoder embedding deferred
Branch: 18-export-metadata-and-dpi

What changed
- Added ExportOptions and metadata/DPI builders in `src/export.rs`.
- Settings Panel: new controls under Export — "Embed metadata (tEXt)" and "DPI hint" with common presets (Disabled, 72, 96, 150, 300).
- Persistence: new flat key `pfse:export_embed_metadata` and existing `pfse:export_dpi` wired.
- Download flow: reads options, builds deterministic metadata, and shows a no-op toast when embedding is not available in the current build; proceeds with the original image URL.
- README updated: documented metadata/DPI options and current no-op behavior.

Why
- Keep exports deterministic while allowing optional metadata and viewer DPI hints.
- Provide graceful UX feedback when PNG byte rewriting is not compiled in yet.

Verification
- Build: cargo check — PASS
- Examples: not applicable (frontend app)
- Tests: `src/export.rs` unit tests cover metadata fields and DPI mapping.
- Manual: toggled settings in the panel; triggered download; observed toast and unmodified PNG download.

Follow-ups
- Implement PNG byte rewriting (wasm/browser path and/or backend service) to actually embed tEXt and pHYs.
- Add a small PNG round-trip readback test when embedding is available.
- Consider exposing more metadata fields once encoder integration lands.
