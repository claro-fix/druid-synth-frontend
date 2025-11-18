# Task 30 — Core moduleization

Status: completed
Branch: 30-core-moduleization
Related: docs/YEW_COMPONENT_DESIGN.md (RFC), docs/YEW_MONOLITH_MIGRATION.md (guide)
Target file: `src/core.rs` (~687 LOC)

## Motivation
`core.rs` hosts many domain concerns (RenderSize, Params, SD/domain constants & helpers, StructuralSkeleton, Units/Scope, payload builders). Splitting into small modules will improve cohesion and testability.

## Goals
- Move domain types and helpers into `src/core/` submodules; re-export via `core.rs`.
- Preserve public API names and semantics.

## Non-goals
- Changing contract semantics or payload shapes.

## Plan
- Create `src/core/` with:
  - `render_size.rs` — enum and helpers
  - `params.rs` — Params + builders
  - `domain.rs` — DomainMode + SD + domain_to_window
  - `skeleton.rs` — StructuralSkeleton + unit helpers
  - `units.rs` — Unit + Scope + related types
  - `payloads.rs` — request payload builders
- Re-export items from `core.rs` to keep external uses stable.

## Acceptance criteria
- Build/tests PASS; no functionality changes.
- Unit tests added/moved where appropriate.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`

## Next steps
- Scaffold core submodules and re-export via core.rs. [DONE]
- Run cargo check/test and ensure no API drift. [DONE]
- Add low-risk unit tests if gaps appear. [N/A – existing tests cover public behavior]

Notes
- Resolved a duplicate type definition by removing an extra `StructuralSkeleton` in `src/core.rs` to ensure DRY and rely solely on `core/skeleton.rs` (re-exported).
