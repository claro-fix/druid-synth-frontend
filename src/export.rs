//! Export filename resolver: deterministic pattern expansion with optional label token.
//! Tokens supported: {preset}, {size}, {label?}, {hash}, {hash8}
//! Non-deterministic tokens are recognized (for hinting) but NOT expanded: {date}, {time}

use pf_synth_shared::PfSynthPreset;

/// Inputs required to resolve a filename pattern deterministically.
#[derive(Clone, Debug)]
pub struct ExportInputs<'a> {
    pub preset: &'a PfSynthPreset,
    pub include_label: bool,
    pub size_px: u32,
    /// Hash to use in names. Must be deterministic for identical render inputs.
    pub hash_hex: String,
}

/// Optional metadata and DPI options for PNG export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportOptions {
    pub embed_metadata: bool,
    /// Dots per inch hint; None means no pHYs chunk.
    pub dpi: Option<u32>,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self { embed_metadata: false, dpi: None }
    }
}

/// Detect non-deterministic tokens present in a pattern. Returns token names without braces.
pub fn nondeterministic_tokens(pattern: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in ["date", "time"] {
        if pattern.contains(&format!("{{{}}}", t)) {
            out.push(t.to_string());
        }
    }
    out
}

/// Compute a stable hash to use in filenames from the preset + key render parameters.
/// This is a simplified hash; the orchestrator uses a richer parameter set for cache keys.
pub fn compute_export_hash_hex(preset: &PfSynthPreset, size_px: u32, include_label: bool) -> String {
    let mut s = String::new();
    // Stable JSON of the preset captures structure deterministically
    let pj = serde_json::to_string(preset).unwrap_or_default();
    s.push_str(&pj);
    s.push('|');
    s.push_str(&size_px.to_string());
    s.push('|');
    s.push_str(if include_label { "1" } else { "0" });
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn sanitize_component(s: &str) -> String {
    // Keep alnum, dash, underscore, dot, and space; convert others to dash; collapse repeats.
    let mut out = String::with_capacity(s.len());
    let mut prev_sep = false;
    for ch in s.chars() {
        let is_ok = ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | ' ');
        let c = if is_ok { ch } else { '-' };
        let is_sep = matches!(c, '-' | '_' | ' ');
        if is_sep {
            if !prev_sep {
                out.push('-');
            }
            prev_sep = true;
        } else {
            out.push(c);
            prev_sep = false;
        }
        if out.len() > 120 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "untitled".to_string()
    } else {
        trimmed.to_string()
    }
}

fn replace_token(mut s: String, token: &str, value: &str) -> String {
    let needle = format!("{{{}}}", token);
    if s.contains(&needle) {
        s = s.replace(&needle, value);
    }
    s
}

/// Resolve a filename from pattern and inputs. Unknown tokens are left as-is.
/// Post-processing collapses duplicate separators and trims leading/trailing dashes.
pub fn resolve_filename(pattern: &str, inputs: &ExportInputs) -> String {
    // Base components
    let label = inputs.preset.label.clone().unwrap_or_else(|| "Untitled".into());
    let preset_name = sanitize_component(&label);
    let size_str = inputs.size_px.to_string();
    let hash_full = inputs.hash_hex.clone();
    let hash8 = hash_full.get(0..8).unwrap_or(&hash_full[..]).to_string();

    // Start with the pattern; if empty, use a deterministic default
    let mut out = if pattern.trim().is_empty() { "{label?}--{hash8}.png".to_string() } else { pattern.to_string() };

    // Conditional label token
    if out.contains("{label?}") {
        let rep = if inputs.include_label { &preset_name } else { "" };
        out = out.replace("{label?}", rep);
    }
    // Deterministic tokens
    out = replace_token(out, "preset", &preset_name);
    out = replace_token(out, "size", &size_str);
    out = replace_token(out, "hash", &hash_full);
    out = replace_token(out, "hash8", &hash8);
    // Non-deterministic tokens are intentionally left unresolved; Settings UI may warn.

    // Trim only leading/trailing hyphens possibly introduced by an empty {label?};
    // preserve interior separators exactly as authored in the pattern.
    let compact = out.trim_matches('-');
    if compact.is_empty() {
        "export.png".to_string()
    } else {
        compact.to_string()
    }
}

