# 105 — URL Hash Fragment State Encoding (save-to-hash)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: AGENTS.md → render/persistence; TASK_OPENING_CLOSING_WORKFLOW.md → branch naming
Depends on: none

Current status (17 Feb 2026)
- Render-state codec exists (RenderStateFragment), but the hash writer still overwrites any existing fragment on mount (no gating after restore), and hashes observed in browser stay at the initial value (`eyJ2ZXJz...`).
- Bootstrap restore decodes `RenderStateFragment` (preferred) or legacy preset; writer/restore precedence is not enforced: URL hash is not protected from being clobbered by initial state.
- No docs/CHANGELOG/task-outcome written yet; acceptance checkboxes remain open.

Branch: 105-save-to-hash
Task file: tasks/105-save-to-hash.md
Outcome file (on completion): task-outcomes/105-save-to-hash.md
Next: implement codec module; wire boot restore; add watch/effect to update hash

## Purpose
Provide a deterministic, versioned, and compact mechanism to encode the current render state (CanvasDocument + render settings) into the browser URL hash fragment so edits are bookmarkable/shareable/restorable without backend dependency, with URL hash taking precedence on load when present.

## Scope
- In-scope: engine-level codec for encode/decode, UI integration for reading/writing `window.location.hash`, and bootstrap restore on app mount.
- Out-of-scope: server-backed short‑ID storage or cross-user sharing (external sync). Optional server-backed features may be follow-ups.

## Assumptions & constraints
- State types implement `Serialize + Deserialize` (serde). Add `version: u32` to any serialized state (`CanvasDocument` etc.).
- Use `serde_json` for deterministic serialization.
- Base64: use URL-safe encoding without padding (`URL_SAFE_NO_PAD`).
- Fragment must be safe to place in `window.location.hash` and not sent to server.

## Fragment payload (render state)
- Define a versioned `RenderStateFragment` (v1) that captures the runtime state needed for identical renders:
    - `doc: CanvasDocument` (with r_scale/r_bias already inside entry args)
    - `metas: Vec<LayerMeta>` (traces, visibility, fx_chain, blend_mode)
    - `activations: Vec<f32>` and `muted: Vec<bool>` (length-aligned)
    - `size: RenderSize` and `include_label: bool`
    - `theta_window: (f64, f64)` derived from current domain mode (store raw window instead of `DomainMode`, since `DomainMode` lacks serde)
- Length invariants: `metas.len() == doc.entries.len()`; `activations.len() == muted.len()`; guard on decode.
- Migration: attempt v1 decode first; if absent/fails, optionally fall back to legacy `PfSynthPreset` decode for backwards compatibility (best-effort, no hash write-back until state changes).

## Invariants & contracts
- Determinism: encode(decode(x)) == x for same schema version.
- Versioning: decoder must verify `version` field and attempt migration or fallback on mismatch.
- Error handling: decoding failures must never crash the app; log and fall back to defaults.

## Engine Interface (required)
Provide a small engine codec trait that can be implemented for any `Serialize`/`Deserialize` type:

```rust
use serde::{Serialize, Deserialize};

#[derive(Debug)]
pub enum CodecError {
    Serialize(String),
    Base64(String),
    Deserialize(String),
    VersionMismatch { expected: u32, found: u32 },
}

pub trait UrlFragmentCodec
where
    Self: Sized + Serialize + for<'de> Deserialize<'de>,
{
    fn encode_to_fragment(&self) -> Result<String, CodecError>;
    fn decode_from_fragment(fragment: &str) -> Result<Self, CodecError>;
}
```

The concrete implementation should:
- `serialize` -> `base64::engine::general_purpose::URL_SAFE_NO_PAD.encode`.
- Inverse on decode with careful error mapping to `CodecError`.

