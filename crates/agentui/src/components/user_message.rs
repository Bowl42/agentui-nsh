//! UserMessage and its parts: agentui's `src/components/user-message.tsx`,
//! written by hand: a message the user sent, at the end of the column, its text in a
//! muted bubble folded to six lines from twelve lines of 16/28 prose, with the
//! mentions, commands and links its text holds.
// tsx2rs-override: src/components/user-message.tsx#UserMessage
// source-sha256: d8affae45368bd508db89765c6b2ee2cfc509b83b92d48f5bff4ab3f22b0ae41
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#UserMessageHeader
// source-sha256: 84a4fc4e03990666e835ce18f7057e48397edd124eab3f5a04b94432158f8a93
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#UserMessageText
// source-sha256: 802e3d50931a6b9581eb10baec122a0042fd5323804f6c6dcfffda71429fb1a7
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#UserMessageFooter
// source-sha256: 32a242430944e6136e17e528d5564f61fa5588f4903abc153d60e2e34518e0f2
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#UserMessageAction
// source-sha256: 7601b621939836bd321aaef54dd08f0cda4d78791be4dc51cd76db696cc2d290
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#MessageMention
// source-sha256: 4f9d4d5855d8c784e940bd06a57a6447a5084a6962c6e8e6f4aa3b87bd9a4ee3
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#MessageMentionLabel
// source-sha256: 2246d95bbab282d843618342cae366b2b7c5db7d8a7a275e214891582d45d5c0
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#MessageCommand
// source-sha256: aa585e3db72535e24d055c7afa8e2d036960d0fba400442b2e4b2e18033bcb90
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#UserMessageCommand
// source-sha256: b2bbc6078857c772e03b2a66cef00358dc8297bfa1d4dc6d5de1a7e227abd5f9
// source-rev: 00d0a93
// tsx2rs-override: src/components/user-message.tsx#MessageLink
// source-sha256: 659c47c9fa0949bbb3e335fc43419470f16d0a57284fd0973d36221807e5cebc
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{LineHeight, RevealOptions, ScrollAlignment, element::StyleRefinement, prelude::*};

use crate::components::clamp::words_in;
use crate::func::Func;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph};
use crate::ui::text::{TextSize, TextTone, TextWeight, mono_family, plain_text};

/// agentui's grid: twelve columns, 16pt gutters.
const GUTTER: f32 = 16.0;

/// The width of the column a [`UserMessage`] lays its parts on (0 until it
/// is measured), for its parts' grid spans.
#[derive(Clone, Copy)]
struct UserMessageColumn(Signal<f32>);

/// `max-w-span-<cols>`: `cols` of the column's twelve, gutters between;
/// outside a message, that share of what holds it.
fn span(s: StyleRefinement, column: Option<UserMessageColumn>, cols: f32) -> StyleRefinement {
    match column.map(|c| c.0.get()) {
        Some(w) if w > 0.0 => s.max_w(px(((w + GUTTER) * cols / 12.0 - GUTTER).max(0.0))),
        _ => s.max_w(relative(cols / 12.0)),
    }
}

/// agentui's `UserMessageLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct UserMessageLabels {
    /// Its screen-reader heading: "You".
    #[prop(default = UserMessageLabels::default().author)]
    pub author: SharedString,
}

impl Default for UserMessageLabels {
    fn default() -> Self {
        Self {
            author: "You".into(),
        }
    }
}

/// agentui's `UserMessageFrom`: who wrote a message in the user's place.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UserMessageFrom {
    /// Who it is from: "Subagent", the app's name. Also its screen-reader
    /// heading.
    pub label: SharedString,
    /// Its text; the folded row shows its first non-empty line.
    pub summary: SharedString,
    /// An icon before its label.
    pub icon: Option<IconName>,
}

/// The first non-empty line of a summary, trimmed.
fn first_line(summary: &str) -> &str {
    summary
        .split('\n')
        .map(str::trim)
        .find(|s| !s.is_empty())
        .unwrap_or("")
}

