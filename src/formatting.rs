use super::aurora::Theme;
use super::*;
use notes::Kind::*;
glyph!(EDIT, "M4 6h16M4 11h10M4 16h6M13 20l1-4 6-6 3 3-6 6Z");
glyph!(BOX, "M6 4h12q2 0 2 2v12q0 2-2 2H6q-2 0-2-2V6q0-2 2-2Z");

pub(super) fn modes(s: &Voice, t: &Theme) -> El {
    let mut bar = row().w_full().h(46.).padding(2.).radius(4.).fill(t.surface);
    for (mode, key, name) in [
        (Mode::Raw, "raw", "Raw"),
        (Mode::Smart, "smart", "Smart"),
        (Mode::Dictation, "dictate", "Dictation"),
    ] {
        let on = s.notes.mode == mode;
        let mut tab = row().grow(1.).center().radius(3.).min_h(44.).child(label(
            name,
            14.,
            if on { 650. } else { 500. },
            if on { t.accent } else { t.ink },
        ));
        if on {
            tab = tab.fill(t.edge);
        }
        bar = bar.child(tap(tab, key, name, true).checked(on));
    }
    bar
}

pub(super) fn chooser(s: &Voice, t: &Theme) -> El {
    let i = s.notes.editing.unwrap();
    let block = &s.notes.blocks[i];
    let mut list = col()
        .key("styles")
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .py(8.);
    for (j, &(kind, title)) in STYLES.iter().enumerate() {
        let mut option = row()
            .min_h(48.)
            .px(18.)
            .center_y()
            .child(label(title, 17., 500., t.ink).grow(1.));
        if block.kind == kind {
            option = option
                .fill(t.accent.alpha(0.09))
                .child(icon(&CHECK, 20.).color(t.accent));
        }
        list = list.child(tap(option, &format!("style-{j}"), title, true));
    }
    col()
        .w_full()
        .h_full()
        .gap(12.)
        .child(
            row()
                .center_y()
                .justify_between()
                .child(label("Format block", 24., 700., t.ink))
                .child(tap(
                    row()
                        .h(44.)
                        .center()
                        .px(8.)
                        .child(label("Cancel", 16., 600., t.accent)),
                    "close-format",
                    "Cancel",
                    true,
                )),
        )
        .child(
            label(&s.transcript[block.range.clone()], 16., 450., t.muted)
                .w_full()
                .wrap()
                .max_lines(3)
                .dir_by_paragraph(),
        )
        .child(t.glass(list, 6.).clip_rounded(6.))
}

pub(super) fn document(s: &Voice, t: &Theme, mut body: El) -> El {
    body = body.gap(6.);
    for (i, b) in s.notes.blocks.iter().enumerate() {
        let value = s.notes.display(&s.transcript, b);
        let original = value == &s.transcript[b.range.clone()];
        // One byte for one byte, so word playback links keep their offsets.
        let flat;
        let value = if s.notes.mode == Mode::Smart && b.kind == Body && value.contains(['\r', '\n'])
        {
            flat = value.replace(['\r', '\n'], " ");
            flat.as_str()
        } else {
            value
        };
        let (size, weight) = match b.kind {
            Title => (23., 700.),
            Sub => (20., 650.),
            Bold => (17., 700.),
            Question | Important => (17., 650.),
            Code => (15., 450.),
            _ => (17., 450.),
        };
        let mut words = label(
            value,
            size,
            weight,
            if b.kind == Done { t.muted } else { t.ink },
        )
        .w_full()
        .wrap_anywhere()
        .selectable(true);
        if b.kind == Code {
            words = words.font(TextStyle::new(size, weight).mono());
        } else if b.kind == Italic {
            words = words.font(TextStyle::new(size, weight).mono().italic());
        }
        let first = s.links.partition_point(|&(_, end)| end <= b.range.start);
        for (j, &(start, end)) in s.links.iter().enumerate().skip(first) {
            if !original || start >= b.range.end {
                break;
            }
            let a = start.max(b.range.start) - b.range.start;
            let z = end.min(b.range.end) - b.range.start;
            if a >= z {
                continue;
            }
            words = words.link(Link::new(a..z, j.to_string()));
            if j as i32 == s.active {
                words = words.spans(vec![Span::new(a, z).bg(t.accent.alpha(0.23), 2.)]);
            }
        }
        let rtl = value
            .chars()
            .find(|c| c.is_alphabetic())
            .is_some_and(|c| matches!(c, '\u{0590}'..='\u{08ff}'));
        let mut line = row().grow(1.).min_w(0.).gap(6.).center_y();
        if rtl {
            line = line.dir(rune::Direction::Rtl);
        }
        let marker =
            match b.kind {
                Bullet => Some(label("•", 21., 600., t.accent)),
                Number => Some(label(&format!("{}.", b.number), 16., 600., t.accent)),
                Task | Done => Some(tap(
                    row().size(44., 44.).center().radius(4.).child(
                        icon(if b.kind == Task { &BOX } else { &CHECK }, 22.).color(t.accent),
                    ),
                    &format!("toggle-{i}"),
                    if b.kind == Task {
                        "Complete task"
                    } else {
                        "Reopen task"
                    },
                    !s.busy,
                )),
                Quote | Important => Some(el().w(3.).min_h(32.).radius(2.).fill(t.accent)),
                _ => None,
            };
        if let Some(m) = marker {
            line = line.child(m);
        }
        if matches!(b.kind, Code | Important | Quote) {
            line = line.padding(8.).radius(4.).fill(t.accent.alpha(0.075));
        }
        let words = words
            .on_link(|_: &mut Voice, id, _| action(&format!("seek{id}")))
            .dir_by_paragraph();
        line = line.child(col().grow(1.).min_w(0.).child(words));
        let mut block = row()
            .key(format!("block-{}", b.range.start))
            .w_full()
            .min_h(44.)
            .center_y()
            .child(line);
        if !s.busy {
            block = block.child(tap(
                row()
                    .size(44., 44.)
                    .radius(4.)
                    .center()
                    .child(icon(&EDIT, 17.).color(t.muted)),
                &format!("edit-{i}"),
                "Format block",
                true,
            ));
        }
        body = body.child(block);
    }
    body
}
