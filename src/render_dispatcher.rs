use std::{cell::RefCell, rc::Rc, thread_local};
use yew::hook;

use crate::persistence::RenderTriggerPolicy;
use crate::render_orchestrator::{OrchestratorService, RenderPayload, RenderTrigger};

/// High-level intent for a render request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderRequestKind {
    Explicit,
    AutoSettings,
    AutoView,
    AutoInterval,
}

/// Originating cause for a render request (for diagnostics/analytics).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderCause {
    ManualButton,
    CompositionChanged,
    ActivationsChanged,
    MutedChanged,
    VisibilityToggled,
    ViewInteraction,
    ExportTab,
    SizeChanged,
    Unknown,
}

/// Fully described render request (kind + cause).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderRequest {
    pub kind: RenderRequestKind,
    pub cause: RenderCause,
}

impl RenderRequest {
    pub fn new(kind: RenderRequestKind, cause: RenderCause) -> Self {
        Self { kind, cause }
    }
    pub fn explicit(cause: RenderCause) -> Self {
        Self::new(RenderRequestKind::Explicit, cause)
    }
    pub fn auto(cause: RenderCause) -> Self {
        Self::new(RenderRequestKind::AutoSettings, cause)
    }
    pub fn view(cause: RenderCause) -> Self {
        Self::new(RenderRequestKind::AutoView, cause)
    }
    pub fn from_trigger(trigger: RenderTrigger) -> Self {
        let kind = match trigger {
            RenderTrigger::ExplicitUserRequest => RenderRequestKind::Explicit,
            RenderTrigger::ViewChanged => RenderRequestKind::AutoView,
            RenderTrigger::AutoIntervalTick => RenderRequestKind::AutoInterval,
            RenderTrigger::SettingsChanged | RenderTrigger::Other(_) => RenderRequestKind::AutoSettings,
        };
        Self::new(kind, RenderCause::Unknown)
    }
}

/// Lightweight snapshot for UI/diagnostics.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RenderDispatchSnapshot {
    pub last_kind: Option<RenderRequestKind>,
    pub last_cause: Option<RenderCause>,
    pub blocked: bool,
}

#[derive(Clone)]
pub struct RenderDispatcher {
    target: Rc<dyn OrchestratorService>,
    state: Rc<RefCell<RenderDispatchSnapshot>>,
}

impl RenderDispatcher {
    pub fn new(target: Rc<dyn OrchestratorService>) -> Self {
        Self { target, state: Rc::new(RefCell::new(RenderDispatchSnapshot::default())) }
    }

    pub fn dispatch(&self, req: RenderRequest, payload: RenderPayload) {
        let allowed = self.allow(&req);
        crate::log(&format!("render_dispatcher: dispatch kind={:?} cause={:?} allowed={}", req.kind, req.cause, allowed));
        if !allowed {
            self.mark_blocked(&req);
            return;
        }
        {
            let mut snap = self.state.borrow_mut();
            snap.last_kind = Some(req.kind.clone());
            snap.last_cause = Some(req.cause.clone());
            snap.blocked = false;
        }
        let trigger = map_kind_to_trigger(&req.kind);
        self.target.request(trigger, payload);
    }

    pub fn snapshot(&self) -> RenderDispatchSnapshot {
        self.state.borrow().clone()
    }

    fn allow(&self, req: &RenderRequest) -> bool {
        if matches!(req.kind, RenderRequestKind::Explicit) {
            return true;
        }
        let policy = current_policy();
        !matches!(policy, RenderTriggerPolicy::Manual)
    }

    fn mark_blocked(&self, req: &RenderRequest) {
        let mut snap = self.state.borrow_mut();
        snap.blocked = true;
        snap.last_kind = Some(req.kind.clone());
        snap.last_cause = Some(req.cause.clone());
    }
}

fn current_policy() -> RenderTriggerPolicy {
    #[cfg(test)]
    {
        if let Some(p) = policy_override::get() {
            return p;
        }
    }
    crate::persistence::get_render_trigger_policy()
}

#[cfg(test)]
mod policy_override {
    use super::RenderTriggerPolicy;
    use std::cell::RefCell;

    thread_local! {
        static POLICY_OVERRIDE: RefCell<Option<RenderTriggerPolicy>> = RefCell::new(None);
    }

    pub fn get() -> Option<RenderTriggerPolicy> {
        POLICY_OVERRIDE.with(|p| p.borrow().clone())
    }

    pub fn set(policy: Option<RenderTriggerPolicy>) {
        POLICY_OVERRIDE.with(|p| *p.borrow_mut() = policy);
    }
}

#[cfg(test)]
fn set_policy_override(policy: Option<RenderTriggerPolicy>) {
    policy_override::set(policy);
}

fn map_kind_to_trigger(kind: &RenderRequestKind) -> RenderTrigger {
    match kind {
        RenderRequestKind::Explicit => RenderTrigger::ExplicitUserRequest,
        RenderRequestKind::AutoSettings => RenderTrigger::SettingsChanged,
        RenderRequestKind::AutoView => RenderTrigger::ViewChanged,
        RenderRequestKind::AutoInterval => RenderTrigger::AutoIntervalTick,
    }
}

#[derive(Clone)]
pub struct RenderDispatcherContext(Rc<RenderDispatcher>);
impl RenderDispatcherContext {
    pub fn new(dispatcher: Rc<RenderDispatcher>) -> Self {
        Self(dispatcher)
    }
    pub fn dispatcher(&self) -> Rc<RenderDispatcher> {
        self.0.clone()
    }
}
impl PartialEq for RenderDispatcherContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl std::fmt::Debug for RenderDispatcherContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RenderDispatcherContext").finish()
    }
}

