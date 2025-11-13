mod api;
mod components;
mod core;
mod events;
pub mod filters;
mod pages; // gallery, easel, info pages module
pub mod persistence;
mod primes;
pub mod render_orchestrator;
mod settings;
mod snapshots;
pub mod export; // export filename resolver
mod view;
pub mod virtualization; // Task 17 virtualization helpers // Task 20 snapshot model & buffer
mod status_strings;
pub mod audio_cues;
mod a11y_audio_help;
mod shortcuts;

// Public test-friendly helpers (kept for existing tests)
pub use crate::components::easel_header::sanitize_label_public;
pub use crate::components::activations_grid::{apply_change, BatchChange};
// Re-export ActivationsGrid component for wasm integration tests (virtualization behaviors).
// Limited to test stability; keep internal until UI API solidifies.
pub use crate::components::activations_grid::ActivationsGrid as PublicActivationsGrid;
// Public re-exports for tests and limited external usage
pub use crate::settings::AppSettings as PublicAppSettings;

// Minimal utilities required by orchestrator and components
use std::collections::{HashMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;

// Lightweight log wrapper usable in wasm and native test builds
pub(crate) fn log(msg: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::console::log_1(&JsValue::from_str(msg));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        println!("{}", msg);
    }
}

// Global URL retention registry (wasm-only) used to prevent premature revocation.
// Snapshots retain their image URLs until evicted from the K-sized buffer.
#[cfg(target_arch = "wasm32")]
thread_local! {
    static RETAINED_URLS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default();
}

#[allow(unused_variables)]
pub(crate) fn retain_url(url: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        RETAINED_URLS.with(|s| {
            s.borrow_mut().insert(url.to_string());
        });
    }
}

#[allow(unused_variables)]
pub(crate) fn release_url(url: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        RETAINED_URLS.with(|s| {
            s.borrow_mut().remove(url);
        });
    }
}

#[allow(unused_variables)]
pub(crate) fn is_url_retained(url: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        return RETAINED_URLS.with(|s| s.borrow().contains(url));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

// Tiny LRU cache for object URLs (revokes on eviction under wasm)
type CacheKeyT = (String, u32, bool);
// Public because RenderOrchestrator::new accepts an Rc<RefCell<LruCache>>; adjust when API stabilizes.
pub struct LruCache {
    cap: usize,
    map: HashMap<CacheKeyT, String>,
    order: VecDeque<CacheKeyT>, // front = LRU, back = MRU
}

impl LruCache {
    pub fn new(cap: usize) -> Self {
        Self { cap, map: HashMap::new(), order: VecDeque::new() }
    }
    pub fn get(&mut self, k: &CacheKeyT) -> Option<&String> {
        if self.map.contains_key(k) {
            // move to MRU
            if let Some(pos) = self.order.iter().position(|x| x == k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            }
            self.map.get(k)
        } else {
            None
        }
    }
    pub fn put(&mut self, k: CacheKeyT, v: String) {
        if let Some(old) = self.map.get_mut(&k) {
            // replace and move to MRU; revoke old URL if supported
            #[cfg(target_arch = "wasm32")]
            {
                if !crate::is_url_retained(old) {
                    let _ = web_sys::Url::revoke_object_url(old);
                }
            }
            *old = v;
            if let Some(pos) = self.order.iter().position(|x| x == &k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            } else {
                self.order.push_back(k.clone());
            }
        } else {
            // insert new and mark MRU
            self.map.insert(k.clone(), v);
            self.order.push_back(k.clone());
            // enforce capacity with eviction
            if self.order.len() > self.cap {
                if let Some(lru_key) = self.order.pop_front() {
                    if let Some(_url) = self.map.remove(&lru_key) {
                        #[cfg(target_arch = "wasm32")]
                        {
                            if !crate::is_url_retained(&_url) {
                                let _ = web_sys::Url::revoke_object_url(&_url);
                            }
                        }
                    }
                }
            }
        }
    }
}

use yew::prelude::*;

#[function_component(App)]
fn app() -> Html {
    // Legacy UI removed (Task 12b). Single shell mount.
    use crate::components::split_layout::SplitLayout;
    html! {
        <crate::settings::SettingsProvider>
            <crate::components::toast::ToastHost>
                <crate::components::notification_boundary::NotificationBoundary>
                    // Live region announcer for render start/finish (aria-live polite)
                    <crate::components::status_announcer::StatusAnnouncer />
                    <SplitLayout />
                    // Dev/test control for audio cues; safe and tiny; disabled when cues are off.
                    <crate::components::test_cues_panel::TestCuesPanel />
                </crate::components::notification_boundary::NotificationBoundary>
            </crate::components::toast::ToastHost>
        </crate::settings::SettingsProvider>
    }
}

#[cfg(all(target_arch = "wasm32", not(feature = "test-api")))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}

// Test-only: allow wasm tests to mount the app explicitly without relying on the start attribute.
#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn mount_app_for_tests() {
    yew::Renderer::<App>::new().render();
}

// Minimal re-exports for integration tests (keeps internal module boundaries while exposing components).
pub use crate::components::split_layout::SplitLayout as PublicSplitLayout;
pub use crate::settings::SettingsProvider as PublicSettingsProvider;
pub use crate::components::toast::ToastHost as PublicToastHost;
pub use crate::components::notification_boundary::NotificationBoundary as PublicNotificationBoundary;

// Test-only mount that wraps SplitLayout with providers and toast host to enable UI interactions.
#[cfg(target_arch = "wasm32")]
pub fn mount_shell_for_tests() {
    use yew::prelude::*;
    #[function_component(TestRoot)]
    fn test_root() -> Html {
        html! {
            <crate::settings::SettingsProvider>
                <crate::components::toast::ToastHost>
                    <crate::components::notification_boundary::NotificationBoundary>
                        <crate::components::split_layout::SplitLayout />
                    </crate::components::notification_boundary::NotificationBoundary>
                </crate::components::toast::ToastHost>
            </crate::settings::SettingsProvider>
        }
    }
    yew::Renderer::<TestRoot>::new().render();
}
/* LEGACY REMNANT (commented out)
mod api;
mod components;
mod pages; // new pages: gallery, easel, info
mod core;
mod events;
pub mod persistence;
mod primes;
pub mod render_orchestrator;
mod view;
// Test-friendly re-export: keep components internal but expose specific helpers as part of public API for tests.
pub use crate::components::easel_header::sanitize_label_public;
pub use crate::components::activations_grid::{apply_batch_values, BatchOp};
use api::{list_presets, get_preset, post_preset, delete_preset, export_sdif, import_sdif, rename_preset, get_limits, Limits};
use core::{render_filename, RenderSize, ViewState};
use pf_synth_shared::PfSynthPreset;
use wasm_bindgen::JsCast;
use web_sys::{Blob, HtmlAnchorElement, Url, HtmlDivElement, KeyboardEvent, WheelEvent, MouseEvent};
use yew::prelude::*;
use wasm_bindgen::JsValue;
use std::collections::{HashMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use crate::events::web::{wheel_payload, mouse_payload, key_payload};
// (Legacy duplicated block removed)
mod event_shims {
}
*/
