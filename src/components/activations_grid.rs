use yew::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{KeyboardEvent, HtmlInputElement};
use crate::primes::primes_prefix;
use crate::filters::{FilterState, compute_visible_indices, shrink_selection};
use crate::virtualization::{VIRTUALIZE_THRESHOLD, EST_ROW_HEIGHT_PX, OVERSCAN_ROWS, compute_row_window, window_indices, page_stride, total_rows};

// NOTE: A previous corrupted merge left an enum here expanding directly to HTML and stray range logic.
// That structure prevented the file from compiling (macros cannot expand to enum variants).
// Removed the bogus enum. Any range selection helper will be defined explicitly if needed.

#[inline]
fn inclusive_range(anchor: usize, to: usize) -> Vec<usize> {
    let (a, b) = if anchor <= to { (anchor, to) } else { (to, anchor) };
    (a..=b).collect()
}

// Visual state classification for a cell value + muted flag.
// Reintroduced after prior merge corruption removed original logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellVisualState {
    Muted,
    Active,
    Inactive,
}

impl CellVisualState {
    fn css_class(&self) -> &'static str {
        match self {
            CellVisualState::Muted => "cell--muted",
            CellVisualState::Active => "cell--active",
            CellVisualState::Inactive => "cell--inactive",
        }
    }
}

#[inline]
fn derive_state(val: f32, muted: bool) -> CellVisualState {
    if muted {
        CellVisualState::Muted
    } else if val > 0.0 {
        CellVisualState::Active
    } else {
        CellVisualState::Inactive
    }
}

// Shift-click selection expansion: inclusive range between anchor and target.
// Tests rely on range ordering being ascending irrespective of anchor order.
#[inline]
fn expand_selection(_current: &Vec<usize>, anchor: usize, to: usize) -> Vec<usize> {
    inclusive_range(anchor, to)
}
fn toggle_in_selection(current: &mut Vec<usize>, idx: usize) {
    if let Some(pos) = current.iter().position(|&i| i == idx) {
        current.remove(pos);
    } else {
        current.push(idx);
        current.sort_unstable();
        current.dedup();
    }
}

// Per-cell circular history (depth 16) for single-cell edits
#[derive(Clone, Debug, Default, PartialEq)]
struct CellHistory {
    undo: Vec<f32>,
    redo: Vec<f32>,
}

