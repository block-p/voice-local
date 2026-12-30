use super::*;
glyph!(
    GLOBE,
    "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM3 12h18M12 3c-5 5-5 13 0 18 5-5 5-13 0-18Z"
);
glyph!(LINES, "M3 10v4M7.5 6v12M12 3v18M16.5 7v10M21 10v4");
glyph!(DOC, "M4 5h16M4 10h12M4 15h16M4 20h8");
glyph!(LOAD, "M12 3a9 9 0 1 0 9 9");

pub(super) struct Theme {
    motion: bool,
    pub(super) ink: Color,
    pub(super) muted: Color,
    pub(super) accent: Color,
    pub(super) surface: Color,
    pub(super) edge: Color,
}
impl Theme {
    fn new(cx: &Cx<Voice>) -> Self {
        Self {
            motion: !cx.is_reduced_motion(),
            ink: color("#ece9e7"),
            muted: color("#928e8e"),
            accent: color("#ec234a"),
            surface: color("#111112"),
            edge: color("#303033"),
        }
    }
    pub(super) fn glass(&self, e: El, r: f32) -> El {
        e.radius(r.min(6.))
            .border_linear_gradient(
                1.,
                0.,
                [
                    (0., self.edge),
                    (0.42, self.edge),
                    (0.72, self.edge),
                    (1., self.edge),
                ],
            )
            .fill(self.surface)
    }
    fn appear(&self, e: El) -> El {
        if !self.motion {
            return e;
        }
        e.transition(Transition::opacity().combined(Transition::offset(0., 7.)))
            .transition_motion(Spring::new(0.34, 0.05), Spring::new(0.16, 0.))
    }
    fn sky(&self) -> El {
        col().w_full().h_full().items_center().fill(color("#0b0b0c"))
    }
}

fn spectrum(s: &Voice, t: &Theme, n: usize, left: bool) -> El {
    let tint = if s.live { t.accent } else { t.muted };
    let mut bars = row().center().gap(3.);
    for i in 0..n {
        let k = if left { i } else { n - i - 1 };
        let x = (k + 1) as f32 / n as f32;
        let amp = (0.2 + 0.8 * (k as f32 * 1.15 + 0.6).sin().abs()) * x;
        let peak = if s.live && t.motion {
            22. + s.level * 58.
        } else {
            32.
        };
        let mut bar = el()
            .key(format!("wave{i}"))
            .size(2., 3. + amp * peak.min(34.))
            .radius(1.)
            .fill(tint.alpha(0.36 + x * 0.5));
        if t.motion && s.live {
            bar = bar.motion(Spring::new(0.19, 0.08));
        }
        bars = bars.child(bar);
    }
    bars
}