/// The props of [`UserMessage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageProps {
    /// Its parts: a UserMessageText, attachments, a footer.
    pub children: Prop<Children>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<UserMessageLabels>,
    /// The level of its screen-reader heading (default 3: the page's h1
    /// names the app, the conversation's h2 its title).
    #[prop(default = 3)]
    pub heading_level: Prop<u32>,
    /// Who wrote it when not the user: folded to their label and first
    /// line.
    pub from: Prop<Option<UserMessageFrom>>,
    /// Custom element icon for `from`, over `from.icon`.
    pub from_icon: Prop<Option<Slot>>,
    /// Its parts shown under `from` (controlled).
    pub open: Prop<Option<bool>>,
    /// Its parts shown under `from` at first (uncontrolled).
    #[prop(default)]
    pub default_open: Prop<bool>,
}

/// The events of a [`UserMessage`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserMessageEvent {
    /// The reader opened or closed the parts under `from`.
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `UserMessage`: a message the user sent, at the end of the
/// column, its parts below it, under a heading for screen readers. With
/// `from`, someone else wrote it: a row of their label and first line that
/// discloses its parts.
#[component]
pub fn UserMessage(props: UserMessageProps, cx: Scope<UserMessageEvent>) -> impl IntoElement {
    let width = signal(0.0f32);
    let column = UserMessageColumn(width);
    provide_context(column);
    let local = signal(untracked(|| props.default_open.get()));
    let open = computed(move || props.open.get().unwrap_or_else(|| local.get()));
    let toggle = move || {
        let next = !open.get_untracked();
        if props.open.get_untracked().is_none() {
            local.set(next);
        }
        cx.emit(UserMessageEvent::OpenChange(next));
    };
    let parts = element_ref();
    let has_from = computed(move || props.from.with(Option::is_some));
    let from_text = move |f: fn(&UserMessageFrom) -> SharedString| {
        move || {
            props
                .from
                .with(|from| from.as_ref().map(f).unwrap_or_default())
        }
    };
    let row = move || {
        nsh_base::button()
            .expanded(move || Some(open.get()))
            .accessibility_controls(move || open.get().then_some(parts))
            .accessibility_label(move || {
                props.from.with(|from| {
                    from.as_ref().map(|f| {
                        SharedString::from(format!("{}: {}", f.label, first_line(&f.summary)))
                    })
                })
            })
            .hit_slop(EdgeInsets::all(px(if is_desktop() { 0.0 } else { 8.0 })))
            .on_press(toggle)
            .flex_row()
            .items_center()
            .gap_1()
            .min_h_7()
            .max_w(relative(1.0))
            .px_2()
            .style_with(|s| s.rounded(px(number::radius_md())))
            .hover(|s| s.style_with(|s| s.bg(color::muted())))
            .active(|s| s.style_with(|s| s.bg(color::muted())))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(when(
                move || props.from_icon.with(Option::is_some),
                move || view().flex_shrink_0().child(props.from_icon.place(|e| e)),
            ))
            .child(when(
                move || {
                    props.from_icon.with(Option::is_none)
                        && props
                            .from
                            .with(|f| f.as_ref().is_some_and(|f| f.icon.is_some()))
                },
                move || {
                    glyph(
                        move || {
                            props
                                .from
                                .with(|f| f.as_ref().and_then(|f| f.icon).unwrap_or_default())
                        },
                        Some(IconTone::Muted),
                    )
                    .size_3p5()
                },
            ))
            .child(
                plain_text(
                    from_text(|f| f.label.clone()),
                    TextSize::Xs,
                    TextTone::Muted,
                    TextWeight::Medium,
                    false,
                )
                .max_w(relative(0.5))
                .flex_shrink_0()
                .number_of_lines(1),
            )
            .child(
                plain_text(
                    from_text(|f| SharedString::from(first_line(&f.summary).to_string())),
                    TextSize::Xs,
                    TextTone::Muted,
                    TextWeight::Normal,
                    false,
                )
                .min_w_0()
                .flex_1()
                .number_of_lines(1),
            )
            .child(
                glyph(
                    move || {
                        if open.get() {
                            IconName::ArrowDown01
                        } else {
                            IconName::ArrowRight01
                        }
                    },
                    Some(IconTone::Muted),
                )
                .size_4(),
            )
    };
    let content = view().flex_1().min_w_0().gap_1().items_end().child(
        when(has_from, move || {
            view()
                .w_full()
                .min_w_0()
                .gap_1()
                .items_end()
                .child(row())
                .child(when(
                    move || open.get(),
                    move || {
                        view()
                            .element_ref(&parts)
                            .w_full()
                            .items_end()
                            .gap_1()
                            .min_w_0()
                            .child(props.children)
                    },
                ))
        })
        .otherwise(move || {
            view()
                .w_full()
                .min_w_0()
                .gap_1()
                .items_end()
                .child(props.children)
        }),
    );
    view()
        .group()
        .w_full()
        .min_w_0()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(
            view()
                .role(AccessibilityRole::Header)
                .accessibility_level(props.heading_level)
                .optional_label(move || {
                    Some(
                        props
                            .from
                            .with(|f| f.as_ref().map(|f| f.label.clone()))
                            .unwrap_or_else(|| props.labels.get().author),
                    )
                })
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden(),
        )
        .child(
            view()
                .flex_row_reverse()
                .w_full()
                .min_w_0()
                .gap_2()
                .child(content),
        )
}

