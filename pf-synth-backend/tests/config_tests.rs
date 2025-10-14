use pf_synth_backend::config::Config;

fn with_env(vars: &[(&str, Option<&str>)], f: impl FnOnce()) {
    let saved: Vec<(String, Option<String>)> = vars.iter().map(|(k, _)| (k.to_string(), std::env::var(k).ok())).collect();
    for (k, v) in vars.iter() {
        match v {
            Some(val) => std::env::set_var(k, val),
            None => std::env::remove_var(k),
        }
    }
    f();
    for (k, v) in saved.into_iter() {
        match v {
            Some(val) => std::env::set_var(k, val),
            None => std::env::remove_var(k),
        }
    }
}

#[test]
fn config_from_env_defaults_and_overrides() {
    with_env(&[("DATA_DIR", None), ("RENDER_TMP_DIR", None), ("INDEX_NAME", None), ("ALLOW_ORIGIN", None), ("BIND_ADDR", None)], || {
        let cfg = Config::from_env();
        assert_eq!(cfg.data_dir, std::path::PathBuf::from("./data"));
        assert_eq!(cfg.render_tmp_dir, std::path::PathBuf::from("./data/renders"));
        assert_eq!(cfg.index_name, "index-local.json");
        assert_eq!(cfg.allow_origin, None);
        assert_eq!(cfg.bind_addr, "127.0.0.1:8080");
    });

    with_env(
        &[
            ("DATA_DIR", Some("/tmp/pf-data")),
            ("RENDER_TMP_DIR", Some("/tmp/pf-renders")),
            ("INDEX_NAME", Some("idx.json")),
            ("ALLOW_ORIGIN", Some("*")),
            ("BIND_ADDR", Some("0.0.0.0:9999")),
        ],
        || {
            let cfg = Config::from_env();
            assert_eq!(cfg.data_dir, std::path::PathBuf::from("/tmp/pf-data"));
            assert_eq!(cfg.render_tmp_dir, std::path::PathBuf::from("/tmp/pf-renders"));
            assert_eq!(cfg.index_name, "idx.json");
            assert_eq!(cfg.allow_origin, Some("*".to_string()));
            assert_eq!(cfg.bind_addr, "0.0.0.0:9999");
        },
    );
}

#[test]
fn config_ensure_dirs_creates_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("data");
    let renders = tmp.path().join("renders");
    let cfg = Config {
        data_dir: data_dir.clone(),
        render_tmp_dir: renders.clone(),
        index_name: "index.json".to_string(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".to_string(),
    };
    cfg.ensure_dirs().unwrap();
    assert!(data_dir.is_dir());
    assert!(renders.is_dir());
}
