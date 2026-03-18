/// Kind of trigger causing a render request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderTrigger {
    SettingsChanged,
    ViewChanged,
    ExplicitUserRequest,
    AutoIntervalTick,
    Other(String),
}

/// Policy evaluation: decide if a trigger kind should auto-fire under current policy.
pub fn should_trigger(policy: &crate::persistence::RenderTriggerPolicy, trigger: &RenderTrigger) -> bool {
    use crate::persistence::RenderTriggerPolicy as P;
    match policy {
        P::AutoOnChange | P::AutoDebounced | P::AutoImmediate => true,
        P::Manual => matches!(trigger, RenderTrigger::ExplicitUserRequest),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionOutcome {
    Accepted,
    SupersededByPending,
    StaleRequestId,
    NoInFlight,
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
    pub next_req_id: u64,
    pub in_flight_req_id: Option<u64>,
    pub debounce_deadline: Option<u64>,
    pub pending_hash: Option<String>,
    pub last_render_hash: Option<String>,
    pub pending_trigger: Option<RenderTrigger>,
    pub metrics: OrchestratorMetrics,
}

impl OrchestratorCore {
    pub fn new(debounce_ms: u32) -> Self {
        Self { debounce_ms, next_req_id: 1, ..Default::default() }
    }
    pub fn request(&mut self, now: u64, trigger: RenderTrigger, hash: String) {
        self.metrics.total_requests += 1;
        if self.in_flight_req_id.is_none() && self.pending_hash.is_none() && self.last_render_hash.as_ref() == Some(&hash) {
            self.metrics.skipped_hash_match += 1;
            return;
        }
        self.pending_hash = Some(hash);
        self.pending_trigger = Some(trigger);
        self.debounce_deadline = Some(now + self.debounce_ms as u64);
    }
    pub fn should_execute(&self, now: u64) -> bool {
        if self.pending_hash.is_none() {
            return false;
        }
        self.debounce_deadline.map(|d| now >= d).unwrap_or(false)
    }
    pub fn mark_executing(&mut self) -> Option<(u64, String, Option<RenderTrigger>)> {
        let hash = self.pending_hash.take()?;
        let trig = self.pending_trigger.take();
        let req_id = self.next_req_id;
        self.next_req_id = self.next_req_id.wrapping_add(1);
        self.in_flight_req_id = Some(req_id);
        self.debounce_deadline = None;
        self.metrics.executed += 1;
        self.metrics.in_flight = true;
        Some((req_id, hash, trig))
    }
    pub fn complete(&mut self, req_id: u64, hash: String, latency_ms: Option<u32>) -> CompletionOutcome {
        let outcome = if let Some(in_f) = self.in_flight_req_id {
            if req_id != in_f {
                self.metrics.dropped_stale += 1;
                CompletionOutcome::StaleRequestId
            } else if self.pending_hash.is_some() {
                self.in_flight_req_id = None;
                self.metrics.dropped_stale += 1;
                self.metrics.in_flight = false;
                CompletionOutcome::SupersededByPending
            } else {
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
                CompletionOutcome::Accepted
            }
        } else {
            self.metrics.dropped_stale += 1;
            CompletionOutcome::NoInFlight
        };
        outcome
    }
}

#[cfg(test)]
mod core_tests {
    use super::*;

    fn executing_core(hash: &str) -> (OrchestratorCore, u64, String) {
        let mut core = OrchestratorCore::new(25);
        core.request(0, RenderTrigger::SettingsChanged, hash.to_string());
        let (req_id, scheduled_hash, _trigger) = core.mark_executing().expect("request should be executing");
        (core, req_id, scheduled_hash)
    }

    #[test]
    fn single_execution_per_burst_with_same_hash() {
        let mut core = OrchestratorCore::new(100);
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
        let outcome = core.complete(req_id, hash.clone(), Some(12));
        assert_eq!(outcome, CompletionOutcome::Accepted);
        assert_eq!(core.last_render_hash, Some("h".into()));
        assert_eq!(core.metrics.executed, 1);
        core.request(now + 1, RenderTrigger::SettingsChanged, "h".into());
        assert_eq!(core.metrics.skipped_hash_match, 1);
    }

    #[test]
    fn complete_returns_no_in_flight_without_mutating_last_hash() {
        let mut core = OrchestratorCore::new(100);
        core.last_render_hash = Some("prior".into());

        let outcome = core.complete(7, "new".into(), Some(9));

        assert_eq!(outcome, CompletionOutcome::NoInFlight);
        assert_eq!(core.last_render_hash.as_deref(), Some("prior"));
        assert_eq!(core.metrics.last_latency_ms, None, "latency should not update when no request is active");
        assert_eq!(core.metrics.dropped_stale, 1);
    }

    #[test]
    fn complete_superseded_clears_in_flight_without_committing_hash() {
        let (mut core, req_id, _hash) = executing_core("h1");
        core.pending_hash = Some("h2".into());

        let outcome = core.complete(req_id, "h1".into(), Some(10));

        assert_eq!(outcome, CompletionOutcome::SupersededByPending);
        assert_eq!(core.in_flight_req_id, None);
        assert!(!core.metrics.in_flight);
        assert_eq!(core.last_render_hash, None, "superseded completion must not commit final hash");
        assert_eq!(core.metrics.last_latency_ms, None, "superseded completion must not commit latency");
    }

    #[test]
    fn stale_request_id_does_not_clear_active_in_flight() {
        let (mut core, req_id, hash) = executing_core("h1");

        let outcome = core.complete(req_id + 1, hash, Some(4));

        assert_eq!(outcome, CompletionOutcome::StaleRequestId);
        assert_eq!(core.in_flight_req_id, Some(req_id), "stale completion must not clear active request");
        assert!(core.metrics.in_flight, "stale completion keeps request active");
        assert_eq!(core.metrics.last_latency_ms, None);
    }

    #[test]
    fn latency_window_updates_only_on_accepted_and_is_bounded() {
        let (mut core, req_id, hash) = executing_core("h1");
        assert_eq!(core.complete(req_id + 1, hash.clone(), Some(1)), CompletionOutcome::StaleRequestId);
        assert!(core.metrics.latency_window.is_empty(), "stale completion must not record latency");

        let accepted = core.complete(req_id, hash, Some(11));
        assert_eq!(accepted, CompletionOutcome::Accepted);
        assert_eq!(core.metrics.last_latency_ms, Some(11));
        assert_eq!(core.metrics.latency_window, vec![11]);

        for idx in 0..25_u32 {
            core.request((idx + 1) as u64, RenderTrigger::SettingsChanged, format!("h{}", idx));
            let (rid, h, _) = core.mark_executing().expect("request should execute");
            assert_eq!(core.complete(rid, h, Some(idx)), CompletionOutcome::Accepted);
        }

        assert_eq!(core.metrics.latency_window.len(), 20, "latency window must stay bounded");
        assert_eq!(core.metrics.latency_window.first().copied(), Some(5));
        assert_eq!(core.metrics.latency_window.last().copied(), Some(24));
    }
}
