use super::*;
#[path = "intent.rs"]
mod intent;
fn role(ws: &[String]) -> (usize, f32) {
    intent::predict(include_bytes!("intent.bin"), ws)
}
pub fn phrase(ws: &[String]) -> Kind {
    if ws.len() < 3 || ws.len() > 24 {
        return Body;
    }
    let (kind, p) = role(ws);
    match kind {
        1 if p > 0.975 => Task,
        2 if p > 0.985
            && (matches!(
                ws[0].as_str(),
                "what"
                    | "which"
                    | "where"
                    | "when"
                    | "why"
                    | "how"
                    | "who"
                    | "is"
                    | "are"
                    | "will"
                    | "did"
                    | "does"
                    | "can"
                    | "could"
                    | "do"
                    | "آیا"
                    | "چطور"
                    | "چرا"
                    | "چند"
                    | "کی"
                    | "چه"
                    | "کجا"
            ) || ws.iter().any(|w| {
                matches!(
                    w.as_str(),
                    "چنده" | "چطوره" | "کجاست" | "چیه" | "میشه" | "کیه" | "چقدر"
                )
            })) =>
        {
            Question
        }
        _ => Body,
    }
}
#[path = "context.rs"]
mod context;
use context::*;
include!(concat!(env!("OUT_DIR"), "/network.rs"));

