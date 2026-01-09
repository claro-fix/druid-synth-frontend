# Yew Component Design (RFC) — Function Components & FRP

This RFC defines conventions for building Yew function components using a functional‑reactive approach. It also provides a monotonic methodology to decompose large components into small, testable ones with predictable contracts. Though generalized for any Yew app, these rules reflect patterns in this repository.

See also: `docs/YEW_MONOLITH_MIGRATION.md` for a hands‑on step‑by‑step migration playbook.

## Motivation

- Reduce cognitive load and cross‑coupling in large components.
- Improve render determinism and testability.
- Enable safe incremental refactors (green between steps).

## Scope & non‑goals

- In scope: Component structure, props/callbacks design, state/effects etiquette, memoization, accessibility, performance.
- Out of scope: Styling systems, router patterns, and app‑level state management libraries beyond Yew’s hooks.

## Design principles (FRP‑aligned)

- Single responsibility: Each component does one thing (render a card, show a pager, etc.).
- Data flows down, events bubble up: Parents own state; children receive props and emit callbacks.
- Contracts first: Define inputs/outputs (props/callbacks) before moving code.
- Determinism: Avoid time-based behavior in UI logic unless required; prefer pure helpers.
- Minimal props: Pass only what’s needed; group related props into structs when >6.
- Cheap comparisons: Derive `Properties, PartialEq` so Yew can skip re-render when props are equal.
- Memoize derived values: Use `use_memo` for computed slices, counts, and min/max.
- Accessibility preserved: Maintain roles/ARIA/live regions exactly; test hooks remain stable.
- Small, composable helpers: Extract non-UI logic into pure functions (unit-testable).

### Yew‑specific conventions

- Prefer function components with `#[function_component]` and `Props` deriving `Properties, PartialEq`.
- Build callbacks outside `html!` when possible to avoid creating new closures on each render.
- Minimize `use_effect` side effects; prefer `use_memo` and props to drive re‑renders.
- Keep `UseStateHandle` ownership at the orchestrator level; children receive plain values and `Callback`s.
- For dynamic lists, pass stable keys/ids and avoid passing large vectors by value; prefer indices or slices.
- Use `AttrValue` for HTML attributes that require owned strings; otherwise pass `&'static str` to avoid `Into` ambiguity.

### Providers and services (App-level pattern)

- AppProvider composes Context providers for cross-cutting concerns:
  - OrchestratorContext (render service API + read-only snapshot)
  - SettingsContext (existing)
  - PersistenceContext (trait-backed accessors for settings/render/baseline)
- Services expose a small typed API and read-only snapshots; UI binds via hooks.
- Avoid thread-local globals for state; favor Context + hooks for determinism and testability.

Orchestrator service (contract):
- API: `request(RenderTrigger)`, `set_debounce(ms)`, `set_size(RenderSize)`, `set_params(…)`, `cancel()`, `snapshot()`
- Snapshot: `{ total_requests, executed, dropped_stale, skipped_hash_match, last_latency_ms, in_flight, last_error, last_object_url }`
- Hooks: `use_orchestrator()` -> (service, snapshot), `use_orchestrator_snapshot()` -> snapshot

Persistence context (contract):
- Trait with getters/setters used by settings and orchestrator; wasm impl talks to localStorage; native impl can be in-memory for tests.

Example (sketch):
```
#[derive(Clone)]
pub struct OrchestratorService { /* hidden */ }

#[derive(Clone, PartialEq)]
pub struct OrchestratorSnapshot { /* fields */ }

#[function_component(AppProvider)]
pub fn app_provider(props: &ChildrenProps) -> Html {
    let orchestrator = use_orchestrator_service_init();
    html! {
        <ContextProvider<OrchestratorService> context={orchestrator.service.clone()}>
          <ContextProvider<OrchestratorSnapshot> context={orchestrator.snapshot.clone()}>
            { for props.children.iter() }
          </ContextProvider<OrchestratorSnapshot>>
        </ContextProvider<OrchestratorService>>
    }
}
```

## Component contracts (IO)

Define a tiny contract per component before extracting it:
- Inputs (Props): shapes, types, and expectations (e.g., 1-based labels vs 0-based indexes).
- Outputs (Callbacks): events with minimal payloads (e.g., index or parsed value).
- Error handling: parse failures, clamps, and no-ops must be deterministic and documented.

Example (Leaf component):
- Inputs: id, class, role, labels, item identifiers, display/value strings, flags (muted/selected/focused), mode, global min/max.
- Outputs: on_click (select/toggle), on_keydown (commit edits), on_input/on_blur (update edit value), on_inc/on_dec/mute/clear.

