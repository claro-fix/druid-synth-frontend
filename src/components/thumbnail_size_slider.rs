use yew::prelude::*;
use crate::history_helpers::THUMB_SIZES;

#[derive(Properties, PartialEq)]
pub struct ThumbnailSizeSliderProps {
    pub size_index: usize,
    pub on_change: Callback<usize>,
}

#[function_component(ThumbnailSizeSlider)]
pub fn thumbnail_size_slider(props: &ThumbnailSizeSliderProps) -> Html {
    let on_smaller = {
        let on_change = props.on_change.clone();
        let idx = props.size_index;
        Callback::from(move |_| {
            if idx > 0 {
                on_change.emit(idx - 1);
            }
        })
    };
    let on_larger = {
        let on_change = props.on_change.clone();
        let idx = props.size_index;
        Callback::from(move |_| {
            if idx + 1 < THUMB_SIZES.len() {
                on_change.emit(idx + 1);
            }
        })
    };
    let size_px = THUMB_SIZES[props.size_index];
    html! {
        <div class="thumb-size-slider" data-testid="thumbnail-size-slider" role="slider"
            aria-label="Thumbnail size"
            aria-valuemin={THUMB_SIZES.first().unwrap().to_string()}
            aria-valuemax={THUMB_SIZES.last().unwrap().to_string()}
            aria-valuenow={size_px.to_string()}>
            <button class="btn" aria-label="Smaller thumbnails" onclick={on_smaller.clone()} disabled={props.size_index == 0}>{"-"}</button>
            <span class="thumb-size-label" aria-live="polite">{format!("{} px", size_px)}</span>
            <button class="btn" aria-label="Larger thumbnails" onclick={on_larger.clone()} disabled={props.size_index + 1 >= THUMB_SIZES.len()}>{"+"}</button>
        </div>
    }
}
