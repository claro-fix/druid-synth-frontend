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
        crate::log("hash_restore: no hash visible at startup");
        return None;
    }

    let short = &frag[..frag.len().min(8)];
    crate::log(&format!("hash_restore: attempting decode frag8={short}"));

    // Preferred: render-state fragment
    match RenderStateFragment::decode_from_fragment(frag) {
        Ok(state) => {
            crate::log(&format!("hash_restore: render-state decode ok frag8={short}"));
            return Some(HashRestore::RenderState(state));
        }
        Err(err) => {
            crate::log(&format!("hash_restore: render-state decode failed frag8={short} err={err:?}"));
        }
    }

    // Fallback: legacy preset-only fragment
    match PfSynthPreset::decode_from_fragment(frag) {
        Ok(preset) => {
            crate::log(&format!("hash_restore: legacy preset decode ok frag8={short}"));
            Some(HashRestore::LegacyPreset(preset))
        }
        Err(err) => {
            crate::log(&format!("hash_restore: legacy preset decode failed frag8={short} err={err:?}"));
            None
        }
    }
}

/// Non-wasm targets do not attempt hash restore.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_from_hash() -> Option<HashRestore> {
    None
}