## State ownership and effects etiquette

- Parent orchestrates: selection, paging, filters, undo/redo stacks, modes, and live regions.
- Children render: presentational UI and local DOM events only; no global state mutation.
- Stable references: Parent passes closures built outside `html!` to avoid re-allocation churn.
- Persistence boundaries: Only parent (or dedicated service) writes to persistence.
- Effects etiquette: Use `use_effect_with(deps, ...)` for subscriptions/timers; return cleanups; avoid ad‑hoc timers inside children.

## Memoization and performance

- Use `use_memo` for:
  - Visible indices from filters
  - Page windows (row/col → indices subset)
  - Global min/max for Counts mode
- Recompute on minimal tuples of dependencies to reduce spurious updates.
- Prefer `clone` of small scalars; avoid cloning large `Vec`s in tight loops.
- Where prop equality is expensive, consider wrapping in `Rc<Vec<_>>` to keep equality by pointer.

## Accessibility (A11y) invariants

- Grid/rowgroup semantics: Viewport wraps grid (role="grid") and inner rowgroup.
- Leaf roles: `checkbox` for binary toggles; `spinbutton` for numeric inputs with `aria-valuemin/max/now/text`.
- Live regions: Keep polite regions for render/zoom/page announcements; avoid duplicates.
- Keyboard: Preserve arrow/Home/End/PageUp/PageDown and Ctrl+Z/Y behavior; Space toggles in binary contexts.

## Testing approach

- Unit tests (native): Cover pure helpers and batch semantics.
- WASM tests (recommended):
  - Pager announcements and blur clamp
  - Selection live region updates
  - Viewport ARIA and rendered count equals page slice
  - Keyboard navigation for grids/lists

## Extraction workflow (repeatable)

1) Baseline
- Ensure green build/tests. Note current behavior and ARIA attributes.

2) Helpers first
- Extract pure helpers for slices, counts, and class names.
- Add unit tests to lock semantics.

3) Leaf component extraction
- Move per-item markup into a dedicated `<LeafComponent />` with Props and callbacks.
- Keep ARIA and data-test hooks unchanged.

4) Toolbar & Filters
- Extract filter inputs and batch actions to dedicated components.
- Children only emit events; parent updates state.

5) Pager
- Extract prev/next and page input; clamp to bounds on blur.
- Parent handles announcement throttling.

6) Viewport wrapper
- Wrap list/grid with a `Viewport` component that sets ARIA row/col counts and provides the container for children (e.g., a `rowgroup`).

7) Cleanup & docs
- Remove dead imports; ensure all new components derive `Properties, PartialEq`.
- Add brief Rustdoc to new components and update design docs.

Green-before-advance rule: After each step, run cargo check/tests; fix regressions immediately.

## Checklist (per component)

- [ ] Define Props struct with minimal fields; derive `Properties, PartialEq, Clone` as needed.
- [ ] Avoid cloning large collections; pass scalars or indices; memoize in parent if heavy.
- [ ] Callback shapes: use `Callback<T>` with lean payloads (index/value);
- [ ] ARIA and test hooks preserved.
- [ ] No persistence writes; let parent orchestrate.
- [ ] Rustdoc header with responsibilities and invariants.
 - [ ] Build callbacks outside `html!` when possible.
 - [ ] Unit tests added for any new pure helpers.

## Anti-patterns to avoid

- Passing entire parent state handles through many layers — prefer targeted props.
- Mutating global state from children — keep side effects centralized.
- Inline massive `html!` with many closures — extract and move closures outside.
- Hidden throttles/timers inside children — parent owns scheduling and metrics.

## Example module layout

```
src/components/
  parent_orchestrator.rs      # Orchestrator (owns state, passes props)
  leaf_component.rs           # Per-item UI
  filters_panel.rs            # Filters UI
  pager.rs                    # Pager controls
  mode_toggle.rs              # Mode switch (if applicable)
  batch_actions.rs            # Batch operations
  undo_redo_controls.rs       # Undo/redo buttons
  viewport.rs                 # List/grid wrapper with ARIA
  helpers.rs                  # Pure helpers + unit tests
```

## Naming and stability

- Prefer clear, non-abbreviated names for components and props.
- Keep public semantics stable; if you change behavior, update docs and tests together.

## Commit discipline and governance

- Branch name must match a task file under `tasks/`.
- Keep outcome summaries under `task-outcomes/`.
- Document non-visual refactors in docs; ensure determinism and accessibility invariants.
