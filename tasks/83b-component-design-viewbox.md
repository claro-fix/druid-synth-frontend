# 83B — Component Design Viewbox

Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 83A-develop-v2-ui-framework

Branch: 83B-component-design-viewbox
Task file: tasks/83b-component-design-viewbox.md
Outcome file (on completion): task-outcomes/83b-component-design-viewbox.md

## Purpose
To create a **Component Design Viewbox** for rendering and interacting with components in isolation. This tool will allow developers to inspect components under all possible states, entirely independent of the main UI. The viewbox will include a sidebar for selecting components and modifying their props/state, and a main display area for rendering the selected component.

## Scope
- **In-scope**:
  - Creating a `Viewbox` component for rendering other components in isolation.
  - Adding a sidebar to enumerate available components and allow selection.
  - Mocking data for components to simulate interactions.
  - Styling the viewbox with a black background and a clean, analytic layout.
- **Out-of-scope**:
  - Routing or query parameters for component selection.
  - Backend integration or live data.

## Assumptions & Constraints
- **Assumption**: All components to be rendered in the viewbox are registered in a central registry.
- **Constraint**: The viewbox must work entirely offline with mocked data.

## Deliverables
- **Code**: A `Viewbox` component with a sidebar and main display area.
- **Tests**: Unit tests for the viewbox and its interactions.
- **Docs**: Updated `README.md` with instructions for using the viewbox.

## Acceptance Criteria
- [ ] The viewbox renders components in isolation.
- [ ] The sidebar lists all available components and allows selection.
- [ ] Mocked data is used to simulate component interactions.
- [ ] The viewbox has a black background and a clean layout.
- [ ] Unit tests pass for the viewbox and its interactions.

## Tasks
### 1. Create the `Viewbox` Component
- File: `src/v2/viewbox.rs`
- Structure:
  - A **main display area** for rendering the selected component.
  - A **sidebar** for listing and selecting components.
  - Mocked data for simulating interactions.

### 2. Add Styling
- File: `src/v2/viewbox.css`
- Example:
  ```css
  .viewbox {
      display: flex;
      height: 100vh;
      background-color: black;
      color: white;
  }

  .viewbox-main {
      flex: 3;
      display: flex;
      justify-content: center;
      align-items: center;
  }

  .viewbox-sidebar {
      flex: 1;
      background-color: #222;
      padding: 1rem;
      overflow-y: auto;
  }
  ```

### 3. Create a Component Registry
- File: `src/v2/registry.rs`
- Example:
  ```rust
  use yew::prelude::*;

  pub fn render_component(name: &str) -> Html {
      match name {
          "ColorSwatch" => html! { <ColorSwatch /> },
          _ => html! { <p>{ "Component not found" }</p> },
      }
  }
  ```

### 4. Implement the Sidebar
- Enumerate all components in the registry.
- Allow selection of a component to render in the main display area.

### 5. Test and Validate
- Write unit tests for the viewbox and its interactions.
- Verify that all components render correctly in isolation.
- Ensure the sidebar updates the main display area dynamically.

## Risks & Mitigations
- **Risk**: Components may not render correctly in isolation → Mitigate by mocking data and testing thoroughly.
- **Risk**: Sidebar becomes cluttered with too many components → Mitigate by grouping components logically.

## Rollback / Roll-forward
- **Rollback**: Revert changes to `src/v2/`.
- **Roll-forward**: Apply small, safe follow-ups to address issues.

## Docs Impact
- `README.md` — Add instructions for using the viewbox.
- `AGENTS.md` — Add section on the viewbox for component testing.
- `CHANGELOG.md` — Unreleased: “Component Design Viewbox.”