fn orb(s: &Voice, t: &Theme, w: f32, compact: bool) -> El {
    let d = if compact { 84. } else { 96. };
    let outer = d + 14.;
    let n = (((w - outer - 68.) / 8.).floor() as usize).clamp(0, 16);
    let icon_color = if s.live { t.accent } else { t.ink };
    let mut halo = el()
        .absolute(0., 0.)
        .size(outer, outer)
        .radius(outer / 2.)
        .border_gradient(1., t.edge, if s.live { t.accent } else { t.edge })
        .fill(t.surface);
    if t.motion && s.live {
        halo = halo.looping(
            LoopSpec::scale(1.7, 0., 0.98, 1.035).fps(20.),
        );
    } else if t.motion && (!s.ready || s.busy) {
        halo = halo.looping(LoopSpec::scale(1.6, 0., 0.985, 1.028));
    }
    let ring_color = if s.live {
        t.accent
    } else if s.busy || !s.ready {
        t.accent.alpha(0.55)
    } else {
        t.muted
    };
    let mut lens = el()
        .key("lens")
        .size(d, d)
        .center()
        .radius(d * 0.5)
        .fill(t.surface)
        .border_gradient(1.5, t.edge, ring_color)
        .child(icon(&MIC, d * 0.39).color(icon_color));
    if t.motion && s.live {
        lens = lens
            .scale(1. + s.level * 0.035)
            .motion(Spring::new(0.23, 0.08));
    }
    let ring = el()
        .size(outer, outer)
        .center()
        .radius(outer / 2.)
        .child(halo)
        .child(lens);
    row()
        .w_full()
        .center()
        .gap(8.)
        .h(outer + 10.)
        .child(spectrum(s, t, n, true))
        .child(tap(
            ring,
            "mic",
            if s.live {
                "Stop recording"
            } else {
                "Start recording"
            },
            s.live || s.ready && !s.busy,
        ))
        .child(spectrum(s, t, n, false))
}
fn transfer_bar(t: &Theme, fraction: f32) -> El {
    let track = row()
        .w_full()
        .h(4.)
        .radius(2.)
        .fill(t.muted.alpha(0.14))
        .clip_rounded(2.);
    if fraction >= 0. {
        track.child(
            el().w_frac(fraction.clamp(0., 1.))
                .h(4.)
                .radius(2.)
                .fill(t.accent),
        )
    } else if t.motion {
        track.child(
            el().w_frac(0.34)
                .h(4.)
                .radius(2.)
                .fill(t.accent)
                .looping(LoopSpec::slide(1.2, [-1., 0.], [3.2, 0.])),
        )
    } else {
        track.child(el().w_frac(0.55).h(4.).radius(2.).fill(t.accent.alpha(0.7)))
    }
}

fn spinners(t: &Theme, size: f32) -> El {
    let mut spin = icon(&LOAD, size).color(t.accent);
    if t.motion {
        spin = spin.looping(LoopSpec::rotation(0.95));
    }
    spin
}

fn languages_view(s: &Voice, t: &Theme) -> El {
    let mut list = col()
        .key("choices")
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .py(6.);
    for (i, name) in s.languages.iter().enumerate() {
        let mut item = row().w_full().min_h(52.).px(18.).center_y().gap(10.).child(
            label(name, 17., 500., t.ink)
                .grow(1.)
                .wrap()
                .dir_by_paragraph(),
        );
        if i == s.selected {
            item = item
                .child(icon(&CHECK, 20.).color(t.accent))
                .fill(t.accent.alpha(0.1));
        }
        list = list.child(tap(item, &format!("pick{i}"), name, true));
    }
    t.appear(
        col()
            .key("languages")
            .w_full()
            .h_full()
            .gap(12.)
            .child(
                row()
                    .center_y()
                    .justify_between()
                    .child(label("Language", 27., 700., t.ink))
                    .child(tap(
                        row()
                            .h(44.)
                            .px(12.)
                            .center()
                            .child(label("Done", 17., 600., t.accent)),
                        "close",
                        "Done",
                        true,
                    )),
            )
        .child(t.glass(list, 6.).clip_rounded(6.)),
    )
}

fn pack(s: &Voice, t: &Theme) -> El {
    let enabled = s.ready && !s.busy;
    let language = s
        .languages
        .get(s.selected)
        .map(String::as_str)
        .unwrap_or("Auto-detect language");
    let saved = s.pack.contains("Saved on device");
    let picker = tap(
        row()
            .grow(1.)
            .min_w(0.)
            .min_h(54.)
            .center_y()
            .gap(11.)
            .child(icon(&GLOBE, 22.).color(t.accent))
            .child(
                col()
                    .grow(1.)
                    .min_w(0.)
                    .gap(3.)
                    .child(label(language, 16., 600., t.ink).w_full().truncate())
                    .child(label(&s.pack, 13., 450., t.muted).w_full().wrap_anywhere()),
            )
            .child(icon(&NEXT, 15.).color(t.muted)),
        "choose",
        "Choose language",
        enabled,
    );
    let mut group = col().padding(12.).pl(17.).gap(9.).child(
        row()
            .center_y()
            .gap(10.)
            .child(picker)
            .child(el().size(1., 27.).fill(t.muted.alpha(0.22)))
            .child(tap(
                row()
                    .size(44., 44.)
                    .center()
                    .radius(5.)
                    .fill(t.accent.alpha(0.09))
                    .child(icon(if saved { &CHECK } else { &DOWN }, 20.).color(t.accent)),
                "loadModel",
                if saved {
                    "Load saved pack"
                } else {
                    "Save pack"
                },
                enabled,
            )),
    );
    if !s.download.is_empty() {
        group = group.child(
            row()
                .w_full()
                .center_y()
                .gap(7.)
                .child(spinners(t, 15.))
                .child(label(&s.download, 13., 550., t.accent).grow(1.).wrap()),
        );
        group = group.child(transfer_bar(t, s.progress));
    }
    t.glass(group, 26.)
}

