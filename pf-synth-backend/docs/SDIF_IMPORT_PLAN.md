# SDIF → Preset Import (Plan)

This outlines a separate workstream to implement SDIF → preset import following `sdif-crate/docs/SDIF_TO_PRESET_SPEC.md`.

## Scope
- Accept a single-frame SDIF snapshot with a qualifying spectrum matrix (Frequency, Amplitude columns).
- Map frequencies to prime-power components per the spec and build a `PfSynthPreset`.

## Contract
- Input: bytes (uploaded file or request body)
- Output: JSON preset (or 400 with error details)
- Endpoint suggestion: `POST /api/presets/import/sdif`
  - Body: raw binary; response: `{ preset, detected_name? }`

## Steps
1. Parser wiring
   - Use `sdif-crate` consumer API to parse header and frames (Big Endian).
   - Validate single-frame constraint and presence of a qualifying matrix with columns [Index, Frequency, Amplitude, Phase?].
2. Selection rules
   - If multiple matrices qualify, choose deterministically (prefer EENV; else first matrix by order).
   - Ignore 1CHA channel gains for now (documented in response metadata if present).
3. Frequency → prime-power mapping
   - Implement integer/power detection with strict tolerance from the spec.
   - Negative frequency encodes negative exponent.
   - Resolve prime index (1-based) and exponent; amplitude becomes activation.
4. Preset assembly
   - Choose Activation form: Counts where possible; otherwise Binary with duplicates expanded as counts.
   - Set `expected_l_len` large enough to cover the maximum prime index.
5. Errors and validation
   - Return 400 Invalid for malformed or out-of-scope files with `code` and human-friendly `message`.
6. Tests
   - Follow `sdif-crate/docs/SDIF_TO_PRESET_TESTS.md` for happy-path and edge cases.
   - Add an integration test exercising the endpoint with a small fixture.

## Out of scope (v1)
- Multi-frame sequences, time-varying imports.
- Non-spectral matrices or additional predefined types beyond EOSC/EENV-like rows.

## Notes
- Keep mapping deterministic; document any tolerance thresholds used.
- Consider emitting import metadata (e.g. stream id, selected matrix type) for diagnostics.
