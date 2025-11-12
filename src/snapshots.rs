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
}

impl SnapshotBuffer {
    pub fn with_capacity(cap: usize) -> Self {
        let cap = cap.max(2).min(64); // clamp for sanity
        Self { cap, items: VecDeque::with_capacity(cap), next_id: 1 }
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
    pub fn push_new(&mut self, mut entry: SnapshotEntry) -> &SnapshotEntry {
        entry.id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.items.push_back(entry);
        while self.items.len() > self.cap {
            let _ = self.items.pop_front();
        }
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
}
