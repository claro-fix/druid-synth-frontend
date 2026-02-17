107 — Brotli URL Compression
============================

Status: backlog (MVP acceptable without compression)
Owner: claro-fix (impl: agentic LLM)
Branch: 107-brotli-url-compression

Purpose
-------
Capture a forward plan for shortening shareable URL hashes by compressing render-state fragments with Brotli while keeping existing uncompressed fragments valid.

Context / facts
---------------
- Current fragment: base64-url-encoded JSON render state (v1), stable and working.
- Risk: long URLs when state grows (layers, traces) hurting shareability/copying.
- Goal: optional Brotli-compressed v2 fragment to reduce length; decode remains backward-compatible with v1.
- Brotli crate: https://docs.rs/brotli/latest/brotli/ (adds ~200–300 KB wasm cost; deterministic with fixed params).

Recommended approach
--------------------
1) Dependency: add `brotli = "3.4"` (or latest) with `default-features = false, features = ["std"]`; consider gating behind feature flag `brotli_fragment` (default off) if wasm size is a concern.
2) Codec: introduce `RenderStateFragmentV2` using Brotli compression of the serialized bytes before base64-url (URL_SAFE_NO_PAD). Deterministic params: quality 6, lgwin 22, buf 4096–8192.
3) Decode order: try v2 (decompress → JSON); on failure, try v1 (raw JSON); log errors, never panic; leave hash untouched on failure.
4) Encode flow (v2): serialize → brotli compress → base64-url (no pad). Decode: base64 → brotli decompress → deserialize.
5) Determinism: fix quality/window constants; avoid custom dictionaries; ensure encode(decode(x)) = x for both v1 and v2.
6) Tests: roundtrip for v2; fallback to v1; error cases (bad base64, bad brotli, version mismatch) return CodecError without crashing; ensure length invariants still validated.
7) Docs: add a short note in docs/hash_fragment.md and CHANGELOG about compressed v2 and decode order.

Open considerations
-------------------
- URL length gain: expect ~30–60% shorter for 2–6 KB JSON; validate with representative presets before enabling by default.
- Feature gating: if wasm size hit is too high, gate v2 under a Cargo feature and keep CI/tests on uncompressed path; enable in release builds if acceptable.
- Telemetry/UX: optional indicator when compression enabled; not required for MVP.

Next
----
- Decide gating strategy (always-on vs feature flag) and acceptable wasm size budget.
- Prototype v2 codec + tests under feature flag and measure URL length savings on sample states.
- If savings justify, document and enable in release builds; otherwise keep as opt-in.
