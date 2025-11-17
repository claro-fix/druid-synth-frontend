use web_sys::KeyboardEvent;
use wasm_bindgen::JsCast;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shortcut {
    RenderNow,
    Save,
    Discard,
    ClearSelection,
    ToggleShowRecent,
    HistoryPrev,
    HistoryNext,
    Region(u8), // 1..=4
}

fn typing_target(e: &KeyboardEvent) -> bool {
    let tag = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).map(|el| el.tag_name().to_uppercase()).unwrap_or_default();
    if tag == "INPUT" || tag == "TEXTAREA" {
        return true;
    }
    // contenteditable
    if let Some(el) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
        if let Some(v) = el.get_attribute("contenteditable") {
            if v != "false" {
                return true;
            }
        }
    }
    false
}

pub fn parse_shortcut(e: &KeyboardEvent) -> Option<Shortcut> {
    if typing_target(e) {
        return None;
    }
    let key = e.key();
    let ctrl = e.ctrl_key();
    let meta = e.meta_key();
    let alt = e.alt_key();
    let shift = e.shift_key();
    // Cross-platform: treat Cmd (macOS meta) and Ctrl (Win/Linux) as equivalent "command-like" modifier.
    let cmd_like = ctrl || meta;

    // Region jumps Alt+1..4
    if alt && !ctrl && !meta {
        if let Some(d) = key.chars().next() {
            if d >= '1' && d <= '4' {
                return Some(Shortcut::Region((d as u8) - b'0'));
            }
        }
        if key == "[" {
            return Some(Shortcut::HistoryPrev);
        }
        if key == "]" {
            return Some(Shortcut::HistoryNext);
        }
    }

    if cmd_like && !alt && !shift {
        match key.as_str() {
            "Enter" => return Some(Shortcut::RenderNow),
            "s" | "S" => return Some(Shortcut::Save),
            _ => {}
        }
    }

    if cmd_like && shift && !alt && (key == "R" || key == "r") {
        return Some(Shortcut::ToggleShowRecent);
    }

    if key == "Escape" {
        // Plain Escape: clear selection; Cmd/Ctrl+Escape => discard
        if cmd_like {
            return Some(Shortcut::Discard);
        } else {
            return Some(Shortcut::ClearSelection);
        }
    }
    None
}
