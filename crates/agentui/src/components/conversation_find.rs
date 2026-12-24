//! ConversationFind: agentui's `src/components/conversation-find.tsx`,
//! written by hand: find
//! in a conversation's messages, agentui's floating find bar (its search
//! icon, the field, where the match gone to is, the previous and next
//! match, close), over the messages' text as data.
// tsx2rs-override: src/components/conversation-find.tsx#ConversationFind
// source-sha256: a546e855a4f1c947fb1537426c37d97d2e1601a61460f3109287d387fc7981fd
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    LineHeight,
    element::{Idiom, KeyOptions},
    keymap::{OverFocused, When},
    prelude::*,
};

use crate::func::Func;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::icon::{IconName, glyph_stroked};

type Count = Func<dyn Fn(f64, f64, bool) -> SharedString>;

/// agentui's `ConversationFindLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ConversationFindLabels {
    /// The field's name and placeholder, and the button that opens it:
    /// "Find in conversation".
    #[prop(default = ConversationFindLabels::default().find)]
    pub find: SharedString,
    /// "Previous match".
    #[prop(default = ConversationFindLabels::default().previous)]
    pub previous: SharedString,
    /// "Next match".
    #[prop(default = ConversationFindLabels::default().next)]
    pub next: SharedString,
    /// "Close find".
    #[prop(default = ConversationFindLabels::default().close)]
    pub close: SharedString,
    /// "3 of 12"; past the cap, `more` and "3 of 1000+".
    #[prop(default = ConversationFindLabels::default().count)]
    pub count: Count,
    /// Nothing found: "No results".
    #[prop(default = ConversationFindLabels::default().none)]
    pub none: SharedString,
}

impl Default for ConversationFindLabels {
    fn default() -> Self {
        Self {
            find: "Find in conversation".into(),
            previous: "Previous match".into(),
            next: "Next match".into(),
            close: "Close find".into(),
            count: Func(Rc::new(|i: f64, n: f64, more: bool| {
                SharedString::from(format!("{i} of {n}{}", if more { "+" } else { "" }))
            }) as Rc<dyn Fn(f64, f64, bool) -> SharedString>),
            none: "No results".into(),
        }
    }
}

/// A message to find in: its id and its text.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ConversationFindItem {
    /// The message's id.
    pub id: SharedString,
    /// Its text, as found in.
    pub text: SharedString,
}

/// A match: the message's id, where in its text (UTF-16 offsets, from
/// `start` up to, not with, `end`), and its text.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ConversationMatch {
    /// The message's id.
    pub id: SharedString,
    /// Where it starts in the text.
    pub start: f64,
    /// Where it ends.
    pub end: f64,
    /// The message's text.
    pub text: SharedString,
}

/// The matches kept, counted and shown: past it, "1000+".
const MATCH_LIMIT: usize = 1000;

/// Case-insensitive NFKC matches as merged UTF-16 ranges in the original text.
pub fn text_matches(text: &str, query: &str) -> Vec<(usize, usize)> {
    super::search_highlight::search_matches_utf16(text, &[query.to_owned().into()])
        .into_iter()
        .map(|found| (found.start, found.end))
        .collect()
}

/// The matches of a query in the messages, in order, up to 1000, and
/// whether there are more (the TSX library's `findConversationMatches`).
pub fn find_conversation_matches(
    items: &[ConversationFindItem],
    query: &str,
) -> (Vec<ConversationMatch>, bool) {
    find_conversation_matches_limited(items, query, MATCH_LIMIT)
}

/// Same as [`find_conversation_matches`] with a caller-provided cap.
pub fn find_conversation_matches_limited(
    items: &[ConversationFindItem],
    query: &str,
    limit: usize,
) -> (Vec<ConversationMatch>, bool) {
    let mut matches = Vec::new();
    if query.is_empty() {
        return (matches, false);
    }
    for item in items {
        for (start, end) in text_matches(&item.text, query) {
            if matches.len() == limit {
                return (matches, true);
            }
            matches.push(ConversationMatch {
                id: item.id.clone(),
                start: start as f64,
                end: end as f64,
                text: item.text.clone(),
            });
        }
    }
    (matches, false)
}

