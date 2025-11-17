# Task Opening & Closing Workflow (LLM/operator guide)

Purpose
- Define a deterministic, low‑surprise workflow for starting and finishing tasks in this repo.
- Ensure every active branch has a matching task file and every completed task produces a task‑outcome file.

Related docs
- `AGENTS.md` — front-door guide (scope, invariants, roadmap).
- `LLM_CONTEXT.md` — compact onboarding and API/flow cheat sheet.
- `README.md` — project overview (see Contributing section for quick start commands).


Scope
- This guide applies to the pf‑synth‑preset‑editor workspace only (frontend, backend, shared types under this monorepo).
- Stay within the task’s described scope; avoid unrelated refactors.

Core invariants
- Determinism: Outputs depend only on inputs/settings; avoid wall‑clock/time unless documented.
- Safety: Keep feature gates respected (e.g., persistence only with `persist`; dev overlays behind compile‑time gated features).
- No surprises: Public behavior changes require docs + CHANGELOG updates.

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