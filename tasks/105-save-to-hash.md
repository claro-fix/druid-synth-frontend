# 105 — URL Hash Fragment State Encoding (save-to-hash)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: AGENTS.md → render/persistence; TASK_OPENING_CLOSING_WORKFLOW.md → branch naming
Depends on: none

Branch: 105-save-to-hash
Task file: tasks/105-save-to-hash.md
Outcome file (on completion): task-outcomes/105-save-to-hash.md
Next: implement codec module; wire boot restore; add watch/effect to update hash

## Purpose
Provide a deterministic, versioned, and compact mechanism to encode application engine state into the browser URL hash fragment so presets are bookmarkable, shareable, and restorable client-side without backend dependency.

## Scope
- In-scope: engine-level codec for encode/decode, UI integration for reading/writing `window.location.hash`, bootstrap restore on app mount, and a compact fallback strategy for oversized payloads.
- Out-of-scope: server-backed short‑ID storage or cross-user sharing (external sync). Optional server-backed features may be follow-ups.

## Assumptions & constraints
- State types implement `Serialize + Deserialize` (serde). Add `version: u32` to any serialized state (`PfSynthPreset` etc.).
- Use `serde_json` for deterministic serialization.
- Compression is recommended; prefer a WASM-safe compression backend (`miniz_oxide` or `flate2` with wasm feature) and gate by target.
- Base64: use URL-safe encoding without padding (`URL_SAFE_NO_PAD`).
- Fragment must be safe to place in `window.location.hash` and not sent to server.

## Invariants & contracts
- Determinism: encode(decode(x)) == x for same schema version.
- Size: encoded fragment should aim to be <= 2000 chars. If exceeded, use localStorage fallback and place a short ID in hash.
- Versioning: decoder must verify `version` field and attempt migration or fallback on mismatch.
- Error handling: decoding failures must never crash the app; log and fall back to defaults.

## Engine Interface (required)
Provide a small engine codec trait that can be implemented for any `Serialize`/`Deserialize` type:

```rust
use serde::{Serialize, Deserialize};

#[derive(Debug)]
pub enum CodecError {
    Serialize(String),
    Compress(String),
    Base64(String),
    Decompress(String),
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
- `serialize` -> (optional) `compress` -> `base64::engine::general_purpose::URL_SAFE_NO_PAD.encode`.
- Inverse on decode with careful error mapping to `CodecError`.

## Deliverables
- Code: `src/url_fragment_codec.rs` (engine codec implementation) and `src/bootstrap/hash_restore.rs` (bootstrap wiring). Optionally `src/components/share_panel.rs` for manual share/commit action.
- Tests: unit tests for roundtrip, error paths, version mismatch behavior, and size fallback; integration test for hash read/write in wasm test harness (where possible).
- Docs: `docs/hash_fragment.md` summarizing format and migration strategy; update `README.md` and CHANGELOG.

## Acceptance (verifier checklist)
- [ ] `UrlFragmentCodec` implemented and covered by unit tests (roundtrip for `PfSynthPreset`).
- [ ] App attempts restore on boot: read hash → decode → validated → applied to engine state exactly once.
- [ ] State-changes (commit/share) write an encoded fragment to `window.location.hash` (or use fallback localStorage + short id) and are reversible.
- [ ] Error cases (invalid base64, invalid gzip, JSON parse, version mismatch) are logged and app falls back to default state without crashing.
- [ ] Size limits handled: when encoded payload would exceed ~2000 chars, fallback behavior stores the payload in `localStorage` and writes a short reference (e.g., `#id:<short>`) in hash.

## Tasks
- [ ] Implement `src/url_fragment_codec.rs` with `UrlFragmentCodec` trait and a `CodecError` type.
- [ ] Add a `impl UrlFragmentCodec for PfSynthPreset` (engine-level) and tests.
- [ ] Add `src/bootstrap/hash_restore.rs` to perform single-run decode on mount and expose `restore_from_hash()` used by root component.
- [ ] Wire a `use_effect` (or equivalent) to write the fragment when a committed preset or significant state changes. Provide an explicit `Share` action as alternative to automatic updates.
- [ ] Implement size fallback to `localStorage` with `pfse:hash:<short>` key and short id generation (e.g., base58 or base62 of a hash) if encoded fragment is too large.
- [ ] Add docs and CHANGELOG entry.

## Tests
### Unit
- `codec_roundtrip_pf_synth_preset` — assert `decode(encode(p)) == p` for canonical presets.
- `codec_error_paths` — invalid base64 / corrupt gzip / malformed JSON map to `CodecError` and do not panic.
- `size_fallback` — ensure payloads > threshold use localStorage fallback and produce short id fragment.

### Unit (explicit roundtrips)
- `codec_roundtrip_pf_synth_preset_defaults` — roundtrip test for the canonical baseline preset `sanity_just_a_circle` (all-defaults). Construct the preset using the canonical fixture described in `docs/composition_baseline_assets.md` (use the `sanity_just_a_circle` BaselinePreset), perform `encode_to_fragment` then `decode_from_fragment`, and assert the resulting `PfSynthPreset` equals the original (exact equality for deterministic fields and exact string fields).
- `codec_roundtrip_pf_synth_preset_stylized_starfish` — roundtrip test for a stylized `test_starfish` preset: start from the `test_starfish` baseline and apply non-default values for the theta range, `evolution` and `yarn` (non-default float values), a custom stroke color, and a custom radial fill color. Encode→decode and assert all these fields are preserved (floats within a small epsilon tolerance where appropriate) and that invariants (activation vector length, theta range validity) hold after decode.

Note: the canonical `sanity_just_a_circle` baseline must use non-zero pair defaults — both `evolution` and `yarn` `alpha`/`beta` values MUST be `1.0` (not `0.0`). Test constructors and fixtures must reflect this invariant so codec roundtrips validate the intended default geometry.


### Integration (WASM)
- `bootstrap_restores_from_hash` — mount app with `window.location.hash` set and verify engine state updated once.

## Edge cases
- Version mismatch: prefer migration functions; if not possible, reject and fallback to defaults and optionally clear the invalid hash.
- Untrusted data: validate invariants after decode (clamp sizes, sanitize labels, limit activations length).
- Browsers with small URL limits: use compression + localStorage fallback.

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS
- Lint: `cargo clippy` — acceptable warnings justified

## Risks & mitigations
- Risk: Very large presets exceed fragment limits → Mitigate via gzip + localStorage fallback + short id.
- Risk: WASM compression tool incompatibility → Prefer `miniz_oxide` (pure-Rust) for WASM builds.
- Risk: Fragment clearing could lose user work → Do not auto-clear invalid hash; surface an optional UI fallback action.

## Rollback / roll‑forward
- Rollback: revert `src/url_fragment_codec.rs` and bootstrap wiring, clear new docs and tests.
- Roll-forward: add server-backed short-id storage and optional public sharing endpoint in a follow-up.

## Docs impact
- Add `docs/hash_fragment.md` (implementation + format + migration strategy).
- CHANGELOG.md — Unreleased: “Add URL hash fragment preset encoding for shareable presets.”

## Definition of Done
- [ ] `UrlFragmentCodec` implemented and tested
- [ ] Boot restore implemented and tested (manual + wasm integration when feasible)
- [ ] Size fallback implemented + documented
- [ ] Task outcome file placed in `task-outcomes/105-save-to-hash.md`
- [ ] `cargo test` passes and `cargo check` passes
