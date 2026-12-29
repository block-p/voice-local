#[path = "neural.rs"]
mod neural;
use crate::features::{extract, norm};
use std::{collections::HashMap, ops::Range};
include!(concat!(env!("OUT_DIR"), "/weights.rs"));

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    Raw,
    #[default]
    Smart,
    Dictation,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Body,
    Title,
    Sub,
    Bullet,
    Number,
    Task,
    Done,
    Quote,
    Important,
    Question,
    Code,
}
use Kind::*;
pub const STYLES: [(Kind, &str); 11] = [
    (Body, "Paragraph"),
    (Title, "Heading"),
    (Sub, "Subheading"),
    (Bullet, "Bullet"),
    (Number, "Numbered"),
    (Task, "Task"),
    (Done, "Completed"),
    (Quote, "Quote"),
    (Important, "Important"),
    (Question, "Question"),
    (Code, "Code"),
];
pub struct Block {
    pub range: Range<usize>,
    pub kind: Kind,
    pub number: usize,
}
#[derive(Default)]
pub struct Notes {
    pub mode: Mode,
    pub blocks: Vec<Block>,
    pub pauses: Vec<u32>,
    pub editing: Option<usize>,
    overrides: HashMap<usize, (String, Kind)>,
}

fn classify(ws: &[String]) -> Kind {
    let mut scores = [0f32; 5];
    let mut hits = 0;
    for feature in extract(ws) {
        if let Ok(i) = WEIGHTS.binary_search_by(|(k, _)| k.cmp(&feature.as_str())) {
            if feature != "bias" && feature != "long" {
                hits += 1;
            }
            for (score, w) in scores.iter_mut().zip(WEIGHTS[i].1) {
                *score += w as f32 / 1024.;
            }
        }
    }
    if hits < 2 {
        return Body;
    }
    let top = (0..5)
        .max_by(|&i, &j| scores[i].total_cmp(&scores[j]))
        .unwrap();
    let confidence = 1. / scores.iter().map(|s| (s - scores[top]).exp()).sum::<f32>();
    if confidence < 0.72 || (top == 2 && ws.len() > 6) {
        return Body;
    }
    [Body, Task, Title, Bullet, Important][top]
}