/// The props of [`UserMessageHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageHeaderProps {
    /// Where it came from: "Sent from queue", with an icon.
    pub children: Prop<Children>,
}

/// agentui's `UserMessageHeader`: over it, where it came from.
#[component]
pub fn UserMessageHeader(props: UserMessageHeaderProps) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Muted);
    view()
        .flex_row()
        .max_w(relative(1.0))
        .min_w_0()
        .items_center()
        .gap_1()
        .style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .children_each(props.children, inline_text)
}

/// A child of a row: text in a text that shrinks, else the element.
fn inline_text(child: Child, _: nsh_core::element::Position) -> AnyElement {
    if child.is_text() {
        text("")
            .flex_shrink(1.0)
            .min_w_0()
            .child(child)
            .into_element()
    } else {
        child.into_element()
    }
}

type Counts = Func<dyn Fn(f64) -> SharedString>;

fn counts(f: fn(f64) -> String) -> Counts {
    Func(Rc::new(move |n: f64| SharedString::from(f(n))) as Rc<dyn Fn(f64) -> SharedString>)
}

/// agentui's `UserMessageTextLabels`: its fold's words and these.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct UserMessageTextLabels {
    /// The button while cut: "Show all".
    #[prop(default = UserMessageTextLabels::default().more)]
    pub more: SharedString,
    /// The button while open: "Show less".
    #[prop(default = UserMessageTextLabels::default().less)]
    pub less: SharedString,
    /// Its length in lines: "12 lines".
    #[prop(default = UserMessageTextLabels::default().lines)]
    pub lines: Counts,
    /// Its length in words: "40 words".
    #[prop(default = UserMessageTextLabels::default().words)]
    pub words: Counts,
    /// The reading bar's button that closes it: "Collapse".
    #[prop(default = UserMessageTextLabels::default().collapse)]
    pub collapse: SharedString,
    /// The reader's title for it opened whole: "Your message".
    #[prop(default = UserMessageTextLabels::default().title)]
    pub title: SharedString,
    /// The button that opens it whole: "Open in reader".
    #[prop(default = UserMessageTextLabels::default().open)]
    pub open: SharedString,
}

impl Default for UserMessageTextLabels {
    fn default() -> Self {
        Self {
            more: "Show all".into(),
            less: "Show less".into(),
            lines: counts(|n| format!("{n} {}", if n == 1.0 { "line" } else { "lines" })),
            words: counts(|n| format!("{n} {}", if n == 1.0 { "word" } else { "words" })),
            collapse: "Collapse".into(),
            title: "Your message".into(),
            open: "Open in reader".into(),
        }
    }
}