impl CellHistory {
    const CAP: usize = 16;
    fn push(&mut self, prev: f32) {
        if self.undo.len() >= Self::CAP {
            self.undo.remove(0);
        }
        self.undo.push(prev);
        self.redo.clear();
    }
    fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    fn undo(&mut self, current: f32) -> Option<f32> {
        if let Some(prev) = self.undo.pop() {
            if self.redo.len() >= Self::CAP {
                self.redo.remove(0);
            }
            self.redo.push(current);
            Some(prev)
        } else {
            None
        }
    }
    fn redo(&mut self, current: f32) -> Option<f32> {
        if let Some(next) = self.redo.pop() {
            if self.undo.len() >= Self::CAP {
                self.undo.remove(0);
            }
            self.undo.push(current);
            Some(next)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum ChangeKind {
    Batch,
    PerCell(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum BatchChange {
    Set(f32),
    Toggle,
    Scale(f32),
    Add(f32),
    Clamp { min: f32, max: f32 },
    ToBinary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationMode {
    Binary,
    Counts,
}

#[derive(Clone)]
struct BatchDiff {
    indices: Vec<usize>,
    prev_values: Vec<f32>,
    change: BatchChange,
}

/// Pure helper: apply a batch change to values and return previous values.
pub fn apply_change(values: &mut [f32], indices: &[usize], change: &BatchChange) -> Vec<f32> {
    let mut prev = Vec::with_capacity(indices.len());
    match change {
        BatchChange::Set(v) => {
            for &i in indices {
                prev.push(values[i]);
                values[i] = *v;
            }
        }
        BatchChange::Toggle => {
            for &i in indices {
                prev.push(values[i]);
                values[i] = if values[i] > 0.0 { 0.0 } else { 1.0 };
            }
        }
        BatchChange::Scale(f) => {
            for &i in indices {
                prev.push(values[i]);
                let nv = (values[i] * *f).max(0.0);
                values[i] = nv;
            }
        }
        BatchChange::Add(d) => {
            for &i in indices {
                prev.push(values[i]);
                let nv = (values[i] + *d).max(0.0);
                values[i] = nv;
            }
        }
        BatchChange::Clamp { min, max } => {
            let (lo, hi) = if min <= max { (*min, *max) } else { (*max, *min) };
            for &i in indices {
                prev.push(values[i]);
                values[i] = values[i].clamp(lo, hi);
            }
        }
        BatchChange::ToBinary => {
            for &i in indices {
                prev.push(values[i]);
                values[i] = if values[i] > 0.0 { 1.0 } else { 0.0 };
            }
        }
    }
    prev
}

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>,         // numeric values
    pub activations_edit: UseStateHandle<Vec<String>>, // string mirror
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_change: Callback<()>, // trigger refresh
    /// When this token changes value, internal undo/redo stacks and per-cell histories are cleared.
    /// Parents should bump this on external restore to avoid mixing history across states.
    #[prop_or_default]
    pub reset_token: Option<u64>,
}

#[function_component(ActivationsGrid)]
pub fn activations_grid(props: &Props) -> Html {
    let props = props.clone();
    let curr_res = *props.resolution;
    let primes = primes_prefix(curr_res as usize);
    let grid_css = "display:grid; grid-template-columns: repeat(6, minmax(180px, 1fr)); gap:8px;";
    let mut cells: Vec<Html> = Vec::new();

    // Selection & history state (component-local, ephemeral)
    let selection = use_state(|| Vec::<usize>::new());
    // Focus is independent of selection for accessibility & navigation (Task 17).
    let focused_pos = use_state(|| 0usize); // index into visible_indices, not underlying prime index.
    let last_anchor = use_state(|| None::<usize>);
    let undo_stack = use_state(|| Vec::<BatchDiff>::new());
    let redo_stack = use_state(|| Vec::<BatchDiff>::new());
    let last_change = use_state(|| None::<ChangeKind>);
    let cell_histories = use_state(|| vec![CellHistory::default(); curr_res as usize]);
    // Clear undo/redo stacks and per-cell histories whenever reset_token changes
    {
        let undo_stack = undo_stack.clone();
        let redo_stack = redo_stack.clone();
        let cell_histories = cell_histories.clone();
        let res = curr_res;
        let token = props.reset_token.unwrap_or(0);
        use_effect_with(token, move |_| {
            undo_stack.set(Vec::new());
            redo_stack.set(Vec::new());
            cell_histories.set(vec![CellHistory::default(); res as usize]);
            || ()
        });
    }
    // Access global toast API (if host mounted)
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    // Filters & mode state
    let filters_state = use_state(FilterState::default);
    let activation_mode = use_state(|| ActivationMode::Counts);

    // Visible indices computed from filters; recompute when activations or filters change.
    let visible_indices = {
        let activations = (*props.activations).clone();
        let f = (*filters_state).clone();
        // Borrow primes directly (Vec<u32>) — cloning would allocate unnecessarily.
        use_memo((activations, primes.clone(), f), move |(acts, prs, fref)| compute_visible_indices(&acts[..], &prs[..], fref))
    };

    // Clamp focused_pos when visible set shrinks.
    {
        let focused_pos = focused_pos.clone();
        let visible_indices = visible_indices.clone();
        use_effect_with((*visible_indices).clone(), move |vis: &Vec<usize>| {
            let mut pos = *focused_pos;
            if vis.is_empty() {
                pos = 0;
            } else if pos >= vis.len() {
                pos = vis.len() - 1;
            }
            focused_pos.set(pos);
            || ()
        });
    }

    // Scroll & viewport tracking for virtualization.
    let scroll_ref = use_node_ref();
    let scroll_top = use_state(|| 0.0f64);
    let viewport_h = use_state(|| 0.0f64);
    {
        // Initialize viewport height on mount.
        let viewport_h = viewport_h.clone();
        let scroll_ref = scroll_ref.clone();
        use_effect(move || {
            if let Some(el) = scroll_ref.cast::<web_sys::Element>() {
                viewport_h.set(el.client_height() as f64);
            }
            || ()
        });
    }

    let onscroll = {
        let scroll_ref = scroll_ref.clone();
        let scroll_top = scroll_top.clone();
        Callback::from(move |_| {
            if let Some(el) = scroll_ref.cast::<web_sys::Element>() {
                scroll_top.set(el.scroll_top() as f64);
            }
        })
    };

    // Compute virtualization window indices (subset) when threshold exceeded.
    // Compute row window and subset (memoized for stability)
    let row_window_and_subset = {
        let st = *scroll_top;
        let vh = *viewport_h;
        let vis = (*visible_indices).clone();
        use_memo((st, vh, vis.clone()), move |(st2, vh2, vis_local)| {
            if vis_local.len() <= VIRTUALIZE_THRESHOLD {
                let total = total_rows(vis_local.len(), 6);
                ((0usize, total), vis_local.clone())
            } else {
                let (row_start, row_end) = compute_row_window(vis_local.len(), 6, *st2, *vh2, EST_ROW_HEIGHT_PX, OVERSCAN_ROWS);
                let subset = window_indices(vis_local, 6, row_start, row_end);
                ((row_start, row_end), subset)
            }
        })
    };
    let ((row_start, row_end), window_subset) = ((*row_window_and_subset).0, (*row_window_and_subset).1.clone());

    // Helper to scroll a focused cell into view when virtualization active.
    let scroll_into_view = {
        let visible_indices = visible_indices.clone();
        let scroll_ref = scroll_ref.clone();
        let viewport_h = viewport_h.clone();
        Callback::from(move |pos: usize| {
            if pos >= visible_indices.len() {
                return;
            }
            // Center the target row when virtualized.
            if let Some(el) = scroll_ref.cast::<web_sys::Element>() {
                let row = pos / 6;
                let target = row as f64 * EST_ROW_HEIGHT_PX - ((*viewport_h) - EST_ROW_HEIGHT_PX) / 2.0;
                let total_h = (total_rows(visible_indices.len(), 6) as f64 * EST_ROW_HEIGHT_PX).max(0.0);
                let max_scroll = (total_h - *viewport_h).max(0.0);
                let clamped = target.max(0.0).min(max_scroll);
                el.set_scroll_top(clamped as i32);
            }
        })
    };

    // Effect: ensure focused cell visible after focus change when virtualization active.
    {
        let focused_pos = focused_pos.clone();
        let scroll_into_view = scroll_into_view.clone();
        let window_subset = window_subset.clone();
        let visible_indices = visible_indices.clone();
        use_effect_with((*focused_pos).clone(), move |fp| {
            if visible_indices.len() > VIRTUALIZE_THRESHOLD {
                // If focused underlying index not in current window subset, scroll to it.
                let underlying = visible_indices.get(*fp).copied();
                if let Some(u) = underlying {
                    if !window_subset.contains(&u) {
                        scroll_into_view.emit(*fp);
                    }
                }
            }
            || ()
        });
    }

    // Shrink selection if filters changed (effect watching filters_state)
    {
        let filters_state = filters_state.clone();
        let selection = selection.clone();
        let visible_indices = visible_indices.clone();
        use_effect_with((*filters_state).clone(), move |_| {
            let mut sel = (*selection).clone();
            shrink_selection(&mut sel, &visible_indices);
            selection.set(sel);
            || ()
        });
    }

    // Batch operations
    let apply_batch = {
        let a_state = props.activations.clone();
        let edit_state = props.activations_edit.clone();
        let sel = selection.clone();
        let undo_stack = undo_stack.clone();
        let redo_stack = redo_stack.clone();
        let refresh = props.on_change.clone();
        let last_change = last_change.clone();
        let muted_state = props.muted.clone();
        Callback::from(move |op: &str| {
            let indices = (*sel).clone();
            if indices.is_empty() {
                return;
            }
            let mut a = (*a_state).clone();
            let muted = (*muted_state).clone();
            let change = match op {
                "activate" => BatchChange::Set(1.0),
                "deactivate" => BatchChange::Set(0.0),
                "toggle" => BatchChange::Toggle,
                "to_binary" => BatchChange::ToBinary,
                _ => return,
            };
            // For destructive ToBinary, skip muted cells (do not modify their underlying values)
            let effective_indices: Vec<usize> =
                if matches!(change, BatchChange::ToBinary) { indices.iter().copied().filter(|&i| !muted[i]).collect() } else { indices.clone() };
            if effective_indices.is_empty() {
                return;
            }
            let prev = apply_change(&mut a, &effective_indices, &change);
            // Update states
            a_state.set(a.clone());
            let mut s = (*edit_state).clone();
            for &i in &effective_indices {
                s[i] = format!("{:.3}", a[i]);
            }
            edit_state.set(s);
            // Persist only values key to remain consistent with existing code
            crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
            // Push undo entry; clear redo
            let mut u = (*undo_stack).clone();
            u.push(BatchDiff { indices: effective_indices.clone(), prev_values: prev, change: change.clone() });
            if u.len() > 64 {
                u.remove(0);
            }
            undo_stack.set(u);
            redo_stack.set(Vec::new());
            last_change.set(Some(ChangeKind::Batch));
            // Single refresh
            refresh.emit(());
        })
    };

    // Batch undo/redo callbacks (internal)
    let do_batch_undo: Callback<()> = {
        let a_state = props.activations.clone();
        let edit_state = props.activations_edit.clone();
        let undo_stack = undo_stack.clone();
        let redo_stack = redo_stack.clone();
        let refresh = props.on_change.clone();
        let last_change = last_change.clone();
        Callback::from(move |_: ()| {
            let mut u = (*undo_stack).clone();
            if let Some(diff) = u.pop() {
                let mut a = (*a_state).clone();
                let mut next_prev = Vec::with_capacity(diff.indices.len());
                for (k, &i) in diff.indices.iter().enumerate() {
                    next_prev.push(a[i]);
                    a[i] = diff.prev_values[k];
                }
                a_state.set(a.clone());
                let mut s = (*edit_state).clone();
                for &i in &diff.indices {
                    s[i] = format!("{:.3}", a[i]);
                }
                edit_state.set(s);
                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                // push to redo with swapped prev
                let mut r = (*redo_stack).clone();
                r.push(BatchDiff { indices: diff.indices, prev_values: next_prev, change: diff.change });
                redo_stack.set(r);
                undo_stack.set(u);
                last_change.set(Some(ChangeKind::Batch));
                refresh.emit(());
            }
        })
    };

    let do_batch_redo: Callback<()> = {
        let a_state = props.activations.clone();
        let edit_state = props.activations_edit.clone();
        let undo_stack = undo_stack.clone();
        let redo_stack = redo_stack.clone();
        let refresh = props.on_change.clone();
        let last_change = last_change.clone();
        Callback::from(move |_: ()| {
            let mut r = (*redo_stack).clone();
            if let Some(diff) = r.pop() {
                let mut a = (*a_state).clone();
                let mut prev_now = Vec::with_capacity(diff.indices.len());
                for &i in &diff.indices {
                    prev_now.push(a[i]);
                }
                // Re-apply change
                let _ = apply_change(&mut a, &diff.indices, &diff.change);
                a_state.set(a.clone());
                let mut s = (*edit_state).clone();
                for &i in &diff.indices {
                    s[i] = format!("{:.3}", a[i]);
                }
                edit_state.set(s);
                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                // push back to undo with prev set
                let mut u = (*undo_stack).clone();
                u.push(BatchDiff { indices: diff.indices, prev_values: prev_now, change: diff.change });
                undo_stack.set(u);
                redo_stack.set(r);
                last_change.set(Some(ChangeKind::Batch));
                refresh.emit(());
            }
        })
    };

    // Per-cell undo/redo helpers
    let do_cell_undo = {
        let a_state = props.activations.clone();
        let edit_state = props.activations_edit.clone();
        let histories = cell_histories.clone();
        let refresh = props.on_change.clone();
        let last_change = last_change.clone();
        move |i: usize| {
            let mut hist = (*histories).clone();
            if i < hist.len() {
                let mut a = (*a_state).clone();
                if let Some(prev) = hist[i].undo(a[i]) {
                    a[i] = prev;
                    a_state.set(a.clone());
                    let mut s = (*edit_state).clone();
                    s[i] = format!("{:.3}", a[i]);
                    edit_state.set(s);
                    crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                    histories.set(hist);
                    last_change.set(Some(ChangeKind::PerCell(i)));
                    refresh.emit(());
                }
            }
        }
    };
    let do_cell_redo = {
        let a_state = props.activations.clone();
        let edit_state = props.activations_edit.clone();
        let histories = cell_histories.clone();
        let refresh = props.on_change.clone();
        let last_change = last_change.clone();
        move |i: usize| {
            let mut hist = (*histories).clone();
            if i < hist.len() {
                let mut a = (*a_state).clone();
                if let Some(next) = hist[i].redo(a[i]) {
                    a[i] = next;
                    a_state.set(a.clone());
                    let mut s = (*edit_state).clone();
                    s[i] = format!("{:.3}", a[i]);
                    edit_state.set(s);
                    crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                    histories.set(hist);
                    last_change.set(Some(ChangeKind::PerCell(i)));
                    refresh.emit(());
                }
            }
        }
    };

    // Live regions for announcements (render status and paging/zoom-like announcements)
    let render_live = use_state(|| String::new());
    let zoom_live = use_state(|| String::new());
    let grid_busy = use_state(|| false);
    {
        // Poll orchestrator metrics to drive aria-busy and render announcements
        let render_live = render_live.clone();
        let grid_busy = grid_busy.clone();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                if let Some(m) = crate::render_orchestrator::global_metrics_snapshot() {
                    if m.in_flight {
                        if !*grid_busy {
                            grid_busy.set(true);
                            render_live.set("Rendering…".to_string());
                        }
                    } else {
                        if *grid_busy {
                            grid_busy.set(false);
                            if let Some(lat) = m.last_latency_ms {
                                render_live.set(format!("Render complete ({} ms)", lat));
                            }
                        }
                    }
                }
            });
            move || drop(interval)
        });
    }

    // Keyboard shortcuts on grid container (routing per last-change and selection size)
    let viewport_h_val_for_keys = *viewport_h; // copy before move into closure
    let on_keydown = {
        let apply_batch = apply_batch.clone();
        let do_batch_undo = do_batch_undo.clone();
        let do_batch_redo = do_batch_redo.clone();
        let last_change = last_change.clone();
        let sel = selection.clone();
        let do_cell_undo = do_cell_undo.clone();
        let do_cell_redo = do_cell_redo.clone();
        let activation_mode = activation_mode.clone();
        let focused_pos = focused_pos.clone();
        let visible_indices = visible_indices.clone();
        let scroll_into_view = scroll_into_view.clone();
        let zoom_live = zoom_live.clone();
        // no direct use yet; reserved for future render avoidance logic in mode switch
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            let ctrl = e.ctrl_key() || e.meta_key();
            let shift = e.shift_key();
            match (ctrl, shift, key.as_str()) {
                (true, false, "z") | (true, false, "Z") => {
                    e.prevent_default();
                    let sel_vec = (*sel).clone();
                    let last = (*last_change).clone();
                    match last {
                        Some(ChangeKind::Batch) => do_batch_undo.emit(()),
                        _ => {
                            if sel_vec.len() == 1 {
                                do_cell_undo(sel_vec[0]);
                            } else {
                                do_batch_undo.emit(());
                            }
                        }
                    }
                }
                (true, true, "z") | (true, true, "Z") => {
                    e.prevent_default();
                    let sel_vec = (*sel).clone();
                    let last = (*last_change).clone();
                    match last {
                        Some(ChangeKind::Batch) => do_batch_redo.emit(()),
                        _ => {
                            if sel_vec.len() == 1 {
                                do_cell_redo(sel_vec[0]);
                            } else {
                                do_batch_redo.emit(());
                            }
                        }
                    }
                }
                (true, false, "y") | (true, false, "Y") => {
                    e.prevent_default();
                    let sel_vec = (*sel).clone();
                    let last = (*last_change).clone();
                    match last {
                        Some(ChangeKind::Batch) => do_batch_redo.emit(()),
                        _ => {
                            if sel_vec.len() == 1 {
                                do_cell_redo(sel_vec[0]);
                            } else {
                                do_batch_redo.emit(());
                            }
                        }
                    }
                }
                (false, false, "+") | (false, false, "=") => {
                    e.prevent_default();
                    apply_batch.emit("activate");
                }
                (false, false, "-") => {
                    e.prevent_default();
                    apply_batch.emit("deactivate");
                }
                (false, false, " ") => {
                    // space bar
                    if *activation_mode == ActivationMode::Binary {
                        e.prevent_default();
                        // Toggle selected cells (binary semantics)
                        apply_batch.emit("toggle");
                    }
                }
                // Navigation keys (Task 17)
                (false, false, "ArrowRight") => {
                    if *focused_pos + 1 < visible_indices.len() {
                        focused_pos.set(*focused_pos + 1);
                        scroll_into_view.emit(*focused_pos + 1);
                    }
                }
                (false, false, "ArrowLeft") => {
                    if *focused_pos >= 1 {
                        focused_pos.set(*focused_pos - 1);
                        scroll_into_view.emit(*focused_pos - 1);
                    }
                }
                (false, false, "ArrowDown") => {
                    let cols = 6usize;
                    let new_pos = *focused_pos + cols;
                    if new_pos < visible_indices.len() {
                        focused_pos.set(new_pos);
                        scroll_into_view.emit(new_pos);
                    }
                }
                (false, false, "ArrowUp") => {
                    let cols = 6usize;
                    if *focused_pos >= cols {
                        let new_pos = *focused_pos - cols;
                        focused_pos.set(new_pos);
                        scroll_into_view.emit(new_pos);
                    }
                }
                (false, false, "Home") => {
                    focused_pos.set(0);
                    scroll_into_view.emit(0);
                    zoom_live.set("First cell".to_string());
                }
                (false, false, "End") => {
                    if !visible_indices.is_empty() {
                        let last = visible_indices.len() - 1;
                        focused_pos.set(last);
                        scroll_into_view.emit(last);
                        zoom_live.set("Last cell".to_string());
                    }
                }
                (false, false, "PageDown") => {
                    let stride = page_stride(viewport_h_val_for_keys, EST_ROW_HEIGHT_PX) * 6; // rows * columns
                    let new_pos = (*focused_pos + stride).min(visible_indices.len().saturating_sub(1));
                    focused_pos.set(new_pos);
                    scroll_into_view.emit(new_pos);
                    if !visible_indices.is_empty() {
                        let row = new_pos / 6 + 1; // 1-based
                        let total = total_rows(visible_indices.len(), 6);
                        zoom_live.set(format!("Page down, row {} of {}", row, total));
                    }
                }
                (false, false, "PageUp") => {
                    let stride = page_stride(viewport_h_val_for_keys, EST_ROW_HEIGHT_PX) * 6;
                    let new_pos = if *focused_pos >= stride { *focused_pos - stride } else { 0 };
                    focused_pos.set(new_pos);
                    scroll_into_view.emit(new_pos);
                    if !visible_indices.is_empty() {
                        let row = new_pos / 6 + 1;
                        let total = total_rows(visible_indices.len(), 6);
                        zoom_live.set(format!("Page up, row {} of {}", row, total));
                    }
                }
                (true, false, "Home") => {
                    focused_pos.set(0);
                    scroll_into_view.emit(0);
                    zoom_live.set("First cell".to_string());
                }
                (true, false, "End") => {
                    if !visible_indices.is_empty() {
                        let last = visible_indices.len() - 1;
                        focused_pos.set(last);
                        scroll_into_view.emit(last);
                        zoom_live.set("Last cell".to_string());
                    }
                }
                (false, false, "Escape") => {
                    sel.set(Vec::new());
                }
                (true, false, "a") | (true, false, "A") => {
                    // Ctrl+A selects only visible
                    sel.set((*visible_indices).clone());
                    e.prevent_default();
                }
                _ => {}
            }
        })
    };

    // Decide which indices to render (virtualized subset or all visible)
    let render_indices: Vec<usize> = window_subset.clone();
    let virtualization_active = (*visible_indices).len() > VIRTUALIZE_THRESHOLD;
    let columns = 6usize;
    let total_rows_all = total_rows((*visible_indices).len(), columns);

    // Compute dynamic min/max for counts-mode aria values
    let (global_min, global_max) = {
        let a = (*props.activations).clone();
        if a.is_empty() {
            (0.0_f32, 1.0_f32)
        } else {
            let mut mn = f32::INFINITY;
            let mut mx = f32::NEG_INFINITY;
            for v in &a {
                if v.is_finite() {
                    if *v < mn {
                        mn = *v;
                    }
                    if *v > mx {
                        mx = *v;
                    }
                }
            }
            if mn == f32::INFINITY || mx == f32::NEG_INFINITY {
                (0.0, 1.0)
            } else if (mx - mn).abs() < 1e-6 {
                (mn.min(0.0), mx.max(1.0))
            } else {
                (mn, mx)
            }
        }
    };
    for i in render_indices.iter().copied() {
        let idx1 = i + 1; // underlying absolute position +1
        let prime = primes.get(i).copied().unwrap_or(0);
        let a_state = props.activations.clone();
        let m_state = props.muted.clone();
        let edit_state = props.activations_edit.clone();
        let refresh = props.on_change.clone();
        let sel = selection.clone();
        let anchor = last_anchor.clone();
        let is_muted = (*m_state)[i];
        let val_display = (*edit_state)[i].clone();
        let is_selected = sel.iter().any(|&k| k == i);
        let is_focused = *focused_pos < (*visible_indices).len() && (*visible_indices)[*focused_pos] == i;
        let mut classes = vec!["cell".to_string()];
        let state = derive_state((*a_state)[i], is_muted);
        classes.push(state.css_class().to_string());
        if is_selected {
            classes.push("cell--selected".to_string());
        }
        if is_focused {
            classes.push("cell--focused".to_string());
        }
        // Compute row & col for ARIA indices
        let pos_in_visible = (*visible_indices).iter().position(|&v| v == i).unwrap_or(0);
        let row_index = pos_in_visible / columns; // zero-based internal
        let col_index = pos_in_visible % columns;
        let aria_rowindex = (row_index + 1).to_string(); // 1-based for ARIA
        let aria_colindex = (col_index + 1).to_string();
        cells.push(html!{
            <div id={format!("cell-{}", i)} role={match *activation_mode { ActivationMode::Binary => "checkbox", ActivationMode::Counts => "spinbutton" }}
                class={classes.join(" ")}
                tabindex={if is_focused { "0" } else { "-1" }}
                aria-label={format!("Prime {} index {} value {}{}{}", prime, idx1, val_display,
                    if is_muted { ", muted" } else { "" }, if is_selected { ", selected" } else { "" })}
                aria-rowindex={aria_rowindex}
                aria-colindex={aria_colindex}
                aria-selected={if is_selected { "true" } else { "false" }}
                aria-checked={if *activation_mode == ActivationMode::Binary { if (*a_state)[i] > 0.0 { "true" } else { "false" } } else { "false" }}
                aria-valuemin={if *activation_mode == ActivationMode::Counts { format!("{}", global_min) } else { "0".into() }}
                aria-valuemax={if *activation_mode == ActivationMode::Counts { format!("{}", global_max) } else { "1".into() }}
                aria-valuenow={if *activation_mode == ActivationMode::Counts { format!("{:.3}", (*a_state)[i]) } else { if (*a_state)[i] > 0.0 { "1".into() } else { "0".into() } }}
                aria-valuetext={if *activation_mode == ActivationMode::Counts { format!("{:.3}", (*a_state)[i]) } else { if (*a_state)[i] > 0.0 { "active".into() } else { "inactive".into() } }}
                
                onclick={{
                    let sel = sel.clone(); let anchor = anchor.clone(); let cell_index = i;
                    Callback::from(move |e: MouseEvent| {
                        let ctrl = e.ctrl_key() || e.meta_key();
                        let shift = e.shift_key();
                        if shift {
                            let new_sel = if let Some(a) = *anchor { expand_selection(&(*sel), a, cell_index) } else { vec![cell_index] };
                            sel.set(new_sel);
                        } else if ctrl {
                            let mut v = (*sel).clone();
                            toggle_in_selection(&mut v, cell_index);
                            sel.set(v);
                            anchor.set(Some(cell_index));
                        } else {
                            sel.set(vec![cell_index]);
                            anchor.set(Some(cell_index));
                        }
                    })
                }}
            >
                <div class="row-between text-muted text-sm">
                    <span>{format!("#{}", idx1)}</span>
                    <span>{format!("prime={} ", prime)}</span>
                </div>
                <div class="row gap-2 mt-2 align-stretch">
                    <input aria-label={format!("Activation value {}", idx1)} type="text" value={val_display.clone()} disabled={*activation_mode == ActivationMode::Binary}
                        onkeydown={{
                            let activation_mode = activation_mode.clone(); let cell_index = i; let edit_state = edit_state.clone(); let a_state = a_state.clone(); let histories = cell_histories.clone(); let last_change = last_change.clone(); let refresh = refresh.clone(); Callback::from(move |ke: KeyboardEvent| {
                                if *activation_mode == ActivationMode::Counts && ke.key() == "Enter" {
                                    if let Ok(v) = (*edit_state)[cell_index].parse::<f32>() {
                                        if v.is_finite() && v >= 0.0 {
                                            let mut a = (*a_state).clone(); let prev = a[cell_index]; a[cell_index] = v; a_state.set(a.clone());
                                            crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                            let mut h = (*histories).clone(); if cell_index < h.len() { h[cell_index].push(prev); histories.set(h); }
                                            last_change.set(Some(ChangeKind::PerCell(cell_index))); refresh.emit(());
                                            ke.prevent_default();
                                        }
                                    }
                                }
                            })
                        }}
                        oninput={{
                        let edit_state = edit_state.clone(); let cell_index = i; Callback::from(move |e: InputEvent| {
                            let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                            let mut s = (*edit_state).clone(); s[cell_index] = input.value(); edit_state.set(s);
                        })
                    }} onblur={{
                        let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let cell_index=i; let histories = cell_histories.clone(); let last_change = last_change.clone(); Callback::from(move |_| {
                            if let Ok(v) = (*edit_state)[cell_index].parse::<f32>() {
                                if v.is_finite() && v >= 0.0 {
                                    let mut a = (*a_state).clone(); let prev = a[cell_index]; a[cell_index] = v; a_state.set(a.clone());
                                    crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                    let mut h = (*histories).clone(); if cell_index < h.len() { h[cell_index].push(prev); histories.set(h); }
                                    last_change.set(Some(ChangeKind::PerCell(cell_index)));
                                    refresh.emit(());
                                }
                            }
                        })
                    }} class="flex-1 minw-0" />
                    <div class="column gap-1">
                        <button aria-label={format!("Increase {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let cell_index=i; let histories = cell_histories.clone(); let last_change = last_change.clone(); Callback::from(move |_e: MouseEvent| {
                                let mut a = (*a_state).clone();
                                let prev = a[cell_index];
                                a[cell_index] = (a[cell_index] + 1.0).max(0.0);
                                a_state.set(a.clone());
                                let mut s = (*edit_state).clone(); s[cell_index] = format!("{:.3}", a[cell_index]); edit_state.set(s);
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                let mut h = (*histories).clone(); if cell_index < h.len() { h[cell_index].push(prev); histories.set(h); }
                                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                                refresh.emit(());
                            })
                        }}>{"+"}</button>
                        <button aria-label={format!("Decrease {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let edit_state = edit_state.clone(); let refresh = refresh.clone(); let cell_index=i; let histories = cell_histories.clone(); let last_change = last_change.clone(); Callback::from(move |_e: MouseEvent| {
                                let mut a = (*a_state).clone(); let prev = a[cell_index]; a[cell_index] = (a[cell_index] - 1.0).max(0.0); a_state.set(a.clone());
                                let mut s = (*edit_state).clone(); s[cell_index] = format!("{:.3}", a[cell_index]); edit_state.set(s);
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                let mut h = (*histories).clone(); if cell_index < h.len() { h[cell_index].push(prev); histories.set(h); }
                                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                                refresh.emit(());
                            })
                        }}>{"-"}</button>
                    </div>
                    <div class="column gap-1">
                        <button aria-pressed={if is_muted { "true" } else { "false" }} aria-label={format!("Mute {}", idx1)} onclick={{
                            let m_state = m_state.clone(); let refresh = refresh.clone(); let cell_index=i; Callback::from(move |_| {
                                let mut m = (*m_state).clone(); m[cell_index] = !m[cell_index]; m_state.set(m.clone());
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_MUTED, &m);
                                refresh.emit(());
                            })
                        }}>{ if is_muted { "Unmute" } else { "Mute" } }</button>
                        <button aria-label={format!("Clear {}", idx1)} onclick={{
                            let a_state = a_state.clone(); let refresh = refresh.clone(); let cell_index=i; let histories = cell_histories.clone(); let last_change = last_change.clone(); Callback::from(move |_| {
                                let mut a = (*a_state).clone(); let prev = a[cell_index]; a[cell_index] = 0.0; a_state.set(a.clone());
                                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                                let mut h = (*histories).clone(); if cell_index < h.len() { h[cell_index].push(prev); histories.set(h); }
                                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                                refresh.emit(());
                            })
                        }}>{"Clear"}</button>
                    </div>
                </div>
            </div>
        });
    }

    let toolbar = html! {
    <div class="toolbar mb-2">
            // Filters UI
            <div class="row gap-2 wrap align-end mb-1">
                <div class="column">
                    <label class="label-xs">{"Value min"}</label>
                    <input type="text" value={filters_state.value_min.map(|v| format!("{:.3}", v)).unwrap_or_default()}
                        onblur={{ let filters_state = filters_state.clone(); Callback::from(move |e: FocusEvent| {
                            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                            let raw = input.value();
                            let txt = raw.trim();
                            let mut f = (*filters_state).clone();
                            f.value_min = if txt.is_empty() { None } else { txt.parse::<f32>().ok() };
                            filters_state.set(f);
                        }) }} />
                </div>
                <div class="column">
                    <label class="label-xs">{"Value max"}</label>
                    <input type="text" value={filters_state.value_max.map(|v| format!("{:.3}", v)).unwrap_or_default()}
                        onblur={{ let filters_state = filters_state.clone(); Callback::from(move |e: FocusEvent| {
                            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                            let raw = input.value();
                            let txt = raw.trim();
                            let mut f = (*filters_state).clone();
                            f.value_max = if txt.is_empty() { None } else { txt.parse::<f32>().ok() };
                            filters_state.set(f);
                        }) }} />
                </div>
                <div class="column">
                    <label class="label-xs">{"Prime min"}</label>
                    <input type="text" value={filters_state.prime_min.map(|v| v.to_string()).unwrap_or_default()}
                        onblur={{ let filters_state = filters_state.clone(); Callback::from(move |e: FocusEvent| {
                            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                            let raw = input.value();
                            let txt = raw.trim();
                            let mut f = (*filters_state).clone();
                            f.prime_min = if txt.is_empty() { None } else { txt.parse::<u32>().ok() };
                            filters_state.set(f);
                        }) }} />
                </div>
                <div class="column">
                    <label class="label-xs">{"Prime max"}</label>
                    <input type="text" value={filters_state.prime_max.map(|v| v.to_string()).unwrap_or_default()}
                        onblur={{ let filters_state = filters_state.clone(); Callback::from(move |e: FocusEvent| {
                            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
                            let raw = input.value();
                            let txt = raw.trim();
                            let mut f = (*filters_state).clone();
                            f.prime_max = if txt.is_empty() { None } else { txt.parse::<u32>().ok() };
                            filters_state.set(f);
                        }) }} />
                </div>
                <button class="btn btn--ghost" onclick={{ let selection = selection.clone(); let visible_indices = visible_indices.clone(); Callback::from(move |_| {
                    selection.set((*visible_indices).clone());
                }) }}>{"Select Visible"}</button>
                <div role="radiogroup" aria-label="Activation mode" class="row gap-2 align-center">
                    <div role="radio"
                        aria-checked={if *activation_mode == ActivationMode::Counts { "true" } else { "false" }}
                        tabindex={if *activation_mode == ActivationMode::Counts { "0" } else { "-1" }}
                        class={format!("chip {}", if *activation_mode == ActivationMode::Counts { "chip--on" } else { "" })}
                        onclick={{ let activation_mode = activation_mode.clone(); Callback::from(move |_| activation_mode.set(ActivationMode::Counts)) }}
                    >{"Counts"}</div>
                    <div role="radio"
                        aria-checked={if *activation_mode == ActivationMode::Binary { "true" } else { "false" }}
                        tabindex={if *activation_mode == ActivationMode::Binary { "0" } else { "-1" }}
                        class={format!("chip {}", if *activation_mode == ActivationMode::Binary { "chip--on" } else { "" })}
                        onclick={{ let activation_mode = activation_mode.clone(); Callback::from(move |_| activation_mode.set(ActivationMode::Binary)) }}
                    >{"Binary"}</div>
                </div>
            </div>
            <button class="btn btn--ghost" onclick={{ let apply_batch = apply_batch.clone(); Callback::from(move |_| apply_batch.emit("activate")) }}>{"Activate"}</button>
            <button class="btn btn--ghost" onclick={{ let apply_batch = apply_batch.clone(); Callback::from(move |_| apply_batch.emit("deactivate")) }}>{"Deactivate"}</button>
            <button class="btn btn--ghost" onclick={{ let apply_batch = apply_batch.clone(); Callback::from(move |_| apply_batch.emit("toggle")) }}>{"Toggle"}</button>
            <button class="btn btn--ghost" onclick={{
                let apply_batch = apply_batch.clone();
                let toast_api = toast_api.clone();
                let undo_cb_for_action = do_batch_undo.clone();
                Callback::from(move |_| {
                    apply_batch.emit("to_binary");
                    if let Some(api) = toast_api.clone() {
                        let inner_undo = undo_cb_for_action.clone();
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: "Converted counts to binary (original counts lost)".to_string(),
                            action_label: Some("Undo"),
                            on_action: Some(Callback::from(move |_| inner_undo.emit(()))),
                            kind: Some(crate::components::toast::ToastKind::Warn),
                            duration_ms: None,
                        });
                    }
                })
            }}>{"Counts→Binary"}</button>
            <span class="flex-1"></span>
            <button class="btn" onclick={{ let last_change = last_change.clone(); let sel = selection.clone(); let do_batch_undo = do_batch_undo.clone(); let do_cell_undo = do_cell_undo.clone(); Callback::from(move |_| {
                match (*last_change).clone() {
                    Some(ChangeKind::Batch) => do_batch_undo.emit(()),
                    _ => { let v = (*sel).clone(); if v.len()==1 { do_cell_undo(v[0]); } else { do_batch_undo.emit(()); } }
                }
            }) }} disabled={(*undo_stack).is_empty() && !{ let v = (*selection).clone(); if v.len()==1 { let i=v[0]; let h = (*cell_histories).clone(); i < h.len() && h[i].can_undo() } else { false }}}>{"Undo"}</button>
            <button class="btn" onclick={{ let last_change = last_change.clone(); let sel = selection.clone(); let do_batch_redo = do_batch_redo.clone(); let do_cell_redo = do_cell_redo.clone(); Callback::from(move |_| {
                match (*last_change).clone() {
                    Some(ChangeKind::Batch) => do_batch_redo.emit(()),
                    _ => { let v = (*sel).clone(); if v.len()==1 { do_cell_redo(v[0]); } else { do_batch_redo.emit(()); } }
                }
            }) }} disabled={(*redo_stack).is_empty() && !{ let v = (*selection).clone(); if v.len()==1 { let i=v[0]; let h = (*cell_histories).clone(); i < h.len() && h[i].can_redo() } else { false }}}>{"Redo"}</button>
        </div>
    };

    // Spacer-based virtualization: top spacer, visible grid, bottom spacer
    let top_spacer_h = (row_start as f64 * EST_ROW_HEIGHT_PX).max(0.0);
    let bottom_spacer_h = ((total_rows_all.saturating_sub(row_end)) as f64 * EST_ROW_HEIGHT_PX).max(0.0);
    let visible_grid = html! { <div role="rowgroup" style={grid_css}>{ for cells.clone() }</div> };
    let cells_fragment = if virtualization_active {
        html! {
            <>
                <div style={format!("height:{}px;", top_spacer_h)} />
                {visible_grid}
                <div style={format!("height:{}px;", bottom_spacer_h)} />
            </>
        }
    } else {
        html! { <div role="rowgroup" style={grid_css}>{ for cells }</div> }
    };

    html! {
        <div role="region" tabindex={"0"} onkeydown={on_keydown}>
            <div id="aria-status-render" aria-live="polite" class="sr-only">{(*render_live).clone()}</div>
            <div id="aria-status-zoom" aria-live="polite" class="sr-only">{(*zoom_live).clone()}</div>
            {toolbar}
            <div ref={scroll_ref} onscroll={onscroll} role="grid" aria-rowcount={total_rows_all.to_string()} aria-busy={if *grid_busy { "true" } else { "false" }} class="scroll-viewport">
                {cells_fragment}
            </div>
            <div class="mt-1 text-sm text-muted">{format!("Visible cells: {} / {}{}", visible_indices.len(), curr_res, if virtualization_active { " (virtualized)" } else { "" })}</div>
            { if virtualization_active {
                let viewport_h_val = *viewport_h; // copy the f64 value before potential moves
                let stride_calc = page_stride(viewport_h_val, EST_ROW_HEIGHT_PX);
                html!{
                    <div class="mt-1 text-xs text-muted">
                        {format!("Rows: start={} end={} total={} | window={} | overscan={} | stride={} | focus_row={}", row_start, row_end, total_rows_all, row_end.saturating_sub(row_start), OVERSCAN_ROWS, stride_calc, (*focused_pos)/columns)}
                    </div>
                }
            } else { html!{} } }
        </div>
    }
}

