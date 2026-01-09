//! Service types for deriving history view state and navigation.
//!
//! Contracts:
//! - Inputs are owned entries in display order (oldest→newest) and optional `previous_id`.
//! - `size_index` selects a value from `THUMB_SIZES` and is clamped on set.
//! - `compute` applies filtering (currently passthrough) and resolves neighbor ids for navigation.
use crate::history_ring::Entry;
use crate::history_helpers::{THUMB_SIZES, history_filter_visible, compute_nav_neighbors};

#[derive(Clone, Debug, PartialEq)]
/// Mutable state used to compute history view data.
///
/// Fields:
/// - `entries_oldest_to_newest`: display-ordered entries used as the working set.
/// - `previous_id`: optional id of the second newest snapshot.
/// - `show_recent`: reserved flag; does not affect filtering under append-only mode.
/// - `selected_id`: current selection id, if any.
/// - `size_index`: index into `THUMB_SIZES` determining `size_px`.
pub struct HistoryState {
    pub entries_oldest_to_newest: Vec<Entry>,
    pub previous_id: Option<u64>,
    pub show_recent: bool,
    pub selected_id: Option<u64>,
    pub size_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
/// Computed view data for the history strip.
///
/// Fields:
/// - `filtered_refs`: entries after filtering (oldest→newest).
/// - `prev_nav`: immediate older neighbor id relative to `selected_id`.
/// - `next_nav`: immediate newer neighbor id relative to `selected_id`.
/// - `size_px`: resolved pixel size from `THUMB_SIZES`.
pub struct HistoryComputed {
    pub filtered_refs: Vec<Entry>,
    pub prev_nav: Option<u64>,
    pub next_nav: Option<u64>,
    pub size_px: u32,
}

impl HistoryState {
    /// Create a new state object.
    pub fn new(entries_oldest_to_newest: Vec<Entry>, previous_id: Option<u64>, show_recent: bool) -> Self {
        Self { entries_oldest_to_newest, previous_id, show_recent, selected_id: None, size_index: 2 }
    }
    /// Set the selected id.
    pub fn select(&mut self, id: u64) {
        self.selected_id = Some(id);
    }
    /// Set the size index with clamping.
    pub fn set_size_index(&mut self, idx: usize) {
        self.size_index = idx.min(THUMB_SIZES.len() - 1);
    }
    /// Toggle recent visibility.
    pub fn set_show_recent(&mut self, v: bool) {
        self.show_recent = v;
    }
    /// Set the previous id.
    pub fn set_previous_id(&mut self, pid: Option<u64>) {
        self.previous_id = pid;
    }
    /// Compute filtered entries, neighbors, and size.
    pub fn compute(&self) -> HistoryComputed {
        let refs: Vec<&Entry> = self.entries_oldest_to_newest.iter().collect();
        let filtered_refs_raw = history_filter_visible(refs, self.previous_id);
        let filtered_refs: Vec<Entry> = filtered_refs_raw.into_iter().cloned().collect();
        let (prev_nav, next_nav) = compute_nav_neighbors(&filtered_refs, self.selected_id);
        HistoryComputed { filtered_refs, prev_nav, next_nav, size_px: THUMB_SIZES[self.size_index] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mk(id: u64) -> Entry {
        Entry { id, hash8: format!("h{id}"), url: None, params: None }
    }

    #[test]
    fn compute_preserves_all_after_third() {
        let entries = vec![mk(1), mk(2), mk(3)]; // oldest→newest
        let st = HistoryState { entries_oldest_to_newest: entries, previous_id: Some(2), show_recent: true, selected_id: None, size_index: 2 };
        let c = st.compute();
        assert_eq!(c.filtered_refs.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2, 3]);
    }
    #[test]
    fn compute_keeps_previous_when_len_two() {
        let entries = vec![mk(1), mk(2)];
        let st = HistoryState { entries_oldest_to_newest: entries, previous_id: Some(2), show_recent: true, selected_id: None, size_index: 2 };
        let c = st.compute();
        assert_eq!(c.filtered_refs.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2]);
    }
    #[test]
    fn navigation_neighbors_resolve() {
        let entries = vec![mk(1), mk(2), mk(3), mk(4)];
        let mut st = HistoryState::new(entries, Some(3), true);
        // No filtering now; expect ids [1,2,3,4]
        st.select(2);
        let c = st.compute();
        assert_eq!(c.filtered_refs.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
        assert_eq!(c.prev_nav, Some(1));
        assert_eq!(c.next_nav, Some(3));
    }
    #[test]
    fn size_index_clamped() {
        let mut st = HistoryState::new(vec![mk(1)], None, false);
        st.set_size_index(999); // clamp
        assert!(st.size_index < THUMB_SIZES.len());
    }
}
