#![cfg_attr(any(test, debug_assertions), allow(unused_imports))]
#![cfg_attr(any(test, debug_assertions), allow(unused_variables))]
#![cfg_attr(any(test, debug_assertions), allow(dead_code))]
#![cfg_attr(any(test, debug_assertions), allow(unused_mut))]
#![cfg_attr(any(test, debug_assertions), allow(noop_method_call))]

// Re-export external workspace crates for internal module use
pub use ::south_north;

pub mod api2;
pub use api2 as api;
pub mod a11y;
mod a11y_audio_help;
pub mod audio_cues;
pub mod bootstrap;
pub mod color_utils;
pub mod style;
mod components;
pub mod contexts;
mod core;
mod events;
pub mod export;
pub mod filters;
pub mod history_helpers;
mod history_items;
pub mod history_ring;
mod history_service;
pub mod model;
mod pages;
pub mod params_validation;
pub mod persistence;
mod primes;
pub mod render_dispatcher;
pub mod render_orchestrator;
pub mod scale_validation; // Task 63: render size validation helpers
pub mod ui_constants;
pub mod url_fragment_codec;
#[cfg(feature = "test-api")]
pub use crate::core::{DomainMode, RenderSize, R_BIAS_PX};
#[cfg(feature = "test-api")]
pub use crate::model::trace::TraceThetaPreset;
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
pub mod activation_layout;
mod app_provider;
pub mod aria;
pub mod classnames;
pub mod formatting; // Shared numeric formatting utilities (DISPLAY_PRECISION_MAX, format_compact_f32)
pub mod granularity; // Task 61: slider granularity & snapping helpers
pub mod layer_validation;
mod settings;
mod shortcuts;
#[path = "snapshots/mod.rs"]
mod snapshots;
mod status_strings;
pub mod theta; // theta presets and Shadow Domain helpers
pub mod validation; // Task 60: theta domain validation helpers
mod view;
pub mod virtualization; // virtualization helpers, snapshot model & buffer, history ring buffer // activation grid pure helpers (state classification, formatting)

pub use crate::history_helpers::history_filter_visible;

// Batch operations & apply_change removed (Task 56 simplification)
pub use crate::components::activations_grid::ActivationsGrid as PublicActivationsGrid;
pub use crate::components::render_export_cluster::RenderExportCluster as PublicRenderExportCluster;
pub use crate::components::render_export_cluster::RenderExportClusterProps as PublicRenderExportClusterProps;
pub use crate::settings::AppSettings as PublicAppSettings;

// Minimal utilities required by orchestrator and components
use std::collections::{HashMap, VecDeque};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CacheKind {
    BackendFinal,
}

type CacheKeyT = (String, String, u32, bool);

#[derive(Default)]
struct CachePartition {
    cap: usize,
    map: HashMap<CacheKeyT, String>,
    order: VecDeque<CacheKeyT>,
}

impl CachePartition {
    fn new(cap: usize) -> Self {
        Self { cap, ..Default::default() }
    }

    fn get(&mut self, k: &CacheKeyT) -> Option<&String> {
        if self.map.contains_key(k) {
            if let Some(pos) = self.order.iter().position(|x| x == k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            }
            self.map.get(k)
        } else {
            None
        }
    }

    fn put(&mut self, k: CacheKeyT, v: String) {
        if let Some(old) = self.map.get_mut(&k) {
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
            return;
        }

        self.map.insert(k.clone(), v);
        self.order.push_back(k.clone());
        if self.order.len() > self.cap {
            if let Some(lru_key) = self.order.pop_front() {
                if let Some(old_url) = self.map.remove(&lru_key) {
                    #[cfg(target_arch = "wasm32")]
                    {
                        if !crate::is_url_retained(&old_url) {
                            let _ = web_sys::Url::revoke_object_url(&old_url);
                        }
                    }
                }
            }
        }
    }
}

pub struct LruCache {
    backend: CachePartition,
}

impl LruCache {
    pub fn new(cap: usize) -> Self {
        Self::with_cap(cap)
    }

    pub fn with_cap(backend_cap: usize) -> Self {
        Self { backend: CachePartition::new(backend_cap) }
    }

    pub fn get(&mut self, kind: CacheKind, k: &CacheKeyT) -> Option<&String> {
        let _ = kind;
        self.backend.get(k)
    }

