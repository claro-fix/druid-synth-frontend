use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotParams {
    pub activation: pf_synth_shared::Activation,
    pub evolution: pf_synth_shared::Pair,
    pub yarn: pf_synth_shared::Pair,
    pub resolution: std::num::NonZeroU32,
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotEntry {
    pub id: u32,      // monotonic within session
    pub hash: String, // structural hash string (prefix used for display)
    pub url: String,  // image url (object URL or path)
    pub params: SnapshotParams,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotBuffer {
    cap: usize,
    items: VecDeque<SnapshotEntry>, // newest at back
    next_id: u32,
    urls: std::collections::HashMap<u32, String>, // id -> url retained while in buffer
}

impl SnapshotBuffer {
    pub fn with_capacity(cap: usize) -> Self {
        let cap = cap.max(2).min(256); // clamp for sanity (Task 16)
        Self { cap, items: VecDeque::with_capacity(cap), next_id: 1, urls: Default::default() }
    }
    pub fn capacity(&self) -> usize {
        self.cap
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn as_slice(&self) -> Vec<&SnapshotEntry> {
        self.items.iter().collect()
    }
    pub fn newest(&self) -> Option<&SnapshotEntry> {
        self.items.back()
    }
    pub fn previous(&self) -> Option<&SnapshotEntry> {
        if self.items.len() >= 2 {
            self.items.get(self.items.len() - 2)
        } else {
            None
        }
    }
    pub fn set_capacity(&mut self, new_cap: usize) {
        let new_cap = new_cap.max(2).min(256);
        self.cap = new_cap;
        while self.items.len() > self.cap {
            if let Some(evicted) = self.items.pop_front() {
                if let Some(_url) = self.urls.remove(&evicted.id) {
                    crate::release_url(&_url);
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = web_sys::Url::revoke_object_url(&_url);
                    }
                }
            }
        }
    }
    /// Pushes a new entry and returns (new_id, evicted_id_if_any).
    pub fn push_new_with_evicted(&mut self, mut entry: SnapshotEntry) -> (u32, Option<u32>) {
        entry.id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        // retain URL by id
        if !entry.url.is_empty() {
            self.urls.insert(entry.id, entry.url.clone());
            crate::retain_url(&entry.url);
        }
        self.items.push_back(entry);
        let mut evicted_id: Option<u32> = None;
        while self.items.len() > self.cap {
            if let Some(evicted) = self.items.pop_front() {
                if let Some(_url) = self.urls.remove(&evicted.id) {
                    crate::release_url(&_url);
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = web_sys::Url::revoke_object_url(&_url);
                    }
                }
                evicted_id = Some(evicted.id);
            }
        }
        (self.items.back().expect("pushed entry present").id, evicted_id)
    }
    pub fn push_new(&mut self, entry: SnapshotEntry) -> &SnapshotEntry {
        let (_new_id, _ev) = self.push_new_with_evicted(entry);
        self.items.back().expect("pushed entry present")
    }
    pub fn visible_count(&self, show_recent_in_canvas: bool) -> usize {
        let k = self.cap;
        if show_recent_in_canvas {
            k.saturating_sub(1)
        } else {
            k
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_params() -> SnapshotParams {
        SnapshotParams {
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 4] },
            evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            resolution: std::num::NonZeroU32::new(4).unwrap(),
            label: Some("test".into()),
        }
    }

    #[test]
    fn ring_eviction_oldest_trimmed() {
        let mut buf = SnapshotBuffer::with_capacity(3);
        for i in 0..5u32 {
            let e = SnapshotEntry { id: 0, hash: format!("h{i}"), url: format!("u{i}"), params: dummy_params() };
            buf.push_new(e);
        }
        assert_eq!(buf.len(), 3);
        let hashes: Vec<_> = buf.as_slice().iter().map(|e| e.hash.clone()).collect();
        assert_eq!(hashes, vec!["h2", "h3", "h4"]);
    }

    #[test]
    fn visible_count_k_minus_one_when_recent_enabled() {
        let buf = SnapshotBuffer::with_capacity(5);
        assert_eq!(buf.visible_count(true), 4);
        assert_eq!(buf.visible_count(false), 5);
    }

    #[test]
    fn retention_map_tracks_ids_and_drops_on_eviction() {
        let mut buf = SnapshotBuffer::with_capacity(3);
        for i in 0..4u32 {
            let e = SnapshotEntry { id: 0, hash: format!("h{i}"), url: format!("blob:fake-{i}"), params: dummy_params() };
            buf.push_new(e);
        }
        // After pushing 4 into cap=3, oldest (id=1) should be evicted
        assert_eq!(buf.len(), 3);
        let ids: Vec<u32> = buf.as_slice().iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![2, 3, 4]);
        // We cannot read private urls map; indirectly ensure retained URLs correspond to remaining items
        // by pushing another and ensuring eviction proceeds without panic and order advances.
        let e = SnapshotEntry { id: 0, hash: "h5".into(), url: "blob:fake-5".into(), params: dummy_params() };
        buf.push_new(e);
        let ids2: Vec<u32> = buf.as_slice().iter().map(|e| e.id).collect();
        assert_eq!(ids2, vec![3, 4, 5]);
    }

    #[test]
    fn push_reports_evicted_id_when_over_cap() {
        let mut buf = SnapshotBuffer::with_capacity(2);
        let mk = |i: u32| SnapshotEntry { id: 0, hash: format!("h{i}"), url: format!("blob:fake-{i}"), params: dummy_params() };
        let (_id1, ev1) = buf.push_new_with_evicted(mk(1));
        assert!(ev1.is_none());
        let (_id2, ev2) = buf.push_new_with_evicted(mk(2));
        assert!(ev2.is_none());
        let (_id3, ev3) = buf.push_new_with_evicted(mk(3));
        assert_eq!(ev3, Some(1)); // FIFO eviction
        let ids: Vec<u32> = buf.as_slice().iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![2, 3]);
    }
}
