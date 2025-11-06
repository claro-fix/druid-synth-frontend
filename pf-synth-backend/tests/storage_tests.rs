use pf_synth_backend::{config::Config, storage};
use pf_synth_shared::{Activation, Pair, PfSynthPreset};
use std::num::NonZeroU32;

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
        fsync_writes: true,
        render_timeout_ms: 10_000,
        max_render_px: 5_600,
    }
}

fn sample_preset(label: Option<&str>) -> PfSynthPreset {
    PfSynthPreset {
        label: label.map(|s| s.to_string()),
        activation: Activation::Binary { v: vec![true, false, true] },
        evolution: Pair { alpha: 0.5, beta: -0.0 },
        // Use only finite floats; JSON cannot represent NaN/Inf reliably
        yarn: Pair { alpha: 1.0, beta: 0.25 },
        resolution: NonZeroU32::new(1).unwrap(),
        expected_l_len: 3,
        version: 1,
    }
}

#[test]
fn index_loads_default_and_saves() {
    let cfg = temp_config();
    let idx = storage::Index::load(&cfg).expect("load default index");
    assert!(idx.nameToHash.is_empty());

    let mut idx2 = storage::Index::default();
    idx2.nameToHash.insert("a".into(), "h1".into());
    idx2.nameToHash.insert("b".into(), "h2".into());
    idx2.save(&cfg).expect("save index");

    let idx3 = storage::Index::load(&cfg).expect("reload index");
    assert_eq!(idx3.nameToHash.get("a").unwrap(), "h1");
    assert_eq!(idx3.nameToHash.get("b").unwrap(), "h2");
}

#[test]
fn write_read_list_delete_roundtrip() {
    let cfg = temp_config();
    let p = sample_preset(Some("demo"));

    // initial list empty
    let list0 = storage::list_presets(&cfg).unwrap();
    assert!(list0.entries.is_empty());

    // write preset by name, idempotent if same content
    let (hash1, name1) = storage::write_preset(&cfg, "demo", &p, /*fail_on_conflict*/ true).unwrap();
    assert!(!hash1.is_empty());
    assert_eq!(name1, "demo");

    // Inspect the on-disk JSON to ensure no `null` appears (would indicate NaN/Inf serialization)
    let preset_path = cfg.data_dir.join("presets").join(format!("{}.json", hash1));
    let json_text = std::fs::read_to_string(&preset_path).unwrap();
    assert!(
        !json_text.contains("null"),
        "Preset JSON unexpectedly contains null (NaN/Inf?): {}",
        json_text
    );

    // idempotent write: same name+content returns same mapping
    let (hash2, name2) = storage::write_preset(&cfg, "demo", &p, /*fail_on_conflict*/ true).unwrap();
    assert_eq!(hash1, hash2);
    assert_eq!(name2, "demo");

    // list shows one entry
    let list1 = storage::list_presets(&cfg).unwrap();
    assert_eq!(list1.entries.len(), 1);
    assert_eq!(list1.entries[0].name, "demo");
    assert_eq!(list1.entries[0].hash, hash1);

    // read by hash
    let p_read = storage::read_preset(&cfg, &hash1).unwrap();
    assert_eq!(p_read.expected_l_len, p.expected_l_len);

    // delete mapping by name only
    let changed = storage::delete_name_mapping(&cfg, "demo").unwrap();
    assert!(changed);
    // preset file still exists until delete_preset
    assert!(storage::read_preset(&cfg, &hash1).is_ok());

    // delete preset by hash removes file and any name refs (none left now)
    let _removed = storage::delete_preset(&cfg, &hash1).unwrap();
    assert!(storage::read_preset(&cfg, &hash1).is_err());
}

#[test]
fn rename_and_conflict_behaviour() {
    let cfg = temp_config();
    let p = sample_preset(None);
    let (_hash, name) = storage::write_preset(&cfg, "first", &p, true).unwrap();
    assert_eq!(name, "first");

    // rename to new name
    storage::rename_preset(&cfg, "first", "second", /*fail_on_conflict*/ true).unwrap();
    let list = storage::list_presets(&cfg).unwrap();
    assert_eq!(list.entries.len(), 1);
    assert_eq!(list.entries[0].name, "second");

    // conflict case: create another preset under name "third"
    // ensure different content -> different hash
    let mut p2 = p.clone();
    p2.label = None;
    p2.evolution.alpha = 0.75;
    let (_h2, _n2) = storage::write_preset(&cfg, "third", &p2, true).unwrap();

    // Attempt renaming "second" -> "third" with conflict allowed=false should error or suffix.
    // Our storage impl will error with NameConflict when fail_on_conflict=true.
    let res = storage::rename_preset(&cfg, "second", "third", /*fail_on_conflict*/ true);
    assert!(res.is_err());
}