#[cfg(test)]
#[allow(unnameable_test_items)] // TODO(Task: activations-presets-evolution) move tests to dedicated file
mod tests {
    use super::*;

    #[test]
    fn batchdiff_toggle_roundtrip() {
        // Start with alternating pattern
        let mut vals = vec![0.0, 1.0, 0.0, 1.0, 0.0];
        let idx = vec![0, 1, 2, 3, 4];
        // Apply toggle batch
        let prev = apply_change(&mut vals, &idx, &BatchChange::Toggle);
        // After toggle: 1,0,1,0,1
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 0.0, 1.0]);
        assert_eq!(prev, vec![0.0, 1.0, 0.0, 1.0, 0.0]);
        // Simulate undo using prev
        for (k, &i) in idx.iter().enumerate() {
            vals[i] = prev[k];
        }
        assert_eq!(vals, vec![0.0, 1.0, 0.0, 1.0, 0.0]);
        // Redo toggle semantics: re-toggle each
        let _redo_prev = apply_change(&mut vals, &idx, &BatchChange::Toggle);
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn multi_batch_undo_redo_sequence() {
        // Simulate three batches then undo twice and redo twice.
        let mut vals = vec![0.0; 6];
        let mut undo: Vec<BatchDiff> = Vec::new();
        let mut redo: Vec<BatchDiff> = Vec::new();

        // Batch 1: Activate indices 0,1
        let idx1 = vec![0, 1];
        let prev1 = apply_change(&mut vals, &idx1, &BatchChange::Set(1.0));
        undo.push(BatchDiff { indices: idx1.clone(), prev_values: prev1, change: BatchChange::Set(1.0) });
        assert_eq!(vals, vec![1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);

        // Batch 2: Toggle indices 1,2,3
        let idx2 = vec![1, 2, 3];
        let prev2 = apply_change(&mut vals, &idx2, &BatchChange::Toggle);
        undo.push(BatchDiff { indices: idx2.clone(), prev_values: prev2, change: BatchChange::Toggle });
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 1.0, 0.0, 0.0]);

        // Batch 3: Deactivate indices 3,4,5
        let idx3 = vec![3, 4, 5];
        let prev3 = apply_change(&mut vals, &idx3, &BatchChange::Set(0.0));
        undo.push(BatchDiff { indices: idx3.clone(), prev_values: prev3, change: BatchChange::Set(0.0) });
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 0.0, 0.0, 0.0]);

        // Undo 1 (Batch 3)
        if let Some(diff) = undo.pop() {
            let mut next_prev = Vec::with_capacity(diff.indices.len());
            for &i in &diff.indices {
                next_prev.push(vals[i]);
            }
            for (k, &i) in diff.indices.iter().enumerate() {
                vals[i] = diff.prev_values[k];
            }
            redo.push(BatchDiff { indices: diff.indices.clone(), prev_values: next_prev, change: diff.change });
        }
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 1.0, 0.0, 0.0]);

        // Undo 2 (Batch 2 – toggle revert)
        if let Some(diff) = undo.pop() {
            let mut next_prev = Vec::with_capacity(diff.indices.len());
            for &i in &diff.indices {
                next_prev.push(vals[i]);
            }
            for (k, &i) in diff.indices.iter().enumerate() {
                vals[i] = diff.prev_values[k];
            }
            redo.push(BatchDiff { indices: diff.indices.clone(), prev_values: next_prev, change: diff.change });
        }
        assert_eq!(vals, vec![1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);

        // Redo 1 (reapply Batch 2 toggle)
        if let Some(diff) = redo.pop() {
            let mut prev_now = Vec::with_capacity(diff.indices.len());
            for &i in &diff.indices {
                prev_now.push(vals[i]);
            }
            let _ = apply_change(&mut vals, &diff.indices, &diff.change);
            undo.push(BatchDiff { indices: diff.indices.clone(), prev_values: prev_now, change: diff.change });
        }
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 1.0, 0.0, 0.0]);

        // Redo 2 (reapply Batch 3 deactivate)
        if let Some(diff) = redo.pop() {
            let mut prev_now = Vec::with_capacity(diff.indices.len());
            for &i in &diff.indices {
                prev_now.push(vals[i]);
            }
            let _ = apply_change(&mut vals, &diff.indices, &diff.change);
            undo.push(BatchDiff { indices: diff.indices.clone(), prev_values: prev_now, change: diff.change });
        }
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    }
    #[test]
    fn selection_expand_basic() {
        let cur = vec![2];
        let r = expand_selection(&cur, 2, 5);
        assert_eq!(r, vec![2, 3, 4, 5]);
        let r2 = expand_selection(&cur, 5, 2);
        assert_eq!(r2, vec![2, 3, 4, 5]);
    }

    #[test]
    fn toggle_in_selection_adds_and_removes() {
        let mut cur = vec![];
        toggle_in_selection(&mut cur, 3);
        assert_eq!(cur, vec![3]);
        toggle_in_selection(&mut cur, 1);
        assert_eq!(cur, vec![1, 3]);
        toggle_in_selection(&mut cur, 3);
        assert_eq!(cur, vec![1]);
    }

    #[test]
    fn batch_apply_activate_and_undo_values() {
        let mut vals = vec![0.0, 0.0, 1.0, 0.0];
        let idx = vec![0, 2, 3];
        let prev = apply_change(&mut vals, &idx, &BatchChange::Set(1.0));
        assert_eq!(prev, vec![0.0, 1.0, 0.0]);
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 1.0]);
        // undo by restoring prev values
        for (k, &i) in idx.iter().enumerate() {
            vals[i] = prev[k];
        }
        assert_eq!(vals, vec![0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn batch_toggle_produces_expected_pattern() {
        let mut vals = vec![0.0, 1.0, 0.0, 1.0];
        let idx = vec![1, 2];
        let prev = apply_change(&mut vals, &idx, &BatchChange::Toggle);
        assert_eq!(prev, vec![1.0, 0.0]);
        assert_eq!(vals, vec![0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn to_binary_skips_muted_cells() {
        // Simulate transform on indices including a muted cell
        let mut vals = vec![0.5, 2.0, 3.0, 0.0];
        let muted = vec![false, true, false, false];
        let indices = vec![0, 1, 2, 3];
        // Expected: cell 1 (muted) unchanged (2.0), others mapped non-zero->1, zero->0
        let mut working = vals.clone();
        let effective: Vec<usize> = indices.iter().copied().filter(|&i| !muted[i]).collect();
        let prev = apply_change(&mut working, &effective, &BatchChange::ToBinary);
        assert_eq!(prev, vec![0.5, 3.0, 0.0]); // previous values for indices 0,2,3 (muted skipped)
        assert_eq!(working, vec![1.0, 2.0, 1.0, 0.0]);
    }

    #[test]
    fn undo_redo_stack_transitions_for_activate() {
        // Simulate component behavior for undo/redo using BatchDiff semantics
        let mut vals = vec![0.0, 0.0, 0.0, 0.0];
        let idx = vec![0, 3];
        // Apply op: Activate
        let prev = apply_change(&mut vals, &idx, &BatchChange::Set(1.0));
        let diff = BatchDiff { indices: idx.clone(), prev_values: prev, change: BatchChange::Set(1.0) };
        assert_eq!(vals, vec![1.0, 0.0, 0.0, 1.0]);
        // Undo
        let mut next_prev: Vec<f32> = Vec::with_capacity(diff.indices.len());
        for &i in &diff.indices {
            next_prev.push(vals[i]);
        }
        for (k, &i) in diff.indices.iter().enumerate() {
            vals[i] = diff.prev_values[k];
        }
        assert_eq!(vals, vec![0.0, 0.0, 0.0, 0.0]);
        // Redo (apply to_value)
        let _ = apply_change(&mut vals, &idx, &BatchChange::Set(1.0));
        assert_eq!(vals, vec![1.0, 0.0, 0.0, 1.0]);
        // next_prev captured the redo's undo baseline
        assert_eq!(next_prev, vec![1.0, 1.0]);
    }

    #[test]
    fn undo_redo_stack_transitions_for_toggle() {
        // Start with mixed values to exercise toggle
        let mut vals = vec![1.0, 0.0, 1.0, 0.0];
        let idx = vec![1, 2];
        // Apply Toggle
        let prev = apply_change(&mut vals, &idx, &BatchChange::Toggle);
        let diff = BatchDiff { indices: idx.clone(), prev_values: prev, change: BatchChange::Toggle };
        assert_eq!(vals, vec![1.0, 1.0, 0.0, 0.0]);
        // Undo (restore previous)
        let mut next_prev: Vec<f32> = Vec::with_capacity(diff.indices.len());
        for &i in &diff.indices {
            next_prev.push(vals[i]);
        }
        for (k, &i) in diff.indices.iter().enumerate() {
            vals[i] = diff.prev_values[k];
        }
        assert_eq!(vals, vec![1.0, 0.0, 1.0, 0.0]);
        // Redo for toggle: flip again
        let _ = apply_change(&mut vals, &idx, &BatchChange::Toggle);
        assert_eq!(vals, vec![1.0, 1.0, 0.0, 0.0]);
        assert_eq!(next_prev, vec![1.0, 0.0]);
    }

    #[test]
    fn cell_history_push_and_undo_redo_cycle() {
        let mut h = CellHistory::default();
        for i in 0..5 {
            h.push(i as f32);
        }
        assert_eq!(h.undo.len(), 5);
        // Undo returns last (4)
        let r = h.undo(99.0).unwrap();
        assert_eq!(r, 4.0);
        // Redo restores 99.0 replaced with previous undo
        let redo_val = h.redo(0.0).unwrap();
        assert_eq!(redo_val, 99.0);
    }

    #[test]
    fn cell_history_cap_eviction() {
        let mut h = CellHistory::default();
        for i in 0..CellHistory::CAP + 5 {
            h.push(i as f32);
        }
        assert_eq!(h.undo.len(), CellHistory::CAP);
        // Oldest should be 5.0 after eviction of first 5
        assert_eq!(h.undo[0], 5.0);
    }
}
