# Task: Migrate to Ideal Semantic UI System

## Purpose
Adopt the RFC-defined atomic and molecular UI system across the entire codebase, ensuring all rendered Yew UI elements use the most semantic, accessible, and maintainable markup. This migration will be systematic, traceable, and minimize risk by proceeding atom-by-atom, then molecule-by-molecule.

---

## Migration Methodology

1. **Subtask Creation**
	 - For each atomic element in the Ideal Atomic Elements RFC, create a subtask (e.g., `atom-1-button`, `atom-2-input-field`, ...).
	 - For each molecule in the Ideal Web Molecules RFC, create a subtask (e.g., `molecule-1-labeled-input`, ...).
	 - Create an `uncategorized` subtask for any UI elements that do not map cleanly to an atom or molecule.

2. **Mapping Existing UI**
	 - Enumerate all current Yew-rendered UI elements in the codebase.
	 - For each, map it to the corresponding atom, molecule, or `uncategorized` subtask.

3. **Subtask Detailing**
	 - Each subtask will:
		 - List all code touch points (files, components, lines) where the atom/molecule appears.
		 - Enumerate the exact tags, selectors, and attributes to be updated.
		 - Specify the ideal markup to be adopted (per RFC).
		 - Track progress and blockers for each migration.

4. **Migration Execution**
	 - Revise existing markup to match the ideal form for each atom/molecule.
	 - Validate accessibility and semantic correctness after each change.

---

## Scope
- **In Scope:**
	- Revising existing markup and attributes to match the ideal atomic/molecular system.
	- Refactoring for semantic, accessible, and maintainable HTML structure.
	- Mapping and documenting all UI elements for migration.
- **Out of Scope:**
	- Creating new functional components or new application behavior.
	- Adding new features or UI not present in the current codebase.

---

## Deliverables
- A complete mapping of all current UI elements to atoms, molecules, or uncategorized.
- A set of subtasks, one per atom/molecule/uncategorized, each with:
	- List of touch points and code locations
	- Migration instructions (tags, selectors, attributes)
	- Progress tracking
- All markup in the codebase revised to match the RFC idealization.

---

## Next Steps
1. Generate subtask list from the RFC docs.
2. Inventory all Yew UI elements in the codebase.
3. Begin per-atom migration, then per-molecule, then uncategorized.
4. Track and review progress for each subtask.
