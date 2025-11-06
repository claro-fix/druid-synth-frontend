use yew::prelude::*;
use wasm_bindgen::JsCast;
use crate::primes::primes_prefix;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>, // numeric values
    pub activations_edit: UseStateHandle<Vec<String>>, // string mirror
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_change: Callback<()>, // trigger refresh
}

#[function_component(ActivationsGrid)]
pub fn activations_grid(props: &Props) -> Html {
    let props = props.clone();
    let curr_res = *props.resolution;
    let primes = primes_prefix(curr_res as usize);
    let grid_css = "display:grid; grid-template-columns: repeat(6, minmax(180px, 1fr)); gap:8px;";
    let mut cells: Vec<Html> = Vec::new();

    for i in 0..(curr_res as usize) {
        let idx1 = i + 1;
        let prime = primes.get(i).copied().unwrap_or(0);
        let a_state = props.activations.clone();
        let m_state = props.muted.clone();
        let edit_state = props.activations_edit.clone();
        let refresh = props.on_change.clone();
        let is_muted = (*m_state)[i];
        let val_display = (*edit_state)[i].clone();
        let cell_style = if is_muted { "opacity:0.6;" } else { "" };
        cells.push(html!{
            <div role="gridcell" aria-label={format!("Activation cell {} prime {}", idx1, prime)} style={format!("padding:8px; border:1px solid #222; background:#111; {}", cell_style)}>
                <div style="display:flex; justify-content:space-between; color:#aaa; font-size:12px;">
                    <span>{format!("#{}", idx1)}</span>
                    <span>{format!("prime={} ", prime)}</span>
                </div>
                <div style="display:flex; gap:8px; margin-top:6px; align-items:stretch;">
                    <input aria-label={format!("Activation value {}", idx1)} type="text" value={val_display.clone()} oninput={{
                        let edit_state = edit_state.clone(); let i = i; Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            let mut s = (*edit_state).clone(); s[i] = input.value(); edit_state.set(s);
                        })
                    }} onblur={{
                        let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                            if let Ok(v) = (*edit_state)[i].parse::<f32>() {
                                if v.is_finite() && v >= 0.0 {
                                    let mut a = (*a_state).clone(); a[i] = v; a_state.set(a.clone());
                                    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                        let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                    }
                                    refresh.emit(());
                                }
                            }
                        })
                    }} style="flex:1; min-width:0;" />
                    <div style="display:flex; flex-direction:column; gap:4px;">
                        <button aria-label={format!("Increase {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_e: MouseEvent| {
                                let mut a = (*a_state).clone(); a[i] = (a[i] + 1.0).max(0.0); a_state.set(a.clone());
                                let mut s = (*edit_state).clone(); s[i] = format!("{:.3}", a[i]); edit_state.set(s);
                                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                    let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                }
                                refresh.emit(());
                            })
                        }}>{"+"}</button>
                        <button aria-label={format!("Decrease {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_e: MouseEvent| {
                                let mut a = (*a_state).clone(); a[i] = (a[i] - 1.0).max(0.0); a_state.set(a.clone());
                                let mut s = (*edit_state).clone(); s[i] = format!("{:.3}", a[i]); edit_state.set(s);
                                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                    let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                }
                                refresh.emit(());
                            })
                        }}>{"-"}</button>
                    </div>
                    <div style="display:flex; flex-direction:column; gap:4px;">
                        <button aria-pressed={if is_muted { "true" } else { "false" }} aria-label={format!("Mute {}", idx1)} onclick={{
                            let m_state = m_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                                let mut m = (*m_state).clone(); m[i] = !m[i]; m_state.set(m.clone());
                                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                    let _ = storage.set_item("pfse:muted", &serde_json::to_string(&m).unwrap_or_default());
                                }
                                refresh.emit(());
                            })
                        }}>{ if is_muted { "Unmute" } else { "Mute" } }</button>
                        <button aria-label={format!("Clear {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let refresh = refresh.clone(); let i=i; Callback::from(move |_| {
                                let mut a = (*a_state).clone(); a[i] = 0.0; a_state.set(a.clone());
                                if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
                                    let _ = storage.set_item("pfse:activations", &serde_json::to_string(&a).unwrap_or_default());
                                }
                                refresh.emit(());
                            })
                        }}>{"Clear"}</button>
                    </div>
                </div>
            </div>
        });
    }

    html! {<div role="grid" style={grid_css}>{ for cells }</div>}
}