fn transcript_view(s: &Voice, t: &Theme, height: f32) -> El {
    let has = !s.transcript.is_empty();
    let head = row()
        .center_y()
        .gap(3.)
        .child(
            label(
                if s.notes.mode == Mode::Raw {
                    "Raw"
                } else {
                    "Notes"
                },
                19.,
                650.,
                t.ink,
            )
            .grow(1.),
        )
        .child(
            button("export", "", &DOWN, t.accent, has).label(if s.notes.mode == Mode::Raw {
                "Download text"
            } else {
                "Download Markdown"
            }),
        )
        .child(
            button(
                "copyTranscript",
                if s.copied { "Copied" } else { "Copy" },
                if s.copied { &CHECK } else { &COPY },
                t.accent,
                has,
            )
            .px(6.),
        )
        .child(button(
            "Clear transcript",
            "",
            &CLEAR,
            t.muted,
            has && !s.busy,
        ));
    let mut body = col()
        .key("words")
        .h(height)
        .scroll(ScrollSpec::stick_bottom());
    if has && s.notes.mode != Mode::Raw {
        body = super::formatting::document(s, t, body);
    } else if has {
        let mut words = label(&s.transcript, 19., 450., t.ink)
            .w_full()
            .wrap_anywhere()
            .selectable(true);
        if s.live {
            let end = s.transcript.trim_end().len();
            let start = s.transcript[..end]
                .split_whitespace()
                .next_back()
                .map_or(end, |word| end - word.len());
            if start < end {
                words = words.spans(vec![Span::new(start, end).color(t.accent)]);
            }
        }
        for (i, &(a, b)) in s.links.iter().enumerate() {
            words = words.link(Link::new(a..b, i.to_string()));
            if i as i32 == s.active {
                words = words.spans(vec![Span::new(a, b).bg(t.accent.alpha(0.24), 2.)]);
            }
        }
        let words = words
            .on_link(|_: &mut Voice, id, _| action(&format!("seek{id}")))
            .dir_by_paragraph();
        body = body.child(t.appear(words.key("speech")));
    } else {
        body = body.child(
            col()
                .w_full()
                .h(height)
                .center()
                .gap(11.)
                .child(icon(if s.live { &LINES } else { &DOC }, 25.).color(t.muted.alpha(0.7)))
                .child(
                    label(
                        if s.live {
                            "Listening for speech…"
                        } else {
                            match s.notes.mode {
                                Mode::Raw => "Your words will appear here",
                                Mode::Smart => "Speak naturally to create formatted notes",
                                Mode::Dictation => {
                                    "Say “heading”, “bullet point”, “عنوان” or “مورد بعدی”"
                                }
                            }
                        },
                        15.,
                        450.,
                        t.muted,
                    )
                    .wrap()
                    .align(rune::Align::Center),
                ),
        );
    }
    let mut panel = col()
        .px(18.)
        .pt(9.)
        .pb(14.)
        .gap(8.)
        .child(head)
        .child(super::formatting::modes(s, t))
        .child(body);
    if s.audio {
        panel = panel.child(
            row()
                .center_y()
                .justify_between()
                .child(button(
                    "play",
                    if s.playing { "Pause" } else { "Play" },
                    if s.playing { &PAUSE } else { &PLAY },
                    t.accent,
                    !s.busy,
                ))
                .child(label(&s.elapsed, 14., 500., t.muted)),
        );
    }
    t.glass(panel, 6.)
}