/// The props of [`ConversationFind`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationFindProps {
    /// The messages, in order.
    #[prop(default)]
    pub items: Prop<Vec<ConversationFindItem>>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// Open at first (uncontrolled).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<ConversationFindLabels>,
    /// Where the match gone to is, over `labels.count` (TSX's function label).
    pub count_label: Prop<Option<SharedString>>,
    /// The conversation wrapped by this find scope: Cmd+F / Ctrl+F opens find
    /// only while focus is inside this container (as in agentui), not window-wide.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ConversationFind`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationFindEvent {
    /// It opened or closed.
    #[args(open)]
    OpenChange(bool),
    /// It closed (its query cleared).
    Close,
    /// The reader goes to a match (typing, Return, the buttons): reveal
    /// what folds it, then scroll to its message.
    #[args(found)]
    Reveal(ConversationMatch),
    /// The current match or the query changed (none while closed), for
    /// the messages' highlights.
    #[args(found, query)]
    MatchChange(Option<ConversationMatch>, SharedString),
    /// Where the current match is: its place, the total, more past the cap.
    #[args(current, total, more)]
    Status(f64, f64, bool),
}

/// agentui's `ConversationFind` with its bar: closed, the button that opens
/// it; open, agentui's floating find bar (`ViewerFind`): the field, where
/// the match gone to is, the previous and next match, close. Return and
/// Shift-Return step, Escape closes; the field takes the focus as it opens.
#[component]
pub fn ConversationFind(
    props: ConversationFindProps,
    cx: Scope<ConversationFindEvent>,
) -> impl IntoElement {
    let opened = signal(untracked(|| props.default_open.get()));
    let active = move || props.open.get().unwrap_or_else(|| opened.get());
    let query = signal(SharedString::default());
    let selected = signal(0usize);
    let identity = signal::<Option<(SharedString, f64)>>(None);
    let input = element_ref();
    let result = computed(move || {
        let q = query.get();
        props
            .items
            .with(|items| find_conversation_matches(items, q.trim()))
    });
    let current_index = computed(move || {
        let key = identity.get();
        result.with(|(matches, _)| {
            key.and_then(|(id, start)| matches.iter().position(|m| m.id == id && m.start == start))
                .unwrap_or_else(|| selected.get().min(matches.len().saturating_sub(1)))
        })
    });
    let current = computed(move || result.with(|(m, _)| m.get(current_index.get()).cloned()));
    provide_context(crate::shell::fold::FoldFind {
        current: computed(move || if active() { current.get() } else { None }),
        query: computed(move || SharedString::from(query.get().trim().to_owned())),
    });
    let total = move || result.with(|(m, _)| m.len());
    let set_open = move |value: bool| {
        opened.set(value);
        cx.emit(ConversationFindEvent::OpenChange(value));
        if !value {
            query.set(SharedString::default());
            cx.emit(ConversationFindEvent::Close);
        }
    };
    let jump = move |index: isize| {
        let n = untracked(total) as isize;
        let at = if n > 0 {
            index.rem_euclid(n) as usize
        } else {
            0
        };
        selected.set(at);
        let found = result.with_untracked(|(m, _)| m.get(at).cloned());
        identity.set(found.as_ref().map(|m| (m.id.clone(), m.start)));
        if let Some(m) = found {
            cx.emit(ConversationFindEvent::Reveal(m));
        }
    };
    let step = move |by: isize| jump(current_index.get_untracked() as isize + by);
    // Content updates refresh highlights and the count without a jump.
    effect(move || {
        let (m, q) = if active() {
            (current.get(), query.get())
        } else {
            (None, SharedString::default())
        };
        untracked(|| cx.emit(ConversationFindEvent::MatchChange(m, q)));
    });
    effect(move || {
        let n = total();
        let more = result.with(|(_, more)| *more);
        let at = if n > 0 { current_index.get() + 1 } else { 0 };
        untracked(|| cx.emit(ConversationFindEvent::Status(at as f64, n as f64, more)));
    });
    effect(move || {
        if active() {
            after_answer(move || input.focus());
        }
    });
    // agentui's Cmd+F (Ctrl+F): opens the bar, or, open, takes the reader back to its field with
    // its words selected — scoped to focus inside ConversationFind (its bar or its children), not
    // window-wide.
    let root = element_ref();
    let trigger = element_ref();
    let in_scope = signal(false);
    root.on_focus_in(move || in_scope.set(true));
    root.on_focus_out(move || in_scope.set(false));
    effect(move || {
        if !in_scope.get() {
            return;
        }
        let options = KeyOptions {
            when: When::Always,
            over_focused: OverFocused::Always,
            ..Default::default()
        };
        untracked(|| {
            on_key_with("mod+f", options, move |_| {
                if active() {
                    input.focus();
                    input.select_all();
                } else {
                    set_open(true);
                }
            });
        });
    });
    // Return, Shift-Return and Escape while the focus is in the bar (agentui's field's keys).
    let within = signal(false);
    let bar = element_ref();
    bar.on_focus_in(move || within.set(true));
    bar.on_focus_out(move || within.set(false));
    effect(move || {
        if !(within.get() && active()) {
            return;
        }
        let options = KeyOptions {
            when: When::Always,
            over_focused: OverFocused::Always,
            ..Default::default()
        };
        untracked(|| {
            on_key_with("enter", options, move |_| step(1));
            on_key_with("shift+enter", options, move |_| step(-1));
            on_key_with("escape", options, move |_| {
                set_open(false);
                after_answer(move || trigger.focus());
            });
        });
    });
    let labels = move || props.labels.get();
    let phone = matches!(idiom(), Idiom::Phone);
    let xs = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
    };
    let finding = move || !query.with(|q| q.trim().is_empty());
    let icon_button = move |label: fn(&ConversationFindLabels) -> SharedString,
                            icon: IconName,
                            press: Rc<dyn Fn()>| {
        button()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconXs)
            .accessibility_label(move || Some(label(&labels())))
            .on_press(move || press())
            .child(glyph_stroked(move || icon, None, "2").size_4())
    };
    view()
        .element_ref(&root)
        .gap_2()
        .child(
            when(active, move || {
                view()
                    .element_ref(&bar)
                    .flex_row()
                    .h_9()
                    .w_full()
                    .items_center()
                    .style_with(move |s| {
                        let s = s
                            .rounded(px(number::radius_lg()))
                            .bg(color::popover())
                            .text_color(color::popover_foreground())
                            .shadow(crate::theme::shadow::FLOAT.layers());
                        if phone {
                            s
                        } else {
                            s.max_w(px(304.0)).self_end()
                        }
                    })
                    .child(
                        view().pl_3().pr_2().items_center().child(
                            glyph_stroked(|| IconName::Search01, None, "2")
                                .size_4()
                                .style_with(|s| s.tint_color(color::muted_foreground())),
                        ),
                    )
                    .child(
                        nsh_core::element::input()
                            .element_ref(&input)
                            .test_id("conversation-find-input")
                            .select_text_on_focus(true)
                            .optional_label(move || Some(labels().find))
                            .placeholder(move || labels().find.to_string())
                            .value(move || query.get().to_string())
                            .on_change(move |v: &str| {
                                query.set(SharedString::from(v.to_owned()));
                                jump(0);
                            })
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .style_with(move |s| {
                                let s = s
                                    .bg(AdaptiveColor::TRANSPARENT)
                                    .text_color(color::foreground())
                                    .placeholder_color(color::muted_foreground());
                                if phone {
                                    s.text_size(px(number::text_base()))
                                } else {
                                    xs(s)
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_0p5()
                            .pr_2()
                            .child(when(finding, move || {
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_0p5()
                                    .child(
                                        text(move || {
                                            if total() > 0 {
                                                props.count_label.get().unwrap_or_else(|| {
                                                    (labels().count)(
                                                        (current_index.get() + 1) as f64,
                                                        total() as f64,
                                                        result.with(|(_, more)| *more),
                                                    )
                                                })
                                            } else {
                                                labels().none
                                            }
                                        })
                                        .whitespace_nowrap()
                                        .tabular_nums()
                                        .px_1()
                                        .style_with(
                                            move |s| xs(s).text_color(color::subtle_foreground()),
                                        ),
                                    )
                                    .child(
                                        icon_button(
                                            |l| l.previous.clone(),
                                            IconName::ArrowUp02,
                                            Rc::new(move || step(-1)),
                                        )
                                        .disabled(move || total() == 0),
                                    )
                                    .child(
                                        icon_button(
                                            |l| l.next.clone(),
                                            IconName::ArrowDown02,
                                            Rc::new(move || step(1)),
                                        )
                                        .disabled(move || total() == 0),
                                    )
                            }))
                            .child(icon_button(
                                |l| l.close.clone(),
                                IconName::Cancel01,
                                Rc::new(move || set_open(false)),
                            )),
                    )
            })
            .otherwise(move || {
                button()
                    .element_ref(&trigger)
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || set_open(true))
                    .self_start()
                    .child(text(move || labels().find))
            }),
        )
        .child(props.children)
}
