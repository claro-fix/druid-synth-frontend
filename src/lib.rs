// Temporary: suppress noisy warnings in pre-launch dev/test builds.
// We scope these to non-release/test configurations to avoid hiding issues in production.
#![cfg_attr(any(test, debug_assertions), allow(unused_imports))]
#![cfg_attr(any(test, debug_assertions), allow(unused_variables))]
#![cfg_attr(any(test, debug_assertions), allow(dead_code))]
#![cfg_attr(any(test, debug_assertions), allow(unused_mut))]
#![cfg_attr(any(test, debug_assertions), allow(noop_method_call))]

pub mod api2;
pub use api2 as api;
mod a11y_audio_help;
pub mod a11y; // accessibility helpers
pub mod audio_cues;
mod components;
mod core;
mod events;
pub mod export; // export filename resolver
pub mod filters;
pub mod history_ring;
mod pages; // gallery, easel, info pages module
pub mod persistence;
mod primes;
pub mod render_orchestrator;
pub mod params_validation;
pub mod ui_constants; // Task 48: shared clamp & spacing constants
// Render arguments summary for UI postbox (new)
#[derive(Clone, Debug, PartialEq)]
pub struct RenderArgs {
    pub req_id: u64,
    pub hash: String,
    pub size_px: u32,
    pub scale_px: u32,
    pub evol_alpha: f32,
    pub evol_beta: f32,
    pub yarn_alpha: f32,
    pub yarn_beta: f32,
    pub include_label: bool,
    pub policy_code: String,
}
mod settings;
mod app_provider;
mod shortcuts;
#[path = "snapshots/mod.rs"]
mod snapshots;
mod status_strings;
pub mod theta; // theta presets and Shadow Domain helpers
mod view;
pub mod virtualization; // virtualization helpers, snapshot model & buffer, history ring buffer

// Public test-friendly helpers (kept for existing tests)
pub use crate::components::easel_header::sanitize_label_public;
pub use crate::components::activations_grid::{apply_change, BatchChange};
// Re-export ActivationsGrid component for wasm integration tests (virtualization behaviors).
// Limited to test stability; keep internal until UI API solidifies.
pub use crate::components::activations_grid::ActivationsGrid as PublicActivationsGrid;
pub use crate::components::export_panel::ExportPanel as PublicExportPanel;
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
    crate::log("App: render start");
    // On mount, log #app child count for DOM insertion diagnostic
    {
        use yew::prelude::*;
        use_effect_with((), move |_| {
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(root) = doc.get_element_by_id("app") {
                    let count = root.child_element_count();
                    crate::log(&format!("App: #app child count = {}", count));
                }
            }
            || ()
        });
    }

    use crate::components::split_layout::SplitLayout;
    // Align global history capacity with current settings on mount
    {
        let settings = use_context::<crate::settings::AppSettingsContext>();
        if let Some(ctx) = settings.as_ref() {
            let cap = ctx.settings.max_history;
            crate::history_ring::set_global_capacity(cap);
        }
    }
    // Construct orchestrator context only for wasm builds; native tests render without it.
    return html! {
        <crate::app_provider::AppProvider>
            <crate::components::toast::ToastHost>
                <crate::components::notification_boundary::NotificationBoundary>
                    // Live region announcer for render start/finish (aria-live polite)
                    <crate::components::status_announcer::StatusAnnouncer />
                    <SplitLayout />
                    // Dev/test control for audio cues; safe and tiny; disabled when cues are off.
                    <crate::components::test_cues_panel::TestCuesPanel />
                </crate::components::notification_boundary::NotificationBoundary>
            </crate::components::toast::ToastHost>
        </crate::app_provider::AppProvider>
    };
}

// Always provide a run_app function for wasm tests and examples.
#[cfg(target_arch = "wasm32")]
pub fn run_app() {
    // Prefer mounting inside #app; fallback to body if missing
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(root) = doc.get_element_by_id("app") {
            crate::log("App: mounting into #app");
            yew::Renderer::<App>::with_root(root).render();
            return;
        }
    }
    crate::log("App: #app not found, mounting to body");
    yew::Renderer::<App>::new().render();
}

// In non-test builds, expose run_app as the JS start entrypoint.
#[cfg(all(target_arch = "wasm32", not(feature = "test-api")))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn _start() {
    // Install a minimal panic hook to surface errors in the browser console
    std::panic::set_hook(Box::new(|info| {
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!("panic: {}", info)));
        }
    }));
    crate::log("WASM start: initializing app");
    run_app();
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
pub use crate::components::toast::{ToastApi as PublicToastApi, ToastRequest as PublicToastRequest};
pub use crate::components::toast::ToastKind as PublicToastKind;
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
