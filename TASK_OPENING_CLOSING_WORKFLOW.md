# Task Opening & Closing Workflow (LLM/operator guide)

Purpose
- Define a deterministic, low‑surprise workflow for starting and finishing tasks in this repo.
- Ensure every active branch has a matching task file and every completed task produces a task‑outcome file.

Audience tiers
- Humans (operators/reviewers) following the standard branch+task lifecycle.
- Automated agents (LLMs) performing iterative build/test/fix cycles inside an approved task scope.

Quick intent summary (why this doc was upgraded)
- Added an explicit "automated agent" execution loop (test‑until‑green) to reduce ambiguity when Exit Code 101 or failing tests occur.
- Added concise command cheat sheet for fast navigation.
- Clarified reporting cadence and non‑final response rule on failures.

Related docs
- `AGENTS.md` — front-door guide (scope, invariants, roadmap).
- `LLM_CONTEXT.md` — compact onboarding and API/flow cheat sheet.
- `README.md` — project overview (see Contributing section for quick start commands).
 - `PLAN.md` — strategic feature sequencing (consult for broader context before proposing cross‑area changes).


Scope
- This guide applies to the pf‑synth‑preset‑editor workspace only (frontend, backend, shared types under this monorepo).
- Stay within the task’s described scope; avoid unrelated refactors.

Core invariants
- Determinism: Outputs depend only on inputs/settings; avoid wall‑clock/time unless documented.
- Safety: Keep feature gates respected (e.g., persistence only with `persist`; dev overlays behind compile‑time gated features).
- No surprises: Public behavior changes require docs + CHANGELOG updates.

Do not add
- Hidden timers, random seeds, or time‑based defaults.
- Persistence side effects when `persist` feature flag is off.
- New public API surface without docs + minimal tests.

Branch naming rule (mandatory)
- Branch name MUST exactly match a file under `tasks/`, minus the `.md` extension.
  - Example: branch `23-keyboard-shortcuts-and-region-nav` ↔ `tasks/23-keyboard-shortcuts-and-region-nav.md`.
- If the task file does not exist, create it first (see Opening step 2) and commit before proceeding.

Opening a task (start checklist)
1) Read context:
   - `PLAN.md` (relevant sections), `IMPLEMENTATION.md`, `AGENTS.md`, and the task file under `tasks/`.
   - Skim related modules referenced by the task (components, pages, orchestrator, persistence).
2) Ensure task file exists and is current:
   - If missing, create from `tasks/TASK_TEMPLATE.md` (Owner: claro‑fix; implementation: agentic‑llm; model: auto‑detect).
   - Fill Purpose, Scope, Acceptance, Tasks, Tests, Edge cases, and DoD. Add a short “Next” list.
3) Create and switch to branch with the exact task file basename.
4) Preflight quality gates (read‑only):
   - cargo check (workspace) and cargo test for touched packages if relevant.
   - Note existing warnings to avoid introducing new ones.
5) Plan changes (strategy for approval):
   - Draft a concise implementation strategy for review and approval BEFORE editing code. Include:
     - Minimal contract (inputs/outputs, data shapes, error modes, success criteria)
     - Files expected to change and new files to add
     - Tests to add first (happy path + 1 edge) and any integration checks
     - Risks and rollbacks
   - Await explicit approval. After approval, proceed agentically within project bounds.

Automated agent strategy approval hint
- Explicitly list: contracts, files touched, tests first, risks, rollback.
- If strategy evolves mid‑task (scope shift), update the task file "Next" section before continuing.

During a task (work loop)
- Keep edits focused; prefer additive changes. Update the task file’s “Next” as you progress.
- After any substantive code change:
  - Run cargo check/tests locally (fast tasks are provided in VS Code).
  - If you add public APIs, add docs comments and minimal unit tests.
 - Agentic execution (post-approval):
    - The LLM may run build/test tasks and edit files autonomously within the task scope.
    - Verify tests and quality gates after each significant step; do not submit for review with failing tests.
- If you touch user‑facing behavior:
  - Update README sections referenced by the task and CHANGELOG Unreleased.
- Accessibility and determinism:
  - Follow aria rules from tasks and PLAN; keep strings centralized when specified.
  - Avoid new timers unless documented; reuse existing polling where required.

Automated agent test‑until‑green loop (MANDATORY)
1. Run `cargo check` (workspace). If failure (Exit Code 101 or errors), collect error list; DO NOT produce a final response.
2. Run `cargo test` (entire workspace or narrowed to failing crate tasks). Capture failing test names & error messages.
3. Diagnose root cause: type mismatch, missing feature gate, borrow error, incorrect test assumption, WASM/native divergence.
4. Patch with smallest viable diff. If behaviour change is intentional, adjust/add tests (happy path + one edge). Keep deterministic.
5. Re-run `cargo check` and only previously failing tests, then full suite.
6. Repeat 3–5 until: build PASS + all tests PASS + no new warnings (or justified with TODO).
7. Only then produce a completion summary / outcome file updates. Never stop early on red.

Progress reporting cadence (agents)
- After every 3–5 tool actions OR >3 file edits: summarize runs, failures, hypothesis, patch intent, next step.
- Omit unchanged plan sections; report just the delta.
- Never claim DONE while any failing test/build remains.

Failure handling rules
- Exit Code 101: treat as build failure; parse all compiler diagnostics before patching.
- Flaky test: stabilize deterministically (fixed inputs, remove sleeps); if unavoidable, document with TODO tag in test.
- Feature flag mismatch: ensure test uses correct compile features or gate behaviour.
- WASM vs native divergence: adjust code path with explicit cfg gate; keep logic parity.