/// The props of [`UserMessageText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageTextProps {
    /// Its text, when it is text (its words are counted).
    pub text: Prop<Option<SharedString>>,
    /// Its content when it is not only text: text with mentions, commands
    /// and links in it, or (with `block`) composed blocks.
    #[prop(default)]
    pub children: Prop<Children>,
    /// The content is blocks laid out in a column, not one text.
    #[prop(default)]
    pub block: Prop<bool>,
    /// Lines shown while it is cut (default 6).
    #[prop(default = 6.0)]
    pub lines: Prop<f64>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// Open at first (uncontrolled).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// A button in its row that opens it whole (agentui's `onOpen` given:
    /// a TSX face sets it).
    #[prop(default)]
    pub openable: Prop<bool>,
    /// In its row when it is long, e.g. a copy button.
    pub actions: Prop<Option<Slot>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<UserMessageTextLabels>,
    /// Its length in lines in the caller's words, over `labels.lines`
    /// (TSX's function label, which cannot cross: its face says it).
    pub lines_label: Prop<Option<SharedString>>,
    /// Its length in words in the caller's words, over `labels.words`.
    pub words_label: Prop<Option<SharedString>>,
    /// Its test id; its text's is `<id>:content`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`UserMessageText`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserMessageTextEvent {
    /// The reader opened or closed it.
    #[args(open)]
    OpenChange(bool),
    /// The button that opens it whole was pressed (`onOpen`).
    Open,
    /// Its length in lines was measured.
    #[args(lines)]
    Measure(f64),
}