    pub fn put(&mut self, kind: CacheKind, k: CacheKeyT, v: String) {
        let _ = kind;
        self.backend.put(k, v)
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub struct DecodedImage {
    pub url: String,
    pub image: web_sys::HtmlImageElement,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct DecodedImage {
    pub url: String,
}

pub struct DecodedImageCache {
    cap: usize,
    map: HashMap<CacheKeyT, DecodedImage>,
    order: VecDeque<CacheKeyT>,
}

impl DecodedImageCache {
    pub fn new(cap: usize) -> Self {
        Self { cap, map: HashMap::new(), order: VecDeque::new() }
    }

    pub fn get(&mut self, k: &CacheKeyT) -> Option<DecodedImage> {
        if self.map.contains_key(k) {
            if let Some(pos) = self.order.iter().position(|x| x == k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            }
            return self.map.get(k).cloned();
        }
        None
    }

    pub fn put(&mut self, k: CacheKeyT, v: DecodedImage) {
        if let Some(old) = self.map.get_mut(&k) {
            #[cfg(target_arch = "wasm32")]
            {
                if !crate::is_url_retained(&old.url) {
                    let _ = web_sys::Url::revoke_object_url(&old.url);
                }
            }
            *old = v;
            if let Some(pos) = self.order.iter().position(|x| x == &k) {
                let key = self.order.remove(pos).unwrap();
                self.order.push_back(key);
            } else {
                self.order.push_back(k.clone());
            }
            return;
        }
        self.map.insert(k.clone(), v);
        self.order.push_back(k.clone());
        if self.order.len() > self.cap {
            if let Some(lru_key) = self.order.pop_front() {
                if let Some(evicted) = self.map.remove(&lru_key) {
                    #[cfg(target_arch = "wasm32")]
                    {
                        if !crate::is_url_retained(&evicted.url) {
                            let _ = web_sys::Url::revoke_object_url(&evicted.url);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    #[cfg(target_arch = "wasm32")]
    fn decoded(url: &str) -> DecodedImage {
        DecodedImage { url: url.into(), image: web_sys::HtmlImageElement::new().expect("image ctor") }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn decoded(url: &str) -> DecodedImage {
        DecodedImage { url: url.into() }
    }

    #[test]
    fn cache_stores_backend_entries() {
        let mut cache = LruCache::with_cap(1);
        let key_backend = ("g1".into(), "s1".into(), 256, true);
        cache.put(CacheKind::BackendFinal, key_backend.clone(), "url-backend".into());
        assert_eq!(cache.get(CacheKind::BackendFinal, &key_backend).cloned(), Some("url-backend".into()));

        cache.put(CacheKind::BackendFinal, ("g3".into(), "s3".into(), 256, true), "url-backend-2".into());
        assert!(cache.get(CacheKind::BackendFinal, &key_backend).is_none(), "backend entry should evict when over cap");
    }

    #[test]
    fn decoded_image_cache_reorders_and_evicts() {
        let mut cache = DecodedImageCache::new(2);
        let k1 = ("g1".into(), "s1".into(), 256, true);
        let k2 = ("g2".into(), "s2".into(), 256, true);
        let k3 = ("g3".into(), "s3".into(), 256, true);
        cache.put(k1.clone(), decoded("u1"));
        cache.put(k2.clone(), decoded("u2"));
        assert_eq!(cache.get(&k1).unwrap().url, "u1");
        let _ = cache.get(&k1);
        cache.put(k3.clone(), decoded("u3"));
        assert!(cache.get(&k2).is_none(), "least recently used should be evicted");
        assert_eq!(cache.get(&k1).unwrap().url, "u1");
        assert_eq!(cache.get(&k3).unwrap().url, "u3");
    }
}

use yew::prelude::*;

#[function_component(App)]
fn app() -> Html {
    // crate::log("App: render start");
    {
        use yew::prelude::*;
        use_effect_with((), move |_| {
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(root) = doc.get_element_by_id("app") {
                    let count = root.child_element_count();
                    // crate::log(&format!("App: #app child count = {}", count));
                }
            }
            || ()
        });
    }

    use crate::components::split_layout::SplitLayout;
    {
        let settings = use_context::<crate::settings::AppSettingsContext>();
        if let Some(ctx) = settings.as_ref() {
            let cap = ctx.settings.max_history;
            crate::history_ring::set_global_capacity(cap);
        }
    }
    return html! {
        <crate::app_provider::AppProvider>
            <crate::components::toast::ToastHost>
                <crate::components::notification_boundary::NotificationBoundary>
                    <crate::components::status_announcer::StatusAnnouncer />
                    <SplitLayout />
                </crate::components::notification_boundary::NotificationBoundary>
            </crate::components::toast::ToastHost>
        </crate::app_provider::AppProvider>
    };
}

#[cfg(target_arch = "wasm32")]
pub fn run_app() {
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

#[cfg(all(target_arch = "wasm32", not(feature = "test-api")))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn _start() {
    std::panic::set_hook(Box::new(|info| {
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!("panic: {}", info)));
        }
    }));
    crate::log("WASM start: initializing app");
    run_app();
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn mount_app_for_tests() {
    yew::Renderer::<App>::new().render();
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn mount_pip_nav_for_tests() {
    use yew::prelude::*;
    use crate::components::pip_nav::PipNav;
    use crate::components::split_layout::PageKind;

    #[function_component(PipHarness)]
    fn pip_harness() -> Html {
        let page = use_state(|| PageKind::Settings);
        let on_change = {
            let page = page.clone();
            Callback::from(move |p: PageKind| page.set(p))
        };
        html! { <PipNav current={*page} on_change={on_change} /> }
    }

    yew::Renderer::<PipHarness>::new().render();
}

pub use crate::components::split_layout::SplitLayout as PublicSplitLayout;
pub use crate::settings::SettingsProvider as PublicSettingsProvider;
pub use crate::components::toast::ToastHost as PublicToastHost;
pub use crate::components::toast::{ToastApi as PublicToastApi, ToastRequest as PublicToastRequest};
pub use crate::components::toast::ToastKind as PublicToastKind;
pub use crate::components::notification_boundary::NotificationBoundary as PublicNotificationBoundary;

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