Minimal contract bullets (recommended pattern in task files)
- Inputs: (list primary params / settings)
- Outputs: (artifacts, updated struct, UI change)
- Errors: (distinct error cases)
- Success: (observable test conditions)

Edge case checklist examples
- Empty preset list
- Zoom at min/max bounds
- Persistence off (no storage side effects)
- Render retry after backend delay
- Dropped object URL after eviction

Closing a task (finish checklist)
1) Ensure Acceptance criteria in the task file are satisfied; all “Tasks” are done or converted to follow‑ups.
2) Quality gates (green):
   - Build: cargo check — PASS
   - Tests: cargo test (package or workspace as applicable) — PASS
   - Lint: no new warnings where practical (add #[allow] only with a TODO and rationale).
   - Do not submit for review until tests are green.
3) Author an outcome file:
   - Path: `task-outcomes/<branch>.md` (exact same basename as the task file).
   - Include:
     - Summary: what changed and why; user‑visible effects (if any).
     - Files changed (high level) and new modules.
     - Tests added/updated and their purpose.
     - Quality gates results (PASS/FAIL) at time of completion.
     - Risks/mitigations and follow‑up tasks (if any).
     - Determinism & a11y notes (if applicable).
4) Commit outcome file and any doc updates; push branch. Follow the squash merge policy in AGENTS.md.
5) If incomplete or partially delivered:
   - Clearly mark which Acceptance items are deferred and create new `tasks/n*` follow‑ups referencing this outcome.

Templates
- New task file: start from `tasks/TASK_TEMPLATE.md` and fill all sections.
- Outcome file (suggested skeleton):
  - Title: `<id — short name> — Outcome`
  - Status: completed / partial
  - Summary
  - Changes (bulleted)
  - Tests
  - Quality gates (Build/Tests/Lint)
  - Risks / mitigations
  - Follow‑ups

Rules of engagement (LLM‑specific)
- Don’t assume file paths—verify before editing. Prefer small, targeted diffs.
- Keep branch in sync with the task file contents (“Next” reflects reality).
- Never introduce non‑deterministic defaults (e.g., random seeds, current time) unless explicitly required.
- Dev/internal features must be compile‑time gated and excluded from default features; add release compile‑time guards when specified by tasks.
 - Commit messages: write fine‑grained, descriptive commit messages (imperative mood). Each commit should capture a single logical change.
 - Merge policy: use squash merge. The final squash commit message concatenates the feature branch’s commit messages (ordered) followed by a short summary.

FAQ
- Q: Can I touch multiple areas? A: Only within the explicit task scope. If you discover necessary adjacent fixes, note them and propose a follow‑up task.
- Q: Where do I put new docs? A: If API/user‑visible, update README and/or add a short section under the relevant task spec. Outcome files summarize the final state.
- Q: What if tests are flaky? A: Stabilize with deterministic inputs; if unavoidable, document in the outcome and add a TODO test note.

Exit criteria (definition of done)
- Task file Acceptance all satisfied or explicitly deferred to a follow‑up task.
- Outcome file exists and documents what changed.
- Quality gates green; no regressions introduced; docs updated where relevant.

Notes
- Use session‑level deduped toasts for one‑time hints (when the task requires it).
- Respect feature flags: e.g., persistence is a no‑op without `persist`.
- Keep UI a11y consistent: role/status, aria‑live, aria‑atomic as specified by relevant tasks.

Global Quality & Integrity (condensed)
MANDATORY principles for any code added/changed:
- Correctness: deterministic, validated inputs, no hidden side effects.
- Resilience: no uncaught panics across public boundaries; graceful partial failure.
- Security: safe handling of external/user data; avoid injection; minimal exposure.
- Performance: avoid accidental O(N^2); document complexity; no premature micro‑opts.
- Maintainability: clear separation of concerns; no magic numbers (use consts); minimal abstractions with rationale.
- Testability: at least happy path + edge test for new logic; property/invariant test if algorithmic.
- Observability: structured log/metric hook points (non‑noisy) — or note where to add later.
- Accessibility/i18n: semantic roles, ARIA hints, externalized user‑visible strings (no hard‑coded UX text for reusable components).
- Configurability: sensible defaults; overridable via feature flags or injected context.
- Idempotency: repeated calls should not corrupt state (especially persistence ops).
- Dependency discipline: prefer std; justify new crates (size, stability, license).

Implementation checklist (quick)
1. Define contract (inputs/outputs/errors).
2. List edge cases: empty, large payload, feature off, retry scenario.
3. Add tests first (happy + edge; property if needed).
4. Implement smallest solution; keep deterministic ordering when exposing collections.
5. Add inline docs for public items; update README/CHANGELOG if behavior is user‑visible.
6. Re-run build + tests; iterate until green (see test‑until‑green loop above).

Failure containment (async/concurrency)
- Use explicit result/error enums; avoid generic anyhow in library core (fine in binaries/examples).
- Prevent race conditions with scoped & minimal mutable state; prefer passing contexts.
- On partial failure: surface which sub‑op failed; continue safe remainder when documented.

Future improvements section (optional in outcome files): list non‑critical enhancements without TODO tags in code.

Usage mini‑prompts (internal)
- Refactor: "Refactor <module> per Global Quality & Integrity; keep API unless necessary; list changes; update tests."
- Performance review: "Profile <module>; list hotspots + 2–3 targeted optimizations (trade‑offs)."
- Security audit: "Audit <module>; Issue | Risk | Fix | Effort." (add only when security‑touching code changed)
- Test expansion: "Expand tests for <fn>; matrix of boundaries + property + failure injection."