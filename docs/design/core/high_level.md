# High-Level Design Specification for PF Synth UI

## 1. Application Shell
The application shell is the stage for the PF Synth experience, designed to feel like a modular instrument. It invites users to explore, play, and create with confidence. The three-column layout is the backbone of the interface, balancing structure with flexibility.

### 1.1 Layout Structure
- **Left Panel**: The creative control hub, where users can shape their synthesis with intuitive tools.
  - **Width**: Resizable, clamped between 280–320px (minimum) and 45–50% (maximum) of the total width, ensuring a balance between space for controls and the canvas.
  - **Content**: Organized into tactile, modular cards for Layers, PF Synth Args, Traces, and Activations.
  - **Scroll Behavior**: Each section scrolls independently, allowing users to focus on specific areas without losing context.

- **Gutter**: A responsive, tactile separator that invites interaction.
  - **Behavior**: Smooth mouse drag and keyboard resizing with immediate feedback.
  - **Accessibility**: ARIA attributes (`aria-orientation`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`) ensure clarity and usability for all users.

- **Right Panel**: The performance space, showcasing the visual synthesis output.
  - **Width**: Dynamically fills the remaining space after the left panel and gutter.
  - **Content**: Includes the primary canvas, optional recent canvas for comparison, and the history strip for creative exploration.
  - **Scroll Behavior**: Independent vertical scrolling for regions within the right panel.

### 1.2 Visual Design
- **Color Palette**: A dark, immersive theme with vibrant accents to guide interaction, using tokens from `style/design_tokens.css`.
  - Background: `--pfse-bg`.
  - Left Panel Surface: `--pfse-surface-primary`.
  - Right Panel Surface: `--pfse-surface-secondary`.
  - Borders: `--pfse-border-primary`.

- **Spacing and Rhythm**:
  - 8px spacing rhythm throughout, creating a sense of order and flow.
  - 16px padding for panels and cards, offering breathing room for exploration.
  - Consistent gaps of 12–16px between elements to maintain clarity and focus.

- **Typography**:
  - Font: `--pfse-font-sans` (system-ui, Roboto, etc.), modern and approachable.
  - Font Sizes:
    - Headers: `--pfse-font-size-h2` or `--pfse-font-size-h3` for clear hierarchy.
    - Body Text: `--pfse-font-size-body` for readability.
  - Line Height: `--pfse-line-height-body` for comfortable reading.

### 1.3 Interaction Model
- **Resizable Panels**:
  - The left panel width can be adjusted with a smooth, responsive gutter that feels tactile and precise.
  - Visual feedback on hover and focus ensures users feel in control.

- **Keyboard Shortcuts**:
  - Zoom: `+`/`-` for intuitive scaling.
  - Fit to screen: `0` or double-click for instant centering.
  - History navigation: `Alt+[`, `Alt+]` for seamless exploration.
  - Render trigger: `Ctrl/Cmd+Enter` for immediate synthesis.

### 1.4 Accessibility
- **Focus Management**:
  - All interactive elements must have visible, inviting focus rings (`--pfse-focus-ring-color`) that guide the user.
  - Focus rings must meet a contrast ratio of at least 3:1, ensuring clarity for all users.

- **ARIA Roles and Attributes**:
  - Panels and controls must include appropriate ARIA roles and labels to support assistive technologies.
  - Gutter must include `aria-orientation`, `aria-valuemin`, `aria-valuemax`, and `aria-valuenow` attributes to communicate its state.

---

## 2. Left Panel
The left panel is the creative cockpit of the PF Synth UI, where users can explore and shape their synthesis. It is designed to feel like a collection of modular instrument panels, each with a specific purpose.

### 2.1 Layers
- **Purpose**: Layers are the building blocks of synthesis, allowing users to stack and organize their creations.
- **Components**:
  - Layer cards: Tactile, modular elements that display layer properties (e.g., name, status, metadata).
  - Add Layer button: A prominent, inviting control for creating new layers.
- **Interaction**:
  - Layer cards respond to hover, focus, and active states with smooth, playful feedback.
  - All actions (e.g., Add, Duplicate, Delete) are reversible, encouraging experimentation.
  - Keyboard navigation is fully supported, ensuring accessibility.

### 2.2 PF Synth Args
- **Purpose**: The PF Synth Args section is the control panel for global synthesis parameters, designed to feel like tuning dials on an instrument.
- **Components**:
  - Tuning dials for Yarn α, Yarn β, Evolution α, Evolution β, and Radial scale.
  - Labels and helper text that guide users in exploring parameters.
- **Interaction**:
  - Tuning dials support scrubbing and direct input, with immediate feedback.
  - Hover and focus states invite interaction and ensure clarity.
  - All changes are reversible, supporting safe exploration.

### 2.3 Traces
- **Purpose**: Traces are the paths of visual synthesis, offering users control over their shapes and properties.
- **Components**:
  - Trace list: A playful, modular interface for managing traces (e.g., "Trace 1," "+ Add trace").
  - Controls for trace properties:
    - Theta preset: A selector for predefined shapes.
    - Theta start and end: Tactile sliders for adjusting the range.
    - Stroke width: A slider for fine-tuning line thickness.
    - Stroke color: A color picker with vibrant swatches.
    - Fill color: A toggle or intensity slider for shading.
    - Render mode: A segmented button for switching between Stroke and Points.
    - Shading preset: A selector for shading styles.
  - Action buttons: Playful, inviting controls for Duplicate, Delete, and Add.
- **Interaction**:
  - Controls provide immediate feedback, with smooth transitions and animations.
  - Hover, active, and focus states are visually distinct and inviting.
  - All actions are reversible, encouraging experimentation.

### 2.4 Activations
- **Purpose**: Activations bring layers to life, allowing users to modulate and animate their synthesis.
- **Components**:
  - Activation grid: A playful, modular interface for managing activations.
  - Pagination controls: Intuitive navigation for exploring multiple activation pages.
  - Undo/Redo buttons: Reassuring controls for safe exploration.
  - Activation cards: Tactile elements with controls for value adjustment and audio feedback.
- **Interaction**:
  - Activation cards respond to hover, focus, and active states with smooth, playful feedback.
  - Pagination controls are keyboard-accessible and provide immediate feedback.
  - Undo/Redo buttons allow users to experiment without fear of losing progress.

---

## 3. Right Panel
The right panel is the performance space of the PF Synth UI, showcasing the visual synthesis output and encouraging exploration.

### 3.1 Canvas
- **Purpose**: The canvas is the heart of the PF Synth experience, where users see their creations come to life.
- **Components**:
  - Primary canvas: The main stage for visual synthesis.
  - Recent canvas (optional): A side-by-side comparison for iterative exploration.
  - Labels: Clear, inviting descriptions of each canvas.
- **Interaction**:
  - Zoom: `Ctrl` + mouse wheel for smooth, cursor-centric scaling.
  - Fit to screen: `0` or double-click for instant centering.
  - Pan: Click and drag to explore the canvas.
  - Idle rounding: After 250ms of no input, zoom snaps to the nearest predefined level, creating a sense of precision and control.

### 3.2 History Strip
- **Purpose**: The history strip is a timeline of creativity, allowing users to revisit and refine their work.
- **Components**:
  - Snapshot thumbnails: Playful, inviting previews of previous states.
  - Navigation controls: Intuitive arrows for stepping through history.
  - Selection indicator: A clear highlight of the current snapshot.
- **Interaction**:
  - Snapshots are selectable and provide immediate visual feedback.
  - Navigation controls are keyboard-accessible and respond to hover and focus states.

---

## 4. Gutter
The gutter is the tactile separator between the left and right panels, inviting users to adjust their workspace.

### 4.1 Visual Design
- **Color Palette**:
  - Background: `--pfse-border-primary`.
  - Focus Ring: `--pfse-focus-ring-color`.

- **Spacing and Rhythm**:
  - Gutter width: ~12px, providing a comfortable grip area.

### 4.2 Interaction Model
- **Mouse Interaction**:
  - Dragging the gutter resizes the left and right panels with smooth, responsive feedback.

- **Keyboard Interaction**:
  - Arrow keys adjust the gutter position by ~12px per press.
  - `Shift` + Arrow keys adjust the gutter position by ~24px per press.
  - `Home` and `End` keys move the gutter to the minimum and maximum positions, respectively.

- **Accessibility**:
  - ARIA attributes (`aria-orientation`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`) must reflect the current state of the gutter.

---

This high-level specification reflects the playful, inviting, tactile, and supportive ethos of the PF Synth UI, ensuring that the foundational structure sets the stage for an engaging and exploratory user experience.
