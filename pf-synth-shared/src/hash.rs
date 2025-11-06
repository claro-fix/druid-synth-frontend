use crate::model::{Activation, Pair, PfSynthPreset};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

#[derive(Debug, thiserror::Error)]
pub enum CanonicalizeError {
    #[error("serde error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Produce deterministic SHA-256 hex over the preset's structural JSON only.
/// Rules:
/// - Sorted keys recursively
/// - Floats encoded as their f32 raw bits in lowercase hex string (no 0x prefix)
/// - Omit non-structural fields (e.g., label) from the hash
/// - Arrays preserved in order; no whitespace
pub fn canonical_hash_hex(preset: &PfSynthPreset) -> Result<String, CanonicalizeError> {
    let val = to_structural_value(preset)?;
    let canonical = canonicalize_json(val);
    let json_bytes = serde_json::to_vec(&canonical)?;

    let mut hasher = Sha256::new();
    hasher.update(&json_bytes);
    let digest = hasher.finalize();
    Ok(hex::encode(digest))
}

fn to_structural_value(p: &PfSynthPreset) -> Result<Value, serde_json::Error> {
    // We manually construct a structural map to guarantee field order intent.
    // Then canonicalize will sort.
    let mut root = Map::new();

    // activation
    let act_val = match &p.activation {
        Activation::Binary { v } => {
            let arr = v.iter().map(|b| Value::Bool(*b)).collect::<Vec<_>>();
            json_obj(&[("kind", Value::String("binary".into())), ("v", Value::Array(arr))])
        }
        Activation::Counts { v } => {
            let arr = v.iter().map(|n| Value::Number((*n).into())).collect::<Vec<_>>();
            json_obj(&[("kind", Value::String("counts".into())), ("v", Value::Array(arr))])
        }
    };
    root.insert("activation".into(), act_val);

    // evolution, yarn with f32 raw bits strings
    root.insert("evolution".into(), pair_to_structural(&p.evolution));
    root.insert("yarn".into(), pair_to_structural(&p.yarn));

    // resolution (NonZeroU32) and expected_l_len, version
    root.insert("resolution".into(), Value::Number(serde_json::Number::from(p.resolution.get())));
    root.insert("expected_l_len".into(), Value::Number(serde_json::Number::from(p.expected_l_len as u64)));
    root.insert("version".into(), Value::Number(serde_json::Number::from(p.version)));

    // label is intentionally omitted from structural hash

    Ok(Value::Object(root))
}

fn pair_to_structural(pair: &Pair) -> Value {
    let mut m = Map::new();
    m.insert("alpha".into(), f32_bits_string(pair.alpha));
    m.insert("beta".into(), f32_bits_string(pair.beta));
    Value::Object(m)
}

fn f32_bits_string(v: f32) -> Value {
    let bits = v.to_bits();
    // Lowercase hex, fixed 8 chars without 0x prefix
    let mut s = String::with_capacity(8);
    write!(&mut s, "{:08x}", bits).unwrap();
    Value::String(s)
}

fn canonicalize_json(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            // sort keys
            let mut items: Vec<(String, Value)> = map.into_iter().collect();
            items.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = Map::new();
            for (k, val) in items {
                out.insert(k, canonicalize_json(val));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(canonicalize_json).collect()),
        // primitives unchanged (note: numbers are kept as-is; floats already encoded as strings)
        _ => v,
    }
}

fn json_obj(entries: &[(impl AsRef<str>, Value)]) -> Value {
    let mut m = Map::new();
    for (k, v) in entries {
        m.insert(k.as_ref().to_string(), v.clone());
    }
    Value::Object(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU32;

    fn base_preset() -> PfSynthPreset {
        PfSynthPreset {
            label: Some("butterfly".into()),
            activation: Activation::Binary { v: vec![false, true, true, false, false] },
            evolution: Pair { alpha: 0.5, beta: -0.0 },
            yarn: Pair { alpha: 1.0, beta: f32::NAN },
            resolution: NonZeroU32::new(1).unwrap(),
            expected_l_len: 5,
            version: 1,
        }
    }

    #[test]
    fn hash_is_deterministic() {
        let p = base_preset();
        let h1 = canonical_hash_hex(&p).unwrap();
        let h2 = canonical_hash_hex(&p).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn label_is_ignored() {
        let p1 = base_preset();
        let mut p2 = base_preset();
        p2.label = Some("different".into());
        let h1 = canonical_hash_hex(&p1).unwrap();
        let h2 = canonical_hash_hex(&p2).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn pos_zero_vs_neg_zero_distinct() {
        let mut p1 = base_preset();
        let p2 = base_preset();
        p1.evolution.beta = 0.0;
        let mut p2 = p2; p2.evolution.beta = -0.0; // keep -0.0
        let h1 = canonical_hash_hex(&p1).unwrap();
        let h2 = canonical_hash_hex(&p2).unwrap();
        assert_ne!(h1, h2, "+0.0 and -0.0 must hash differently by bits");
    }

    #[test]
    fn nan_payload_stability() {
        let mut p = base_preset();
        // Set beta to a specific NaN payload and ensure it stays stable
        let nan_bits: u32 = 0x7FC0_0001; // quiet NaN with payload 1
        p.yarn.beta = f32::from_bits(nan_bits);
        let h = canonical_hash_hex(&p).unwrap();

        // recompute should be identical
        let h2 = canonical_hash_hex(&p).unwrap();
        assert_eq!(h, h2);

        // changing payload changes hash
        p.yarn.beta = f32::from_bits(0x7FC0_0002);
        let h3 = canonical_hash_hex(&p).unwrap();
        assert_ne!(h, h3);
    }

    #[test]
    fn array_order_matters() {
        let p1 = base_preset();
        let mut p2 = base_preset();
        if let Activation::Binary { v } = &mut p2.activation {
            // swap indices with different values to ensure a change
            v.swap(0, 1);
        }
        let h1 = canonical_hash_hex(&p1).unwrap();
        let h2 = canonical_hash_hex(&p2).unwrap();
        assert_ne!(h1, h2);
    }
}