/// agentui's `UserMessageText`: its text in a muted bubble at the end of
/// the column, at most 9 of its 12 columns (a long one 10), in 16/28
/// prose cut to `lines` lines when longer, with a row saying how long it
/// is, `actions` and, when `openable`, a button that opens it whole.
#[component]
pub fn UserMessageText(
    props: UserMessageTextProps,
    cx: Scope<UserMessageTextEvent>,
) -> impl IntoElement {
    let column = use_context::<UserMessageColumn>();
    let local = signal(untracked(|| props.default_open.get()));
    let total = signal(0usize);
    let measured = stored(false);
    // New content is measured again.
    effect(move || {
        props.text.with(|_| ());
        props.children.with(|_| ());
        measured.replace(false);
    });
    let limit = move || props.lines.get().max(1.0) as usize;
    let explicit_lines = computed(move || {
        props.text.with(|t| match t {
            Some(s) => s.bytes().filter(|&b| b == b'\n').count() + 1,
            None => 1,
        })
    });
    let open = computed(move || props.open.get().unwrap_or_else(|| local.get()));
    let long = computed(move || super::clamp::should_clamp(total.get(), limit()));
    let lead = number::leading_display;
    let root = element_ref();
    let reading = super::clamp::ReadingBar::new(root, open, long);
    let toggle = move || {
        let next = !open.get_untracked();
        let was_past = reading.past.get_untracked().is_some();
        if props.open.get_untracked().is_none() {
            local.set(next);
        }
        cx.emit(UserMessageTextEvent::OpenChange(next));
        if !next && was_past {
            set_timeout(std::time::Duration::ZERO, move || {
                root.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .animated(false),
                );
            });
        }
    };
    let measure = move |h: f32| {
        if !measured.get() && h > 0.0 {
            measured.replace(true);
            let lines = h / lead();
            let lines = if props.block.get_untracked() {
                lines.ceil()
            } else {
                lines.round()
            } as usize;
            total.set(lines);
            cx.emit(UserMessageTextEvent::Measure(lines as f64));
        }
    };
    let content = when(props.block, move || {
        view()
            .on_layout(move |b: &Bounds<Points>| measure(b.size.height.0))
            .child(props.children)
    })
    .otherwise(move || {
        text("")
            .flex_shrink_0()
            .text_size(move || px(number::text_base()))
            .line_height(move || LineHeight::Points(px(lead())))
            .style_with(|s| s.text_color(color::foreground()))
            .on_layout(move |b: &Bounds<Points>| measure(b.size.height.0))
            .child(when(
                move || props.text.with(Option::is_some),
                move || text(move || props.text.get().unwrap_or_default()),
            ))
            .child(props.children)
    });
    let controls = move || {
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(fold_button(open, props.labels, toggle))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .child(plain_text(
                        move || {
                            props
                                .lines_label
                                .get()
                                .unwrap_or_else(|| (props.labels.get().lines)(total.get() as f64))
                        },
                        TextSize::Xs,
                        TextTone::Muted,
                        TextWeight::Normal,
                        false,
                    ))
                    .child(when(
                        move || props.text.with(Option::is_some),
                        move || {
                            plain_text(
                                move || {
                                    let words = props.words_label.get().unwrap_or_else(|| {
                                        let n = props
                                            .text
                                            .with(|t| words_in(t.as_deref().unwrap_or("")));
                                        (props.labels.get().words)(n as f64)
                                    });
                                    SharedString::from(format!("· {words}"))
                                },
                                TextSize::Xs,
                                TextTone::Muted,
                                TextWeight::Normal,
                                false,
                            )
                        },
                    )),
            )
            .child(when(
                move || props.actions.with(Option::is_some),
                move || props.actions.place(|e| e),
            ))
            .child(when(props.openable, move || {
                action_button(
                    move || props.labels.get().open,
                    move || IconName::ArrowExpand01,
                    move || cx.emit(UserMessageTextEvent::Open),
                )
            }))
    };
    view()
        .element_ref(&root)
        .part_test_id(props.test_id)
        .relative()
        .on_layout(move |_: &Bounds<Points>| {
            if long.get_untracked() && open.get_untracked() {
                reading.layout_tick.update(|tick| *tick += 1);
            }
        })
        .child(reading.view(
            props.test_id,
            move || Some(props.labels.get().title),
            move || {
                props
                    .lines_label
                    .get()
                    .unwrap_or_else(|| (props.labels.get().lines)(total.get() as f64))
            },
            move || {
                props.text.with(|source| {
                    source.as_ref().map(|value| {
                        props
                            .words_label
                            .get()
                            .unwrap_or_else(|| (props.labels.get().words)(words_in(value) as f64))
                    })
                })
            },
            move || props.labels.get().collapse,
            toggle,
        ))
        .self_end()
        .min_w_0()
        .gap_1()
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .px_3()
        .py_2()
        .style_with(move |s| {
            let s = span(s, column, if long.get() { 10.0 } else { 9.0 });
            // Wrapped prose fills its max-width column span (CoreText shrinks
            // wrapped lines to the widest line's glyph advance instead).
            let s = if total.get() > explicit_lines.get() || long.get() {
                s.w_full()
            } else {
                s
            };
            s.rounded(px(number::radius_xl())).bg(color::muted())
        })
        .child(
            view()
                .when_some(
                    untracked(|| props.test_id.get()).map(|id| format!("{id}:content")),
                    |e, id| e.test_id(&id),
                )
                .selectable(true)
                .overflow_hidden()
                .style_with(move |s| {
                    if open.get() || (total.get() > 0 && !long.get()) {
                        s
                    } else {
                        super::clamp::capped(s, limit(), lead(), long.get())
                    }
                })
                .child(content),
        )
        .child(when(long, controls))
}

