//! MessageReader: agentui's `src/components/message-reader.tsx`, written by
//! hand: a message to read
//! on its own over the conversation: its title, a search of its text
//! alone, its actions, its outline beside it and how far the reader is,
//! its text in a scroll; on a phone the whole screen, with back, and a bar
//! with the outline, search, how far and the actions.
// tsx2rs-override: src/components/message-reader.tsx#MessageReader
// source-sha256: 651d39bd725ac22014f9e31154804574c548cb2c26495c8ff5fd85749f4a7b61
// source-rev: 00d0a93

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use nsh_core::{
    LineHeight, RevealOptions, ScrollAlignment,
    element::{Idiom, KeyOptions},
    keymap::When,
    prelude::*,
};

use crate::components::markdown::{
    MarkdownFindAnchor, MarkdownProseSize, ReaderHeadingTarget, count_markdown_find_matches,
    markdown,
};
use crate::components::message_outline::{OutlineHeading, message_outline};
use crate::func::Func;
use crate::popup::{ModalLook, ModalPlace, Naming, PopupParts};
use crate::scroll::scroll;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

type Matches = Func<dyn Fn(f64, f64) -> SharedString>;

/// agentui's `MessageReaderLabels`: its outline's words and these.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MessageReaderLabels {
    /// The outline's name: "On this answer".
    #[prop(default = MessageReaderLabels::default().title)]
    pub title: SharedString,
    /// The outline's button to the previous section: "Previous section".
    #[prop(default = MessageReaderLabels::default().previous)]
    pub previous: SharedString,
    /// The outline's button to the next section: "Next section".
    #[prop(default = MessageReaderLabels::default().next)]
    pub next: SharedString,
    /// The search field's name: "Search in message".
    #[prop(default = MessageReaderLabels::default().search)]
    pub search: SharedString,
    /// Where the match shown is: "2 of 6".
    #[prop(default = MessageReaderLabels::default().matches)]
    pub matches: Matches,
    /// "No results".
    #[prop(default = MessageReaderLabels::default().no_matches)]
    pub no_matches: SharedString,
    /// "Previous match".
    #[prop(default = MessageReaderLabels::default().previous_match)]
    pub previous_match: SharedString,
    /// "Next match".
    #[prop(default = MessageReaderLabels::default().next_match)]
    pub next_match: SharedString,
    /// The button that closes it: "Close".
    #[prop(default = MessageReaderLabels::default().close)]
    pub close: SharedString,
    /// On a phone, the button that goes back to the conversation: "Back".
    #[prop(default = MessageReaderLabels::default().back)]
    pub back: SharedString,
    /// On a phone, the button that shows the outline: "Outline".
    #[prop(default = MessageReaderLabels::default().outline)]
    pub outline: SharedString,
}

impl Default for MessageReaderLabels {
    fn default() -> Self {
        Self {
            title: "On this answer".into(),
            previous: "Previous section".into(),
            next: "Next section".into(),
            search: "Search in message".into(),
            matches: Func(
                Rc::new(|i: f64, n: f64| SharedString::from(format!("{i} of {n}")))
                    as Rc<dyn Fn(f64, f64) -> SharedString>,
            ),
            no_matches: "No results".into(),
            previous_match: "Previous match".into(),
            next_match: "Next match".into(),
            close: "Close".into(),
            back: "Back".into(),
            outline: "Outline".into(),
        }
    }
}

/// A section of a message: from one heading to the next (the first may
/// have none).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MessageSection {
    /// `section-<n>`.
    pub id: SharedString,
    /// Its heading's words, or empty.
    pub title: SharedString,
    /// Its heading's level (0 without one).
    pub level: u8,
    /// Its Markdown, its heading's line first.
    pub source: SharedString,
}

