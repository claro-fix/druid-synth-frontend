use crate::history_ring;

/// Kind of trigger causing a render request.
#[derive(Clone, Debug)]
pub enum RenderTrigger {
    SettingsChanged,
    ViewChanged,
    ExplicitUserRequest,
    AutoIntervalTick,
    Other(String),
}

/// Policy evaluation (Task 08): decide if a trigger kind should auto-fire under current policy.
pub fn should_trigger(policy: &crate::persistence::RenderTriggerPolicy, trigger: &RenderTrigger) -> bool {
    use crate::persistence::RenderTriggerPolicy as P;
    match policy {
        P::AutoOnChange | P::AutoDebounced => true,
        P::Manual => matches!(trigger, RenderTrigger::ExplicitUserRequest),
        P::Hybrid => match trigger {
            RenderTrigger::SettingsChanged => true,
            RenderTrigger::ViewChanged => true,
            RenderTrigger::ExplicitUserRequest => true,
            RenderTrigger::AutoIntervalTick => false,
            RenderTrigger::Other(_) => true,
        },
    }
}

/// Metrics snapshot (immutable data returned to observers / UI).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrchestratorMetrics {
    pub total_requests: u64,
    pub executed: u64,
    pub dropped_stale: u64,
    pub skipped_hash_match: u64,
    pub last_latency_ms: Option<u32>,
    pub last_trigger_kind: Option<String>,
    pub in_flight: bool,
    pub latency_window: Vec<u32>,
    pub last_error_count: u64,
    pub last_error_message: Option<String>,
}

/// Pure state machine core (no Yew handles) enabling deterministic unit tests.
#[derive(Debug, Default, Clone)]
pub struct OrchestratorCore {
    pub debounce_ms: u32,
    pub max_wait_ms: u32,
    pub next_req_id: u64,
    pub in_flight_req_id: Option<u64>,
    pub debounce_deadline: Option<u64>,
    pub max_wait_deadline: Option<u64>,
    pub pending_hash: Option<String>,
    pub last_render_hash: Option<String>,
    pub pending_trigger: Option<RenderTrigger>,
    pub metrics: OrchestratorMetrics,
}

impl OrchestratorCore {
    pub fn new(debounce_ms: u32, max_wait_ms: u32) -> Self {
        Self { debounce_ms, max_wait_ms, next_req_id: 1, ..Default::default() }
    }
    pub fn recompute_max_wait(&mut self, now: u64) {
        let mut new_mw = self.debounce_ms.saturating_mul(2);
        if new_mw < 400 { new_mw = 400; }
        if new_mw > 3000 { new_mw = 3000; }
        self.max_wait_ms = new_mw;
        if self.pending_hash.is_some() && self.max_wait_deadline.is_none() {
            self.max_wait_deadline = Some(now + self.max_wait_ms as u64);
        }
    }
    pub fn request(&mut self, now: u64, trigger: RenderTrigger, hash: String) {
        self.metrics.total_requests += 1;
        if self.in_flight_req_id.is_none() && self.pending_hash.is_none() && self.last_render_hash.as_ref() == Some(&hash) {
            self.metrics.skipped_hash_match += 1;
            return;
        }
        self.pending_hash = Some(hash);
        self.pending_trigger = Some(trigger);
        if self.debounce_deadline.is_none() {
            self.debounce_deadline = Some(now + self.debounce_ms as u64);
        }
        if self.max_wait_deadline.is_none() {
            self.max_wait_deadline = Some(now + self.max_wait_ms as u64);
        }
    }
    pub fn should_execute(&self, now: u64) -> bool {
        if self.pending_hash.is_none() { return false; }
        let ready_debounce = self.debounce_deadline.map(|d| now >= d).unwrap_or(false);
        let force_max = self.max_wait_deadline.map(|d| now >= d).unwrap_or(false);
        ready_debounce || force_max
    }
    pub fn mark_executing(&mut self) -> Option<(u64, String, Option<RenderTrigger>)> {
        let hash = self.pending_hash.take()?;
        let trig = self.pending_trigger.take();
        let req_id = self.next_req_id;
        self.next_req_id = self.next_req_id.wrapping_add(1);
        self.in_flight_req_id = Some(req_id);
        self.debounce_deadline = None;
        self.max_wait_deadline = None;
        self.metrics.executed += 1;
        self.metrics.in_flight = true;
        Some((req_id, hash, trig))
    }
    pub fn complete(&mut self, req_id: u64, hash: String, latency_ms: Option<u32>) {
        if let Some(in_f) = self.in_flight_req_id {
            if req_id != in_f {
                self.metrics.dropped_stale += 1;
                return;
            }
        }
        if self.pending_hash.is_some() {
            self.in_flight_req_id = None;
            self.metrics.dropped_stale += 1;
            self.metrics.in_flight = false;
            return;
        }
        self.in_flight_req_id = None;
        self.last_render_hash = Some(hash);
        if let Some(lat) = latency_ms {
            self.metrics.last_latency_ms = Some(lat);
            self.metrics.latency_window.push(lat);
            if self.metrics.latency_window.len() > 20 {
                let overflow = self.metrics.latency_window.len() - 20;
                self.metrics.latency_window.drain(0..overflow);
            }
        }
        self.metrics.in_flight = false;
    }
}

#[cfg(test)]
mod core_tests {
    use super::*;

    #[test]
    fn single_execution_per_burst_with_same_hash() {
        let mut core = OrchestratorCore::new(100, 500);
        core.request(0, RenderTrigger::SettingsChanged, "h".into());
        core.request(10, RenderTrigger::SettingsChanged, "h".into());
        core.request(20, RenderTrigger::ViewChanged, "h".into());
        assert_eq!(core.metrics.total_requests, 3);
        let d1 = core.debounce_deadline;
        assert!(d1.is_some());
        let now = d1.unwrap();
        assert!(core.should_execute(now));
        let (req_id, hash, _trig) = core.mark_executing().expect("mark_executing should produce a request");
        assert_eq!(hash, "h");
        core.complete(req_id, hash.clone(), Some(12));
        assert_eq!(core.last_render_hash, Some("h".into()));
        assert_eq!(core.metrics.executed, 1);
        core.request(now + 1, RenderTrigger::SettingsChanged, "h".into());
        assert_eq!(core.metrics.skipped_hash_match, 1);
    }
}