## Deliverables
- Codec: `src/url_fragment_codec.rs` adds a versioned `RenderStateFragment` encode/decode (v1) over doc + metas + activations/muted + size + include_label + theta_window; validates lengths and doc version.
- Bootstrap: `src/bootstrap/hash_restore.rs` reads hash first; on success it seeds all editor stores (doc, metas, activations/muted, size, include_label, theta/domain) and marks restore complete so the writer cannot clobber the incoming hash; falls back to legacy preset decode if needed. URL hash always takes precedence when present.
- Writer: effect watching render state (doc/meta/traces, activations/muted, size, include_label, theta window) writes `window.location.hash` only after restore completes; dedupes against last hash; fires after successful render (render_doc completion) so hash reflects the current image; optional Share action retained.
- Tests: roundtrip/error/version mismatch coverage for the render-state codec including metas/traces; legacy preset fallback covered.
- Docs: `docs/hash_fragment.md` (format + migration strategy); README/CHANGELOG updated; outcome file on completion.

## Acceptance (verifier checklist)
- [ ] `UrlFragmentCodec` covers current render state via `RenderStateFragment` with unit tests (roundtrip + error + version mismatch + length validation).
- [ ] App attempts restore on boot: URL hash is read first; when present and decodable, state is applied and writer is gated until restore completes; legacy preset hash restores doc minimally without crashing.
- [ ] Render-affecting state changes (doc/layers/traces/metas, activations/muted, size, include_label, theta window) write an encoded fragment after successful render, and the hash roundtrips on reload.
- [ ] Error cases (invalid base64, JSON parse, version mismatch) are logged and app falls back to defaults without crashing.

## Tasks
- [ ] Define `RenderStateFragment { version: u32, doc, metas, activations, muted, size, include_label, theta_window }` in `url_fragment_codec` and add encode/decode with length validation and doc.version check.
- [ ] Update bootstrap restore to decode `RenderStateFragment`, seed doc/metas/activations/muted/size/include_label/theta state, gate writer until restore completes, and fall back to legacy preset decode when v1 fails. URL hash always wins over defaults.
- [ ] Replace hash writer watcher to track render-state changes (doc/meta/traces, activations/muted, size, include_label, theta window) and write fragment only after restore; tie writes to successful render completions; keep an optional Share action.
- [ ] Add docs and CHANGELOG entry.

## Tests
- Roundtrip render state: encode/decode of a canonical `CanvasDocument` + metas + activations/muted + size/include_label + theta window restores identical values (floats within epsilon; metas/traces preserved; lengths validated).
- Error paths: invalid base64 / malformed JSON map to `CodecError` without panic; version mismatch yields `VersionMismatch`; length mismatches rejected.
- Edge roundtrips: default doc (baseline circle) and a stylized multi-layer doc with non-default theta/style/trace params ensure floats survive within epsilon and invariants hold (activation lengths, theta bounds, metas/doc length alignment).



## Edge cases
- Version mismatch: prefer migration functions; if not possible, reject and fallback to defaults and optionally clear the invalid hash.
- Untrusted data: validate invariants after decode (clamp sizes, sanitize labels, limit activations length).

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS
- Lint: `cargo clippy` — acceptable warnings justified

## Risks & mitigations
- Risk: Fragment clearing could lose user work → Do not auto-clear invalid hash; surface an optional UI fallback action.

## Rollback / roll‑forward
- Rollback: revert `src/url_fragment_codec.rs` and bootstrap wiring, clear new docs and tests.
- Roll-forward: add server-backed short-id storage and optional public sharing endpoint in a follow-up.

## Docs impact
- Add `docs/hash_fragment.md` (implementation + format + migration strategy).
- CHANGELOG.md — Unreleased: “Add URL hash fragment preset encoding for shareable presets.”

## Definition of Done
- [ ] `UrlFragmentCodec` implemented and tested
- [ ] Boot restore implemented and tested (manual)
- [ ] Task outcome file placed in `task-outcomes/105-save-to-hash.md`
- [ ] `cargo test` passes and `cargo check` passes