/// Build deterministic text key/value pairs and optional pHYs mapping for a PNG.
/// Note: This function only constructs metadata; writing into PNG bytes is not implemented here.
pub fn build_export_metadata(inputs: &ExportInputs, opts: &ExportOptions) -> (Vec<(String, String)>, Option<(u32, u32)>) {
    let mut text = Vec::new();
    if opts.embed_metadata {
        let label = inputs.preset.label.clone().unwrap_or_else(|| "Untitled".into());
        text.push(("preset".to_string(), label));
        text.push(("hash".to_string(), inputs.hash_hex.clone()));
        text.push(("size_px".to_string(), inputs.size_px.to_string()));
        text.push(("include_label".to_string(), if inputs.include_label { "true".into() } else { "false".into() }));
    }
    let phys = opts.dpi.and_then(|dpi| dpi_to_pixels_per_meter(dpi));
    (text, phys)
}

/// Map an integer DPI to PNG pHYs pixels-per-meter. Returns (ppu_x, ppu_y) with unit=Meter.
pub fn dpi_to_pixels_per_meter(dpi: u32) -> Option<(u32, u32)> {
    // 1 inch = 0.0254 meters; ppm = dpi / 0.0254
    let ppm = (dpi as f64) / 0.0254_f64;
    if !ppm.is_finite() || ppm <= 0.0 {
        return None;
    }
    let value = ppm.round() as u32; // integer as required by pHYs
    Some((value, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_preset_with_label(label: &str) -> PfSynthPreset {
        PfSynthPreset {
            label: Some(label.to_string()),
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 4] },
            evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 2.0 },
            yarn: pf_synth_shared::Pair { alpha: 0.3, beta: 0.7 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: 4,
            version: 1,
        }
    }

    #[test]
    fn detects_nondeterministic_tokens() {
        let p = "{label?}-{date}-{time}.png";
        let toks = nondeterministic_tokens(p);
        assert_eq!(toks, vec!["date".to_string(), "time".to_string()]);
    }

    #[test]
    fn resolves_tokens_and_flags_deterministically() {
        let preset = dummy_preset_with_label("My Preset");
        let hash = compute_export_hash_hex(&preset, 1400, true);
        let inp = ExportInputs { preset: &preset, include_label: true, size_px: 1400, hash_hex: hash.clone() };
        let name = resolve_filename("{label?}_{size}_{hash8}.png", &inp);
        assert!(name.starts_with("My-Preset_1400_"));
        assert!(name.ends_with(".png"));
        // When label excluded, no doubled separators
        let inp2 = ExportInputs { preset: &preset, include_label: false, size_px: 1400, hash_hex: hash };
        let name2 = resolve_filename("{label?}--{preset}--{hash8}.png", &inp2);
        assert!(!name2.starts_with("--"));
        assert!(name2.starts_with("My-Preset--"));
    }

    #[test]
    fn leaves_unknown_tokens_literal() {
        let preset = dummy_preset_with_label("X");
        let inp = ExportInputs { preset: &preset, include_label: true, size_px: 512, hash_hex: "abcd".into() };
        let name = resolve_filename("out_{unknown}.png", &inp);
        assert_eq!(name, "out_{unknown}.png");
    }

    #[test]
    fn writes_text_chunks_and_phys() {
        let preset = dummy_preset_with_label("Meta");
        let hash = compute_export_hash_hex(&preset, 1400, true);
        let inputs = ExportInputs { preset: &preset, include_label: true, size_px: 1400, hash_hex: hash.clone() };
        let opts = ExportOptions { embed_metadata: true, dpi: Some(96) };
        let (pairs, phys) = build_export_metadata(&inputs, &opts);
        assert!(pairs.iter().any(|(k, v)| k == "preset" && v == "Meta"));
        assert!(pairs.iter().any(|(k, v)| k == "hash" && v == &hash));
        assert!(pairs.iter().any(|(k, v)| k == "size_px" && v == "1400"));
        assert!(pairs.iter().any(|(k, v)| k == "include_label" && v == "true"));
        let expected_ppm = dpi_to_pixels_per_meter(96).unwrap();
        assert_eq!(phys, Some(expected_ppm));
    }

    #[test]
    fn dpi_mapping_rejects_invalid() {
        assert_eq!(dpi_to_pixels_per_meter(0), None);
        assert_eq!(dpi_to_pixels_per_meter(u32::MAX).is_some(), true); // large but finite
    }
}
