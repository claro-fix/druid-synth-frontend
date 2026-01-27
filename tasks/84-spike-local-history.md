# Spike: Local History Feature

## Observations and Findings

### Overview
The "history" feature in the PF Synth Preset Editor provides a visual and interactive way to navigate through snapshots or entries in a timeline-like interface. It includes components for displaying thumbnails, navigation, and dynamic resizing of thumbnails. The feature is modular and relies on several interconnected modules and services.

### Key Components and Modules

#### 1. `HistoryStrip` Component
- **Location**: `src/components/history_strip.rs`
- **Purpose**: Renders the history UI, including thumbnails, navigation buttons, and a size slider.
- **Key Props**:
  - `entries`: List of history entries (oldest → newest).
  - `selected_id`: Currently selected entry ID.
  - `on_select`: Callback for selection changes.
  - `on_restore_previous`: Optional callback for restoring the previous entry.
- **Dependencies**:
  - `history_helpers`: Provides utilities like `THUMB_SIZES` and filtering logic.
  - `history_service`: Computes filtered entries and navigation targets.
  - `history_ring`: Represents the underlying data structure for history entries.

#### 2. `history_service` Module
- **Location**: `src/history_service.rs`
- **Purpose**: Manages the state and computation for the history view.
- **Key Structures**:
  - `HistoryState`: Holds the current state (entries, selected ID, etc.).
  - `HistoryComputed`: Represents the computed view (filtered entries, navigation neighbors).
- **Logic**:
  - Filters visible entries based on the current state.
  - Computes the previous and next navigation targets.

#### 3. `history_helpers` Module
- **Location**: `src/history_helpers.rs`
- **Purpose**: Provides helper functions for history-related operations.
- **Key Functions**:
  - `history_filter_visible`: Filters entries based on visibility rules.
  - `compute_nav_neighbors`: Determines the previous and next navigation targets.
  - `THUMB_SIZES`: Defines available thumbnail sizes.

#### 4. `history_ring` Module
- **Location**: `src/history_ring.rs`
- **Purpose**: Represents the data structure for storing history entries.
- **Key Functions**:
  - `push_snapshot`: Adds a new snapshot to the history ring.
  - `get_visible_owned`: Retrieves visible entries based on the current state.

### Mechanics
- **Data Flow**:
  1. Parent components provide a list of history entries and callbacks.
  2. `HistoryState` initializes with the provided data.
  3. `compute()` in `history_service` filters entries and calculates navigation targets.
  4. `HistoryStrip` renders the filtered entries and handles user interactions.
- **User Interaction**:
  - Clicking a thumbnail selects it.
  - Navigation buttons move between entries.
  - The size slider adjusts thumbnail sizes dynamically.
- **Accessibility**:
  - Thumbnails use `role="option"` and `aria-selected` attributes.
  - The size slider uses `role="slider"` with live feedback.

### Design Notes
- **CSS Variables**:
  - `--pfse-thumb-size`: Controls thumbnail size dynamically.
  - `--pfse-accent-primary`: Used for active outlines.
- **Edge Cases**:
  - Empty history: UI remains functional but disabled.
  - Single snapshot: Always selected; navigation disabled.

### Recent Changes
- **History Push Disabled**:
  - Calls to `push_snapshot` in `src/render_orchestrator/orchestrator.rs` were commented out to disconnect history updates.
- **UI Hidden**:
  - The `HistoryStrip` component was removed from the `html!` macro in `src/components/split_layout.rs`.
- **Unused Section Removed**:
  - The `splitlayout-right-bottom` div was removed from `src/components/split_layout.rs`.

### Future Considerations
- **Revisit Utility**:
  - Evaluate the utility of the history feature and its impact on memory and performance.
- **Enhance Design**:
  - Improve the modularity and testability of the history components.
- **Accessibility Audit**:
  - Ensure compliance with accessibility standards.

---
Documented on January 27, 2026, for future development and revisitation of the history feature.