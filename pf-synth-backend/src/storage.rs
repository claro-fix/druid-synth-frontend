use crate::config::Config;
use pf_synth_shared::{PfSynthPreset, canonical_hash_hex};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
use anyhow::{Context, Result};

#[derive(Debug, Default, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct Index {
    #[serde(default)]
    pub nameToHash: BTreeMap<String, String>,
}

impl Index {
    pub fn load(cfg: &Config) -> Result<Self> {
        let path = index_path(cfg);
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read(&path).with_context(|| format!("reading index: {}", path.display()))?;
        let idx: Self = serde_json::from_slice(&data).with_context(|| "parse index json")?;
        Ok(idx)
    }

    pub fn save(&self, cfg: &Config) -> Result<()> {
        let path = index_path(cfg);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_vec_pretty(self)?;
        fs::write(&path, json).with_context(|| format!("write index: {}", path.display()))?;
        Ok(())
    }
}

fn index_path(cfg: &Config) -> PathBuf {
    cfg.data_dir.join(&cfg.index_name)
}

fn presets_dir(cfg: &Config) -> PathBuf {
    cfg.data_dir.join("presets")
}

pub(crate) fn preset_file(cfg: &Config, hash: &str) -> PathBuf {
    presets_dir(cfg).join(format!("{}.json", hash))
}

pub fn read_preset(cfg: &Config, hash: &str) -> Result<PfSynthPreset> {
    let path = preset_file(cfg, hash);
    let data = fs::read(&path).with_context(|| format!("read preset {}", path.display()))?;
    let preset: PfSynthPreset = serde_json::from_slice(&data)?;
    Ok(preset)
}

pub fn write_preset(cfg: &Config, name: &str, preset: &PfSynthPreset, fail_on_conflict: bool) -> Result<(String, String)> {
    // Returns (hash, final_name)
    if !presets_dir(cfg).exists() {
        fs::create_dir_all(presets_dir(cfg))?;
    }

    let hash = canonical_hash_hex(preset)?;

    let mut index = Index::load(cfg)?;
    match index.nameToHash.get(name) {
        Some(existing) if existing == &hash => {
            // idempotent
            let path = preset_file(cfg, &hash);
            if !path.exists() {
                let json = serde_json::to_vec_pretty(preset)?;
                fs::write(&path, json)?;
            }
            return Ok((hash, name.to_string()));
        }
        Some(_different) => {
            if fail_on_conflict {
                anyhow::bail!("name_conflict");
            }
        }
        None => {}
    }

    // Save preset
    let path = preset_file(cfg, &hash);
    if !path.exists() {
        let json = serde_json::to_vec_pretty(preset)?;
        fs::write(&path, json)?;
    }

    // Resolve name mapping
    let final_name = if index.nameToHash.contains_key(name) {
        // append timestamp suffix
        let ts = chrono::Local::now().format("-%Y%m%d-%H%M%S");
        format!("{}{}", name, ts)
    } else {
        name.to_string()
    };
    index.nameToHash.insert(final_name.clone(), hash.clone());
    index.save(cfg)?;

    Ok((hash, final_name))
}

#[derive(Debug, Serialize)]
pub struct PresetsList {
    pub entries: Vec<NamedHash>,
}

#[derive(Debug, Serialize)]
pub struct NamedHash {
    pub name: String,
    pub hash: String,
}

pub fn list_presets(cfg: &Config) -> Result<PresetsList> {
    let idx = Index::load(cfg)?;
    let mut entries: Vec<_> = idx.nameToHash.iter().map(|(k, v)| NamedHash { name: k.clone(), hash: v.clone() }).collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(PresetsList { entries })
}

pub fn delete_preset(cfg: &Config, hash: &str) -> Result<bool> {
    let mut idx = Index::load(cfg)?;
    // remove mapping(s) that reference hash
    let before = idx.nameToHash.len();
    idx.nameToHash.retain(|_, v| v != hash);
    let changed = idx.nameToHash.len() != before;
    idx.save(cfg)?;

    let path = preset_file(cfg, hash);
    let _ = fs::remove_file(path);

    Ok(changed)
}
