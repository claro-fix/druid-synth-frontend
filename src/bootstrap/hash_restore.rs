use crate::url_fragment_codec::{RenderStateFragment, UrlFragmentCodec};
use pf_synth_shared::PfSynthPreset;

#[derive(Debug, Clone)]
pub enum HashRestore {
    RenderState(RenderStateFragment),
    LegacyPreset(PfSynthPreset),
}

/// Decode a preset from `window.location.hash` once at startup.
/// Returns `None` when hash is empty or when decoding fails.
#[cfg(target_arch = "wasm32")]
pub fn decode_from_hash() -> Option<HashRestore> {
    use web_sys::window;

    let window = window()?;
    let hash = window.location().hash().ok().unwrap_or_default();
    let frag = hash.strip_prefix('#').unwrap_or(hash.as_str());
    if frag.is_empty() {
        return None;
    }

    // Preferred: render-state fragment
    match RenderStateFragment::decode_from_fragment(frag) {
        Ok(state) => return Some(HashRestore::RenderState(state)),
        Err(_) => {}
    }

    // Fallback: legacy preset-only fragment
    match PfSynthPreset::decode_from_fragment(frag) {
        Ok(preset) => Some(HashRestore::LegacyPreset(preset)),
        Err(_) => None,
    }
}

/// Non-wasm targets do not attempt hash restore.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_from_hash() -> Option<HashRestore> {
    None
}
