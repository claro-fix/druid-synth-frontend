#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Document, Element, HtmlButtonElement};
use yew::prelude::*;

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

/// Small host that wires ActivationsGrid with a reset_token bump button to test history clearing.
#[function_component(TestHost)]
fn test_host() -> Html {
    let resolution = use_state(|| 8u32);
    let activations = use_state(|| vec![0.0_f32; *resolution as usize]);
    let activations_edit = {
        let a = (*activations).clone();
        use_state(move || a.iter().map(|v| format!("{:.3}", v)).collect::<Vec<_>>())
    };
    let muted = use_state(|| vec![false; *resolution as usize]);
    let reset_token = use_state(|| 0_u64);
    let bump = {
        let reset_token = reset_token.clone();
        Callback::from(move |_| {
            let next = (*reset_token).wrapping_add(1);
            reset_token.set(next);
        })
    };
    html! {
        <div id="host-root">
            <button id="bump-reset" onclick={bump}>{"Bump Reset"}</button>
            <pf_synth_preset_editor::PublicActivationsGrid
                resolution={resolution.clone()}
                activations={activations.clone()}
                activations_edit={activations_edit.clone()}
                muted={muted.clone()}
                on_change={Callback::from(|_| {})}
                reset_token={Some(*reset_token)}
            />
        </div>
    }
}

#[wasm_bindgen_test]
async fn clears_histories_on_reset_token_bump() {
    yew::Renderer::<TestHost>::new().render();
    // Select first cell to make Undo button eligibility depend on cell history
    let doc = document();
    // Cells render with id="cell-0", "cell-1", ...
    let cell0: Element = doc.get_element_by_id("cell-0").expect("cell-0 present");
    cell0.dyn_ref::<web_sys::HtmlElement>().unwrap().click();

    // Click Increase button for cell 1 (aria-label="Increase 1")
    let inc_btn = doc
        .query_selector("button[aria-label='Increase 1']")
        .unwrap()
        .expect("increase button present");
    inc_btn.dyn_ref::<HtmlButtonElement>().unwrap().click();

    // Find Undo button and assert it is enabled (histories present and single selection)
    let buttons = doc.query_selector_all("button").unwrap();
    let mut undo_btn: Option<HtmlButtonElement> = None;
    for i in 0..buttons.length() {
        let el = buttons.item(i).unwrap();
        if let Some(b) = el.dyn_ref::<HtmlButtonElement>() {
            if b.inner_text() == "Undo" {
                undo_btn = Some(b.clone());
                break;
            }
        }
    }
    let undo = undo_btn.expect("Undo button present");
    assert_eq!(undo.disabled(), false, "Undo should be enabled after an edit");

    // Bump reset token and wait a microtask turn
    let bump = doc.get_element_by_id("bump-reset").expect("bump reset btn");
    bump.dyn_ref::<HtmlButtonElement>().unwrap().click();
    gloo::timers::future::TimeoutFuture::new(10).await;

    // Re-query Undo button; it should be disabled (histories cleared)
    let buttons2 = doc.query_selector_all("button").unwrap();
    let mut undo_btn2: Option<HtmlButtonElement> = None;
    for i in 0..buttons2.length() {
        let el = buttons2.item(i).unwrap();
        if let Some(b) = el.dyn_ref::<HtmlButtonElement>() {
            if b.inner_text() == "Undo" {
                undo_btn2 = Some(b.clone());
                break;
            }
        }
    }
    let undo2 = undo_btn2.expect("Undo button still present");
    assert_eq!(undo2.disabled(), true, "Undo should be disabled after reset_token bump");
}