/// An ATX heading's level and words (`## Words ##`), if the line is one.
fn heading(line: &str) -> Option<(u8, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let level = rest.len() - rest.trim_start_matches('#').len();
    if !(1..=6).contains(&level) {
        return None;
    }
    let words = &rest[level..];
    if !(words.is_empty() || words.starts_with([' ', '\t'])) {
        return None;
    }
    let words = words.trim().trim_end_matches('#').trim();
    let words: String = words
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`'))
        .collect();
    Some((level as u8, words))
}

/// A message's sections, by its ATX headings outside fenced code.
pub fn message_sections(source: &str) -> Vec<MessageSection> {
    let mut sections: Vec<MessageSection> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut start = 0;
    let mut current: Option<(u8, String)> = None;
    let mut at = 0;
    let close =
        |sections: &mut Vec<MessageSection>, from: usize, to: usize, head: Option<(u8, String)>| {
            if to > from || head.is_some() {
                let (level, title) = head.unwrap_or_default();
                sections.push(MessageSection {
                    id: format!("section-{}", sections.len()).into(),
                    title: title.into(),
                    level,
                    source: source[from..to].to_string().into(),
                });
            }
        };
    for line in source.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        let trimmed = bare.trim_start_matches(' ');
        let marker = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
        if let Some(c) = marker {
            let run = trimmed.len() - trimmed.trim_start_matches(c).len();
            if run >= 3 {
                match fence {
                    None => fence = Some((c, run)),
                    Some((open, len))
                        if open == c && run >= len && trimmed[run..].trim().is_empty() =>
                    {
                        fence = None
                    }
                    _ => {}
                }
            }
        }
        if fence.is_none()
            && marker.is_none()
            && let Some(h) = heading(bare)
        {
            close(&mut sections, start, at, current.take());
            start = at;
            current = Some(h);
        }
        at += line.len();
    }
    close(&mut sections, start, at, current);
    sections
}

/// The props of [`MessageReader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageReaderProps {
    /// Open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Its title (the dialog's name).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What it is: "Assistant · 2,140 words · 9 min".
    pub description: Prop<Option<SharedString>>,
    /// The message's Markdown.
    #[prop(default)]
    pub children: Prop<SharedString>,
    /// Icon buttons for the message, e.g. a CopyButton.
    pub actions: Prop<Option<Slot>>,
    /// At the header's end, before close: a ⋯ button; on a phone, opposite back.
    pub menu: Prop<Option<Slot>>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<MessageReaderLabels>,
    /// Pre-formatted match count string over `labels.matches` (for TSX function labels).
    pub matches_label: Prop<Option<SharedString>>,
    /// Its test id: its panel `<id>:panel`, its outline `<id>:outline`, its text `<id>:content`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`MessageReader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageReaderEvent {
    /// It opened or closed (Escape, close, back).
    #[args(open)]
    OpenChange(bool),
    /// The search match position or count changed (1-based `current`, `total`; both 0 when none).
    #[args(current, total)]
    FindChange(f64, f64),
}

/// A part's test id: the reader's with a suffix.
fn part(e: View, id: Prop<Option<SharedString>>, suffix: &str) -> View {
    match untracked(|| id.get()) {
        Some(id) => e.test_id(&format!("{id}:{suffix}")),
        None => e,
    }
}

/// agentui's `MessageReader`: over the whole window (the whole screen on
/// a phone), its title and description, its search (Return for the next
/// match, Shift-Return the one before; ⌘F or Ctrl-F), its actions and
/// menu, its outline beside the text where the dialog is wide enough, how
/// far the reader is along the top, and the text. Escape closes it.
#[component]
pub fn MessageReader(props: MessageReaderProps, cx: Scope<MessageReaderEvent>) -> impl IntoElement {
    let popup = crate::popup::Popup::held(
        move || Some(props.open.get()),
        false,
        move |open| cx.emit(MessageReaderEvent::OpenChange(open)),
        false,
    );
    let phone = matches!(idiom(), Idiom::Phone);
    view().child(crate::popup::modal(
        Some(popup),
        ModalLook {
            backdrop_id: props.test_id,
            alert: false,
            backdrop: "bg-overlay",
        },
        move || {
            if phone {
                ModalPlace::Cover
            } else {
                ModalPlace::Fill(32.0)
            }
        },
        || {},
        move |_| reader(props.clone(), popup, phone, cx).into_element(),
    ))
}

fn reader(
    props: MessageReaderProps,
    popup: crate::popup::Popup,
    phone: bool,
    cx: Scope<MessageReaderEvent>,
) -> View {
    crate::popup::naming(Naming::Title, move || Some(props.title.get()));
    crate::popup::naming(Naming::Description, move || props.description.get());
    let labels = move || props.labels.get();
    let sections = computed(move || props.children.with(|s| message_sections(s)));
    let titled = computed(move || {
        sections.with(|all| {
            let top = all
                .iter()
                .filter(|s| s.level > 0)
                .map(|s| s.level)
                .min()
                .unwrap_or(1);
            all.iter()
                .filter(|s| s.level > 0)
                .map(|s| OutlineHeading {
                    id: s.id.clone(),
                    text: s.title.clone(),
                    sub: s.level > top,
                })
                .collect::<Vec<_>>()
        })
    });
    // Where each section is in the text, its container element, and its heading element.
    type SectionPlace = (ElementRef, Rc<Cell<Option<ElementRef>>>, f32);
    let places: Rc<RefCell<HashMap<SharedString, SectionPlace>>> = Rc::default();
    let offset = signal(0.0f32);
    let viewport = signal(1.0f32);
    let height = signal(0.0f32);
    let width = signal(0.0f32);
    let percent = computed(move || {
        let room = (height.get() - viewport.get()).max(1.0);
        ((offset.get() / room).clamp(0.0, 1.0) * 100.0).round()
    });
    let tick = signal(0u32);
    let active = {
        let places = places.clone();
        computed(move || {
            tick.get();
            let line = offset.get() + viewport.get() / 4.0;
            let places = places.borrow();
            let mut at = 0;
            titled.with(|hs| {
                for (i, h) in hs.iter().enumerate() {
                    if places.get(&h.id).is_some_and(|(_, _, top)| *top <= line) {
                        at = i;
                    }
                }
            });
            at as f64
        })
    };
    let jump = {
        let places = places.clone();
        Rc::new(
            move |id: &SharedString, focus_heading: bool, defer_focus: bool| {
                if let Some((r, heading_ref, _)) = places.borrow().get(id) {
                    let mut options = RevealOptions::default();
                    options.vertical = ScrollAlignment::Start;
                    options.animated = false;
                    r.reveal(options);
                    if focus_heading {
                        let target = heading_ref.get().unwrap_or(*r);
                        if defer_focus {
                            after_answer(move || target.focus());
                        } else {
                            target.focus();
                        }
                    }
                }
            },
        )
    };
    // Its search: the matches in the sections' text, the one shown.
    let searching = signal(!phone);
    let query = signal(SharedString::default());
    let shown = signal(0usize);
    let section_matches = computed(move || {
        let q = query.get();
        let q = q.trim();
        sections.with(|all| {
            let mut spans = HashMap::with_capacity(all.len());
            let mut ids = Vec::new();
            let mut at = 0usize;
            for s in all {
                let n = count_markdown_find_matches(&s.source, q);
                spans.insert(s.id.clone(), (at, n));
                for _ in 0..n {
                    ids.push(s.id.clone());
                }
                at += n;
            }
            (ids, spans)
        })
    });
    let found = computed(move || section_matches.with(|(ids, _)| ids.clone()));
    effect(move || {
        let n = found.with(Vec::len);
        let cur = if n > 0 {
            (shown.get().min(n - 1) + 1) as f64
        } else {
            0.0
        };
        cx.emit(MessageReaderEvent::FindChange(cur, n as f64));
    });
    let scroller_ref = element_ref();
    provide_context(crate::components::clamp::ClampScroll {
        viewport: scroller_ref,
        offset: computed(move || offset.get() as f64),
    });
    provide_context(MarkdownFindAnchor {
        scroll_to: Rc::new(move |mark_ref: ElementRef| {
            spawn(async move {
                let mark = mark_ref.measure();
                let scroller = scroller_ref.measure();
                let (Some(m), Some(sc)) = (mark.await, scroller.await) else {
                    return;
                };
                if m.frame.size.height.0 <= 0.0 {
                    return;
                }
                let top = m.page.y.0 - sc.page.y.0;
                let vp_h = sc.frame.size.height.0;
                if top < 0.0 || top > vp_h - 48.0 {
                    let next_y = (offset.get_untracked() + top - vp_h / 3.0).max(0.0);
                    scroller_ref.scroll_to(Point::new(px(0.0), px(next_y)), false);
                }
            });
        }),
    });
    let go = {
        let jump = jump.clone();
        Rc::new(move |index: usize| {
            shown.set(index);
            if let Some(id) = found.with_untracked(|f| f.get(index).cloned()) {
                jump(&id, false, false);
            }
        })
    };
    let step = {
        let go = go.clone();
        Rc::new(move |by: isize| {
            let n = found.with_untracked(Vec::len) as isize;
            if n > 0 {
                go((shown.get_untracked() as isize + by).rem_euclid(n) as usize);
            }
        })
    };
    let field = element_ref();
    let open_search = move || {
        searching.set(true);
        after_answer(move || field.focus());
    };
    {
        let step = step.clone();
        let within = signal(false);
        field.on_focus_in(move || within.set(true));
        field.on_focus_out(move || within.set(false));
        effect(move || {
            if !within.get() {
                return;
            }
            let options = KeyOptions {
                when: When::Always,
                ..Default::default()
            };
            let (a, b) = (step.clone(), step.clone());
            untracked(|| {
                on_key_with("enter", options, move |_| a(1));
                on_key_with("shift+enter", options, move |_| b(-1));
            });
        });
    }
    on_key_with(
        "mod+f",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_| open_search(),
    );
    let search_field = {
        let go = go.clone();
        let step = step.clone();
        move || {
            search_field(
                field,
                query,
                found,
                shown,
                labels,
                props.matches_label,
                go.clone(),
                step.clone(),
                phone,
            )
        }
    };
    let outline_open = signal(false);
    let outline = {
        let jump = jump.clone();
        move |in_popover: bool| {
            let jump = jump.clone();
            let l = labels();
            message_outline()
                .headings(move || titled.get())
                .active(active)
                .progress(move || percent.get() as f64)
                .min_screens(0.0)
                .labels(crate::components::message_outline::MessageOutlineLabels {
                    title: l.title,
                    previous: l.previous,
                    next: l.next,
                    ..Default::default()
                })
                .on_select(move |id: &SharedString| {
                    if in_popover {
                        outline_open.set(false);
                    }
                    jump(id, true, in_popover);
                    tick.update(|n| *n += 1);
                })
        }
    };
    let content = {
        let places = places.clone();
        let prose_size = if phone {
            MarkdownProseSize::ReaderPhone
        } else {
            MarkdownProseSize::Reader
        };
        scroll()
            .element_ref(&scroller_ref)
            .flex_1()
            .min_w_0()
            .on_layout(move |b: &Bounds<Points>| viewport.set(b.size.height.0.max(1.0)))
            .on_scroll(move |e: &ScrollEvent| {
                offset.set(e.offset.y.0);
                viewport.set(e.size.height.0.max(1.0));
                height.set(e.content_size.height.0);
            })
            .style_with(move |s| {
                if phone {
                    s.p_4()
                } else if titled.with(Vec::len) > 1 && width.get() >= 768.0 {
                    s.pt_8().pb_8().ps_2().pe_12()
                } else {
                    s.p_8()
                }
            })
            .child(
                part(view(), props.test_id, "content")
                    .w_full()
                    .max_w(px(640.0))
                    .self_center()
                    .on_layout(move |b: &Bounds<Points>| height.set(b.size.height.0))
                    .child(each(
                        move || sections.get(),
                        |s: &MessageSection| s.id.clone(),
                        move |s, _| {
                            let r = element_ref();
                            let id = s.with_untracked(|s| s.id.clone());
                            let has_title = s.with_untracked(|s| s.level > 0);
                            let heading_slot = Rc::new(Cell::new(None));
                            places
                                .borrow_mut()
                                .insert(id.clone(), (r, heading_slot.clone(), 0.0));
                            let places = places.clone();
                            let gone = places.clone();
                            let key = id.clone();
                            let mark_id = id.clone();
                            cleanup(move || {
                                gone.borrow_mut().remove(&key);
                            });
                            let active_in_section = computed(move || {
                                let cur = shown.get();
                                section_matches.with(|(_, spans)| {
                                    let &(start, count) = spans.get(&mark_id)?;
                                    (count > 0 && cur >= start && cur < start + count)
                                        .then(|| cur - start)
                                })
                            });
                            if has_title {
                                provide_context(ReaderHeadingTarget(heading_slot));
                            }
                            view()
                                .element_ref(&r)
                                .on_layout(move |b: &Bounds<Points>| {
                                    if let Some(p) = places.borrow_mut().get_mut(&id) {
                                        p.2 = b.origin.y.0;
                                    }
                                    tick.update(|n| *n += 1);
                                })
                                .child(
                                    markdown()
                                        .prose_size(prose_size)
                                        .find_query(move || {
                                            let q = query.get();
                                            (!q.trim().is_empty()).then_some(q)
                                        })
                                        .find_active(active_in_section)
                                        .children(move || s.with(|s| s.source.clone())),
                                )
                        },
                    )),
            )
    };
    let small = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
            .text_color(color::muted_foreground())
    };
    let title_text = move || {
        text(move || props.title.get())
            .min_w_0()
            .truncate()
            .font_weight(FontWeight::SEMIBOLD)
            .style_with(|s| {
                s.text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
            })
    };
    let description = move || {
        when(
            move || props.description.with(Option::is_some),
            move || {
                text(move || props.description.get().unwrap_or_default())
                    .min_w_0()
                    .truncate()
                    .style_with(small)
            },
        )
    };
    let close_popup = move || popup.set_open(false);
    let panel = part(view(), props.test_id, "panel")
        .popup_modal()
        .relative()
        .flex_col()
        .overflow_hidden()
        .style_with(move |s| {
            let s = s
                .bg(color::popover())
                .text_color(color::popover_foreground());
            if phone {
                s
            } else {
                s.rounded(px(number::radius_2xl()))
                    .shadow(crate::theme::shadow::DIALOG.layers())
            }
        })
        .style_with(move |s| {
            crate::popup::place_popup(
                s,
                if phone {
                    ModalPlace::Cover
                } else {
                    ModalPlace::Fill(32.0)
                },
            )
        })
        // How far the reader is, along the top.
        .child(
            view()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h_0p5()
                .z_index(10)
                .accessible(false)
                .child(
                    view()
                        .h_full()
                        .w(move || relative(percent.get() / 100.0))
                        .style_with(|s| s.bg(color::foreground())),
                ),
        );
    let border = |s: nsh_core::element::StyleRefinement| s.border_color(color::border());
    if phone {
        let search_row = search_field.clone();
        panel
            .child(
                view()
                    .flex_row()
                    .h_14()
                    .flex_shrink_0()
                    .items_center()
                    .border_b(px(1.0))
                    .px_1()
                    .style_with(border)
                    .child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconLg)
                            .accessibility_label(move || Some(labels().back))
                            .on_press(close_popup)
                            .style_with(|s| s.size_11())
                            .child(glyph_stroked(|| IconName::ArrowLeft01, None, "2").size_4()),
                    )
                    .child(
                        view()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .child(title_text().max_w(relative(1.0)).text_center())
                            .child(description()),
                    )
                    .child(
                        view()
                            .size_11()
                            .items_center()
                            .justify_center()
                            .child(props.menu.place(|e| e)),
                    ),
            )
            .child(when(
                move || searching.get(),
                move || {
                    view()
                        .flex_shrink_0()
                        .border_b(px(1.0))
                        .px_4()
                        .py_2()
                        .style_with(border)
                        .child(search_row())
                },
            ))
            .child(view().flex_row().flex_1().min_h_0().child(content))
            .child({
                let outline_popup = crate::popup::Popup::held(
                    move || Some(outline_open.get()),
                    false,
                    move |v| outline_open.set(v),
                    false,
                );
                let outline = outline.clone();
                view()
                    .flex_row()
                    .h(px(52.0))
                    .flex_shrink_0()
                    .items_center()
                    .justify_around()
                    .border_t(px(1.0))
                    .px_2()
                    .style_with(border)
                    .child(
                        nsh_base::button()
                            .element_ref(&outline_popup.anchor)
                            .accessibility_label(move || Some(labels().outline))
                            .expanded(move || Some(outline_open.get()))
                            .has_popup(true)
                            .disabled(move || titled.with(Vec::len) < 2)
                            .on_press(move || outline_open.set(!outline_open.get_untracked()))
                            .size_11()
                            .items_center()
                            .justify_center()
                            .style_with(|s| s.rounded(px(number::radius_lg())))
                            .hover(|s| s.style_with(|s| s.bg(color::muted())))
                            .child(glyph_stroked(|| IconName::ListView, None, "2").size_5()),
                    )
                    .child(crate::popup::positioner(
                        Some(outline_popup),
                        None,
                        || {},
                        move |o| {
                            let outline = outline.clone();
                            o.placement(|| Placement::Top)
                                .align(|| Align::Start)
                                .offset(|| px(4.0))
                                .z_index(50)
                                .child(
                                    view()
                                        .popup_dialog()
                                        .optional_label(move || Some(labels().title))
                                        .p_3()
                                        .shadow_md()
                                        .style_with(|s| {
                                            s.rounded(px(number::radius_2xl()))
                                                .bg(color::popover())
                                                .text_color(color::popover_foreground())
                                        })
                                        .child(outline(true)),
                                )
                        },
                    ))
                    .child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconLg)
                            .accessibility_label(move || Some(labels().search))
                            .pressed(move || searching.get())
                            .on_press(move || {
                                if searching.get_untracked() {
                                    searching.set(false);
                                } else {
                                    open_search();
                                }
                            })
                            .style_with(move |s| {
                                let s = s.size_11();
                                if searching.get() {
                                    s.bg(color::muted())
                                } else {
                                    s
                                }
                            })
                            .child(glyph_stroked(|| IconName::Search01, None, "2").size_5()),
                    )
                    .child(
                        text(move || SharedString::from(format!("{}%", percent.get())))
                            .tabular_nums()
                            .style_with(|s| {
                                s.text_size(px(number::text_sm()))
                                    .line_height(LineHeight::Points(px(number::leading_sm())))
                                    .text_color(color::muted_foreground())
                            }),
                    )
                    .child(props.actions.place(|e| e.flex_row().items_center()))
            })
    } else {
        panel
            .child(
                view()
                    .flex_row()
                    .h_14()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .border_b(px(1.0))
                    .ps_6()
                    .pe_3()
                    .style_with(border)
                    .child(title_text())
                    .child(description())
                    .child(
                        view()
                            .flex_row()
                            .ms(Length::Auto)
                            .flex_shrink_0()
                            .items_center()
                            .gap_0p5()
                            .child(view().me_2().w_56().child(search_field()))
                            .child(props.actions.place(|e| e.flex_row().items_center()))
                            .child(props.menu.place(|e| e))
                            .child(
                                button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .accessibility_label(move || Some(labels().close))
                                    .on_press(close_popup)
                                    .child(
                                        glyph_stroked(|| IconName::Cancel01, None, "2").size_4(),
                                    ),
                            ),
                    ),
            )
            .child(
                view()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                    // Its outline beside the text where the dialog is wide enough for both.
                    .child(when(
                        move || titled.with(Vec::len) > 1 && width.get() >= 768.0,
                        move || {
                            part(view(), props.test_id, "outline")
                                .w_60()
                                .flex_shrink_0()
                                .p_6()
                                .child(outline(false))
                        },
                    ))
                    .child(content),
            )
    }
}

