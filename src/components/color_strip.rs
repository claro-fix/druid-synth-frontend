use south_north::style::Color;
use yew::prelude::*;

use crate::color_utils::color_to_hex_rgba;
use crate::components::color_strip_store::{use_color_strip_store, COLOR_STRIP_CAPACITY};

#[derive(Properties, PartialEq)]
pub struct ColorStripProps {
    /// Optional container classes to compose with defaults.
    #[prop_or_default]
    pub class: Option<String>,
    /// Accessible label for the swatch row.
    #[prop_or_default]
    pub aria_label: Option<String>,
    /// Custom caption text (used when show_caption is true).
    #[prop_or_default]
    pub caption: Option<String>,
    /// When true, renders the caption below the strip.
    #[prop_or_default]
    pub show_caption: bool,
    /// Compact layout reduces gaps and swatch size.
    #[prop_or_default]
    pub compact: bool,
    /// When true, renders per-item remove buttons.
    #[prop_or_default]
    pub show_remove: bool,
    /// Optional handler invoked when a swatch is picked.
    #[prop_or_default]
    pub on_pick: Option<Callback<Color>>,
    /// Optional handler for remove; defaults to store.remove when present.
    #[prop_or_default]
    pub on_remove: Option<Callback<usize>>,
    /// Test id prefix; defaults to "colorstrip".
    #[prop_or_default]
    pub testid_prefix: Option<String>,
}

#[function_component(ColorStrip)]
pub fn color_strip(props: &ColorStripProps) -> Html {
    let store = match use_color_strip_store() {
        Some(store) => store,
        None => return html! {},
    };

    let base_testid = props.testid_prefix.clone().unwrap_or_else(|| "colorstrip".to_string());
    let aria_label = props.aria_label.clone().unwrap_or_else(|| "Recent colors".to_string());
    let caption = props.caption.clone().unwrap_or_else(|| "Recent colors".to_string());

    let default_remove = props.on_remove.clone().unwrap_or_else(|| store.remove.clone());
    let on_pick_external = props.on_pick.clone();

    let class = classes!("color-strip", props.class.clone(), props.compact.then_some("color-strip--compact"),);

    html! {
        <div class={class} data-testid={base_testid.clone()}>
            <div class="color-strip__row" role="list" aria-label={aria_label}>
                { for store.strip.iter().enumerate().map(|(idx, color)| {
                    let swatch = color_to_hex_rgba(*color);
                    let on_pick = {
                        let on_pick_external = on_pick_external.clone();
                        let color = *color;
                        Callback::from(move |_| {
                            if let Some(cb) = &on_pick_external {
                                cb.emit(color);
                            }
                        })
                    };
                    let on_remove = {
                        let default_remove = default_remove.clone();
                        Callback::from(move |_| default_remove.emit(idx))
                    };
                    html! {
                        <div class="color-strip__item" role="listitem">
                            <button
                                type="button"
                                class="color-strip__swatch"
                                style={format!("background-color:{};", swatch)}
                                data-testid={format!("{}-item-{}", base_testid, idx)}
                                aria-label={format!("Use strip color {}", idx + 1)}
                                onclick={on_pick}
                            >
                            </button>
                            if props.show_remove {
                                <button
                                    type="button"
                                    class="color-strip__remove"
                                    data-testid={format!("{}-remove-{}", base_testid, idx)}
                                    aria-label={format!("Remove strip color {}", idx + 1)}
                                    onclick={on_remove}
                                >
                                    {"x"}
                                </button>
                            }
                        </div>
                    }
                }) }
            </div>
            if props.show_caption {
                <div class="color-strip__caption text-muted" data-testid={format!("{}-caption", base_testid)}>
                    { caption }
                </div>
            }
        </div>
    }
}
