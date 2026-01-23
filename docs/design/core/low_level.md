# Low-Level Design Specification for PF Synth UI

The low-level design specification focuses on the smallest, most granular components of the PF Synth UI. These components are the building blocks of the interface and must align with the design principles outlined in the PF Synth UI Design Specification. Each component is designed to feel tactile, expressive, and instrument-like, encouraging exploration and interaction.

---

## 1. Inputs

### 1.1 Numeric Inputs
- **Purpose**: Allow users to input precise numeric values for parameters (e.g., Yarn α, Yarn β, Evolution α, Evolution β, Radial scale).
- **Visual Design**:
  - Use `--pfse-control-height-md` for consistent sizing.
  - Background: `--pfse-surface-primary`.
  - Text: `--pfse-text-high` for input values, `--pfse-text-muted` for placeholder text.
  - Borders: `--pfse-border-primary` with a focus ring using `--pfse-focus-ring-color`.
- **States**:
  - Default: Neutral background and border.
  - Hover: Slightly elevated background or border color change.
  - Focus: Highlighted border using `--pfse-focus-ring-color`.
  - Disabled: Reduced opacity and pointer events disabled.
- **Interaction**:
  - Support scrubbing for continuous adjustments, with smooth, playful feedback.
  - Allow direct text input with validation for acceptable ranges.
  - Provide immediate feedback on value changes, encouraging exploration.
- **Accessibility**:
  - Include `aria-label` or `aria-labelledby` for all inputs.
  - Ensure focus rings are visible and meet contrast requirements.

### 1.2 Sliders
- **Purpose**: Enable continuous adjustments for parameters like Theta start/end and Stroke width.
- **Visual Design**:
  - Track: `--pfse-surface-secondary`.
  - Thumb: `--pfse-accent-primary` with a shadow for a tactile feel.
  - Labels: `--pfse-text-high` for current value.
- **States**:
  - Default: Thumb is visible and rests on the track.
  - Hover: Thumb slightly enlarges or changes color.
  - Active: Thumb compresses slightly to indicate interaction.
- **Interaction**:
  - Dragging the thumb updates the value in real-time, with smooth transitions.
  - Clicking on the track moves the thumb to the clicked position.
  - Keyboard support: Arrow keys for fine adjustments, `Shift` + Arrow for larger steps.
- **Accessibility**:
  - Use `role="slider"` with `aria-valuemin`, `aria-valuemax`, and `aria-valuenow` attributes.
  - Ensure the thumb is focusable and has a visible focus ring.

### 1.3 Toggles
- **Purpose**: Enable or disable features (e.g., Fill color).
- **Visual Design**:
  - Background: `--pfse-surface-primary`.
  - Active state: `--pfse-accent-primary`.
  - Inactive state: `--pfse-text-muted`.
- **States**:
  - Default: Neutral background with clear indication of on/off state.
  - Hover: Slight color change to indicate interactivity.
  - Active: Smooth transition between on and off states.
- **Interaction**:
  - Clicking toggles the state with immediate feedback.
  - Smooth transitions between on and off states create a sense of playfulness.
- **Accessibility**:
  - Use `role="switch"` with `aria-checked` to indicate state.
  - Ensure the toggle is keyboard-accessible and has a visible focus ring.

### 1.4 Dropdowns
- **Purpose**: Allow users to select from a predefined list of options (e.g., Theta preset, Shading preset).
- **Visual Design**:
  - Trigger: `--pfse-surface-primary` with `--pfse-text-high` for the label.
  - Menu: `--pfse-surface-secondary` with `--pfse-border-primary` for the border.
  - Selected item: Highlighted with `--pfse-accent-primary`.
- **States**:
  - Default: Neutral background and border.
  - Hover: Slightly elevated background or border color change.
  - Active: Highlighted selected item.
- **Interaction**:
  - Clicking the trigger opens the dropdown menu, with smooth animations.
  - Keyboard navigation: Up/Down to navigate, Enter to select, Esc to close.
- **Accessibility**:
  - Use `role="listbox"` for the menu and `role="option"` for items.
  - Ensure focus trapping within the dropdown when open.

---

## 2. Buttons

### 2.1 Action Buttons
- **Purpose**: Trigger actions like Add, Duplicate, Delete, Undo, and Redo.
- **Visual Design**:
  - Background: `--pfse-accent-primary` for primary actions, `--pfse-surface-primary` for secondary actions.
  - Text: `--pfse-text-high`.
  - Borders: `--pfse-border-primary`.
- **States**:
  - Default: Neutral background and border.
  - Hover: Slightly elevated background or border color change.
  - Active: Button compresses slightly to indicate interaction.
  - Disabled: Reduced opacity and pointer events disabled.
- **Interaction**:
  - Buttons must provide immediate feedback on click, with playful animations.
  - Keyboard-accessible with `Tab` and `Enter`/`Space`.
- **Accessibility**:
  - Include `aria-label` or `aria-labelledby` for all buttons.
  - Ensure focus rings are visible and meet contrast requirements.

---

## 3. Panels and Cards

### 3.1 Layer Cards
- **Purpose**: Display and manage individual layers.
- **Visual Design**:
  - Background: `--pfse-surface-primary`.
  - Borders: `--pfse-border-primary`.
  - Text: `--pfse-text-high` for labels, `--pfse-text-muted` for metadata.
  - Padding: 16px.
- **States**:
  - Default: Neutral background and border.
  - Hover: Slightly elevated background or border color change.
  - Active: Highlighted border using `--pfse-accent-primary`.
- **Interaction**:
  - Clicking a layer card selects it and updates the active layer.
  - Action buttons (e.g., Duplicate, Delete) must provide immediate feedback.
- **Accessibility**:
  - Layer cards must be focusable and have visible focus rings.
  - Action buttons must include `aria-label` attributes.

---

## 4. Icons

### 4.1 General Icon Design
- **Purpose**: Provide visual cues for actions and states (e.g., speaker icon, arrows).
- **Visual Design**:
  - Icons must align to a 16px grid.
  - Use consistent stroke weight and style.
  - Colors:
    - Default: `--pfse-text-muted`.
    - Active: `--pfse-accent-primary`.
- **Interaction**:
  - Icons must respond to hover and active states with color changes or subtle animations.
- **Accessibility**:
  - Include `aria-hidden="true"` for decorative icons.
  - Provide `aria-label` or `aria-labelledby` for functional icons.

---

## 5. Accessibility and Test Hooks

### 5.1 Accessibility
- All components must:
  - Include appropriate ARIA roles and attributes.
  - Provide visible focus rings using `--pfse-focus-ring-color`.
  - Meet contrast requirements for text and interactive elements.

### 5.2 Test Hooks
- All components must include `data-testid` attributes for testing.
- Test hooks should use kebab-case naming conventions (e.g., `data-testid="btn-add-layer"`).

---

This low-level specification ensures that every component in the PF Synth UI is designed with precision, aligning with the playful, inviting, tactile, and supportive ethos of the PF Synth UI Design Specification.