# 106 — Delete Dead Struct (PfSynthPreset)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 105-save-to-hash (hash state scope); AGENTS.md (invariants)
Depends on: none

## Current state (17 Feb 2026)
- `PfSynthPreset` lives in pf-synth-shared and is still used by backend `/api/presets/:hash`, export hashing, and initial editor seed.
- The editor render path no longer depends on live `PfSynthPreset` mutations; it renders `CanvasDocument` + metas + activations + size/label.
- Hash writer watches `PfSynthPreset`, so URL fragment does not reflect user edits to layers/activations/scale.
- Presets panel and yarn/evolution panels still bind to `PfSynthPreset`; backend storage expects it.

## Problem
`PfSynthPreset` is now misleading for editor state: most user-visible changes bypass it. Keeping it as the hash/share payload yields stale URLs; maintaining two parallel shapes (preset vs CanvasDocument) adds confusion. We want CanvasDocument to be the single “preset” representation for the editor. Backend `/api/presets/:hash` is not desired right now.

## Goal
Document a plan to retire or minimize `PfSynthPreset` in the editor, pivot hash/share and UI state to `CanvasDocument`, and scope any backend changes needed. No code changes in this task; just plan and approvals.

## Scope
In-scope (analysis & plan):
- Identify all editor-side `PfSynthPreset` touchpoints and classify as removable, replaceable with `CanvasDocument`, or backend-only.
- Propose migration for hash/share to use `CanvasDocument` + size/include_label.
- Propose deprecation path for preset-bound panels (yarn/evolution/growth) or their binding to doc/meta instead.
- Clarify backend impact: if `/api/presets/:hash` is out-of-scope, note removal/feature-flag options.
Out-of-scope: implementing the removal/migration; changing backend APIs.

## Proposed steps (to be approved)
1) Inventory: list all uses of `PfSynthPreset` (editor, shared, backend) and categorize: hash/share, UI panels, export, baseline snapshots, backend storage.
2) Decide target “preset” shape: `CanvasDocument` (+ metas?) as sole editor state; determine minimal extras (size, include_label, domain mode, r_scale/r_bias, activations/muted).
3) Hash/share plan: define fragment codec over `CanvasDocument` payload + render settings; note versioning and size constraints.
4) UI plan: rebind yarn/evolution/scale controls to mutate `CanvasDocument`/LayerMeta entries instead of `PfSynthPreset`; ensure panels keep working.
5) Backend note: document that `/api/presets/:hash` is to be disabled/flagged or left untouched; if removed, outline migration for any callers.
6) Risks/mitigations: state explosion in hash; doc schema drift; test coverage gaps; backward compatibility for stored presets.

## Acceptance (for this task doc)
- Written rationale of what `PfSynthPreset` currently does and why it’s mismatched with editor state.
- Complete touchpoint list with remove/keep decision notes.
- Proposed migration path to make `CanvasDocument` the primary preset representation for hash/share and UI edits.
- Identified backend/API considerations and open questions.

## Risks & questions
- Size of `CanvasDocument` in URL hash; may need compression or pruning (e.g., drop decoded cache-only fields).
- Backward compatibility: what to do with stored presets or import flows if `PfSynthPreset` is removed from UI.
- Tests: need new roundtrip/unit coverage for `CanvasDocument` codec if/when implemented.

## DoD for the plan
- This task file updated with the above items.
- No code changes required in this task.
