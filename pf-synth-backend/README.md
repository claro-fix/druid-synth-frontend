# PF Synth Backend

This service provides a simple filesystem-backed API for managing PfSynth presets.

## SDIF export

- Endpoint: `GET /api/presets/{hash}/sdif`
- Description: Exports a preset as a single-frame SDIF file (Big Endian) using EOSC/EENV with Frequency/Amplitude columns. The payload is returned as a binary attachment with filename `{hash}.sdif`.
- Content type: `application/octet-stream`
- Notes:
  - Binary activation → prime exponent 1; Counts activation → prime exponent = count (1-based prime indices).
  - The export is implemented via the `sdif-crate` writer utilities.

See `docs/openapi.json` for the formal contract.
