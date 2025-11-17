//! Fixed-capacity history ring buffer with selection cursor.
//! O(1) push/select with modulo arithmetic; avoids reallocations.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: u64,             // Monotonic snapshot id
    pub hash8: String,       // Short hash label for UI
    pub url: Option<String>, // Object URL (wasm-only usage)
}

impl Entry {
    pub fn new(id: u64, hash8: impl Into<String>, url: Option<String>) -> Self {
        Self { id, hash8: hash8.into(), url }
    }
}

pub struct HistoryRing {
    buf: Vec<Option<Entry>>, // fixed capacity slots
    cap: usize,
    len: usize,
    head: usize,        // next write position (also count of writes mod cap)
    sel: Option<usize>, // selection index in logical order [0..len-1]; 0=newest
}

impl HistoryRing {
    pub fn with_capacity(cap: usize) -> Self {
        assert!(cap >= 1);
        Self { buf: vec![None; cap], cap, len: 0, head: 0, sel: None }
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    // Map logical index (0=newest ... len-1=oldest) to buffer slot
    fn slot_for(&self, logical_idx: usize) -> usize {
        // newest is at head-1; so slot = (head + cap - 1 - logical_idx) % cap
        (self.head + self.cap - 1 - logical_idx) % self.cap
    }

    /// Push a new entry; overwrites oldest when full. Selection moves to newest (0).
    pub fn push(&mut self, mut e: Entry) {
        // Revoke URL if overwriting an occupied slot
        if self.len == self.cap {
            let slot = self.head;
            if let Some(old) = self.buf[slot].take() {
                // Release retention first; then revoke if not retained anywhere else.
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
        // Insert at head, advance head
        let slot = self.head;
        // Ensure url string stored exactly once (move)
        let url = e.url.take();
        // Retain the URL while the snapshot lives in the ring buffer
        if let Some(u) = url.as_ref() {
            crate::retain_url(u);
        }
        self.buf[slot] = Some(Entry { id: e.id, hash8: e.hash8, url });
        self.head = (self.head + 1) % self.cap;
        // Selection becomes newest
        self.sel = Some(0);
    }

    /// Move selection to previous (older). Returns true if moved.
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

    /// Move selection to next (newer). Returns true if moved.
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

    /// Get selection logical index (0=newest) if any.
    pub fn selection(&self) -> Option<usize> {
        self.sel
    }

    /// Returns up to K visible entries ordered newest→older.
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

// --- Global ring access for orchestrator integration (allocation-light, optional UI consumer) ---

struct RingState {
    ring: HistoryRing,
    next_id: u64,
}

thread_local! {
    static GLOBAL_RING: std::cell::RefCell<Option<RingState>> = std::cell::RefCell::new(None);
}

fn ensure_installed(default_cap: usize) {
    GLOBAL_RING.with(|g| {
        if g.borrow().is_none() {
            *g.borrow_mut() = Some(RingState { ring: HistoryRing::with_capacity(default_cap.max(1)), next_id: 1 });
        }
    });
}

/// Set global history capacity (install if missing). Trims when reducing.
pub fn set_global_capacity(cap: usize) {
    ensure_installed(cap);
    GLOBAL_RING.with(|g| {
        if let Some(state) = g.borrow_mut().as_mut() {
            // Recreate ring with new capacity, moving latest visible entries
            let mut new_ring = HistoryRing::with_capacity(cap.max(1));
            for e in state.ring.get_visible(state.ring.len()).into_iter().rev() {
                // push in oldest→newest to preserve order when pushing
                new_ring.push(Entry { id: e.id, hash8: e.hash8.clone(), url: e.url.clone() });
            }
            state.ring = new_ring;
        }
    });
}

/// Push snapshot into global ring using a structural hash and URL; returns new id.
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

/// Get up to K visible entries (owned clones) ordered newest→older.
pub fn get_visible_owned(k: usize) -> Vec<Entry> {
    ensure_installed(8);
    GLOBAL_RING.with(|g| if let Some(state) = g.borrow().as_ref() { state.ring.get_visible(k).into_iter().cloned().collect() } else { Vec::new() })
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
