use pf_synth_backend::{
    config::Config,
    storage::{Index, delete_preset},
};

fn temp_config() -> Config {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();
    Config {
        data_dir,
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-test.json".to_string(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".to_string(),
        fsync_writes: false,
        render_timeout_ms: 10_000,
        max_render_px: 5_600,
    }
}

#[test]
fn index_load_save_roundtrip() {
    let cfg = temp_config();
    // load should return default when no file exists
    let mut idx = Index::load(&cfg).unwrap();
    assert!(idx.nameToHash.is_empty());

    idx.nameToHash.insert("foo".into(), "hash1".into());
    idx.nameToHash.insert("bar".into(), "hash2".into());
    idx.save(&cfg).unwrap();

    let idx2 = Index::load(&cfg).unwrap();
    assert_eq!(idx2.nameToHash.get("foo").unwrap(), "hash1");
    assert_eq!(idx2.nameToHash.get("bar").unwrap(), "hash2");
}

#[test]
fn delete_preset_removes_only_matching_entries() {
    let cfg = temp_config();
    let mut idx = Index::default();
    idx.nameToHash.insert("a".into(), "h1".into());
    idx.nameToHash.insert("b".into(), "h2".into());
    idx.nameToHash.insert("c".into(), "h1".into());
    idx.save(&cfg).unwrap();

    // delete h1 should remove entries a and c, keep b
    let changed = delete_preset(&cfg, "h1").unwrap();
    assert!(changed);
    let idx2 = Index::load(&cfg).unwrap();
    assert!(!idx2.nameToHash.contains_key("a"));
    assert!(!idx2.nameToHash.contains_key("c"));
    assert_eq!(idx2.nameToHash.get("b").unwrap(), "h2");

    // deleting non-existent hash should be no-op and still succeed
    let changed2 = delete_preset(&cfg, "nope").unwrap();
    assert!(!changed2);
}
