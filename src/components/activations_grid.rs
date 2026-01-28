use yew::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{KeyboardEvent, HtmlInputElement};
use crate::primes::primes_prefix;
use crate::filters::{FilterState, compute_visible_indices, shrink_selection};
// Removed scroll virtualization; no need for total_rows helper.
use super::activations_grid_helpers::build_card_classes;
use super::activation_card::ActivationCard;
use crate::activation_layout::{format_weight, classify_state, ActivationState};
use crate::formatting::format_compact_f32;

#[inline]
fn inclusive_range(anchor: usize, to: usize) -> Vec<usize> {
    let (a, b) = if anchor <= to { (anchor, to) } else { (to, anchor) };
    (a..=b).collect()
}

// Visual state classification for a cell value + muted flag.
// Logic restored after a prior merge conflict to ensure expected behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellVisualState {
    Muted,
    NonZero,
    Zero,
}

impl CellVisualState {
    fn css_class(&self) -> &'static str {
        match self {
            CellVisualState::Muted => "cell--muted",
            CellVisualState::NonZero => "cell--active",
            CellVisualState::Zero => "cell--inactive",
        }
    }
}

#[inline]
fn derive_state(val: f32, muted: bool) -> CellVisualState {
    if muted {
        return CellVisualState::Muted;
    }
    if val != 0.0 {
        return CellVisualState::NonZero;
    }
    CellVisualState::Zero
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
    PerCell(usize),
    None,
}

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>,
    pub activations_edit: UseStateHandle<Vec<String>>,
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_change: Callback<()>,
    #[prop_or_default]
    pub reset_token: Option<u64>,
}
#[function_component(ActivationsGrid)]
pub fn activations_grid(props: &Props) -> Html {
    let props = props.clone();
    // Debug render guard dropped after stabilizing effects; keep code path simple.
    // Derive effective resolution from activations length to ensure values/primes parity
    let curr_res = (*props.activations).len() as u32;
    {
        let logged = use_mut_ref(|| false);
        if !*logged.borrow() {
            crate::log(&format!("ActivationsGrid: mount with len={} (props.res={}?)", curr_res, *props.resolution));
            *logged.borrow_mut() = true;
        }
    }
    let primes = primes_prefix(curr_res as usize);
    // Layout updated: 2 columns x 3 rows (page size 6). Inline style retained for now; TODO migrate to class.
    let grid_css = "display:grid; grid-template-columns: repeat(2, minmax(160px, 1fr)); gap:10px;";
    let mut cells: Vec<Html> = Vec::new();

    // Selection & history state (component-local, ephemeral)
    let selection = use_state(|| Vec::<usize>::new());
    // Focus is independent of selection for accessibility & navigation.
    let focused_pos = use_state(|| None::<usize>); // index into visible_indices, not underlying prime index.
    let last_anchor = use_state(|| None::<usize>);
    // Removed batch undo/redo stacks; per-cell histories only.
    let last_change = use_state(|| None::<ChangeKind>);
    let cell_histories = use_state(|| vec![CellHistory::default(); curr_res as usize]);
    // Clear undo/redo stacks and per-cell histories whenever reset_token changes
    {
        let cell_histories = cell_histories.clone();
        let res = curr_res;
        let token = props.reset_token.unwrap_or(0);
        use_effect_with(token, move |_| {
            // Batch stacks removed; nothing to clear beyond histories.
            cell_histories.set(vec![CellHistory::default(); res as usize]);
            || ()
        });
    }
    // Access global toast API (if host mounted)
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let _toast_api_counts_to_binary = toast_api.clone(); // placeholder retained for future per-cell toasts
                                                         // Filters & mode state
    let filters_state = use_state(FilterState::default);

    // Visible indices computed from filters; recompute when activations or filters change.
    let visible_indices = {
        let activations = (*props.activations).clone();
        let f = (*filters_state).clone();
        // Borrow primes directly (Vec<u32>) — cloning would allocate unnecessarily.
        use_memo((activations, primes.clone(), f), move |(acts, prs, fref)| compute_visible_indices(&acts[..], &prs[..], fref))
    };
    crate::log(&format!("ActivationsGrid: visible_indices={} (values={}, primes={})", (*visible_indices).len(), (*props.activations).len(), primes.len()));

    // Clamp focused_pos when visible set shrinks (but do not force focus when none is set).
    {
        let focused_pos = focused_pos.clone();
        let visible_indices = visible_indices.clone();
        use_effect_with((*visible_indices).clone(), move |vis: &Vec<usize>| {
            if let Some(mut pos) = *focused_pos {
                if vis.is_empty() {
                    focused_pos.set(None);
                } else {
                    if pos >= vis.len() {
                        pos = vis.len() - 1;
                    }
                    if Some(pos) != *focused_pos {
                        focused_pos.set(Some(pos));
                    }
                }
            }
            || ()
        });
    }

    // Paging mode (replaces scroll-based virtualization). Always-on for simplicity.
    let scroll_ref = use_node_ref();
    let rows_per_page: usize = 3; // Task 56: 3 rows per page
    let page = use_state(|| 0usize);

    // Compute page-based window and subset (memoized)
    let page_size = 6usize; // 2 cols × 3 rows
    let window_subset = {
        let vis = (*visible_indices).clone();
        let page = *page;
        use_memo((vis.clone(), page), move |(vis_local, page_idx)| {
            let start = page_idx.saturating_mul(page_size);
            let end = (start + page_size).min(vis_local.len());
            vis_local[start..end].to_vec()
        })
    };
    let total_pages = {
        let vis = (*visible_indices).len();
        if vis == 0 {
            1
        } else {
            (vis + page_size - 1) / page_size
        }
    };

    // Helper to scroll a focused cell into view: no-op in paging mode.
    let scroll_into_view = Callback::from(|_pos: usize| {});

    // Effect: when page changes or visible set changes, clamp focused_pos to current page start
    {
        let focused_pos = focused_pos.clone();
        let visible_indices = visible_indices.clone();
        let page = page.clone();
        use_effect_with((*page, (*visible_indices).len()), move |(p, vis_len)| {
            if let Some(_) = *focused_pos {
                let start = p.saturating_mul(6);
                let max_pos = vis_len.saturating_sub(1);
                let new_pos = if *vis_len == 0 { None } else { Some(start.min(max_pos)) };
                if new_pos != *focused_pos {
                    focused_pos.set(new_pos);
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

    // Batch operations removed.

    // Batch undo/redo callbacks (internal)
    // Batch undo/redo removed; only per-cell histories remain.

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
                    s[i] = format_weight(a[i] as f64);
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
        // Poll orchestrator service snapshot to drive aria-busy and render announcements
        let render_live = render_live.clone();
        let grid_busy = grid_busy.clone();
        let svc = crate::render_orchestrator::use_render_orchestrator();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                if let Some(s) = svc.as_ref() {
                    let m = s.snapshot().metrics;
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
    let on_keydown = {
        let last_change = last_change.clone();
        let sel = selection.clone();
        let do_cell_undo = do_cell_undo.clone();
        let do_cell_redo = do_cell_redo.clone();
        let focused_pos = focused_pos.clone();
        let visible_indices = visible_indices.clone();
        let scroll_into_view = scroll_into_view.clone();
        let zoom_live = zoom_live.clone();
        let page_handle = page.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            let ctrl = e.ctrl_key() || e.meta_key();
            let shift = e.shift_key();
            match (ctrl, shift, key.as_str()) {
                (true, false, "z") | (true, false, "Z") => {
                    e.prevent_default();
                    let sel_vec = (*sel).clone();
                    if sel_vec.len() == 1 {
                        do_cell_undo(sel_vec[0]);
                    }
                }
                (true, true, "z") | (true, true, "Z") | (true, false, "y") | (true, false, "Y") => {
                    e.prevent_default();
                    let sel_vec = (*sel).clone();
                    if sel_vec.len() == 1 {
                        do_cell_redo(sel_vec[0]);
                    }
                }
                (false, false, "+") | (false, false, "=") => {
                    e.prevent_default(); /* inc handled at input level */
                }
                (false, false, "-") => {
                    e.prevent_default(); /* dec handled at input level */
                }
                (false, false, " ") => { /* space: no-op */ }
                // Navigation keys
                (false, false, "ArrowRight") => {
                    let current = (*focused_pos).unwrap_or(0);
                    if current + 1 < visible_indices.len() {
                        let next = current + 1;
                        focused_pos.set(Some(next));
                        scroll_into_view.emit(next);
                    } else if (*focused_pos).is_none() && !visible_indices.is_empty() {
                        focused_pos.set(Some(0));
                        scroll_into_view.emit(0);
                    }
                }
                (false, false, "ArrowLeft") => {
                    let current = (*focused_pos).unwrap_or(0);
                    if current >= 1 {
                        let next = current - 1;
                        focused_pos.set(Some(next));
                        scroll_into_view.emit(next);
                    } else if (*focused_pos).is_none() && !visible_indices.is_empty() {
                        focused_pos.set(Some(0));
                        scroll_into_view.emit(0);
                    }
                }
                (false, false, "ArrowDown") => {
                    let cols = 6usize;
                    let current = (*focused_pos).unwrap_or(0);
                    let new_pos = current + cols;
                    if new_pos < visible_indices.len() {
                        focused_pos.set(Some(new_pos));
                        scroll_into_view.emit(new_pos);
                    } else if (*focused_pos).is_none() && !visible_indices.is_empty() {
                        focused_pos.set(Some(0));
                        scroll_into_view.emit(0);
                    }
                }
                (false, false, "ArrowUp") => {
                    let cols = 6usize;
                    let current = (*focused_pos).unwrap_or(0);
                    if current >= cols {
                        let new_pos = current - cols;
                        focused_pos.set(Some(new_pos));
                        scroll_into_view.emit(new_pos);
                    } else if (*focused_pos).is_none() && !visible_indices.is_empty() {
                        focused_pos.set(Some(0));
                        scroll_into_view.emit(0);
                    }
                }
                (false, false, "Home") => {
                    if !visible_indices.is_empty() {
                        focused_pos.set(Some(0));
                        scroll_into_view.emit(0);
                        zoom_live.set("First cell".to_string());
                    }
                }
                (false, false, "End") => {
                    if !visible_indices.is_empty() {
                        let last = visible_indices.len() - 1;
                        focused_pos.set(Some(last));
                        scroll_into_view.emit(last);
                        zoom_live.set("Last cell".to_string());
                    }
                }
                (false, false, "PageDown") => {
                    // Next page
                    let vis_len = visible_indices.len();
                    let max_page = if vis_len == 0 { 0 } else { (vis_len - 1) / page_size };
                    if *page_handle < max_page {
                        page_handle.set(*page_handle + 1);
                    }
                    let start = (*page_handle).min(max_page) * page_size;
                    let new_pos = if vis_len == 0 { None } else { Some(start.min(vis_len.saturating_sub(1))) };
                    focused_pos.set(new_pos);
                    if vis_len > 0 {
                        zoom_live.set(format!("Page {} of {}", (*page_handle).min(max_page) + 1, (vis_len + page_size - 1) / page_size));
                    }
                }
                (false, false, "PageUp") => {
                    // Previous page
                    let vis_len = visible_indices.len();
                    let max_page = if vis_len == 0 { 0 } else { (vis_len - 1) / page_size };
                    if *page_handle > 0 {
                        page_handle.set(*page_handle - 1);
                    }
                    let start = (*page_handle).saturating_mul(page_size);
                    let new_pos = if vis_len == 0 { None } else { Some(start.min(vis_len.saturating_sub(1))) };
                    focused_pos.set(new_pos);
                    if vis_len > 0 {
                        zoom_live.set(format!("Page {} of {}", (*page_handle) + 1, (vis_len + page_size - 1) / page_size));
                    }
                }
                (true, false, "Home") => {
                    // Jump to first page
                    if *page_handle != 0 {
                        page_handle.set(0);
                    }
                    focused_pos.set(if visible_indices.is_empty() { None } else { Some(0) });
                    zoom_live.set("First page".to_string());
                }
                (true, false, "End") => {
                    // Jump to last page
                    let vis_len = visible_indices.len();
                    let max_page = if vis_len == 0 { 0 } else { (vis_len - 1) / page_size };
                    if *page_handle != max_page {
                        page_handle.set(max_page);
                    }
                    if !visible_indices.is_empty() {
                        let last = vis_len - 1;
                        focused_pos.set(Some(last));
                        zoom_live.set("Last page".to_string());
                    } else {
                        focused_pos.set(None);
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

    // Decide which indices to render (page subset)
    let render_indices: Vec<usize> = (*window_subset).clone();
    let virtualization_active = false; // paging disables scroll virtualization
    let columns = 2usize; // Task 56: 2 columns per row (3 rows => 6 cells/page)
                          // total_rows_all computed above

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
        let is_focused = matches!(*focused_pos, Some(pos) if pos < (*visible_indices).len() && (*visible_indices)[pos] == i);
        let state = derive_state((*a_state)[i], is_muted);
        let classes = build_card_classes(state.css_class(), is_selected, is_focused);
        // Compute row & col for ARIA indices
        let pos_in_visible = (*visible_indices).iter().position(|&v| v == i).unwrap_or(0);
        let row_index = pos_in_visible / columns; // zero-based internal
        let col_index = pos_in_visible % columns;
        let is_tabstop = is_focused || (*focused_pos).is_none() && pos_in_visible == 0;
        let aria_rowindex = (row_index + 1).to_string(); // 1-based for ARIA
        let aria_colindex = (col_index + 1).to_string();

        // Event closures (unchanged behavior)
        let onclick_cell = {
            let sel = sel.clone();
            let anchor = anchor.clone();
            let cell_index = i;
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
        };
        let on_keydown_input = {
            let cell_index = i;
            let edit_state = edit_state.clone();
            let a_state = a_state.clone();
            let histories = cell_histories.clone();
            let last_change = last_change.clone();
            let refresh = refresh.clone();
            Callback::from(move |ke: KeyboardEvent| {
                if ke.key() == "Enter" {
                    if let Ok(mut v) = (*edit_state)[cell_index].parse::<f32>() {
                        if v.is_finite() {
                            v = v.max(0.0).round();
                            let mut a = (*a_state).clone();
                            let prev = a[cell_index];
                            a[cell_index] = v;
                            a_state.set(a.clone());
                            crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                            let mut h = (*histories).clone();
                            if cell_index < h.len() {
                                h[cell_index].push(prev);
                                histories.set(h);
                            }
                            let mut s = (*edit_state).clone();
                            s[cell_index] = format!("{}", v as u32);
                            edit_state.set(s);
                            last_change.set(Some(ChangeKind::PerCell(cell_index)));
                            refresh.emit(());
                            ke.prevent_default();
                        }
                    }
                }
            })
        };
        let on_input_change = {
            let edit_state = edit_state.clone();
            let cell_index = i;
            let refresh = refresh.clone();
            Callback::from(move |e: InputEvent| {
                let input = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
                let mut s = (*edit_state).clone();
                s[cell_index] = input.value();
                edit_state.set(s);
                // Inform host that input changed (can debounce downstream)
                refresh.emit(());
            })
        };
        let on_input_blur = {
            let a_state = a_state.clone();
            let edit_state = edit_state.clone();
            let refresh = refresh.clone();
            let cell_index = i;
            let histories = cell_histories.clone();
            let last_change = last_change.clone();
            Callback::from(move |_| {
                if let Ok(mut v) = (*edit_state)[cell_index].parse::<f32>() {
                    if v.is_finite() {
                        v = v.max(0.0).round();
                        let mut a = (*a_state).clone();
                        let prev = a[cell_index];
                        a[cell_index] = v;
                        a_state.set(a.clone());
                        crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                        let mut h = (*histories).clone();
                        if cell_index < h.len() {
                            h[cell_index].push(prev);
                            histories.set(h);
                        }
                        let mut s = (*edit_state).clone();
                        s[cell_index] = format!("{}", v as u32);
                        edit_state.set(s);
                        last_change.set(Some(ChangeKind::PerCell(cell_index)));
                        refresh.emit(());
                    }
                }
            })
        };
        let on_inc = {
            let a_state = a_state.clone();
            let edit_state = edit_state.clone();
            let refresh = refresh.clone();
            let cell_index = i;
            let histories = cell_histories.clone();
            let last_change = last_change.clone();
            Callback::from(move |_e: MouseEvent| {
                let mut a = (*a_state).clone();
                let prev = a[cell_index];
                a[cell_index] = (a[cell_index] + 1.0).max(0.0).round();
                a_state.set(a.clone());
                let mut s = (*edit_state).clone();
                s[cell_index] = format!("{}", a[cell_index] as u32);
                edit_state.set(s);
                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                let mut h = (*histories).clone();
                if cell_index < h.len() {
                    h[cell_index].push(prev);
                    histories.set(h);
                }
                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                refresh.emit(());
            })
        };
        let on_dec = {
            let a_state = a_state.clone();
            let edit_state = edit_state.clone();
            let refresh = refresh.clone();
            let cell_index = i;
            let histories = cell_histories.clone();
            let last_change = last_change.clone();
            Callback::from(move |_e: MouseEvent| {
                let mut a = (*a_state).clone();
                let prev = a[cell_index];
                a[cell_index] = (a[cell_index] - 1.0).max(0.0).round();
                a_state.set(a.clone());
                let mut s = (*edit_state).clone();
                s[cell_index] = format!("{}", a[cell_index] as u32);
                edit_state.set(s);
                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_VALUES, &a);
                let mut h = (*histories).clone();
                if cell_index < h.len() {
                    h[cell_index].push(prev);
                    histories.set(h);
                }
                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                refresh.emit(());
            })
        };
        let on_mute = {
            let m_state = m_state.clone();
            let refresh = refresh.clone();
            let last_change = last_change.clone();
            let cell_index = i;
            Callback::from(move |_| {
                let mut m = (*m_state).clone();
                m[cell_index] = !m[cell_index];
                m_state.set(m.clone());
                crate::persistence::set_json(crate::persistence::keys::ACTIVATIONS_MUTED, &m);
                last_change.set(Some(ChangeKind::PerCell(cell_index)));
                refresh.emit(());
            })
        };
        cells.push(html! {
            <ActivationCard
                id={AttrValue::from(format!("cell-{}", i))}
                role={AttrValue::from("spinbutton")}
                class={AttrValue::from(classes)}
                tabindex={AttrValue::from(if is_tabstop { "0" } else { "-1" })}
                aria_label={AttrValue::from(format!("Prime {} index {} value {}{}{}", prime, idx1, format!("{}", (*a_state)[i] as u32),
                    if is_muted { ", muted" } else { "" }, if is_selected { ", selected" } else { "" }))}
                aria_rowindex={AttrValue::from(aria_rowindex)}
                aria_colindex={AttrValue::from(aria_colindex)}
                aria_selected={AttrValue::from(if is_selected { "true" } else { "false" })}
                aria_checked={AttrValue::from("false")}
                aria_valuemin={AttrValue::from("0")}
                aria_valuemax={AttrValue::from("12")}
                aria_valuenow={AttrValue::from(format!("{}", (*a_state)[i] as u32))}
                aria_valuetext={AttrValue::from(format!("{}", (*a_state)[i] as u32))}
                header_index={idx1}
                prime={prime}
                value_display={AttrValue::from(format!("{}", (*a_state)[i] as u32))}
                input_disabled={false}
                is_muted={is_muted}
                on_click={onclick_cell}
                on_keydown={on_keydown_input}
                on_input={on_input_change}
                on_blur={on_input_blur}
                on_inc={on_inc}
                on_dec={on_dec}
                on_mute={on_mute}
            />
        });
    }
    // Pager controls (Prev/Next and page input)
    let current_page_1based = (*page).min(total_pages.saturating_sub(1)) + 1;
    let on_page_input_blur = {
        let page = page.clone();
        Callback::from(move |e: FocusEvent| {
            let input = e.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
            let raw = input.value();
            let txt = raw.trim();
            if let Ok(mut p) = txt.parse::<usize>() {
                if p == 0 {
                    p = 1;
                }
                let zero_based = p.saturating_sub(1).min(total_pages.saturating_sub(1));
                page.set(zero_based);
            }
        })
    };
    let toolbar = html! {
    <div class="toolbar mb-2">
            <div class="row gap-2 wrap align-end mb-1">
                <></>
                <crate::components::activation_pager::ActivationPager
                    current_page_label={format!("Page {} of {}", current_page_1based, total_pages)}
                    current_page_value={current_page_1based.to_string()}
                    on_prev={{ let page = page.clone(); Callback::from(move |_| { if *page > 0 { page.set(*page - 1); } }) }}
                    on_next={{ let page = page.clone(); Callback::from(move |_| { let max = total_pages.saturating_sub(1); if *page < max { page.set(*page + 1); } }) }}
                    on_page_input_blur={on_page_input_blur}
                />
            </div>
            <span class="flex-1"></span>
            <crate::components::undo_redo_controls::UndoRedoControls
                can_undo={{ let sel = selection.clone(); let h = (*cell_histories).clone(); sel.len()==1 && { let i=sel[0]; i < h.len() && h[i].can_undo() } }}
                can_redo={{ let sel = selection.clone(); let h = (*cell_histories).clone(); sel.len()==1 && { let i=sel[0]; i < h.len() && h[i].can_redo() } }}
                on_undo={{ let sel = selection.clone(); let do_cell_undo = do_cell_undo.clone(); Callback::from(move |_| { let v = (*sel).clone(); if v.len()==1 { do_cell_undo(v[0]); } }) }}
                on_redo={{ let sel = selection.clone(); let do_cell_redo = do_cell_redo.clone(); Callback::from(move |_| { let v = (*sel).clone(); if v.len()==1 { do_cell_redo(v[0]); } }) }}
            />
        </div>
    };

    // Paging: no spacers; render only current page subset
    let cells_fragment = html! { { for cells } };

    let out = html! {
        <div class="activations-grid-card" role="region" tabindex={"0"} onkeydown={on_keydown}>
            <div class="activations-grid-header">{"Activations"}</div>
            <details class="activations-grid-help">
                <summary>{"How Activations Work"}</summary>
                <ul class="activations-help-points">
                    <li>{"Each coefficient targets its prime number directly (index = position, prime = numeric)."}</li>
                    <li>{"Nonzero values highlight the cell; muted state desaturates the card."}</li>
                    <li>{"Use the inline ± controls to adjust, or click the value to type a new number (clamped to range)."}</li>
                    <li>{"Mute via the speaker toggle; muting does not clear the numeric value."}</li>
                    <li>{"Pager arrows ⬅️ ➡️ move pages; type a page number and blur to jump."}</li>
                </ul>
            </details>
            <div id="aria-status-render" aria-live="polite" class="sr-only">{(*render_live).clone()}</div>
            <div id="aria-status-zoom" aria-live="polite" class="sr-only">{(*zoom_live).clone()}</div>
            {toolbar}
            <crate::components::activation_grid_viewport::ActivationGridViewport aria_rowcount={visible_indices.len().to_string()} style={grid_css}>
                {cells_fragment}
            </crate::components::activation_grid_viewport::ActivationGridViewport>

        </div>
    };
    crate::log("ActivationsGrid: render complete");
    out
}

#[cfg(test)]
#[allow(unnameable_test_items)] // TODO: move tests to dedicated file
mod tests {
    use super::*;
    #[test]
    fn selection_expand_basic() {
        let cur = vec![2];
        let r = expand_selection(&cur, 2, 5);
        assert_eq!(r, vec![2, 3, 4, 5]);
        let r2 = expand_selection(&cur, 5, 2);
        assert_eq!(r2, vec![2, 3, 4, 5]);
    }

    #[test]
    fn toggle_in_selection_sequence() {
        let mut cur = vec![];
        toggle_in_selection(&mut cur, 3);
        assert_eq!(cur, vec![3]);
        toggle_in_selection(&mut cur, 1);
        assert_eq!(cur, vec![1, 3]);
        toggle_in_selection(&mut cur, 3);
        assert_eq!(cur, vec![1]);
    }

    #[test]
    fn cell_history_basic_undo_redo() {
        let mut h = CellHistory::default();
        h.push(10.0);
        h.push(20.0);
        assert!(h.can_undo());
        let prev = h.undo(30.0).unwrap();
        assert_eq!(prev, 20.0);
        assert!(h.can_redo());
        let redo_val = h.redo(99.0).unwrap();
        assert_eq!(redo_val, 30.0);
    }
}