/// The fold's button: agentui's Clamp's, "Show all" over an arrow.
fn fold_button(
    open: Memo<bool>,
    labels: Prop<UserMessageTextLabels>,
    toggle: impl Fn() + Copy + 'static,
) -> impl IntoElement {
    nsh_base::button()
        .expanded(move || Some(open.get()))
        .hit_slop(EdgeInsets::all(px(10.0)))
        .on_press(toggle)
        .flex_row()
        .items_center()
        .gap_1()
        .h_6()
        .px_2()
        .style_with(|s| {
            s.rounded(px(number::radius_sm()))
                .text_color(color::muted_foreground())
        })
        .hover(|s| {
            s.style_with(|s| {
                s.bg(color::foreground().opacity(0.1))
                    .text_color(color::foreground())
            })
        })
        .active(|s| s.style_with(|s| s.bg(color::foreground().opacity(0.2))))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(
            glyph(
                move || {
                    if open.get() {
                        IconName::ArrowUp01
                    } else {
                        IconName::ArrowDown01
                    }
                },
                Some(IconTone::Muted),
            )
            .size(px(12.0)),
        )
        .child(plain_text(
            move || {
                let l = labels.get();
                if open.get() { l.less } else { l.more }
            },
            TextSize::Xs,
            TextTone::Inherit,
            TextWeight::Medium,
            false,
        ))
}

/// agentui's `UserMessageAction` look: a 28pt ghost icon button in the
/// faintest grey till hovered, named by `label`, its name in a tooltip.
fn action_button(
    label: impl Fn() -> SharedString + Copy + 'static,
    icon: impl Fn() -> IconName + 'static,
    press: impl Fn() + 'static,
) -> crate::ui::button::ButtonElement {
    crate::ui::button::button()
        .variant(crate::ui::button::ButtonVariant::Ghost)
        .size(crate::ui::button::ButtonSize::IconSm)
        .accessibility_label(move || Some(label()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(label)))
        .on_press(press)
        .group()
        .child(
            glyph(icon, Some(IconTone::Subtle))
                .size_3p5()
                .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground()))),
        )
}

/// The props of [`UserMessageFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageFooterProps {
    /// When it was sent, and what the reader can do with it.
    pub children: Prop<Children>,
}

/// agentui's `UserMessageFooter`: under it, when it was sent and its
/// actions; shown while the pointer is on the message or focus is in it,
/// and always on touch screens.
#[component]
pub fn UserMessageFooter(props: UserMessageFooterProps) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Muted);
    let quiet = is_desktop();
    view()
        .flex_row()
        .max_w(relative(1.0))
        .min_w_0()
        .items_center()
        .justify_end()
        .gap_1()
        .tabular_nums()
        .style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .when(quiet, |e| {
            e.opacity(0.0)
                .transition_opacity()
                .duration(crate::theme::motion::FADE)
                .group_hover(|s| s.opacity(1.0))
                .group_focus_within(|s| s.opacity(1.0))
        })
        .children_each(props.children, inline_text)
}