pub(super) fn view(s: &Voice, cx: &mut Cx<Voice>) -> El {
    let t = Theme::new(cx);
    let (w, h) = cx.window_size();
    let compact = h < 730. || w < 355.;
    let root = t.sky();
    let page = col()
        .w_full()
        .max_w(580.)
        .h_full()
        .px(if compact { 12. } else { 18. })
        .pt(10.)
        .gap(8.);
    if s.notes.editing.is_some() {
        return root.child(page.pb(14.).child(super::formatting::chooser(s, &t)));
    }
    if s.choosing {
        return root.child(page.pb(14.).child(languages_view(s, &t)));
    }
    let header = row()
        .h(50.)
        .center_y()
        .px(3.)
        .gap(9.)
        .child(icon(&LINES, 27.).color(t.accent))
        .child(label("Voice local", 22., 700., t.ink).grow(1.))
        .child(
            row()
                .center_y()
                .gap(5.)
                .child(icon(&LOCK, 15.).color(t.muted))
                .child(label("On-device", 13., 550., t.muted)),
        );
    let title = if s.live {
        "Tap to stop"
    } else if s.busy && s.audio {
        "Transcribing"
    } else if !s.ready || s.busy {
        "Preparing…"
    } else {
        "Tap to record"
    };
    let mut hero = col()
        .w_full()
        .items_center()
        .gap(5.)
        .py(if compact { 4. } else { 11. })
        .child(orb(s, &t, w.min(580.), compact))
        .child(tap(
            row()
                .center()
                .h(44.)
                .px(12.)
                .radius(4.)
                .child(label(title, 19., 600., t.accent)),
            "mic-caption",
            title,
            s.live || s.ready && !s.busy,
        ));
    if !s.status.is_empty() && s.status != "Ready to record" {
        hero = hero.child(
            label(&s.status, 14., 500., t.muted)
                .w_full()
                .wrap_anywhere()
                .align(rune::Align::Center),
        );
    }
    if !s.engine.is_empty() {
        let marker = if s.engine_done {
            icon(&CHECK, 15.).color(t.accent)
        } else {
            spinners(&t, 15.)
        };
        let mut engine_row = col()
            .w_full()
            .max_w(320.)
            .items_center()
            .gap(5.)
            .child(
                row()
                    .center()
                    .gap(6.)
                    .child(marker)
                    .child(
                        label(
                            &s.engine,
                            13.,
                            500.,
                            if s.engine_done { t.ink } else { t.muted },
                        )
                        .wrap()
                        .align(rune::Align::Center),
                    ),
            );
        if !s.engine_done {
            engine_row = engine_row.child(transfer_bar(&t, s.engine_progress));
        }
        hero = hero.child(engine_row);
    }
    let area = (h - if compact { 578. } else { 645. }).clamp(132., 400.);
    let mut actions = row().center().gap(16.).px(18.).min_h(52.).child(button(
        "filebtn",
        "Import audio",
        &FILE,
        t.accent,
        s.ready && !s.busy,
    ));
    if s.saved {
        actions = actions.child(button("save", "Save audio", &DOWN, t.accent, true));
    }
    let content = col()
        .key("main")
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .gap(if compact { 10. } else { 15. })
        .pb(16.)
        .child(hero)
        .child(pack(s, &t))
        .child(transcript_view(s, &t, area))
        .child(t.glass(actions.self_center(), 26.))
        .child(
            row()
                .center()
                .gap(18.)
                .children(["TinyASR", "Rune"].map(|k| {
                    tap(
                        row().h(44.).center().child(label(k, 13., 500., t.muted)),
                        k,
                        k,
                        true,
                    )
                })),
        );
    root.child(page.child(header).child(content))
}
