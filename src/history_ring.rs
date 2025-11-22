//! Fixed-capacity history ring with selection and global helpers.
//!
//! Semantics:
//! - Logical indexing is newest‑first: selection index 0 refers to the newest entry.
//! - `push` is O(1), overwriting the oldest when full, and selects the newest.
//! - `get_visible(k)` returns up to `k` entries in newest→older order without allocation of entries.
//! - Global functions wrap a thread‑local singleton for simple integration.

#[derive(Clone, Debug, PartialEq)]
/// Snapshot entry stored in the history ring.
pub struct Entry {
    pub id: u64,
    pub hash8: String,
    pub url: Option<String>,
    pub params: Option<crate::RenderArgs>,
}

impl Entry {
    /// Create a new entry without params.
    pub fn new(id: u64, hash8: impl Into<String>, url: Option<String>) -> Self {
        Self { id, hash8: hash8.into(), url, params: None }
    }
    /// Create a new entry with optional params.
    pub fn with_params(id: u64, hash8: impl Into<String>, url: Option<String>, params: Option<crate::RenderArgs>) -> Self {
        Self { id, hash8: hash8.into(), url, params }
    }
}

/// Circular buffer with O(1) push and selection.
pub struct HistoryRing {
    buf: Vec<Option<Entry>>,
    cap: usize,
    len: usize,
    head: usize,
    sel: Option<usize>,
}

impl HistoryRing {
    /// Construct with a fixed capacity ≥ 1.
    pub fn with_capacity(cap: usize) -> Self {
        assert!(cap >= 1);
        Self { buf: vec![None; cap], cap, len: 0, head: 0, sel: None }
    }

    /// Capacity in entries.
    pub fn capacity(&self) -> usize {
        self.cap
    }
    /// Current number of stored entries.
    pub fn len(&self) -> usize {
        self.len
    }
    /// True when the ring is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn slot_for(&self, logical_idx: usize) -> usize {
        (self.head + self.cap - 1 - logical_idx) % self.cap
    }

    /// Push a new entry; overwrites oldest when full and selects newest.
    pub fn push(&mut self, mut e: Entry) {
        if self.len == self.cap {
            let slot = self.head;
            if let Some(old) = self.buf[slot].take() {
                #[allow(unused_variables)]
                if let Some(url) = old.url {
                    crate::release_url(&url);
                    #[cfg(target_arch = "wasm32")]
                    {
                        if !crate::is_url_retained(&url) {
                            let _ = web_sys::Url::revoke_object_url(&url);
                        }
                    }
                }
            }
        } else {
            self.len += 1;
        }
        let slot = self.head;
        let url = e.url.take();
        let params = e.params.take();
        if let Some(u) = url.as_ref() {
            crate::retain_url(u);
        }
        self.buf[slot] = Some(Entry { id: e.id, hash8: e.hash8, url, params });
        self.head = (self.head + 1) % self.cap;
        self.sel = Some(0);
    }

    /// Move selection to previous (older).
    pub fn select_prev(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        let cur = self.sel.unwrap_or(0);
        if cur + 1 < self.len {
            self.sel = Some(cur + 1);
            true
        } else {
            false
        }
    }

    /// Move selection to next (newer).
    pub fn select_next(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        let cur = self.sel.unwrap_or(0);
        if cur > 0 {
            self.sel = Some(cur - 1);
            true
        } else {
            false
        }
    }

    /// Get selection index (0=newest).
    pub fn selection(&self) -> Option<usize> {
        self.sel
    }

    /// Return up to k entries ordered newest→older.
    pub fn get_visible(&self, k: usize) -> Vec<&Entry> {
        let take_n = k.min(self.len);
        let mut out = Vec::with_capacity(take_n);
        for i in 0..take_n {
            let slot = self.slot_for(i);
            if let Some(ref e) = self.buf[slot] {
                out.push(e);
            }
        }
        out
    }
}

struct RingState {
    ring: HistoryRing,
    next_id: u64,
}

thread_local! {
    static GLOBAL_RING: std::cell::RefCell<Option<RingState>> = std::cell::RefCell::new(None);
}
/// Ensure a global ring exists.
fn ensure_installed(default_cap: usize) {
    GLOBAL_RING.with(|g| {
        if g.borrow().is_none() {
            *g.borrow_mut() = Some(RingState { ring: HistoryRing::with_capacity(default_cap.max(1)), next_id: 1 });
        }
    });
}

/// Set the global history capacity, trimming if reduced.
pub fn set_global_capacity(cap: usize) {
    ensure_installed(cap);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow_mut().as_mut() {
            // Recreate ring with new capacity, moving latest visible entries
            let mut new_ring = HistoryRing::with_capacity(cap.max(1));
            for e in state.ring.get_visible(state.ring.len()).into_iter().rev() {
                // push in oldest→newest to preserve order when pushing
                new_ring.push(Entry { id: e.id, hash8: e.hash8.clone(), url: e.url.clone(), params: e.params.clone() });
            }
            state.ring = new_ring;
        }
    });
}

