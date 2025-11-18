d# Task 30 — Core moduleization

Status: Proposed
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

## Next steps (after approval)
- Create branch; move in small slices; validate after each slice.
