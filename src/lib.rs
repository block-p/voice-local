#![forbid(unsafe_code)]
use std::cell::RefCell;
mod features;
mod notes;
#[cfg(feature = "ui")]
mod ui;
use notes::{Kind, Mode, Notes, STYLES};
use wasm_bindgen::prelude::*;

thread_local! {
 static FALLBACK:RefCell<(Notes,String)>=RefCell::new((Notes::default(),String::new()));
}
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn fallback_json(n: &Notes, raw: &str) -> String {
    use std::fmt::Write;
    let mode_name = match n.mode {
        Mode::Raw => "raw",
        Mode::Smart => "smart",
        Mode::Dictation => "dictate",
    };
    let mut out = String::from("{\"mode\":");
    out.push_str(&json_str(mode_name));
    out.push_str(",\"markdown\":");
    out.push_str(&json_str(&n.markdown(raw)));
    out.push_str(",\"blocks\":[");
    for (i, b) in n.blocks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let value = n.display(raw, b);
        let original = value == &raw[b.range.clone()];
        let flat;
        let value = if n.mode == Mode::Smart && b.kind == Kind::Body && value.contains(['\r', '\n']) {
            flat = value.replace(['\r', '\n'], " ");
            flat.as_str()
        } else {
            value
        };
        let rtl = value
            .chars()
            .find(|c| c.is_alphabetic())
            .is_some_and(|c| matches!(c, '\u{0590}'..='\u{08ff}'));
        let kind_str = format!("{:?}", b.kind);
        let _ = write!(
            out,
            "{{\"kind\":{},\"number\":{},\"start\":{},\"end\":{},\"original\":{},\"rtl\":{},\"text\":{}}}",
            json_str(&kind_str),
            b.number,
            b.range.start,
            b.range.end,
            original,
            rtl,
            json_str(value),
        );
    }
    out.push_str("]}");
    out
}
#[wasm_bindgen]
pub fn fallback_styles() -> String {
    let mut out = String::from("[");
    for (i, &(_, title)) in STYLES.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_str(title));
    }
    out.push(']');
    out
}
#[wasm_bindgen]
pub fn fallback_sync(transcript: String, pauses: Vec<u32>, mode: String) -> String {
    FALLBACK.with(|cell| {
        let mut guard = cell.borrow_mut();
        let (ref mut n, ref mut raw) = *guard;
        let next_mode = match mode.as_str() {
            "raw" => Mode::Raw,
            "dictate" => Mode::Dictation,
            _ => Mode::Smart,
        };
        let changed = *raw != transcript || n.pauses != pauses || n.mode != next_mode;
        n.mode = next_mode;
        if changed {
            *raw = transcript;
            n.pauses = pauses;
            n.rebuild(raw);
        }
        fallback_json(n, raw)
    })
}
#[wasm_bindgen]
pub fn fallback_toggle(index: usize) -> String {
    FALLBACK.with(|cell| {
        let mut guard = cell.borrow_mut();
        let (ref mut n, ref raw) = *guard;
        if let Some(b) = n.blocks.get(index) {
            let kind = if b.kind == Kind::Done {
                Kind::Task
            } else {
                Kind::Done
            };
            n.style(raw, index, kind);
        }
        fallback_json(n, raw)
    })
}
#[wasm_bindgen]
pub fn fallback_style(index: usize, style_index: usize) -> String {
    FALLBACK.with(|cell| {
        let mut guard = cell.borrow_mut();
        let (ref mut n, ref raw) = *guard;
        if let Some(&(kind, _)) = STYLES.get(style_index) {
            n.style(raw, index, kind);
        }
        fallback_json(n, raw)
    })
}
