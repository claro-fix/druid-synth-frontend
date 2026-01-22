#![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn migration_backs_up_and_sets_version() {
    // Only meaningful under wasm + persist, but this compiles for the harness.
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        use pf_synth_preset_editor::persistence::{self, keys, CURRENT_VERSION};
        let win = web_sys::window().unwrap();
        let store = win.local_storage().ok().flatten().unwrap();
        // Simulate old version
        let _ = store.set_item(&format!("pfse:{}", keys::VERSION), "0");
        // Write a value to back up
        let _ = store.set_item(&format!("pfse:{}", keys::THEME), "\"Dark\"");
        // Run migrations
        persistence::run_migrations();
        // Expect version updated
        let ver = store.get_item(&format!("pfse:{}", keys::VERSION)).ok().flatten().unwrap();
        assert_eq!(ver, CURRENT_VERSION.to_string());
        // Expect backup exists
        let bk = store.get_item("pfse:backup:v0:theme").ok().flatten();
        assert!(bk.is_some());
        // Purge backups
        persistence::purge_backups_if_ready();
        let bk2 = store.get_item("pfse:backup:v0:theme").ok().flatten();
        assert!(bk2.is_none());
    }
}

#[wasm_bindgen_test]
fn corrupt_values_quarantined() {
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        use pf_synth_preset_editor::persistence;
        let win = web_sys::window().unwrap();
        let store = win.local_storage().ok().flatten().unwrap();
        let array_key = "test:f32_array";
        // Write an invalid JSON value
        let _ = store.set_item(&format!("pfse:{}", array_key), "not-json");
        // Attempt to read via typed helper triggers quarantine
        let _v: Vec<f32> = persistence::get_f32_array(array_key, &[]);
        let quarantined = store.get_item("pfse:corrupt:test:f32_array").ok().flatten();
        assert!(quarantined.is_some());
    }
}
