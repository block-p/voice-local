#[path = "neural.rs"]
mod neural;
#[path = "style.rs"]
mod style;
use crate::features::norm;
use std::{collections::HashMap, ops::Range};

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
    Bold,
    Italic,
}
use Kind::*;
pub const STYLES: [(Kind, &str); 13] = [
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
    (Bold, "Bold"),
    (Italic, "Italic"),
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

// Same order as KINDS in build.rs and style::C.
const STYLE_KINDS: [Kind; style::C] = [
    Body, Task, Title, Sub, Bullet, Important, Question, Quote, Code, Bold, Italic,
];

fn classify(ws: &[String]) -> (Kind, f32) {
    let (i, confidence) = style::predict(
        include_bytes!(concat!(env!("OUT_DIR"), "/style.bin")),
        ws,
    );
    (STYLE_KINDS[i], confidence)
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
                "bold" | "بولد" | "پررنگ" | "highlight" => Some((Bold, 1)),
                "italic" | "ایتالیک" | "کج" | "مورب" => Some((Italic, 1)),
                "title" | "task" | "question" | "سوال" | "مهم" | "important" | "code" | "کد"
                    if explicit =>
                {
                    Some((
                        match a {
                            "title" => Title,
                            "task" => Task,
                            "question" | "سوال" => Question,
                            "code" | "کد" => Code,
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
    // An unnamed run of comma-separated words is ordinary prose, not a
    // list.  Only an introduced list (heading, intro phrase or explicit
    // spoken cue) can become bullets/tasks.
    if !named
        || (blocks.len() < 2
            && !(blocks.len() == 1 && hints[start].head > 0 && hints[first].split))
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
                // In Smart mode a formatting word at the start of an
                // ordinary sentence ("Bold text is hard to read", "نکته مهم
                // را در حاشیه نوشتم") is usually just prose.  Compare the
                // intended command kind with the whole-sentence style
                // prediction, allowing explicit colon commands unconditionally.
                if smart
                    && !matches!(kind, Body | Number)
                    && !raw[offsets[start].clone()].ends_with(':')
                {
                    let end = (start + 1..n)
                        .find(|&k| {
                            raw[offsets[k - 1].end..offsets[k].start].contains('\n')
                                || raw[offsets[k - 1].clone()]
                                    .ends_with(['.', '?', '!', '؟', '؛', ';', '…'])
                        })
                        .unwrap_or(n);
                    let (predicted, confidence) = classify(&words[start..end]);
                    let compatible = kind == predicted
                        || matches!((kind, predicted), (Title | Sub, Title | Sub));
                    let reject = if predicted == Body {
                        confidence >= 0.45
                    } else {
                        confidence >= 0.55
                    };
                    if reject && !compatible {
                        return false;
                    }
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
                let paused_here = self
                    .pauses
                    .binary_search(&(offsets[j].start as u32))
                    .is_ok();
                let marker = command(&words[j..], !smart).is_some_and(|_| {
                    !smart || prev.ends_with(['،', ',']) || paused_here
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
                if intro {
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
                let interrogative = words[i..j].iter().any(|w| {
                    matches!(
                        w.as_str(),
                        "چیست"
                            | "چیه"
                            | "چطور"
                            | "چطوره"
                            | "چرا"
                            | "کجا"
                            | "کدام"
                            | "کدوم"
                            | "چند"
                            | "چقدر"
                            | "آیا"
                            | "کی"
                            | "کیه"
                            | "چگونه"
                            | "what"
                            | "which"
                            | "where"
                            | "when"
                            | "why"
                            | "how"
                            | "who"
                            | "whose"
                    )
                });
                if !interrogative
                    && !phrase.contains("نباید")
                    && !phrase.contains("دیروز")
                    && words[i..j].iter().take(2).any(|w| w == "باید")
                {
                    return Task;
                }
                let (mut fallback, confidence) = classify(&words[i..j]);
                // The style model is tiny, so out-of-domain prose can look
                // confidently like a heading, code block or quote.  Without
                // an explicit spoken command or list cue, only styles whose
                // wording is self-evident may be inferred from content:
                // questions, direct tasks, and bold/italic requests.
                if fallback == Bullet && list.is_none() {
                    fallback = Body;
                }
                let threshold = match fallback {
                    Question => 0.60,
                    Task if !interrogative => 0.75,
                    Bold | Italic => 0.90,
                    Title if !interrogative && (2..=6).contains(&(j - i)) => 0.997,
                    _ => f32::INFINITY,
                };
                if fallback != Body && confidence >= threshold {
                    fallback
                } else if fallback == Body && confidence >= 0.72 {
                    Body
                } else {
                    neural::phrase(&words[i..j])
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
                Bold => format!("**{s}**"),
                Italic => format!("*{s}*"),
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
    fn prose_with_formatting_words_stays_body() {
        for raw in [
            "Bold text is hard to read on a small screen.",
            "Italic formatting is supported in the editor.",
            "Bullet points make the notes easier to scan.",
            "Code block examples are helpful for new users.",
            "Code examples are helpful for new users.",
            "Heading styles are available in the toolbar.",
            "Quote this price in the final email.",
            "Important note was on the table yesterday.",
            "Important notes are saved in the shared folder.",
            "Our team uses bullet points in every weekly update.",
            "You can add a heading to any section of the document.",
            "This question came up during the meeting.",
            "Subheading text should be smaller than the heading.",
            "Quote of the day is displayed in the lobby.",
            "Code is deployed every Friday.",
            "نکته مهم را در حاشیه صفحه نوشتم.",
            "بولد کردن کلمات در این برنامه ممکن است.",
            "ایتالیک کردن عنوان در این سند مجاز است.",
            "بولت گذاشتن در این سند اختیاری است.",
            "مهم است که این نکته را یادداشت کنم.",
            "عنوان این کتاب خیلی طولانی است.",
            "نکته مهم این جلسه را یادداشت کردم.",
            "این پرسش را در گزارش نوشتم.",
        ] {
            assert_eq!(render(raw), raw, "{raw}");
        }
    }
    #[test]
    fn real_prose_is_not_reformatted() {
        for raw in [
            "تهران، پرجمعیت‌ترین شهر و پایتخت ایران، مرکز استان تهران است.",
            "این کتاب (به انگلیسی: The Book) دربارهٔ اینکه آیا ماشین‌ها می‌توانند یاد بگیرند توضیح می‌دهد.",
            "این مسئله را باید مهم‌ترین موضوع جلسه دانست.",
            "برنامه‌نویسی شامل عمل‌هایی مثل: تحلیل، ایجاد الگوریتم‌ها و تست است.",
            "آهنگ بارون",
            "پیش‌بینی هفته چیست",
            "تنظیمات هشدار",
            "ساکت",
            "قهوه",
            "رویداد جدید",
            "یک لیست جدید شروع کن",
        ] {
            assert_eq!(render(raw), raw, "{raw}");
        }
        assert_eq!(render("My trip"), "# My trip");
    }
    #[test]
    fn explicit_commands_still_format() {
        for (raw, want) in [
            ("heading Quarterly results", "# Quarterly results"),
            ("subheading Customer feedback", "## Customer feedback"),
            ("bullet fresh basil", "- fresh basil"),
            ("quote the early bird gets the worm", "> the early bird gets the worm"),
            (
                "important note bring your passport",
                "> **bring your passport**",
            ),
            ("code block npm install", "```\nnpm install\n```"),
            ("bold total amount", "**total amount**"),
            ("italic foreign phrase", "*foreign phrase*"),
            ("todo renew passport", "- [ ] renew passport"),
            ("numbered item buy milk", "1. buy milk"),
            ("new paragraph back to normal", "back to normal"),
            ("عنوان نتایج سه ماهه", "# نتایج سه ماهه"),
            ("زیر عنوان بازخورد مشتری", "## بازخورد مشتری"),
            ("بولت ریحان تازه", "- ریحان تازه"),
            ("نقل قول علم نور است", "> علم نور است"),
            ("نکته مهم پاسپورت را بیاور", "> **پاسپورت را بیاور**"),
            ("شروع کد چاپ سلام", "```\nچاپ سلام\n```"),
            ("بولد مبلغ نهایی", "**مبلغ نهایی**"),
            ("ایتالیک عبارت خارجی", "*عبارت خارجی*"),
            ("تسک تمدید پاسپورت", "- [ ] تمدید پاسپورت"),
            ("پاراگراف جدید برگردیم به متن عادی", "برگردیم به متن عادی"),
        ] {
            assert_eq!(render(raw), want, "{raw}");
        }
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
