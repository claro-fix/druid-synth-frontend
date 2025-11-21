//! Build the visible items vector and previews for the history strip.
//!
//! Inputs and conventions:
//! - Accepts entries in ring order (newest→older).
//! - Emits `items_vec` in display order (oldest→newest).
//! - Applies a size cap `history_k` by trimming from the oldest side.
//! - Derives `preview_current` (newest) and `preview_previous` (second newest) without filtering.

use crate::history_ring::Entry;

#[derive(Debug, PartialEq, Clone)]
/// Result of building history items and preview entries.
///
/// Fields:
/// - `items_vec`: items for display left→right (oldest→newest) after trimming.
/// - `preview_current`: newest entry, if any.
/// - `preview_previous`: second newest entry, if any.
pub struct HistoryItemsResult {
    pub items_vec: Vec<Entry>,              // oldest→newest for display
    pub preview_current: Option<Entry>,     // newest (or selected, if logic extended later)
    pub preview_previous: Option<Entry>,    // immediate older neighbor (after filtering rule)
}

/// Build the items vector (oldest→newest) and the current/previous previews.
///
/// Behavior:
/// - Reverses the input (newest→older) to display order (oldest→newest).
/// - Trims from the left when length exceeds `history_k` to keep the newest window.
/// - Previews are derived before trimming to reflect logical "current" and "previous".
pub fn build_items_vec(
    mut ring_visible_newest_to_older: Vec<Entry>,
    history_k: usize,
    _recent_enabled: bool,
) -> HistoryItemsResult {
    let current_snapshot = ring_visible_newest_to_older.first().cloned();
    let previous_snapshot = if ring_visible_newest_to_older.len() >= 2 {
        ring_visible_newest_to_older.get(1).cloned()
    } else {
        None
    };

    ring_visible_newest_to_older.reverse();
    let mut items_vec = ring_visible_newest_to_older;

    if items_vec.len() > history_k {
        let start = items_vec.len() - history_k;
        items_vec = items_vec[start..].to_vec();
    }

    let preview_current = current_snapshot.clone();
    let preview_previous = previous_snapshot.clone();

    HistoryItemsResult { items_vec, preview_current, preview_previous }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(id: u64) -> Entry { Entry { id, hash8: format!("h{id}"), url: None, params: None } }

    #[test]
    fn empty_input() {
        let r = build_items_vec(Vec::new(), 8, true);
        assert!(r.items_vec.is_empty());
        assert!(r.preview_current.is_none());
        assert!(r.preview_previous.is_none());
    }

    #[test]
    fn single_entry() {
        let r = build_items_vec(vec![mk(1)], 8, true);
        assert_eq!(r.items_vec.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1]);
        assert_eq!(r.preview_current.unwrap().id, 1);
        assert!(r.preview_previous.is_none());
    }

    #[test]
    fn two_entries_recent_enabled_keeps_previous() {
        // newest→older input ordering: [2,1]
        let r = build_items_vec(vec![mk(2), mk(1)], 8, true);
        // Output oldest→newest: [1,2]
        assert_eq!(r.items_vec.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2]);
        assert_eq!(r.preview_current.unwrap().id, 2);
        assert_eq!(r.preview_previous.unwrap().id, 1);
    }

    #[test]
    fn three_entries_preserved() {
        // newest→older: [3,2,1]
        let r = build_items_vec(vec![mk(3), mk(2), mk(1)], 8, true);
        // Output oldest→newest includes all: [1,2,3]
        assert_eq!(r.items_vec.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3]);
        assert_eq!(r.preview_current.unwrap().id, 3);
        assert_eq!(r.preview_previous.unwrap().id, 2);
    }

    #[test]
    fn four_entries_preserved_then_trimmed() {
        // newest→older: [4,3,2,1]; enforce k=3 -> keep last 3 (newest side) after reversing: oldest→newest: [1,2,3,4] -> trim oldest -> [2,3,4]
        let r = build_items_vec(vec![mk(4), mk(3), mk(2), mk(1)], 3, true);
        assert_eq!(r.items_vec.iter().map(|e| e.id).collect::<Vec<_>>(), vec![2,3,4]);
        assert_eq!(r.preview_current.unwrap().id, 4);
        assert_eq!(r.preview_previous.unwrap().id, 3);
    }

    #[test]
    fn recent_flag_ignored_append_only() {
        let r = build_items_vec(vec![mk(4), mk(3), mk(2), mk(1)], 8, false);
        assert_eq!(r.items_vec.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3,4]);
        assert_eq!(r.preview_previous.unwrap().id, 3);
    }
}