fn predict(c: &[usize], i: usize, state: usize) -> (usize, f32) {
    let mut h = [0f32; H];
    for k in input(c, i, state) {
        for (v, w) in h.iter_mut().zip(A[k]) {
            *v += w as f32 / 4096.;
        }
    }
    let mut z = [0f32; OUT];
    for (v, row) in h.into_iter().zip(B) {
        let t = v.tanh();
        for (score, w) in z.iter_mut().zip(row) {
            *score += t * w as f32 / 4096.;
        }
    }
    let tag = (0..OUT).max_by(|&a, &b| z[a].total_cmp(&z[b])).unwrap();
    (tag, 1. / z.iter().map(|s| (s - z[tag]).exp()).sum::<f32>())
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Hint {
    pub head: usize,
    pub chain: usize,
    pub kind: Option<Kind>,
    pub split: bool,
    pub stop: bool,
    pub compound: bool,
}
pub fn analyze(words: &[String], raw: &str, offsets: &[Range<usize>]) -> Vec<Hint> {
    let mut c = words.iter().map(|w| class(w)).collect::<Vec<_>>();
    for i in 1..c.len() {
        if words[i] == "email"
            && matches!(
                words[i - 1].as_str(),
                "an" | "the" | "my" | "your" | "send" | "check"
            )
        {
            c[i] = 12;
        }
    }
    let mut state = 0;
    let mut next = 0;
    let mut hints = vec![Hint::default(); c.len()];
    for i in 0..c.len() {
        let gap = |k: usize| &raw[offsets[k - 1].end..offsets[k].start];
        if i > 0 && gap(i).contains("\n\n") {
            state = 0;
            next = i
        }
        if i < next {
            continue;
        }
        let word = words[i].as_str();
        let second = words.get(i + 1).map_or("", String::as_str);
        if matches!(word, "my" | "the")
            && matches!(second, "shopping" | "grocery" | "packing")
            && i + 3 < c.len()
            && words[i + 2] == "list"
            && matches!(c[i + 3], 7 | 8)
            && !raw[offsets[i].end..offsets[i + 3].start].contains("\n\n")
        {
            hints[i].head = 3;
            hints[i].kind = Some(Bullet);
            state = SHOP;
            next = i + 3;
            continue;
        }
        let pair = match (word, second) {
            ("shopping" | "grocery" | "packing", "list") | ("لیست" | "فهرست", "خرید" | "خریدم") => {
                (2, SHOP)
            }
            ("action", "items")
            | ("to-do" | "todo", "list")
            | ("لیست" | "فهرست", "کارها" | "کارام")
            | ("today's" | "tomorrow's" | "my", "tasks")
            | ("کارهای" | "کارای" | "وظایف", "فردا" | "امروز" | "امشب" | "هفته" | "من")
            | ("tasks", "today" | "tomorrow") => (2, TODO),
            ("groceries", _) => (1, SHOP),
            ("tasks" | "errands" | "کارها", _) => (1, TODO),
            _ => (0, 0),
        };
        if pair.0 > 1 && gap(i + 1).contains("\n\n") {
            continue;
        }
        if state == SHOP && c[i] == 0 && !word.is_empty() {
            let (food, p) = role(&words[i..i + 1]);
            if food == 3 && p > 0.9 {
                c[i] = 7;
            }
        }
        let (tag, confidence) = predict(&c, i, state);
        let hint = &mut hints[i];
        if pair.0 > 0 && i + pair.0 < c.len() && !gap(i + pair.0).contains("\n\n") {
            let follows = c[i + pair.0];
            let supported = tag == pair.1 && confidence >= 0.65;
            let evidence = if pair.1 == SHOP {
                matches!(follows, 7 | 8)
            } else {
                matches!(follows, 10 | 2)
            };
            let repeated = i + 2 * pair.0 < c.len()
                && words[i..i + pair.0] == words[i + pair.0..i + 2 * pair.0];
            if (repeated || supported || evidence || state != 0 && pair.0 == 2)
                && !matches!(follows, 17)
                && !matches!(
                    words[i + pair.0].as_str(),
                    "رو" | "را" | "were" | "yesterday"
                )
            {
                hint.head = pair.0;
                hint.kind = Some(if pair.1 == SHOP { Bullet } else { Task });
                state = pair.1;
                next = i + pair.0;
                continue;
            }
        }
        if (tag == NOTE && confidence > 0.8 && c[i] == 14 && c.get(i + 1) == Some(&15))
            || matches!(
                (word, second),
                ("حتما" | "حتماً", "قبل" | "بعد" | "یادت") | ("important", "note") | ("نکته", "مهم")
            )
        {
            hint.kind = Some(Important);
            hint.stop = true;
            state = 0;
            continue;
        }
        if matches!(
            (word, second),
            ("به", "نظرت" | "نظرتون" | "نظرشما")
                | ("آیا", _)
                | ("do", "you")
                | ("can", "we")
                | ("what", "do")
                | ("how", "can")
        ) && (i == 0
            || !matches!(
                words[i - 1].as_str(),
                "if" | "that" | "که" | "بدونم" | "پرسید"
            ))
        {
            hint.kind = Some(Question);
            hint.stop = true;
            state = 0;
            continue;
        }
        if state == 0 {
            continue;
        }
        let prev = if i > 0 { c[i - 1] } else { 23 };
        if i > next
            && (matches!(c[i], 16 | 18)
                || matches!(word, "برای" | "for") && matches!(second, "انجام" | "the" | "this")
                || matches!(word, "به" | "what") && matches!(second, "نظرت" | "do"))
        {
            hint.stop = true;
            state = 0;
            continue;
        }
        let compound = matches!(
            (words.get(i.wrapping_sub(1)).map(String::as_str), word),
            (Some("تخم"), "مرغ")
                | (Some("سیب"), "زمینی")
                | (Some("گوجه"), "فرنگی")
                | (Some("روغن"), "زیتون")
                | (Some("orange"), "juice")
                | (Some("peanut"), "butter")
                | (Some("olive"), "oil")
                | (Some("ice"), "cream")
                | (Some("cream"), "cheese")
                | (Some("paper"), "towels")
        );
        hint.compound = compound;
        hint.split = !compound
            && i >= next
            && match state {
                SHOP => {
                    matches!(c[i], 7 | 8)
                        && (prev != 8 || i == next)
                        && tag == ITEM
                        && confidence > 0.50
                }
                TODO => {
                    matches!(c[i], 10 | 2)
                        && (prev != 11 || i == next)
                        && ((tag == TASK && confidence > 0.58)
                            || (c[i] == 10 && c.get(i + 1) == Some(&12)))
                }
                _ => false,
            };
    }
    refine(words, raw, offsets, &mut hints);
    hints
}

#[path = "bigru.rs"]
mod bigru;
// Never carry context between recordings. Explicit markers and known compounds
// keep priority over recurrent predictions.
fn refine(words: &[String], raw: &str, offsets: &[Range<usize>], hints: &mut [Hint]) {
    let mut base = 0;
    while base < words.len() {
        let end = (base + 1..words.len())
            .find(|&i| raw[offsets[i - 1].end..offsets[i].start].contains("\n\n"))
            .unwrap_or(words.len());
        let w = &words[base..end];
        let h = &mut hints[base..end];
        let ids = w
            .iter()
            .enumerate()
            .map(|(i, s)| {
                bigru::ids(
                    s,
                    class(s),
                    if i == 0 {
                        ""
                    } else {
                        &raw[offsets[base + i - 1].clone()]
                    },
                )
            })
            .collect::<Vec<_>>();
        let pred = bigru::predict(&ids);
        let mut active = 0;
        let mut first = 0;
        for i in 0..w.len() {
            let (tag, p) = pred[i];
            if i < first {
                continue;
            }
            if h[i].head == 0 && matches!(tag, 1 | 2) && p > 0.92 {
                // A new heading must be followed by multiple predicted items of its type.
                let want = tag + 2;
                let mut items = (i + 1..w.len().min(i + 20))
                    .take_while(|&k| !matches!(pred[k].0, 1 | 2 | 5 | 7))
                    .filter(|&k| pred[k].0 == want && pred[k].1 > 0.78);
                if let (Some(a), Some(_)) = (items.next(), items.next()) {
                    if a - i <= 6 {
                        let title = w[i..a].join(" ");
                        let spoken = matches!(
                            title.as_str(),
                            "فردا باید"
                                | "امروز باید"
                                | "باید"
                                | "یادم باشه"
                                | "i need to"
                                | "we need to"
                                | "today i have to"
                                | "tomorrow i need to"
                                | "remember to"
                        );
                        let list = matches!(
                            w[i].as_str(),
                            "shopping"
                                | "grocery"
                                | "packing"
                                | "groceries"
                                | "things"
                                | "what"
                                | "supplies"
                                | "items"
                                | "خریدهای"
                                | "خریدای"
                                | "وسایل"
                                | "چیزهایی"
                                | "چیزایی"
                                | "لیست"
                                | "فهرست"
                                | "خرید"
                        );
                        let jobs = matches!(
                            w[i].as_str(),
                            "tasks"
                                | "action"
                                | "today's"
                                | "tomorrow's"
                                | "errands"
                                | "checklist"
                                | "to"
                                | "things"
                                | "plan"
                                | "next"
                                | "کارای"
                                | "کارهای"
                                | "کارها"
                                | "کارام"
                                | "وظایف"
                                | "برنامه"
                                | "کارهایی"
                                | "فهرست"
                                | "لیست"
                        );
                        if spoken && tag == 2 && (i == 0 || active != 0) {
                            h[i].chain = a - i;
                        } else if tag == 1 && list || tag == 2 && jobs {
                            h[i].head = a - i;
                            h[i].kind = Some(if tag == 1 { Bullet } else { Task });
                            h[i].stop = false;
                        }
                    }
                }
            }
            if h[i].head > 0 {
                active = if h[i].kind == Some(Task) { 4 } else { 3 };
                first = i + h[i].head;
                continue;
            }
            if h[i].stop {
                active = 0;
                continue;
            }
            if active == 0 {
                continue;
            }
            if i > first && tag == 7 && p > 0.97 && matches!(class(&w[i]), 16 | 17) {
                h[i].stop = true;
                active = 0;
                continue;
            }
            let c = class(&w[i]);
            if tag == active && p > 0.91 && !h[i].compound && c != 13 {
                // Ambiguous final descriptors stay with their noun unless evidence is strong.
                let tail = i + 1 == w.len() || h[i + 1].head > 0 || h[i + 1].stop;
                let prev = if i == 0 { "" } else { w[i - 1].as_str() };
                if active == 3
                    && !(tail && c == 0 && p < 0.9995)
                    && !matches!(
                        prev,
                        "fresh"
                            | "دانه"
                            | "مایع"
                            | "یک"
                            | "دو"
                            | "three"
                            | "two"
                            | "phone"
                            | "travel"
                    )
                {
                    h[i].split = true;
                } else if active == 4
                    && !matches!(class(prev), 11)
                    && i + 1 < w.len()
                    && !matches!(c, 11 | 13 | 12 | 4)
                {
                    h[i].split = true;
                }
            }
            if i > first && tag == 0 && p > 0.995 && active == 3 && !matches!(c, 7 | 8) {
                h[i].compound = true;
                h[i].split = false;
            }
        }
        base = end;
    }
}

// Explicit sequence connectors plus a predicted task sequence allow unpunctuated
// conversational speech to become checkboxes without changing stored word offsets.
pub fn chain(
    raw: &str,
    w: &[String],
    spans: &[Range<usize>],
    h: &[Hint],
    start: usize,
) -> Option<(usize, Vec<Block>)> {
    let skip = h[start].chain;
    if skip == 0 {
        return None;
    }
    let mut i = start + skip;
    let mut j = i + 1;
    let mut out = vec![];
    loop {
        let stop = j >= w.len()
            || raw[spans[j - 1].end..spans[j].start].contains("\n\n")
            || raw[spans[j - 1].clone()].ends_with(['.', '؟', '?', '!'])
            || h[j].head > 0
            || matches!(h[j].kind, Some(Question | Important));
        let mut len = 0;
        if !stop {
            for sep in [
                "راستی یادم نره",
                "بعد از اون",
                "و بعد",
                "بعدش",
                "بعدشم",
                "بعد",
                "در آخر",
                "همچنین",
                "and then",
                "after that",
                "then",
                "finally",
                "next",
            ] {
                let n = sep.split_whitespace().count();
                if j + n < w.len()
                    && w[j..j + n]
                        .iter()
                        .map(String::as_str)
                        .eq(sep.split_whitespace())
                    && !raw[spans[j].end..spans[j + n].start].contains("\n\n")
                {
                    len = n;
                    break;
                }
            }
        }
        if stop || len > 0 {
            if j - i > 18 {
                return None;
            }
            out.push(Block {
                kind: Task,
                range: spans[i].start..spans[j - 1].end,
                number: 0,
            });
            if stop {
                break;
            }
            i = j + len;
            j = i;
        }
        j += 1;
    }
    (out.len() > 1).then_some((j, out))
}