fn command(w: &[String], explicit: bool) -> Option<(Kind, usize)> {
    let a = w.first()?.as_str();
    let b = w.get(1).map_or("", String::as_str);
    let pair = match (a, b) {
        ("new", "paragraph") | ("new", "line") | ("پاراگراف", "جدید") | ("خط", "جدید") => {
            Body
        }
        ("bullet", "point") | ("next", "bullet") | ("بولت", "پوینت") | ("مورد", "بعدی") => {
            Bullet
        }
        ("numbered", "item") | ("شماره", "بعدی") => Number,
        ("action", "item") | ("new", "task") | ("کار", "جدید") => Task,
        ("important", "note") | ("نکته", "مهم") => Important,
        ("نقل", "قول") | ("begin", "quote") => Quote,
        ("زیر", "عنوان") | ("sub", "heading") => Sub,
        ("code", "block") | ("شروع", "کد") => Code,
        ("end", "code") | ("پایان", "کد") | ("end", "quote") => Body,
        _ => {
            return match a {
                "heading" | "عنوان" | "تیتر" => Some((Title, 1)),
                "subheading" | "زیرعنوان" => Some((Sub, 1)),
                "bullet" | "بولت" => Some((Bullet, 1)),
                "quote" | "نقلقول" => Some((Quote, 1)),
                "todo" | "تسک" => Some((Task, 1)),
                "title" | "task" | "question" | "سوال" | "مهم" | "important" | "bold" | "پررنگ"
                | "کد"
                    if explicit =>
                {
                    Some((
                        match a {
                            "title" => Title,
                            "task" => Task,
                            "question" | "سوال" => Question,
                            "کد" => Code,
                            _ => Important,
                        },
                        1,
                    ))
                }
                _ => None,
            };
        }
    };
    Some((pair, 2))
}
fn ordinal(w: &str) -> Option<usize> {
    match w {
        "اولی" | "اولاً" | "اولا" | "firstly" | "1" | "۱" | "1st" | "اولین" => {
            return Some(1);
        }
        "دومی" | "دوما" | "secondly" | "2" | "۲" | "2nd" | "دومین" => return Some(2),
        "سومی" | "سوما" | "thirdly" | "3" | "۳" | "3rd" | "سومین" => return Some(3),
        "4" | "۴" => return Some(4),
        "5" | "۵" => return Some(5),
        "6" | "۶" => return Some(6),
        "7" | "۷" => return Some(7),
        "8" | "۸" => return Some(8),
        "9" | "۹" => return Some(9),
        "10" | "۱۰" => return Some(10),
        _ => {}
    }
    [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ]
    .iter()
    .position(|v| *v == w)
    .or_else(|| {
        [
            "اول",
            "دوم",
            "سوم",
            "چهارم",
            "پنجم",
            "ششم",
            "هفتم",
            "هشتم",
            "نهم",
            "دهم",
        ]
        .iter()
        .position(|v| *v == w)
    })
    .map(|i| i + 1)
}
fn task_list(s: &str) -> bool {
    [
        "to do",
        "todo",
        "action items",
        "tasks",
        "checklist",
        "need to",
        "have to",
        "باید",
        "کارهای",
        "لیست کار",
        "فهرست کار",
        "کارها",
    ]
    .iter()
    .any(|v| s.contains(v))
}
fn list_intro(s: &str) -> bool {
    let s = s
        .strip_prefix("my ")
        .or_else(|| s.strip_prefix("the "))
        .unwrap_or(s);
    [
        "shopping list",
        "grocery list",
        "my list",
        "the following",
        "لیست خرید",
        "فهرست خرید",
        "موارد زیر",
        "عبارتند از",
    ]
    .iter()
    .any(|v| s == *v)
}
// Detect short series before sentence classification. A pause alone is never
// evidence of a list unless the speaker has introduced one.
fn series(
    raw: &str,
    offsets: &[Range<usize>],
    words: &[String],
    pauses: &[u32],
    start: usize,
    hints: &[neural::Hint],
) -> Option<(usize, Vec<Block>)> {
    let n = words.len();
    let token = |k: usize| &raw[offsets[k].clone()];
    let gap = |k: usize| &raw[offsets[k - 1].end..offsets[k].start];
    let paused = |k: usize| pauses.binary_search(&(offsets[k].start as u32)).is_ok();
    let conjunction = |k: usize| matches!(words[k].as_str(), "and" | "و");
    let mut first = start;
    let mut kind = Bullet;
    let mut shopping = false;
    if hints[start].head > 0 {
        first = start + hints[start].head;
        kind = hints[start].kind.unwrap();
    }
    for k in start + 1..=n.min(start + 8) {
        if first != start || (k > start + 1 && hints[k - 1].head > 0) {
            break;
        }
        if k > start + 1
            && (gap(k - 1).contains("\n\n") || token(k - 2).ends_with(['.', '؟', '?', '!']))
        {
            break;
        }
        let text = words[start..k].join(" ");
        let tasks = matches!(
            text.as_str(),
            "to do list"
                | "todo list"
                | "tasks"
                | "my tasks"
                | "action items"
                | "things to do"
                | "checklist"
                | "لیست کارها"
                | "فهرست کارها"
                | "کارهای امروز"
                | "کارهای فردا"
                | "کارهای من"
        );
        let buy = matches!(
            text.as_str(),
            "برای خرید باید" | "باید بخرم" | "i need to buy" | "we need to buy" | "i have to buy"
        );
        if tasks
            || buy
            || list_intro(&text)
            || matches!(
                text.as_str(),
                "groceries"
                    | "next steps"
                    | "key points"
                    | "key takeaways"
                    | "موارد"
                    | "نکات مهم"
                    | "مراحل بعدی"
                    | "چیزهایی که باید بخرم"
                    | "لیست خریدم"
                    | "لیست خرید من"
            )
            || (token(k - 1).ends_with(':') && k - start <= 6)
        {
            first = k;
            if tasks {
                kind = Task
            }
            shopping = buy;
            break;
        }
        if token(k - 1).ends_with([',', '،']) {
            break;
        }
    }
    let named = first != start;
    if named
        && first < n
        && matches!(
            words[first].as_str(),
            "را" | "رو" | "was" | "is" | "were" | "بود" | "شد"
        )
        && hints[start].head == 0
    {
        return None;
    }
    if named
        && first < n
        && matches!(
            words[first].as_str(),
            "is" | "includes" | "are" | "شامل" | "ایناست" | "اینه"
        )
    {
        first += 1;
    }
    if first >= n || (named && gap(first).contains("\n\n")) {
        return None;
    }
    let mut blocks = Vec::new();
    let mut i = first;
    let mut commas = 0;
    let mut joined = false;
    while i < n {
        if hints[i].head > 0 || hints[i].stop {
            break;
        }
        if !blocks.is_empty()
            && (token(i - 1).ends_with(['.', '!', '؟', '?']) || paused(i))
            && matches!(
                words[i].as_str(),
                "this"
                    | "it"
                    | "they"
                    | "i"
                    | "we"
                    | "that"
                    | "then"
                    | "من"
                    | "ما"
                    | "این"
                    | "اون"
                    | "بعد"
            )
        {
            break;
        }
        if command(&words[i..], false).is_some()
            || ordinal(&words[i]).is_some()
            || matches!(
                words[i].as_str(),
                "anyway" | "however" | "بعدش" | "راستی" | "خب" | "اما" | "ولی"
            )
        {
            break;
        }
        let mut j = i + 1;
        while j < n {
            if hints[j].head > 0
                || hints[j].stop
                || (named && hints[j].split)
                || gap(j).contains('\n')
                || token(j - 1).ends_with([',', '،', '؛', ';', '.', '!', '؟', '?', ':'])
                || conjunction(j)
                || (named && paused(j) && !hints[j].compound)
            {
                break;
            }
            if j - i >= if named { 9 } else { 4 } {
                return None;
            }
            j += 1;
        }
        let comma = token(j - 1).ends_with([',', '،', '؛', ';']);
        let stop = token(j - 1).ends_with(['.', '!', '؟', '?']);
        if comma {
            commas += 1
        }
        let mut end = offsets[j - 1].end;
        if shopping
            && j > i + 1
            && matches!(words[j - 1].as_str(), "بگیرم" | "بخرم" | "بگیریم" | "بخریم")
        {
            end = offsets[j - 2].end;
        } else if comma {
            end -= token(j - 1).chars().last()?.len_utf8();
        }
        if end <= offsets[i].start {
            return None;
        }
        blocks.push(Block {
            kind,
            range: offsets[i].start..end,
            number: 0,
        });
        i = j;
        if i == n || gap(i).contains("\n\n") || (stop && (!named || joined)) {
            break;
        }
        if conjunction(i) && i + 1 < n && !gap(i + 1).contains("\n\n") {
            joined = true;
            i += 1;
        } else if (joined && !hints[i].split) || (!named && !comma) {
            break;
        } else if stop
            && (i..n.min(i + 3)).all(|k| !token(k).ends_with(['.', ',', '،', '!']))
            && n - i > 3
        {
            break;
        }
    }
    if (blocks.len() < 2 && !(blocks.len() == 1 && hints[start].head > 0 && hints[first].split))
        || (!named && (blocks.len() < 3 || commas == 0))
    {
        return None;
    }
    if !named
        && matches!(
            words[start].as_str(),
            "i" | "we" | "you" | "he" | "she" | "it" | "they" | "من" | "ما" | "تو" | "او" | "شما"
        )
    {
        return None;
    }
    if named {
        blocks.insert(
            0,
            Block {
                kind: Title,
                range: offsets[start].start..offsets[first - 1].end,
                number: 0,
            },
        );
    }
    Some((i, blocks))
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if "\\`*_[]<>#~|".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    if out.starts_with("- ") || out.starts_with("+ ") {
        out.insert(0, '\\');
    }
    let digits = out.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && (out[digits..].starts_with(". ") || out[digits..].starts_with(") ")) {
        out.insert(digits, '\\');
    }
    out
}
impl Notes {
    pub fn style(&mut self, raw: &str, i: usize, kind: Kind) {
        if let Some(block) = self.blocks.get_mut(i) {
            self.overrides.insert(
                block.range.start,
                (raw[block.range.clone()].to_owned(), kind),
            );
            block.kind = kind;
        }
        self.editing = None;
        self.renumber();
    }
    fn renumber(&mut self) {
        let mut n = 0;
        for block in &mut self.blocks {
            n = if block.kind == Number { n + 1 } else { 0 };
            block.number = n;
        }
    }
    pub fn rebuild(&mut self, raw: &str) {
        self.blocks.clear();
        self.editing = None;
        if raw.is_empty() {
            self.overrides.clear();
            return;
        }
        if self.mode == Mode::Raw {
            return;
        }
        let smart = self.mode == Mode::Smart;
        let mut offsets = vec![];
        let mut words = vec![];
        let mut cursor = 0;
        for token in raw.split_whitespace() {
            let start = cursor + raw[cursor..].find(token).unwrap();
            cursor = start + token.len();
            offsets.push(start..cursor);
            words.push(norm(token));
        }
        let n = words.len();
        let hints = if smart {
            neural::analyze(&words, raw, &offsets)
        } else {
            vec![]
        };
        let mut start = 0;

        let mut list = None;
        let mut expected = 1;
        let mut in_code = false;
        let mut cardinal_run = false;
        while start < n {
            let at = |i: usize| &raw[offsets[i].clone()];
            let normalized = |i: usize| words[i].as_str();
            let spoken = |k: usize| match normalized(k) {
                "one" | "یک" | "یکم" | "1" | "۱" => Some(1),
                "two" | "دو" | "2" | "۲" => Some(2),
                "three" | "سه" | "3" | "۳" => Some(3),
                "four" | "چهار" | "4" | "۴" => Some(4),
                "five" | "پنج" | "5" | "۵" => Some(5),
                _ => None,
            };
            let in_cardinals = spoken(start).is_some() && (expected == 1 || cardinal_run);
            let marker_number = |k: usize| {
                if k + 1 >= n || raw[offsets[k].end..offsets[k + 1].start].contains("\n\n") {
                    return None;
                }
                if matches!(normalized(k), "first" | "second" | "اولین" | "دومین")
                    && matches!(
                        normalized(k + 1),
                        "time" | "day" | "week" | "year" | "month" | "بار" | "روز" | "سال"
                    )
                {
                    return None;
                }
                if let Some(v) = spoken(k) {
                    if v > 1 && in_cardinals {
                        return Some(v);
                    }
                    if v == 1
                        && (k == start
                            || matches!(normalized(k), "1" | "۱")
                            || at(k - 1).ends_with([':', ',', '،'])
                            || self
                                .pauses
                                .binary_search(&(offsets[k].start as u32))
                                .is_ok())
                    {
                        let mut want = 2;
                        for q in k + 2..n.min(k + 40) {
                            if raw[offsets[q - 1].end..offsets[q].start].contains("\n\n") {
                                break;
                            }
                            if spoken(q) == Some(want) {
                                want += 1;
                            }
                            if want == 4 && q + 1 < n {
                                return Some(1);
                            }
                        }
                    }
                }
                let word = normalized(k);
                if word.chars().all(char::is_numeric) && !at(k).ends_with(['.', ')', '-', '،', ':'])
                {
                    None
                } else {
                    ordinal(word)
                }
            };
            let has_next = |i: usize| {
                (i + 1..n.min(i + 41))
                    .take_while(|&k| !raw[offsets[k - 1].end..offsets[k].start].contains("\n\n"))
                    .any(|k| {
                        marker_number(k) == Some(2)
                            || (spoken(i) == Some(1) && spoken(k) == Some(2))
                    })
            };
            if smart && !in_code && (expected == 1 || hints[start].head > 0) {
                let len = hints[start].head;
                if len > 0
                    && start + 2 * len <= n
                    && hints[start + len].head == len
                    && words[start..start + len] == words[start + len..start + 2 * len]
                    && !raw[offsets[start + len - 1].end..offsets[start + len].start]
                        .contains("\n\n")
                {
                    start += len;
                    continue;
                }
                if let Some((end, mut items)) = neural::chain(raw, &words, &offsets, &hints, start)
                    .or_else(|| series(raw, &offsets, &words, &self.pauses, start, &hints))
                {
                    for block in &mut items {
                        if let Some((before, style)) = self.overrides.get(&block.range.start) {
                            if before == &raw[block.range.clone()] {
                                block.kind = *style;
                            }
                        }
                    }
                    self.blocks.extend(items);
                    expected = 1;
                    start = end;
                    list = None;
                    continue;
                }
            }
            let ord = marker_number(start);
            let is_item =
                ord.is_some_and(|v| (v == 1 && has_next(start)) || (v == expected && v > 1));
            let explicit = !smart || at(start).ends_with(':');
            // Closing words are structural only when they actually close a block.
            if start + 1 < n
                && ((in_code
                    && matches!(
                        (normalized(start), normalized(start + 1)),
                        ("end", "code") | ("پایان", "کد")
                    ))
                    || (self.blocks.last().is_some_and(|b| b.kind == Quote)
                        && normalized(start) == "end"
                        && normalized(start + 1) == "quote"))
            {
                start += 2;
                in_code = false;
                continue;
            }
            let cmd = command(&words[start..], explicit).filter(|&(kind, count)| {
                if start + count >= n {
                    return false;
                }
                let next = normalized(start + count);
                if smart
                    && kind == Title
                    && matches!(next, "home" | "out" | "to" | "back" | "for" | "into" | "of")
                {
                    return false;
                }
                !smart
                    || !raw[offsets[start + count - 1].end..offsets[start + count].start]
                        .contains("\n\n")
            });
            let mut forced = None;
            let mut i = start;
            if let Some((kind, count)) = cmd {
                forced = Some(kind);
                i += count;
                list = None;
                expected = 1;
                in_code = kind == Code;
            } else if is_item && smart {
                cardinal_run = spoken(start).is_some();
                expected = ord.unwrap() + 1;
                forced = Some(if list == Some(Task) { Task } else { Number });
                i += 1;
            }
            if i >= n {
                // A standalone cue remains visible until the next words arrive.
                i = start;
                forced = Some(Body);
            }
            let mut j = i + 1;
            while j < n {
                let prev = at(j - 1);
                let gap = &raw[offsets[j - 1].end..offsets[j].start];
                let next = normalized(j);
                if in_code {
                    if (next == "end" || next == "پایان")
                        && command(&words[j..], true) == Some((Body, 2))
                    {
                        break;
                    }
                    if gap.contains("\n\n") {
                        in_code = false;
                        break;
                    }
                    j += 1;
                    continue;
                }
                let boundary = prev.ends_with(['.', '?', '!', '؟', '؛', ';', '…', ':'])
                    || gap.contains('\n')
                    || (smart
                        && list.is_some()
                        && self
                            .pauses
                            .binary_search(&(offsets[j].start as u32))
                            .is_ok());
                let enumeration = smart
                    && marker_number(j)
                        .is_some_and(|v| (v == 1 && has_next(j)) || (v > 1 && v == expected));
                let marker = command(&words[j..], !smart).is_some_and(|(kind, len)| {
                    !smart
                        || prev.ends_with(['،', ','])
                        || matches!(kind, Bullet | Number | Task)
                        || (len == 2 && matches!(kind, Important | Code | Body))
                });
                let comma = smart && prev.ends_with([',', '،']) && list.is_some() && !is_item;
                if boundary
                    || enumeration
                    || marker
                    || comma
                    || (smart && (hints[j].head > 0 || hints[j].stop))
                {
                    break;
                }
                j += 1;
            }
            let mut range = offsets[i].start..offsets[j - 1].end;
            let value = &raw[range.clone()];
            let phrase = words[i..j].join(" ");
            let question = value.ends_with(['?', '؟']);
            let tasks = task_list(&phrase);
            let enumeration_follows = j < n && marker_number(j) == Some(1) && has_next(j);
            let intro = smart
                && (list_intro(&phrase)
                    || tasks
                        && (enumeration_follows
                            || value.ends_with(':')
                            || matches!(
                                phrase.as_str(),
                                "کارهای فردا" | "کارهای امروز" | "کارهای من"
                            )
                            || phrase == "action items"
                            || phrase == "tasks"));
            let intro = intro && !question && j - i <= 14;
            let mut kind = forced.unwrap_or_else(|| {
                if !smart {
                    return Body;
                }
                if hints[i].kind == Some(Important) {
                    return Important;
                }
                if question || hints[i].kind == Some(Question) {
                    return Question;
                }
                if !intro
                    && (phrase.contains("shopping list")
                        || phrase.contains("لیست خرید")
                        || phrase.contains("کارهای "))
                    && !value.ends_with(':')
                    && !phrase.contains("باید")
                {
                    return Body;
                }
                if intro || (value.ends_with(':') && j - i <= 6) {
                    return Title;
                }
                if let Some(k) = list {
                    if j - i <= 8 && expected == 1 {
                        return k;
                    }
                }
                if phrase.starts_with("i don't need")
                    || phrase.starts_with("we don't have")
                    || phrase.contains("لازم نیست")
                    || phrase.contains("قرار بود")
                    || phrase.contains("نباید")
                    || phrase.contains("دیروز")
                    || phrase.contains("yesterday")
                {
                    return Body;
                }
                if [
                    "i need to ",
                    "we need to ",
                    "i have to ",
                    "we have to ",
                    "remember to ",
                    "remind me to ",
                    "don't forget to ",
                    "یادم باشه ",
                    "یادم نره ",
                ]
                .iter()
                .any(|prefix| phrase.starts_with(prefix))
                {
                    return Task;
                }
                if !phrase.contains("نباید")
                    && !phrase.contains("دیروز")
                    && words[i..j].iter().take(4).any(|w| w == "باید")
                {
                    return Task;
                }
                let fallback = classify(&words[i..j]);
                if fallback == Body {
                    neural::phrase(&words[i..j])
                } else {
                    fallback
                }
            });
            if intro && !is_item {
                list = Some(if tasks { Task } else { Bullet });
                expected = 1;
            } else if !is_item && !value.ends_with([',', '،']) {
                list = None;
                expected = 1;
            }
            if matches!(kind, Task | Number | Bullet)
                && range.len() > 2
                && value.ends_with([',', '،'])
            {
                range.end -= value.chars().last().unwrap().len_utf8();
            }
            if let Some((before, style)) = self.overrides.get(&range.start) {
                if before == &raw[range.clone()] {
                    kind = *style;
                }
            }
            // Sentence boundaries are useful for classification, not layout.
            if smart
                && kind == Body
                && forced.is_none()
                && !self.overrides.contains_key(&range.start)
            {
                if let Some(last) = self.blocks.last_mut() {
                    if last.kind == Body
                        && !self.overrides.contains_key(&last.range.start)
                        && raw[last.range.end..range.start].trim().is_empty()
                        && !raw[last.range.end..range.start].contains("\n\n")
                    {
                        last.range.end = range.end;
                        start = j;
                        continue;
                    }
                }
            }
            self.blocks.push(Block {
                kind,
                range,
                number: 0,
            });
            start = j;
            if j < n && raw[offsets[j - 1].end..offsets[j].start].contains("\n\n") {
                list = None;
                expected = 1;
            }
        }
        self.renumber();
    }
    pub fn display<'a>(&self, raw: &'a str, block: &Block) -> &'a str {
        let text = &raw[block.range.clone()];
        if self.mode == Mode::Smart && block.kind == Title {
            match text.trim_end_matches([':', ',', '،', '.']) {
                "برای خرید باید" | "باید بخرم" => return "لیست خرید",
                "I need to buy" | "We need to buy" | "I have to buy" | "i need to buy"
                | "we need to buy" | "i have to buy" => return "Shopping list",
                _ => {}
            }
        }
        text
    }
    pub fn markdown(&self, raw: &str) -> String {
        if self.mode == Mode::Raw {
            return raw.to_owned();
        }
        let mut result = String::new();
        let mut last = None;
        for block in &self.blocks {
            let source = self.display(raw, block);
            let s = if self.mode == Mode::Smart && block.kind == Body {
                escape(&source.replace(['\r', '\n'], " "))
            } else {
                escape(source)
            };
            let group = match block.kind {
                Task | Done | Bullet => Some(1),
                Number => Some(2),
                _ => None,
            };
            if !result.is_empty() {
                result.push_str(if group.is_some() && group == last {
                    "\n"
                } else {
                    "\n\n"
                });
            }
            last = group;
            let line = match block.kind {
                Body => s,
                Title => format!("# {s}"),
                Sub => format!("## {s}"),
                Bullet => format!("- {s}"),
                Number => format!("{}. {s}", block.number),
                Task => format!("- [ ] {s}"),
                Done => format!("- [x] {s}"),
                Quote => format!("> {s}"),
                Important => format!("> **{s}**"),
                Question => format!("**{s}**"),
                Code => {
                    let fence = "`".repeat(
                        3.max(source.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1),
                    );
                    format!("{fence}\n{source}\n{fence}")
                }
            };
            result.push_str(&line);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn render(raw: &str) -> String {
        let mut n = Notes::default();
        n.rebuild(raw);
        n.markdown(raw)
    }
    #[test]
    fn compound_items() {
        assert_eq!(
            render(
                "Grocery list peanut butter olive oil orange juice green tea action items finish the report send the email call Sara"
            ),
            "# Grocery list\n\n- peanut butter\n- olive oil\n- orange juice\n- green tea\n\n# action items\n\n- [ ] finish the report\n- [ ] send the email\n- [ ] call Sara"
        );
        assert_eq!(
            render(
                "لیست خرید گوجه فرنگی سیب زمینی روغن زیتون تخم مرغ کارهای امروز تماس با مریم ارسال ایمیل پرداخت اجاره"
            ),
            "# لیست خرید\n\n- گوجه فرنگی\n- سیب زمینی\n- روغن زیتون\n- تخم مرغ\n\n# کارهای امروز\n\n- [ ] تماس با مریم\n- [ ] ارسال ایمیل\n- [ ] پرداخت اجاره"
        );
    }
    #[test]
    fn mentions_are_not_headings() {
        for raw in [
            "I finished my tasks today. The shopping list is on the table.",
            "We talked about the shopping list yesterday. Today we stayed home.",
            "کارهای امروز را انجام دادم. درباره لیست خرید صحبت کردیم.",
        ] {
            assert_eq!(render(raw), raw)
        }
    }
    #[test]
    fn repeated_headings() {
        assert_eq!(
            render("Tasks tomorrow tasks tomorrow call Peter pay rent"),
            "# tasks tomorrow\n\n- [ ] call Peter\n- [ ] pay rent"
        );
    }
    #[test]
    fn questions_and_tasks() {
        assert_eq!(render("فردا هوا چطوره"), "**فردا هوا چطوره**");
        assert_eq!(render("What time is it"), "**What time is it**");
        assert_eq!(
            render("send an email to sarah"),
            "- [ ] send an email to sarah"
        );
    }
    #[test]
    fn source_offsets_and_modes() {
        let text = "لیست خرید سیب زمینی شیر";
        let mut n = Notes::default();
        n.pauses.push(text.find("زمینی").unwrap() as u32);
        n.rebuild(text);
        assert_eq!(n.markdown(text), "# لیست خرید\n\n- سیب زمینی\n- شیر");
        n.mode = Mode::Raw;
        n.rebuild(text);
        assert_eq!(n.markdown(text), text);
        n.mode = Mode::Dictation;
        n.rebuild(text);
        assert_eq!(n.markdown(text), text);
    }
}

#[cfg(test)]
mod sequence_tests {
    use super::*;
    #[test]
    fn spoken_sequences_keep_original_ranges() {
        for (src, tasks) in [
            (
                "today I have to pay the bills then meet Kai and then send the report",
                vec!["pay the bills", "meet Kai", "send the report"],
            ),
            (
                "فردا باید برم بانک بعد به علی زنگ بزنم بعدشم گزارش پروژه رو بفرستم راستی یادم نره شیر بخرم",
                vec![
                    "برم بانک",
                    "به علی زنگ بزنم",
                    "گزارش پروژه رو بفرستم",
                    "شیر بخرم",
                ],
            ),
        ] {
            let mut n = Notes::default();
            n.rebuild(src);
            assert_eq!(n.blocks.len(), tasks.len());
            for (b, t) in n.blocks.iter().zip(tasks) {
                assert_eq!(b.kind, Task);
                assert_eq!(&src[b.range.clone()], t);
            }
            n.style(src, 0, Done);
            n.rebuild(src);
            assert_eq!(n.blocks[0].kind, Done);
            n.mode = Mode::Raw;
            n.rebuild(src);
            assert_eq!(n.markdown(src), src);
        }
    }
}
