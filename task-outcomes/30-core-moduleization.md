# Task 30 — Core moduleization (Outcome)

Date: 2025-11-18
Branch: 30-core-moduleization

Summary
- Split the monolithic `src/core.rs` into cohesive submodules under `src/core/` and re-exported them via `core.rs` to preserve the public API.
- Submodules added:
  - `render_size.rs` — RenderSize enum + helpers
  - `params.rs` — Params + build_params_from_v
  - `domain.rs` — SD constant, DomainMode, domain_to_window
  - `skeleton.rs` — StructuralSkeleton + unit helpers (validator/rectifier)
  - `units.rs` — Unit, ThetaSlice, Scope, View (+ to_px)
  - `payloads.rs` — render_request_payload, render_request_params_payload, request_params_hash_hex, next_delay_ms
- Removed a duplicate `StructuralSkeleton` definition from `src/core.rs` to keep a single source of truth and avoid E0255.

Quality gates
- Build: PASS (`cargo check`)
- Tests: PASS (`cargo test` workspace crate)
- Lint/Typecheck: PASS (via build)

Public API
- Names and re-exports preserved. No changes to payload shapes or semantics.

Rationale
- Improves cohesion/testability and aligns with the migration plan (`docs/YEW_MONOLITH_MIGRATION.md`).

Follow-ups (optional)
- Consider moving remaining test-only helpers into their respective modules’ `#[cfg(test)]` scopes.
- Evaluate adding micro tests for `request_params_hash_hex` edge cases if behavior evolves.
