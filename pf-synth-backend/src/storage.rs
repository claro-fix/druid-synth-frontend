use crate::config::Config;
use pf_synth_shared::{canonical_hash_hex, PfSynthPreset};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("not found")]
    NotFound,
    #[error("name conflict")]
    NameConflict,
    #[error("invalid preset: {0}")]
    InvalidPreset(String),
    #[error("preset corrupt: {0}")]
    PresetCorrupt(String),
    #[error("index corrupt: {0}")]
    IndexCorrupt(String),
    #[error("io error: {0}")]
    Io(String),
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct Index {
    #[serde(default)]
    pub nameToHash: BTreeMap<String, String>,
}

impl Index {
    pub fn load(cfg: &Config) -> Result<Self, StorageError> {
        let path = index_path(cfg);
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read(&path).map_err(|e| StorageError::Io(format!("reading index {}: {}", path.display(), e)))?;
        let idx: Self = serde_json::from_slice(&data).map_err(|e| StorageError::IndexCorrupt(e.to_string()))?;
        Ok(idx)
    }

    pub fn save(&self, cfg: &Config) -> Result<(), StorageError> {
        let path = index_path(cfg);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| StorageError::Io(format!("create index dir {}: {}", dir.display(), e)))?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|e| StorageError::Io(format!("serialize index: {}", e)))?;
        atomic_write(&path, &json, cfg.fsync_writes)?;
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

pub fn read_preset(cfg: &Config, hash: &str) -> Result<PfSynthPreset, StorageError> {
    let path = preset_file(cfg, hash);
    let data = fs::read(&path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => StorageError::NotFound,
        _ => StorageError::Io(format!("read preset {}: {}", path.display(), e)),
    })?;
    let preset: PfSynthPreset = serde_json::from_slice(&data).map_err(|e| StorageError::PresetCorrupt(e.to_string()))?;
    Ok(preset)
}

pub fn write_preset(cfg: &Config, name: &str, preset: &PfSynthPreset, fail_on_conflict: bool) -> Result<(String, String), StorageError> {
    // Returns (hash, final_name)
    if !presets_dir(cfg).exists() {
        fs::create_dir_all(presets_dir(cfg)).map_err(|e| StorageError::Io(format!("create presets dir: {}", e)))?;
    }

    let hash = canonical_hash_hex(preset).map_err(|e| StorageError::InvalidPreset(e.to_string()))?;

    let mut index = Index::load(cfg)?;
    match index.nameToHash.get(name) {
        Some(existing) if existing == &hash => {
            // idempotent
            let path = preset_file(cfg, &hash);
            if !path.exists() {
                let json = serde_json::to_vec_pretty(preset).map_err(|e| StorageError::InvalidPreset(e.to_string()))?;
                atomic_write(&path, &json, cfg.fsync_writes)?;
            }
            return Ok((hash, name.to_string()));
        }
        Some(_different) => {
            if fail_on_conflict {
                return Err(StorageError::NameConflict);
            }
        }
        None => {}
    }

    // Save preset
    let path = preset_file(cfg, &hash);
    if !path.exists() {
        let json = serde_json::to_vec_pretty(preset).map_err(|e| StorageError::InvalidPreset(e.to_string()))?;
        atomic_write(&path, &json, cfg.fsync_writes)?;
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

#[derive(Debug, Serialize, Clone)]
pub struct PresetsList {
    pub entries: Vec<NamedHash>,
}

#[derive(Debug, Serialize, Clone)]
pub struct NamedHash {
    pub name: String,
    pub hash: String,
}

pub fn list_presets(cfg: &Config) -> Result<PresetsList, StorageError> {
    let idx = Index::load(cfg)?;
    let mut entries: Vec<_> = idx.nameToHash.iter().map(|(k, v)| NamedHash { name: k.clone(), hash: v.clone() }).collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(PresetsList { entries })
}

pub fn delete_preset(cfg: &Config, hash: &str) -> Result<bool, StorageError> {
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

pub fn delete_name_mapping(cfg: &Config, name: &str) -> Result<bool, StorageError> {
    let mut idx = Index::load(cfg)?;
    let changed = idx.nameToHash.remove(name).is_some();
    idx.save(cfg)?;
    Ok(changed)
}

pub fn rename_preset(cfg: &Config, from: &str, to: &str, fail_on_conflict: bool) -> Result<(), StorageError> {
    let mut idx = Index::load(cfg)?;
    let Some(hash) = idx.nameToHash.get(from).cloned() else {
        return Err(StorageError::NotFound);
    };
    if let Some(existing) = idx.nameToHash.get(to) {
        if existing != &hash {
            if fail_on_conflict {
                return Err(StorageError::NameConflict);
            }
            // else suffix the target name
            let ts = chrono::Local::now().format("-%Y%m%d-%H%M%S");
            let suffixed = format!("{}{}", to, ts);
            idx.nameToHash.insert(suffixed, hash);
        } else {
            // same mapping: idempotent, no-op
        }
    } else {
        idx.nameToHash.insert(to.to_string(), hash);
    }
    // remove the old name regardless
    idx.nameToHash.remove(from);
    idx.save(cfg)?;
    Ok(())
}

fn atomic_write(path: &Path, data: &[u8], fsync_writes: bool) -> Result<(), StorageError> {
    use std::io::Write;
    let dir = path.parent().ok_or_else(|| StorageError::Io("path has no parent".into()))?;
    let file_name = path.file_name().and_then(|s| s.to_str()).ok_or_else(|| StorageError::Io("invalid file name".into()))?;
    let mut tmp_name = String::from(file_name);
    tmp_name.push_str(".tmp");
    let tmp_path = dir.join(&tmp_name);

    // Write to temp file
    let mut f = fs::File::create(&tmp_path).map_err(|e| StorageError::Io(format!("create tmp {}: {}", tmp_path.display(), e)))?;
    f.write_all(data).map_err(|e| StorageError::Io(format!("write tmp {}: {}", tmp_path.display(), e)))?;
    if fsync_writes {
        f.sync_all().map_err(|e| StorageError::Io(format!("fsync tmp {}: {}", tmp_path.display(), e)))?;
    }
    drop(f);

    // Rename into place
    fs::rename(&tmp_path, path).map_err(|e| StorageError::Io(format!("rename {} -> {}: {}", tmp_path.display(), path.display(), e)))?;

    // Fsync directory to persist rename (optional)
    if fsync_writes {
        let dir_file = fs::File::open(dir).map_err(|e| StorageError::Io(format!("open dir {}: {}", dir.display(), e)))?;
        dir_file.sync_all().map_err(|e| StorageError::Io(format!("fsync dir {}: {}", dir.display(), e)))?;
    }
    Ok(())
}