/// agentui's inline `ViewerFind`: a quiet filled field, its search icon,
/// and while there is a query, where the match shown is and the previous
/// and next match.
#[allow(clippy::too_many_arguments)]
fn search_field(
    field: ElementRef,
    query: Signal<SharedString>,
    found: Memo<Vec<SharedString>>,
    shown: Signal<usize>,
    labels: impl Fn() -> MessageReaderLabels + Copy + 'static,
    matches_label: Prop<Option<SharedString>>,
    go: Rc<dyn Fn(usize)>,
    step: Rc<dyn Fn(isize)>,
    phone: bool,
) -> View {
    let finding = move || !query.with(|q| q.trim().is_empty());
    let total = move || found.with(Vec::len);
    let (back, on) = (step.clone(), step);
    view()
        .relative()
        .flex_row()
        .w_full()
        .items_center()
        .border_1()
        .style_with(move |s| {
            let s = s
                .border_color(color::border())
                .bg(color::muted().opacity(0.5))
                .rounded(px(number::radius_lg()));
            if phone { s.h_9() } else { s.h_7() }
        })
        .child(
            view()
                .absolute()
                .left_2()
                .top_0()
                .bottom_0()
                .justify_center()
                .accessible(false)
                .child(glyph_stroked(|| IconName::Search01, Some(IconTone::Muted), "2").size_4()),
        )
        .child(
            nsh_core::element::input()
                .element_ref(&field)
                .test_id("conversation-find-input")
                .optional_label(move || Some(labels().search))
                .placeholder(move || labels().search.to_string())
                .value(move || query.get().to_string())
                .on_change(move |v: &str| {
                    query.set(SharedString::from(v.to_owned()));
                    go(0);
                })
                .flex_1()
                .min_w_0()
                .h_full()
                .pl_8()
                .pr_2()
                .style_with(move |s| {
                    let s = s
                        .bg(AdaptiveColor::TRANSPARENT)
                        .text_color(color::foreground())
                        .placeholder_color(color::muted_foreground());
                    if phone {
                        s.text_size(px(number::text_base()))
                    } else {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                    }
                }),
        )
        .child(when(finding, move || {
            let (back, on) = (back.clone(), on.clone());
            view()
                .flex_row()
                .items_center()
                .pr_1()
                .child(
                    text(move || {
                        let n = total();
                        if n > 0 {
                            matches_label.get().unwrap_or_else(|| {
                                (labels().matches)((shown.get().min(n - 1) + 1) as f64, n as f64)
                            })
                        } else {
                            labels().no_matches
                        }
                    })
                    .whitespace_nowrap()
                    .tabular_nums()
                    .px_1()
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::subtle_foreground())
                    }),
                )
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconXs)
                        .accessibility_label(move || Some(labels().previous_match))
                        .disabled(move || total() == 0)
                        .on_press(move || back(-1))
                        .child(glyph_stroked(|| IconName::ArrowUp02, None, "2").size_4()),
                )
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconXs)
                        .accessibility_label(move || Some(labels().next_match))
                        .disabled(move || total() == 0)
                        .on_press(move || on(1))
                        .child(glyph_stroked(|| IconName::ArrowDown02, None, "2").size_4()),
                )
        }))
}