/// The props of [`UserMessageAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageActionProps {
    /// Its name, for screen readers and its tooltip: "Edit".
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Its icon.
    pub icon: Prop<Option<IconName>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its content without an icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`UserMessageAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserMessageActionEvent {
    /// It was pressed.
    Press,
}

/// agentui's `UserMessageAction`: an icon button for the message, e.g.
/// "Edit", its name in a tooltip.
#[component]
pub fn UserMessageAction(
    props: UserMessageActionProps,
    cx: Scope<UserMessageActionEvent>,
) -> impl IntoElement {
    crate::ui::button::button()
        .variant(crate::ui::button::ButtonVariant::Ghost)
        .size(crate::ui::button::ButtonSize::IconSm)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(move || props.label.get())))
        .on_press(move || cx.emit(UserMessageActionEvent::Press))
        .group()
        .child(
            when(
                move || props.icon.with(Option::is_some),
                move || {
                    glyph(
                        move || props.icon.get().unwrap_or_default(),
                        Some(IconTone::Subtle),
                    )
                    .size_3p5()
                    .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground())))
                },
            )
            .otherwise(move || props.children.get()),
        )
}

/// agentui's `chipVariants({ variant: "raised" })` with `mx-px`: a chip on
/// the page's colour, in the message's text.
fn raised_chip<E: Styled>(e: E) -> E {
    e.flex_row()
        .h_6()
        .max_w_64()
        .min_w_0()
        .items_center()
        .gap_1()
        .overflow_hidden()
        .mx(px(1.0))
        .ps_2()
        .pe_2()
        .whitespace_nowrap()
        .inset_ring(px(1.0))
        .style_with(|s| {
            s.rounded(px(number::radius_md()))
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(24.0)))
                .text_color(color::foreground())
                .inset_ring_color(color::border())
                .bg(color::background())
        })
}

/// The props of [`MessageMention`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageMentionProps {
    /// Its icon or thumbnail, then its name (a MessageMentionLabel).
    pub children: Prop<Children>,
    /// After its name: "12 pages".
    pub detail: Prop<Option<SharedString>>,
    /// Custom detail element, over `detail`.
    pub detail_slot: Prop<Option<Slot>>,
    /// It is a button (agentui's `onClick` given: a TSX face sets it).
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// What screen readers call the button, when its content is not
    /// enough.
    pub label: Prop<Option<SharedString>>,
}

/// The events of a [`MessageMention`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageMentionEvent {
    /// It was pressed.
    Press,
}

/// agentui's `MessageMention`: something the message refers to, in its
/// text (a file, an image, a link), as the composer showed it; a button
/// when `pressable`.
#[component]
pub fn MessageMention(
    props: MessageMentionProps,
    cx: Scope<MessageMentionEvent>,
) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Default);
    crate::ink::provide_size(14.0);
    let detail = move || {
        when(
            move || props.detail_slot.with(Option::is_some),
            move || {
                view()
                    .min_w_0()
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::muted_foreground())
                    })
                    .child(props.detail_slot.place(|e| e))
            },
        )
        .otherwise(move || {
            when(
                move || props.detail.with(Option::is_some),
                move || {
                    plain_text(
                        move || props.detail.get().unwrap_or_default(),
                        TextSize::Xs,
                        TextTone::Muted,
                        TextWeight::Normal,
                        false,
                    )
                    .min_w_0()
                    .truncate()
                },
            )
        })
    };
    when(props.pressable, move || {
        raised_chip(nsh_base::button())
            .accessibility_label(props.label)
            .hit_slop(EdgeInsets::all(px(8.0)))
            .on_press(move || cx.emit(MessageMentionEvent::Press))
            .hover(|s| {
                s.style_with(|s| {
                    s.bg(color::foreground().opacity(0.05))
                        .dark(|s| s.bg(color::foreground().opacity(0.1)))
                })
            })
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(props.children)
            .child(detail())
            .into_element()
    })
    .otherwise(move || {
        raised_chip(view())
            .child(props.children)
            .child(detail())
            .into_element()
    })
}

/// The props of [`MessageMentionLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageMentionLabelProps {
    /// Its name.
    pub children: Prop<Children>,
}

/// agentui's `MessageMentionLabel`: a mention's name, cut short with an
/// ellipsis when long.
#[component]
pub fn MessageMentionLabel(props: MessageMentionLabelProps) -> impl IntoElement {
    text("")
        .min_w_0()
        .number_of_lines(1)
        .font_weight(FontWeight::MEDIUM)
        .text_size(move || px(number::text_2sm()))
        .line_height(move || LineHeight::Points(px(number::leading_2sm())))
        .child(props.children)
}

/// The props of [`MessageCommand`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageCommandProps {
    /// The command: "/review".
    pub children: Prop<Children>,
}

/// agentui's `MessageCommand`: a command in the message's text, as the
/// composer's chip showed it, in monospace.
#[component]
pub fn MessageCommand(props: MessageCommandProps) -> impl IntoElement {
    raised_chip(view()).child(
        text("")
            .text_size(move || px(number::text_2sm()))
            .line_height(move || LineHeight::Points(px(number::leading_2sm())))
            .style_with(|s| s.font_family(mono_family()))
            .child(props.children),
    )
}

/// The props of [`UserMessageCommand`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserMessageCommandProps {
    /// The command: "/compact", an icon before it.
    pub children: Prop<Children>,
}

