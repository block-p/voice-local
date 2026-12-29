#![forbid(unsafe_code)]
use rune::{
    App, AppHandle, AppSpec, Color, Cx, El, Icon, Link, LoopSpec, ScrollSpec, Span, Spring,
    TextStyle, Transition, col, el, icon, row, text,
};
use std::cell::RefCell;
mod features;
mod notes;
use notes::{Kind, Mode, Notes, STYLES};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=window,js_name=voiceAction)]
    fn action(key: &str);
    #[wasm_bindgen(js_namespace=window,js_name=voiceDocument)]
    fn deliver(content: &str, download: bool, raw: bool);
}

#[derive(Default)]
struct Voice {
    notes: Notes,
    languages: Vec<String>,
    selected: usize,
    choosing: bool,
    ready: bool,
    busy: bool,
    live: bool,
    saved: bool,
    playing: bool,
    audio: bool,
    level: f32,
    status: String,
    pack: String,
    download: String,
    progress: f32,
    copied: bool,
    elapsed: String,
    active: i32,
    transcript: String,
    links: Vec<(usize, usize)>,
}
thread_local! {
 static HANDLE:RefCell<Option<AppHandle<Voice>>>=const {RefCell::new(None)};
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
fn update(f: impl FnOnce(&mut Voice) + Send + 'static) {
    HANDLE.with(|h| {
        if let Some(app) = h.borrow().as_ref() {
            app.update(move |s, _| f(s));
        }
    });
}
#[wasm_bindgen]
pub fn languages(names: Vec<String>) {
    update(move |s| s.languages = names);
}
#[wasm_bindgen]
pub fn sync(
    selected: usize,
    ready: bool,
    busy: bool,
    live: bool,
    saved: bool,
    playing: bool,
    audio: bool,
    copied: bool,
    status: String,
    pack: String,
    download: String,
    progress: f32,
    elapsed: String,
    active: i32,
) {
    update(move |s| {
        s.selected = selected;
        s.ready = ready;
        s.busy = busy;
        s.live = live;
        s.saved = saved;
        s.playing = playing;
        s.audio = audio;
        s.copied = copied;
        s.status = status;
        s.pack = pack;
        s.download = download;
        s.progress = progress;
        s.elapsed = elapsed;
        s.active = active;
        if busy {
            s.choosing = false;
        }
    });
}
#[wasm_bindgen]
pub fn level(value: f32) {
    update(move |s| s.level = value.clamp(0., 1.));
}
#[wasm_bindgen]
pub fn transcript(value: String, ranges: Vec<u32>, pauses: Vec<u32>) {
    update(move |s| {
        if value != s.transcript || pauses != s.notes.pauses {
            s.transcript = value;
            s.notes.pauses = pauses;
            s.notes.rebuild(&s.transcript);
        }
        s.links = ranges
            .chunks_exact(2)
            .map(|p| (p[0] as usize, p[1] as usize))
            .collect();
    });
}
fn color(hex: &str) -> Color {
    rune::color::hex(hex).unwrap()
}
fn label(value: &str, size: f32, weight: f32, c: Color) -> El {
    text(value.to_owned())
        .font(TextStyle::new(size, weight).mono())
        .color(c)
}
macro_rules! glyph {
 ($id:ident,$path:literal)=>{static $id:Icon=Icon{name:stringify!($id),view:24.,body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" d=""#,$path,r#""/>"#)};};
}
glyph!(
    MIC,
    "M9 6a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0ZM5 11a7 7 0 0 0 14 0M12 18v4M9 22h6"
);
glyph!(DOWN, "M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4");
glyph!(FILE, "M14 3H5v18h14V8l-5-5v5h5M9 14v2m3-4v6m3-5v4");
glyph!(COPY, "M9 9h11v12H9ZM15 6V3H4v13h2");
glyph!(CLEAR, "M4 7h16M6 7l1 14h10l1-14M9 7V4h6v3M10 11v6m4-6v6");
glyph!(CHECK, "M4 12l5 5L20 6");
glyph!(NEXT, "M9 5l7 7-7 7");
glyph!(PLAY, "M7 4v16l13-8Z");
glyph!(PAUSE, "M8 5v14M16 5v14");
glyph!(LOCK, "M5 10h14v11H5ZM8 10V7a4 4 0 0 1 8 0v3M12 14v3");

fn tap(e: El, key: &str, title: &str, enabled: bool) -> El {
    let cmd = key.to_owned();
    e.key(key.to_owned())
        .role("button")
        .label(title)
        .focusable(enabled)
        .press_on_return()
        .focus_ring(2., 3., color("#ec234a"))
        .press_motion(Spring::new(0.15, 0.), Spring::new(0.33, 0.18))
        .press_scale(0.95)
        .press(color("#ec234a").alpha(0.1))
        .on_press(move |s: &mut Voice| match cmd.as_str() {
            "copyTranscript" | "export" => deliver(
                &s.notes.markdown(&s.transcript),
                cmd == "export",
                s.notes.mode == Mode::Raw,
            ),
            "raw" | "smart" | "dictate" => {
                s.notes.mode = match cmd.as_str() {
                    "raw" => Mode::Raw,
                    "smart" => Mode::Smart,
                    _ => Mode::Dictation,
                };
                s.notes.rebuild(&s.transcript);
            }
            "close-format" => s.notes.editing = None,
            k if k.starts_with("edit-") => s.notes.editing = k[5..].parse().ok(),
            k if k.starts_with("style-") => {
                if let (Some(i), Ok(j)) = (s.notes.editing, k[6..].parse::<usize>()) {
                    if let Some(&(kind, _)) = STYLES.get(j) {
                        s.notes.style(&s.transcript, i, kind);
                    }
                }
            }
            k if k.starts_with("toggle-") => {
                if let Ok(i) = k[7..].parse::<usize>() {
                    if let Some(b) = s.notes.blocks.get(i) {
                        let kind = if b.kind == Kind::Done {
                            Kind::Task
                        } else {
                            Kind::Done
                        };
                        s.notes.style(&s.transcript, i, kind);
                    }
                }
            }
            "mic-caption" => action("mic"),
            "choose" => s.choosing = true,
            "close" => s.choosing = false,
            _ => {
                s.choosing = false;
                action(&cmd)
            }
        })
        .disabled(!enabled)
        .opacity(if enabled { 1. } else { 0.44 })
}
fn button(key: &str, name: &str, g: &'static Icon, c: Color, enabled: bool) -> El {
    let mut e = row()
        .min_h(44.)
        .min_w(44.)
        .center()
        .gap(6.)
        .radius(5.)
        .child(icon(g, 18.).color(c));
    if !name.is_empty() {
        e = e.child(label(name, 14., 600., c));
    }
    tap(e, key, if name.is_empty() { key } else { name }, enabled)
}
mod aurora;
mod formatting;
use aurora::view;

#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    let app = App::new(AppSpec::new(
        "Voice local",
        (390., 820.),
        Voice::default,
        view,
    ))
    .canvas_id("voice");
    HANDLE.with(|h| *h.borrow_mut() = Some(app.handle()));
    app.try_run().map_err(|e| JsValue::from_str(&e))
}
