
92-theta-preset-norming — Promote TraceThetaPreset to canonical preset type (Canonical)
Status: planned
Milestone: R1
Owner: claro-fix, agentic-llm
Branch: 92-theta-preset-norming
Task file: tasks/92-theta-preset-norming.md
Outcome file (on completion): task-outcomes/92-theta-preset-norming.md
Next:
 - Create branch `92-theta-preset-norming` and push an empty task branch.
 - Run a final repository search for the legacy preset enum name (exact token) to confirm the touch-point list before edits.
 - Prepare a dedicated PR branch with this task file and the migration plan attached.

Purpose
-------
Replace the legacy preset type with the single canonical `TraceThetaPreset` across the frontend workspace. This is a one-shot migration: do not provide shims, aliases, or backward-compatibility layers. The goal is a single, authoritative enum and matching/parsing surface that includes all previous preset variants plus UI-only variants such as `Custom` and any additional trace-specific options.

Scope
-----
- In-scope: the frontend crate `pf-synth-preset-editor-webapp` (src/, tests, docs under this crate). Update enums, helper functions, DomainMode usage, UI mappings, and tests. Update docs that mention the legacy preset enum name.
- Out-of-scope: backend crates, external APIs, and persisted serialized formats outside this repository.

Assumptions & constraints
------------------------
- No legacy/backwards support: remove the legacy preset type entirely. Do not leave type aliases or compatibility layers.
- `TraceThetaPreset` must subsume all legacy preset variants and also include UI-only variants (e.g., `Custom`).
- Numeric window matching must use tolerance eps = 0.001: a numeric window matches a variant only if both endpoints are within eps of the variant's canonical endpoints.
- Preserve deterministic math constants (e.g., `SD`, `THETA_SEGMENT_WIDTH`) and use them as the canonical basis for windows.

Invariants & contracts
----------------------
- The mapping from named preset → numeric window must remain stable and deterministic.
- Parsing and matching: when parsing an input string or numeric window, if both endpoints are within eps = 0.001 of a canonical variant, the result must be that variant; otherwise treat as `Custom`.
- No runtime feature flags to gate this change; the codebase must compile and tests must pass with the new single-type model.

Deliverables
------------
- Updated type surface: `TraceThetaPreset` used everywhere (src/model/trace.rs extended as authoritative). Remove the legacy preset type from source.
- Centralized parsing/matching helpers (string codes, code→variant, variant→window, match-by-eps) collocated where the theta helpers live (src/theta.rs or src/model/trace.rs as appropriate).
- Updated `DomainMode` and `domain_to_window` to reference the new type.
- UI components updated to use `TraceThetaPreset` (layer inspector, theta window section, layer meta defaults, layer list, render payloads).
- Tests updated and strengthened: unit tests covering parse, eps matching, round-trips, and integration tests exercising payload generation and UI selection behavior.
- Documentation updated: docs that referenced the legacy preset enum name must be rewritten to reference the single canonical type and parsing rules.

Acceptance (verifier checklist)
-------------------------------
- All references to the legacy preset enum name must be removed from the workspace source and tests. A repository search for the exact legacy enum token must return zero results.
- `cargo check` for the workspace passes with no new warnings caused by this change.
- `cargo test` for the frontend crate `pf-synth-preset-editor` passes; unit coverage exists for parsing and eps matching.
- UI: the layer inspector and theta window section expose the same named choices via `TraceThetaPreset` and `Custom` remains editable.
- No serialization or public re-exports referencing the legacy preset enum remain (update `src/lib.rs` exports accordingly).

Files/locations to edit (touch points)
-------------------------------------
Primary locations that MUST be changed to complete the migration (edit each in-place):
- src/core.rs — remove the old preset enum declaration, adjust `DomainMode` if needed, keep `SD` and `THETA_SEGMENT_WIDTH` as canonical constants.
- src/theta.rs — replace usages of the legacy preset type in catalogs and helpers with the canonical `TraceThetaPreset` API (ALL_THETA_PRESETS, THETA_PRESET_CATALOG, theta_preset_code, theta_preset_from_code, match_theta_window).
- src/model/trace.rs — extend `TraceThetaPreset` to be canonical (include all A..H, Entire, Left, Right variants and UI-only variants), implement parsing, window mapping and eps-matching here (or provide a stable API surface that other files call). Remove conversions that return or accept the old preset enum.
- src/model/layer_meta.rs — imports and default trace initialization referencing the old preset enum must switch to TraceThetaPreset and call the new window helper.
- src/components/layer_inspector.rs — replace legacy preset imports/usages and string→preset mappings to use TraceThetaPreset parsing/matcher; ensure UI uses eps matching when recognizing numeric windows.
- src/components/theta_window_section.rs — present choices via TraceThetaPreset and use its label/code helpers.
- src/components/layer_list.rs — confirm trace defaults and any references updated.
- src/render_orchestrator/payload.rs — update DomainMode usage, imports, and any payload builders that previously accepted the old preset enum.
- src/lib.rs — remove any `pub use ...` re-exports of the legacy preset; re-export TraceThetaPreset if the API requires.
- src/theta.rs tests and src/core.rs tests — update tests to assert behavior against TraceThetaPreset and the new match-with-eps rules.
- docs/ and tasks/ references — update any documentation that referenced the legacy preset enum name (examples, design docs, API docs). Specific docs known to reference them: docs/design/sidebar_upgrade.md and docs/api/frontend_to_canvas_doc.md.

Implementation steps (prescriptive, principal engineer)
-----------------------------------------------------
1) Prep
 - Create branch `92-theta-preset-norming` from the current mainline. Attach this task file to the branch.
 - Run a repository-wide search for the legacy enum name (exact token) and record all hits as a checklist. Use that list to drive the edits below.

