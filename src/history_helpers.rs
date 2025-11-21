//! Helpers for history navigation, sizing, and selection.
//!
//! Conventions:
//! - Ordering terms are explicit: "oldest→newest" for display order, "newest→older" for ring order.
//! - IDs are stable and monotonically increasing in practice, but logic does not assume contiguity.
/// Discrete thumbnail sizes in pixels.
pub const THUMB_SIZES: [u32; 5] = [32, 48, 72, 128, 360];

/// Compute the next index given a current index, a direction, and a length.
///
/// Rules:
/// - Direction: negative moves toward older (−1), non‑negative moves toward newer (+1).
/// - Bounds: clamps to [0, len‑1]; for len ∈ {0,1} always returns 0.
/// - Pure and deterministic; no allocation.
pub fn next_index(current: usize, dir: i32, len: usize) -> usize {
    if len == 0 { return 0; }
    if len == 1 { return 0; }
    let delta = if dir < 0 { -1 } else { 1 };
    let new_i = current as i32 + delta;
    if new_i < 0 { 0 } else if new_i >= len as i32 { len - 1 } else { new_i as usize }
}


/// Filter visible entries (oldest→newest) under the current append‑only policy.
///
/// Inputs:
/// - `entries_oldest_to_newest`: owned vector of references in display order (oldest→newest).
/// - `previous_id_opt`: optional id for the "previous" snapshot (second newest).
/// - `recent_enabled`: flag retained for compatibility; currently ignored.
///
/// Behavior:
/// - Append‑only: returns all entries unchanged; no dropping of the previous snapshot.
/// - Stable: preserves input ordering and identity.
///
/// Returns a Vec<&Entry> in the same order (oldest→newest).
pub fn history_filter_visible<'a>(
    entries_oldest_to_newest: Vec<&'a crate::history_ring::Entry>,
    _previous_id_opt: Option<u64>,
    _recent_enabled: bool,
) -> Vec<&'a crate::history_ring::Entry> {
    entries_oldest_to_newest
}

/// Compute previous and next ids relative to the selected id.
///
/// Inputs:
/// - `items_oldest_to_newest`: slice of entries in display order (oldest→newest).
/// - `selected_id`: id that should be present in the slice; if absent, returns (None, None).
///
/// Returns:
/// - `(prev, next)` where `prev` is the immediate older neighbor (if any) and `next` is the newer neighbor (if any).
pub fn compute_nav_neighbors(items_oldest_to_newest: &[crate::history_ring::Entry], selected_id: Option<u64>) -> (Option<u64>, Option<u64>) {
    if let Some(sel) = selected_id {
        if let Some(pos) = items_oldest_to_newest.iter().position(|e| e.id == sel) {
            let prev = if pos > 0 { Some(items_oldest_to_newest[pos - 1].id) } else { None };
            let next = if pos + 1 < items_oldest_to_newest.len() { Some(items_oldest_to_newest[pos + 1].id) } else { None };
            (prev, next)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    }
}

#[cfg(test)]
mod filter_tests {
    use super::*;
    use crate::history_ring::Entry;

    #[test]
    fn filter_recent_disabled_keeps_all() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None }; let e3 = Entry { id:3, hash8:"c".into(), url:None, params: None };
        let v = history_filter_visible(vec![&e1,&e2,&e3], Some(2), false);
        assert_eq!(v.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3]);
    }
    #[test]
    fn filter_recent_enabled_len_2_keeps_previous() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None };
        let v = history_filter_visible(vec![&e1,&e2], Some(2), true);
        assert_eq!(v.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2]);
    }
    #[test]
    fn filter_recent_enabled_len_gt_2_preserves_all() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None }; let e3 = Entry { id:3, hash8:"c".into(), url:None, params: None };
        let v = history_filter_visible(vec![&e1,&e2,&e3], Some(2), true);
        assert_eq!(v.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3]);
    }
    #[test]
    fn filter_recent_enabled_unknown_previous_id_keeps_all() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None }; let e3 = Entry { id:3, hash8:"c".into(), url:None, params: None };
        let v = history_filter_visible(vec![&e1,&e2,&e3], None, true);
        assert_eq!(v.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3]);
    }

    #[test]
    fn nav_neighbors_middle() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None }; let e3 = Entry { id:3, hash8:"c".into(), url:None, params: None };
        let items = vec![e1.clone(), e2.clone(), e3.clone()];
        assert_eq!(compute_nav_neighbors(&items, Some(2)), (Some(1), Some(3)));
    }
    #[test]
    fn nav_neighbors_first() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None };
        let items = vec![e1.clone(), e2.clone()];
        assert_eq!(compute_nav_neighbors(&items, Some(1)), (None, Some(2)));
    }
    #[test]
    fn nav_neighbors_last() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None };
        let items = vec![e1.clone(), e2.clone()];
        assert_eq!(compute_nav_neighbors(&items, Some(2)), (Some(1), None));
    }
    #[test]
    fn nav_neighbors_none_selected() {
        let e1 = Entry { id:1, hash8:"a".into(), url:None, params: None }; let e2 = Entry { id:2, hash8:"b".into(), url:None, params: None };
        let items = vec![e1.clone(), e2.clone()];
        assert_eq!(compute_nav_neighbors(&items, None), (None, None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_index_empty() { assert_eq!(next_index(0, 1, 0), 0); }
    #[test]
    fn next_index_single() { assert_eq!(next_index(0, 1, 1), 0); assert_eq!(next_index(0, -1, 1), 0); }
    #[test]
    fn next_index_prev_boundary() { assert_eq!(next_index(0, -1, 5), 0); }
    #[test]
    fn next_index_next_boundary() { assert_eq!(next_index(4, 1, 5), 4); }
    #[test]
    fn next_index_mid_forward() { assert_eq!(next_index(2, 1, 5), 3); }
    #[test]
    fn next_index_mid_backward() { assert_eq!(next_index(2, -1, 5), 1); }

}