/// Push a snapshot into the global ring and return its id.
pub fn push_snapshot(hash_full: &str, url: &str) -> u64 {
    ensure_installed(8);
    let hash8 = &hash_full[..hash_full.len().min(8)];
    GLOBAL_RING.with(|g| {
        let mut b = g.borrow_mut();
        let state = b.as_mut().unwrap();
        let id = state.next_id;
        state.next_id = state.next_id.wrapping_add(1);
        state.ring.push(Entry::new(id, hash8, Some(url.to_string())));
        id
    })
}

/// Push a snapshot with associated render parameters and return its id.
pub fn push_snapshot_with_args(hash_full: &str, url: &str, params: crate::RenderArgs) -> u64 {
    ensure_installed(8);
    let hash8 = &hash_full[..hash_full.len().min(8)];
    GLOBAL_RING.with(|g| {
        let mut b = g.borrow_mut();
        let state = b.as_mut().unwrap();
        let id = state.next_id;
        state.next_id = state.next_id.wrapping_add(1);
        state.ring.push(Entry::with_params(id, hash8, Some(url.to_string()), Some(params)));
        id
    })
}

/// Get up to k visible entries as owned clones (newest→older).
pub fn get_visible_owned(k: usize) -> Vec<Entry> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| if let Some(state) = g.borrow().as_ref() { state.ring.get_visible(k).into_iter().cloned().collect() } else { Vec::new() })
}

/// Select the previous snapshot globally and return the selected id.
pub fn select_prev() -> Option<u64> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow_mut().as_mut() {
            if state.ring.select_prev() {
                state.ring.selected_id()
            } else {
                state.ring.selected_id()
            }
        } else {
            None
        }
    })
}

/// Select the next snapshot globally and return the selected id.
pub fn select_next() -> Option<u64> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow_mut().as_mut() {
            if state.ring.select_next() {
                state.ring.selected_id()
            } else {
                state.ring.selected_id()
            }
        } else {
            None
        }
    })
}

/// Select a snapshot by id.
pub fn select_by_id(id: u64) -> bool {
    ensure_installed(8);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow_mut().as_mut() {
            // Find logical index (0=newest) of id
            for logical in 0..state.ring.len() {
                let slot = state.ring.slot_for(logical);
                if let Some(ref e) = state.ring.buf[slot] {
                    if e.id == id {
                        state.ring.sel = Some(logical);
                        return true;
                    }
                }
            }
            false
        } else {
            false
        }
    })
}

/// Get the currently selected snapshot id.
pub fn get_selected_id() -> Option<u64> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| g.borrow().as_ref().and_then(|s| s.ring.selected_id()))
}

/// Get the currently selected render parameters, if any.
pub fn get_selected_params() -> Option<crate::RenderArgs> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow().as_ref() {
            if let Some(logical) = state.ring.sel {
                let slot = state.ring.slot_for(logical);
                if let Some(ref e) = state.ring.buf[slot] {
                    return e.params.clone();
                }
            }
        }
        None
    })
}

impl HistoryRing {
    fn selected_id(&self) -> Option<u64> {
        self.sel.map(|logical| {
            let slot = self.slot_for(logical);
            self.buf[slot].as_ref().map(|e| e.id).unwrap_or(0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_overwrites_with_revocation() {
        let mut r = HistoryRing::with_capacity(3);
        assert_eq!(r.len(), 0);
        r.push(Entry::new(1, "a", None));
        r.push(Entry::new(2, "b", None));
        r.push(Entry::new(3, "c", None));
        assert_eq!(r.len(), 3);
        // Overwrite oldest by pushing d; visible newest→older should be d,c,b
        r.push(Entry::new(4, "d", None));
        let v = r.get_visible(10);
        assert_eq!(v.iter().map(|e| e.hash8.as_str()).collect::<Vec<_>>(), vec!["d", "c", "b"]);
        // Selection resets to newest
        assert_eq!(r.selection(), Some(0));
        // Move prev twice then next once => selection at 1
        assert!(r.select_prev());
        assert!(r.select_prev());
        assert!(!r.select_prev()); // at oldest bound
        assert!(r.select_next());
        assert_eq!(r.selection(), Some(1));
    }

    #[test]
    fn capacity_one_bounds() {
        let mut r = HistoryRing::with_capacity(1);
        r.push(Entry::new(1, "a", None));
        r.push(Entry::new(2, "b", None)); // overwrites
        let v = r.get_visible(5);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].hash8, "b");
        assert!(!r.select_prev());
        assert!(!r.select_next());
    }
}