2) Type-level migration (no compatibility layers)
 - Delete the old preset enum declaration from `src/core.rs`. Do not replace it with an alias. There must be no remaining definition with the legacy enum name.
 - Promote `TraceThetaPreset` in `src/model/trace.rs` to contain all the variants previously provided by the legacy preset plus UI-only variants (including `Custom`). Add the canonical set of named variants in the same lexical order as they previously appeared (A..H, Entire, Left, etc.).
 - Implement within `TraceThetaPreset` (or a closely coupled `theta` helper module) the following API surfaces: variant→window (returns Option<(f64,f64)> for `Custom`), code→variant parsing (by code strings like "A","LeftInner"), match_window(min,max,eps) returning Option<TraceThetaPreset>, and parse_with_eps that accepts strings and numeric inputs and applies eps matching with eps = 0.001.

3) Helper relocation and signature updates
 - Move or rewrite the helper functions that previously referenced the legacy preset type to now reference `TraceThetaPreset`. This includes THETA_PRESET_CATALOG, ALL_THETA_PRESETS, theta_preset_code, theta_preset_from_code, and match_theta_window. Prefer keeping these functions in `src/theta.rs` but change their types to operate on `TraceThetaPreset` (caller surface remains the same but the enum type changes).
 - Keep math constants e.g., `SD` and `THETA_SEGMENT_WIDTH` in `src/core.rs` and ensure helpers use them as the canonical constants.

4) Update DomainMode / domain_to_window
 - Change `DomainMode::Preset` to carry `TraceThetaPreset` (update the type and all call sites). Update `domain_to_window` to accept the new segment type and resolve via the new variant→window helper.

5) Update all UI & payload references
 - Update imports where the old preset enum was used to instead import `TraceThetaPreset` from `crate::model::trace`. Replace any call sites that previously converted between `TraceThetaPreset` and the legacy preset enum with direct calls to the new matching and window APIs.
 - In `src/components/layer_inspector.rs` ensure string mappings, dropdowns, and numeric-to-preset detection use the new parse_with_eps matcher.
 - In `src/components/theta_window_section.rs` update the labels and catalog to iterate the new `TraceThetaPreset` source.
 - In `src/render_orchestrator/payload.rs` and other render builders, ensure `DomainMode::Preset` now carries a `TraceThetaPreset` and the payload builders call the new `domain_to_window` to resolve numeric windows.

6) Tests and docs
 - Update unit tests in `src/theta.rs`, `src/core.rs`, and `src/model/trace.rs` to reference `TraceThetaPreset` and to assert eps-based matching (eps = 0.001). Strengthen tests to include borderline cases at ±eps.
 - Update integration tests and any test data fixtures that previously serialized the legacy preset enum string values to now expect the new `TraceThetaPreset` code strings.
 - Update documentation references in docs/* and tasks/* to reflect the single-type model. Mention the eps matching rule in docs where window matching / parsing is described.

7) Final verification and cleanup
 - Run workspace `cargo check` and then `cargo test` for the frontend crate. Fix any compiler or test failures.
 - Run a repository search for the legacy enum name and confirm zero results. If any remain, fix or remove them.
 - Remove any dead imports and reformat files with the workspace style conventions.
 - Author the outcome file task-outcomes/92-theta-preset-norming.md with a short summary of changes, rationale, and any follow-ups.

Tests to add or update
----------------------
 - Unit tests that exercise parse_with_eps for the following scenarios: exact canonical windows, windows within eps of a canonical preset, windows just outside eps, and string code parsing variations (case-insensitive or exact as the project prefers).
 - Round-trip tests: from variant → window → match_window with eps must return the same variant for canonical and near-canonical windows.
 - Integration tests: payload construction and hashing must reflect the resolved numeric window using domain_to_window(mode).

Edge cases
----------
 - Ensure `Custom` remains fully authoritative: if parse_with_eps does not find a match, the numeric values must be preserved as provided and not coerced.
 - If multiple variants are within eps (highly unlikely), define deterministic tie-breaker: prefer the canonical catalog order (A..H, Entire, Left, ...). Document this in the code comment and tests.

Quality gates
-------------
 - Build: workspace `cargo check` must pass.
 - Tests: `cargo test` for the frontend crate must pass; new tests for matching/parsing must be present.
 - Lint/format: run cargo fmt and cargo clippy per repo standards; fix any new warnings introduced by the migration.

Rollback / roll-forward
-----------------------
 - Rollback: revert the branch `92-theta-preset-norming` if the migration introduces regressions. Keep small commits per area to ease revert.
 - Roll-forward: if a blocking issue arises, open a small follow-up task to introduce a minimal compatibility shim and track the decision in the outcome file — however, the original directive is to avoid any shims where possible.

Docs impact
-----------
 - Update docs/design/sidebar_upgrade.md and docs/api/frontend_to_canvas_doc.md to remove references to the legacy preset enum name and reference `TraceThetaPreset` instead. Document the eps = 0.001 matching rule.

Definition of Done
------------------
 - All code compiles and tests pass.
 - No occurrences of the legacy preset identifier anywhere in the repository.
 - The new `TraceThetaPreset` API provides parsing, matching-with-eps, label/code helpers, and a variant→window mapping surface used by all callers.
 - Outcome file authored and the PR opened against the main branch with the task file attached and reviewers assigned.

References
----------
 - Task template: tasks/TASK_TEMPLATE.md
 - Recent related/completed tasks: tasks/completed/76-color-swatch.md, tasks/completed/78-dead-ui-removal.md, tasks/completed/85-task-group.md