/// agentui's `UserMessageCommand`: a message that is only a command, no
/// bubble: a quiet line in monospace on a hairline at the message's end.
#[component]
pub fn UserMessageCommand(props: UserMessageCommandProps) -> impl IntoElement {
    let column = use_context::<UserMessageColumn>();
    crate::ink::provide_fixed(IconTone::Muted);
    crate::ink::provide_size(14.0);
    view()
        .self_end()
        .flex_row()
        .min_h_7()
        .min_w_0()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .inset_ring(px(1.0))
        .style_with(move |s| {
            let s = span(s, column, 9.0);
            s.rounded(px(number::radius_md()))
                .inset_ring_color(color::border())
        })
        .child(
            text("")
                .flex_shrink(1.0)
                .min_w_0()
                .text_size(move || px(number::text_2sm()))
                .line_height(move || LineHeight::Points(px(20.0)))
                .style_with(|s| {
                    s.font_family(mono_family())
                        .text_color(color::muted_foreground())
                })
                .child(props.children),
        )
}

/// The props of [`MessageLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageLinkProps {
    /// Where it goes.
    pub href: Prop<Option<SharedString>>,
    /// What its page is called, in the hint over it.
    pub title: Prop<Option<SharedString>>,
    /// How `href` opens: `"system"` (default) or `"app"` (`onOpen`).
    #[prop(default)]
    pub open_with: Prop<nsh_base::LinkOpenWith>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers say, when its words are not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its words, when they are text.
    pub text: Prop<Option<SharedString>>,
    /// Optional site icon before its words.
    pub icon: Prop<Option<Slot>>,
    /// Non-string words (or extra content when `text` is omitted).
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`MessageLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageLinkEvent {
    /// It opens its `href`.
    #[args(href)]
    Open(SharedString),
    /// It was pressed.
    Press,
}

/// agentui's `MessageLink`: a web address in the message's text, its
/// site's icon before its words, underlined as a reply's links are.
#[component]
pub fn MessageLink(props: MessageLinkProps, cx: Scope<MessageLinkEvent>) -> impl IntoElement {
    crate::slot::provide("link");
    let marker = crate::slot::inside("marker-content");
    nsh_base::link()
        .href(props.href)
        .title(props.title)
        .open_with(props.open_with)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_open(move |href: &SharedString| cx.emit(MessageLinkEvent::Open(href.clone())))
        .on_press(move || cx.emit(MessageLinkEvent::Press))
        .style_with(move |s| {
            if marker {
                s.underline().underline_offset(px(3.0))
            } else {
                s
            }
        })
        .hover(move |s| {
            s.style_with(move |s| {
                if marker {
                    s.text_color(color::foreground())
                } else {
                    s
                }
            })
        })
        .flex_row()
        .items_center()
        .gap_1()
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(when(
            move || props.icon.with(Option::is_some),
            move || view().flex_shrink_0().child(props.icon.place(|e| e)),
        ))
        .child(when(
            move || props.text.with(Option::is_some),
            move || {
                text(move || props.text.get().unwrap_or_default())
                    .text_size(move || px(number::text_base()))
                    .line_height(move || LineHeight::Points(px(number::leading_display())))
                    .underline()
                    .text_decoration_color(color::muted_foreground)
                    .style_with(|s| s.text_color(color::foreground()))
            },
        ))
        .child(when(
            move || props.text.with(Option::is_none),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .style_with(|s| {
                        s.text_size(px(number::text_base()))
                            .line_height(LineHeight::Points(px(number::leading_display())))
                            .text_color(color::foreground())
                            .underline()
                    })
                    .child(props.children)
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_summary_folds_to_its_first_line() {
        assert_eq!(first_line("\n First report\nSecond report"), "First report");
        assert_eq!(first_line(""), "");
        let l = UserMessageTextLabels::default();
        assert_eq!((l.lines)(24.0), "24 lines");
        assert_eq!((l.words)(1.0), "1 word");
    }
}
