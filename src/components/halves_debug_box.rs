use yew::{function_component, html, Html, use_state, use_effect_with, Callback, Properties};
use crate::core::{SD, test_parity_params, render_request_params_payload};
use crate::api::render_png_params;

#[function_component(HalvesDebugBox)]
pub fn halves_debug_box() -> Html {
    let sd = SD;
    let loading = use_state(|| false);
    let expected_imgs = use_state(|| Vec::<(String, String)>::new()); // (label, static asset URL)
    let actual_imgs = use_state(|| Vec::<(String, String)>::new());
    let error = use_state(|| Option::<String>::None);
    let generate: Callback<web_sys::MouseEvent> = {
        let loading_handle = loading.clone();
        let expected_handle = expected_imgs.clone();
        let actual_handle = actual_imgs.clone();
        let error_handle = error.clone();
        Callback::from(move |_| {
            loading_handle.set(true);
            error_handle.set(None);
            expected_handle.set(Vec::new());
            actual_handle.set(Vec::new());

            let (params, size_px) = test_parity_params();
            let sd_local = sd;
            let windows = vec![
                ("neg_half".to_string(), -sd_local * 0.5, 0.0),
                ("pos_half".to_string(), 0.0, sd_local * 0.5),
                ("full_half".to_string(), -sd_local * 0.5, sd_local * 0.5),
            ];

            // Pre-populate expected images from static assets (user should place PNGs here):
            // /data/renders/halves_expected/{label}.png (neg_half.png, pos_half.png, full_half.png)
            // Use absolute origin to avoid ambiguity with proxy; Trunk serves frontend on 8081 and proxies /data/*.
            let origin = web_sys::window().unwrap().location().origin().unwrap_or_else(|_| "http://127.0.0.1:8081".into());
            let static_expected: Vec<(String, String)> = windows
                .iter()
                .map(|(label, tmin, tmax)| {
                    let url = format!("{}/data/renders/halves_expected/{}.png", origin, label);
                    (format!("expected:{} θ=[{:.3},{:.3}]", label, tmin, tmax), url)
                })
                .collect();
            expected_handle.set(static_expected);

            let loading_async = loading_handle.clone();
            // expected_async not needed; we already set expected_handle synchronously.
            let actual_async = actual_handle.clone();
            let error_async = error_handle.clone();

            wasm_bindgen_futures::spawn_local(async move {
                // Expected set earlier from static assets; only build actual renders.
                let mut act_acc: Vec<(String, String)> = Vec::new();
                for (label, tmin, tmax) in windows.into_iter() {
                    let mut payload = render_request_params_payload(&params, size_px);
                    if let Some(obj) = payload.as_object_mut() {
                        obj.insert("theta_min".into(), serde_json::json!(tmin));
                        obj.insert("theta_max".into(), serde_json::json!(tmax));
                        obj.insert("style".into(), serde_json::json!({"stroke_width":4.0, "background":"black"}));
                    }
                    match render_png_params(payload).await {
                        Ok(bytes) => {
                            let blob = web_sys::Blob::new_with_u8_array_sequence(&js_sys::Array::of1(&js_sys::Uint8Array::from(bytes.as_slice()))).unwrap();
                            let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
                            act_acc.push((format!("actual:{} θ=[{:.3},{:.3}]", label, tmin, tmax), url));
                        }
                        Err(e) => {
                            error_async.set(Some(format!("render error {}: {}", label, e)));
                            break;
                        }
                    }
                }
                actual_async.set(act_acc);
                loading_async.set(false);
            });
        })
    };
    html! {
        <div style="border:2px solid #888; padding:12px; margin-top:24px;">
            <h3>{"Halves Debug (Test Parity)"}</h3>
            <p style="font-size:12px; opacity:0.85;">{"Generates three renders using test params (v=[0,1,1], r_bias=1.0, r_scale=100, size=900) for windows: [-SD/2,0], [0,SD/2], [-SD/2,SD/2]. Compare visual differences immediately. Golden assets can be added later."}</p>
            <button onclick={generate.clone()} disabled={*loading}>{ if *loading {"Generating…"} else {"Generate Parity Renders"} }</button>
            { if let Some(err) = &*error { html!{<div style="color:red;">{format!("Error: {}", err)}</div>} } else { html!{} } }
            <div style="display:flex; gap:24px; margin-top:12px;">
                <div style="flex:1;">
                    <h4 style="margin:4px 0;">{"Expected"}</h4>
                    { for expected_imgs.iter().map(|(label, url)| {
                        html!{<ExpectedImg label={label.clone()} url={url.clone()} />}
                    }) }
                </div>
                <div style="flex:1;">
                    <h4 style="margin:4px 0;">{"Actual (Same Params)"}</h4>
                    { for actual_imgs.iter().map(|(label, url)| html!{<div style="margin-bottom:8px;">
                        <div style="font-size:11px;">{label}</div>
                        <img src={url.clone()} style="width:300px; height:300px; object-fit:contain; background:black;" />
                    </div>}) }
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct ExpectedImgProps {
    pub label: String,
    pub url: String,
}

#[function_component(ExpectedImg)]
fn expected_img(props: &ExpectedImgProps) -> Html {
    let status = use_state(|| "checking".to_string());
    let url = props.url.clone();
    let status_handle = status.clone();
    use_effect_with((url.clone(),), move |_| {
        // Fire off a fetch to see if asset exists
        let url2 = url.clone();
        let status2 = status_handle.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let resp = match wasm_bindgen_futures::JsFuture::from(web_sys::window().unwrap().fetch_with_str(&url2)).await {
                Ok(r) => web_sys::Response::from(r),
                Err(_) => {
                    status2.set("error".into());
                    return;
                }
            };
            if resp.ok() {
                status2.set("ok".into());
            } else {
                status2.set(format!("{}", resp.status()));
            }
        });
        || ()
    });
    let badge = match &*status {
        s if s == "ok" => html! {<span style="color:#0f0; font-size:10px;">{"OK"}</span>},
        s if s == "checking" => html! {<span style="color:#888; font-size:10px;">{"…"}</span>},
        other => html! {<span style="color:#f33; font-size:10px;">{other}</span>},
    };
    html! {<div style="margin-bottom:8px;">
        <div style="display:flex; justify-content:space-between; font-size:11px;">
            <span>{props.label.clone()}</span>{badge}
        </div>
        <img src={props.url.clone()} style="width:300px; height:300px; object-fit:contain; background:black;" />
        <div style="font-size:10px; opacity:0.6;">{"Expected asset URL: "}{props.url.clone()}</div>
    </div>}
}
