use yew::prelude::*;
use crate::components::pip_nav::PipNav;
use crate::components::easel_runtime_header::EaselRuntimeHeader;

#[derive(PartialEq, Clone, Copy)]
pub enum PageKind {
    Gallery,
    Easel,
    Info,
}

#[function_component(SplitLayout)]
pub fn split_layout() -> Html {
    let page = use_state(|| PageKind::Gallery);
    // Placeholder preset & trigger handles for header integration until full new-UI state wiring lands.
    // Reuse minimal Untitled preset (not yet sharing legacy state).
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });
    let render_trigger = Callback::from(|t: crate::render_orchestrator::RenderTrigger| {
        // Emit explicit user request only for now (new UI not yet driving legacy orchestrator)
        if matches!(t, crate::render_orchestrator::RenderTrigger::ExplicitUserRequest) {
            // invoke refresh via global metrics side-effects (orchestrator created in legacy path)
            // No direct call here until shared context introduced.
        }
    });
    let on_sel = {
        let page = page.clone();
        Callback::from(move |kind: PageKind| page.set(kind))
    };
    let left_content = match *page {
        PageKind::Gallery => html! { <div class="panel" data-testid="panel-gallery">{"Gallery (placeholder)"}</div> },
        PageKind::Easel => html! { <div class="panel" data-testid="panel-easel">{"Easel (placeholder)"}</div> },
        PageKind::Info => html! { <div class="panel" data-testid="panel-info">{"Info (placeholder)"}</div> },
    };
    html! {
        <div class="splitlayout-root" data-testid="splitlayout-root">
            <div class="splitlayout-left">
                <div class="splitlayout-left-header toolbar">
                    <PipNav current={*page} on_change={on_sel} />
                </div>
                <div class="splitlayout-left-scroll">{left_content}</div>
            </div>
            <div class="splitlayout-right" style="position: relative;">
                <div class="splitlayout-right-top" data-testid="workspace-top">
                    { if matches!(*page, PageKind::Easel) { html!{ <EaselRuntimeHeader preset={preset.clone()} render_trigger={render_trigger.clone()} /> } } else { html!{"Primary Canvas Row (placeholder)"} } }
                </div>
                <div class="splitlayout-right-bottom" data-testid="workspace-bottom">{"History Strip (placeholder)"}</div>
                { if matches!(*page, PageKind::Easel) {
                    html!{ <crate::components::render_metrics_overlay::RenderMetricsOverlay initially_visible={false} /> }
                } else { html!{} } }
            </div>
        </div>
    }
}

/*
TODO (future tasks):
- Replace temporary nav buttons with PipNav (task 02).
- Populate panels with real controls and content.
- Introduce accessibility roles & region jump shortcuts (task 19).
*/
