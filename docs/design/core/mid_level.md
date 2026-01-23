# Mid-Level Design Specification for PF Synth UI

## 1. Left Panel
The left panel is the creative control hub of the PF Synth UI, designed to feel like a modular instrument. It is divided into distinct sections, each inviting users to explore and shape their synthesis with confidence.

### 1.1 Layers
- **Purpose**: Layers are the building blocks of synthesis, allowing users to stack and organize their creations.
- **Position**: The "Layers" section is prominently placed at the top of the left panel, ensuring easy access.
- **Components**:
  - **Layer List**: A tactile, modular interface displaying all layers with their properties.
    - Each layer card includes:
      - Layer name (e.g., "Layer 1"), editable for personalization.
      - Status indicator (e.g., "Active"), providing immediate feedback.
      - Metadata (e.g., Traces, FX, Outputs), visually distinct.
      - Visibility toggle, inviting interaction.
      - Action buttons: Duplicate, Delete, with playful hover states.
  - **Add Layer Button**: A prominent, inviting control for creating new layers.
- **Interaction**:
  - Layer cards respond to hover, active, and focus states with smooth, playful feedback.
  - All actions (e.g., Add, Duplicate, Delete) are reversible, encouraging experimentation.
  - Keyboard navigation is fully supported, ensuring accessibility.

### 1.2 PF Synth Args
- **Purpose**: The PF Synth Args section is the control panel for global synthesis parameters, designed to feel like tuning dials on an instrument.
- **Position**: Located below the "Layers" section in the left panel.
- **Components**:
  - Tuning dials for Yarn α, Yarn β, Evolution α, Evolution β, and Radial scale.
  - Labels and helper text that guide users in exploring parameters.
- **Interaction**:
  - Tuning dials support scrubbing and direct input, with immediate feedback.
  - Hover and focus states invite interaction and ensure clarity.
  - All changes are reversible, supporting safe exploration.

### 1.3 Traces
- **Purpose**: Traces are the paths of visual synthesis, offering users control over their shapes and properties.
- **Position**: Located below the "PF Synth Args" section in the left panel.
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

### 1.4 Activations
- **Purpose**: Activations bring layers to life, allowing users to modulate and animate their synthesis.
- **Position**: Located below the "Traces" section in the left panel.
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

## 2. Right Panel
The right panel is the performance space of the PF Synth UI, showcasing the visual synthesis output and encouraging exploration.

### 2.1 Canvas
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

### 2.2 History Strip
- **Purpose**: The history strip is a timeline of creativity, allowing users to revisit and refine their work.
- **Components**:
  - Snapshot thumbnails: Playful, inviting previews of previous states.
  - Navigation controls: Intuitive arrows for stepping through history.
  - Selection indicator: A clear highlight of the current snapshot.
- **Interaction**:
  - Snapshots are selectable and provide immediate visual feedback.
  - Navigation controls are keyboard-accessible and respond to hover and focus states.

---

This mid-level specification reflects the playful, inviting, tactile, and supportive ethos of the PF Synth UI, ensuring that the core sections encourage exploration and creativity.