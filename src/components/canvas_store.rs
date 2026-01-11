use std::rc::Rc;
use yew::prelude::*;

use pf_synth_shared::CanvasDocument;
use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::math::SD;

use crate::model::layer_meta::LayerMeta;
use crate::model::echo::EchoSpec;
use pf_synth_shared::DEFAULT_THETA_SAMPLES;

#[derive(Clone)]
pub struct CanvasStore {
    pub doc: UseStateHandle<CanvasDocument>,
    pub metas: UseStateHandle<Vec<LayerMeta>>,
    pub selected_id: UseStateHandle<Option<String>>,
    pub add_layer: Callback<()>,
    pub duplicate_layer: Callback<String>,
    pub echo_layers: Callback<EchoSpec>,
    pub delete_layer: Callback<String>,
    pub reorder_layers: Callback<(usize, usize)>,
    pub toggle_visibility: Callback<String>,
    pub select_layer: Callback<Option<String>>,
}

#[derive(Clone)]
pub struct CanvasStoreContext(Rc<CanvasStore>);
impl CanvasStoreContext {
    pub fn new(store: CanvasStore) -> Self {
        Self(Rc::new(store))
    }
    pub fn store(&self) -> Rc<CanvasStore> {
        self.0.clone()
    }
}
impl PartialEq for CanvasStoreContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[hook]
pub fn use_canvas_store() -> Option<Rc<CanvasStore>> {
    let ctx = use_context::<CanvasStoreContext>();
    ctx.map(|c| c.store())
}

/// Helpers used by the store operations (pure functions for testability).
pub fn duplicate_entry(entry: &CanvasEntry, new_id: String, name_hint: String) -> (CanvasEntry, LayerMeta) {
    (entry.clone(), LayerMeta { id: new_id, name: name_hint, visible: true })
}

pub fn default_entry_like(doc: &CanvasDocument) -> CanvasEntry {
    if let Some(entry) = doc.entries.last() {
        return entry.clone();
    }
    let args = PfSynthArgs::with_v(vec![0.0; 8]);
    CanvasEntry {
        args,
        theta: ThetaSpec::path(-SD, SD, DEFAULT_THETA_SAMPLES),
        style: StyleSpec::default(),
        placement: PlacementSpec { output_size: doc.canvas_size.0 as f64, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
    }
}

pub fn move_item<T: Clone>(items: &mut Vec<T>, from: usize, to: usize) {
    if from >= items.len() || to >= items.len() {
        return;
    }
    let item = items.remove(from);
    items.insert(to, item);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_doc() -> CanvasDocument {
        let entry = default_entry_like(&CanvasDocument { version: "1.0".into(), canvas_size: (512, 512), entries: Vec::new() });
        CanvasDocument { version: "1.0".into(), canvas_size: (512, 512), entries: vec![entry] }
    }

    #[test]
    fn move_item_reorders() {
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 1, 3);
        assert_eq!(v, vec![1, 3, 4, 2]);
        move_item(&mut v, 3, 0);
        assert_eq!(v, vec![2, 1, 3, 4]);
    }

    #[test]
    fn default_entry_uses_last_when_present() {
        let mut doc = base_doc();
        doc.entries[0].args.v = vec![9.0];
        let entry = default_entry_like(&doc);
        assert_eq!(entry.args.v, vec![9.0]);
    }

    #[test]
    fn add_and_delete_layers_keep_lengths_aligned() {
        let mut doc = base_doc();
        let mut metas = vec![LayerMeta::new("layer-1", "Layer 1")];
        // add
        let new_entry = default_entry_like(&doc);
        doc.entries.push(new_entry);
        metas.push(LayerMeta::new("layer-2", "Layer 2"));
        assert_eq!(doc.entries.len(), metas.len());
        // delete first
        doc.entries.remove(0);
        metas.remove(0);
        assert_eq!(doc.entries.len(), metas.len());
    }

    #[test]
    fn duplicate_and_reorder_layers() {
        let mut doc = base_doc();
        let mut metas = vec![LayerMeta::new("layer-1", "Layer 1")];
        // duplicate
        let (entry_copy, meta_copy) = duplicate_entry(&doc.entries[0], "layer-2".into(), "Layer 1 copy".into());
        doc.entries.push(entry_copy);
        metas.push(meta_copy);
        assert_eq!(doc.entries.len(), 2);
        // reorder
        move_item(&mut doc.entries, 0, 1);
        move_item(&mut metas, 0, 1);
        assert_eq!(doc.entries.len(), metas.len());
        assert_eq!(metas[0].id, "layer-2");
    }
}