#[hook]
pub fn use_render_dispatcher() -> Option<Rc<RenderDispatcher>> {
    let ctx = yew::prelude::use_context::<RenderDispatcherContext>();
    ctx.map(|c| c.dispatcher())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{DomainMode, RenderSize, SD};
    use crate::render_orchestrator::Snapshot;
    use pf_synth_shared::{Activation, Pair, PfSynthPreset};
    use std::num::NonZeroU32;

    #[derive(Default, Clone)]
    struct MockOrchestrator {
        triggers: Rc<RefCell<Vec<RenderTrigger>>>,
    }

    impl MockOrchestrator {
        fn take(&self) -> Vec<RenderTrigger> {
            std::mem::take(&mut self.triggers.borrow_mut())
        }
    }

    impl OrchestratorService for MockOrchestrator {
        fn request(&self, trigger: RenderTrigger, _payload: RenderPayload) {
            self.triggers.borrow_mut().push(trigger);
        }
        fn set_debounce(&self, _ms: u32) {}
        fn snapshot(&self) -> Snapshot {
            Snapshot::default()
        }
        fn set_size(&self, _size: RenderSize) {}
        fn set_radius_params(&self, _r_bias_px: f64, _r_scale_px: f64) {}
        fn activations_handle(&self) -> Option<yew::UseStateHandle<Vec<f32>>> {
            None
        }
        fn muted_handle(&self) -> Option<yew::UseStateHandle<Vec<bool>>> {
            None
        }
    }

    fn dummy_payload() -> RenderPayload {
        let preset = PfSynthPreset {
            label: Some("Test".into()),
            activation: Activation::Counts { v: vec![0; 8] },
            evolution: Pair { alpha: 1.0, beta: 1.0 },
            yarn: Pair { alpha: 1.0, beta: 1.0 },
            resolution: NonZeroU32::new(1).unwrap(),
            expected_l_len: 8,
            version: 1,
        };
        let activations = vec![0.0_f32; 8];
        let muted = vec![false; 8];
        let domain = DomainMode::Custom { min: -SD, max: SD };
        let doc = crate::render_orchestrator::build_canvas_document(
            &preset,
            &activations,
            &muted,
            &domain,
            crate::core::R_BIAS_PX,
            720.0,
            crate::validation::C_MIN,
            RenderSize::Px700,
        );
        RenderPayload { doc, size: RenderSize::Px700, include_label: true }
    }

    struct PolicyGuard;

    impl PolicyGuard {
        fn manual() -> Self {
            set_policy_override(Some(RenderTriggerPolicy::Manual));
            Self
        }
    }

    impl Drop for PolicyGuard {
        fn drop(&mut self) {
            set_policy_override(None);
        }
    }

    #[test]
    fn explicit_dispatch_maps_and_tracks() {
        let mock = Rc::new(MockOrchestrator::default());
        let dispatcher = RenderDispatcher::new(mock.clone());
        dispatcher.dispatch(RenderRequest::explicit(RenderCause::ManualButton), dummy_payload());
        assert_eq!(mock.take(), vec![RenderTrigger::ExplicitUserRequest]);
        let snap = dispatcher.snapshot();
        assert_eq!(snap.last_kind, Some(RenderRequestKind::Explicit));
        assert_eq!(snap.last_cause, Some(RenderCause::ManualButton));
        assert!(!snap.blocked);
    }

    #[test]
    fn auto_view_maps_to_view_trigger() {
        let mock = Rc::new(MockOrchestrator::default());
        let dispatcher = RenderDispatcher::new(mock.clone());
        dispatcher.dispatch(RenderRequest::view(RenderCause::ViewInteraction), dummy_payload());
        assert_eq!(mock.take(), vec![RenderTrigger::ViewChanged]);
    }

    #[test]
    fn auto_settings_maps_to_settings_trigger() {
        let mock = Rc::new(MockOrchestrator::default());
        let dispatcher = RenderDispatcher::new(mock.clone());
        dispatcher.dispatch(RenderRequest::auto(RenderCause::CompositionChanged), dummy_payload());
        assert_eq!(mock.take(), vec![RenderTrigger::SettingsChanged]);
    }

    #[test]
    fn manual_policy_blocks_auto_requests() {
        let mock = Rc::new(MockOrchestrator::default());
        let dispatcher = RenderDispatcher::new(mock.clone());
        let _guard = PolicyGuard::manual();
        dispatcher.dispatch(RenderRequest::auto(RenderCause::CompositionChanged), dummy_payload());
        assert_eq!(mock.take(), Vec::<RenderTrigger>::new());
        let snap = dispatcher.snapshot();
        assert_eq!(snap.last_kind, Some(RenderRequestKind::AutoSettings));
        assert_eq!(snap.last_cause, Some(RenderCause::CompositionChanged));
        assert!(snap.blocked);
    }

    #[test]
    fn manual_policy_allows_explicit_requests() {
        let mock = Rc::new(MockOrchestrator::default());
        let dispatcher = RenderDispatcher::new(mock.clone());
        let _guard = PolicyGuard::manual();
        dispatcher.dispatch(RenderRequest::explicit(RenderCause::ManualButton), dummy_payload());
        assert_eq!(mock.take(), vec![RenderTrigger::ExplicitUserRequest]);
        let snap = dispatcher.snapshot();
        assert_eq!(snap.last_kind, Some(RenderRequestKind::Explicit));
        assert_eq!(snap.last_cause, Some(RenderCause::ManualButton));
        assert!(!snap.blocked);
    }
}
