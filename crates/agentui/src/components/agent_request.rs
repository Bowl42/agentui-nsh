//! AgentRequest, its parts and AgentRequestReview: agentui's
//! `src/components/agent-request.tsx`, written by hand (tools/tsx2rs
//!, "AgentRequest"): the agent asks the reader (to allow a
//! tool call, a question), a card while it asks, a quiet row once decided
//! or while it waits below. The TSX library's API: the title, description,
//! icon and actions are props (its actions data, an action pressed an
//! `Action` event by index), the parts read the request through a Rust
//! context.
// tsx2rs-override: src/components/agent-request.tsx#AgentRequest
// source-sha256: ec51529d86bef068977d63d8f32c3377c57a085af298ae01d35df728771286c1
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#Card
// source-sha256: 2c9b76b8092d33615fede3ab68c4de081c2793a62b44eecf847e7a435543720e
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#RowParts
// source-sha256: 737a893357479e91dd24ea8e40513b4432ba41e6f64f2be5e38ae19dbef7fe5e
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#rowClassName
// source-sha256: 18600cc53e427f2a35fe3fdd9b6ab80340c14bc29e9b65c2ec70614a9300cc45
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestTitle
// source-sha256: 248ec471464b602c19c6ad998b19a42c1e6b40bcb0c5f2b9a1fd9b93014a4080
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestHeader
// source-sha256: a5e56dd573ce05343da591021c5547c96ceb73793d9b76bb1b8ba4c5066901b6
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestDescription
// source-sha256: 3139c5fb88592594b407802eda5d1bf67d86e2336fdb0f03f9554cb78fee1e6d
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestContent
// source-sha256: dbd9d20510baa5acf4e9dc64e3a74a77a9e63285544722ca15488a2fd1b0cfd8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestFooter
// source-sha256: 821107b26ef4223f45f471cfe235f4929c3aef78b6e92c5c9f778d52784ccbc8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestStatus
// source-sha256: 90d75e9734552c170496e606da53d768237add9abea4b74b5bb13476b366615a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestError
// source-sha256: 3a35495501299a120e4b363ecd92f667d0f090af7ab17a53a8b5c8664edfb6aa
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestAnswer
// source-sha256: 0553e25f74d1deb091bae4b2e449ce259c61bbc4642c7ff7ad9e6b25a6d0f66f
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestQuestion
// source-sha256: 70fad1be1c5312201c66f48729e8b2f0d869e7a4aca7507d81ea63cd444c3344
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestOptions
// source-sha256: d46377c5a17c552e6d96df00872fa8fcbabb1f1a913a652e2e4bffd1224a1508
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestOption
// source-sha256: 0fe12944038c3f8c55b4c99fef2125d09eaed7892ee1d6de3f77d23c452ca447
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#ReviewMark
// source-sha256: a7da22626e49d6f7f0b563bbb89d07a75e46ba5f3bde23e7ffdefed60a64b5e2
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-request.tsx#AgentRequestReview
// source-sha256: 9238d4771f9cb3a16565a57911eee90c1785c00708e15ba750eb1d6ad977f7b8
// source-rev: 00d0a93

use std::{cell::RefCell, collections::HashMap, collections::HashSet, rc::Rc};

use nsh_core::{
    AccessibilityCurrent, Checked, LineHeight, LiveRegion,
    element::{LayoutTransition, Spring, StyleRefinement},
    keymap::OverFocused,
    prelude::*,
};

use crate::func::Func;
use crate::scroll::scroll;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};
use crate::ui::text::{TextSize, TextTone, TextWeight, plain_text};

/// agentui's `@max-md/agent-request`: a card narrower than 28rem.
const NARROW: f32 = 448.0;

/// What a request tells its parts: whether it is decided (its footer and
/// errors go, its review is read only), whether it is narrow, and
/// whether it has an icon (a footer reaches
/// the card's edges past its column).
#[derive(Clone, Copy)]
struct RequestState {
    decided: Memo<bool>,
    narrow: Signal<bool>,
    icon: Memo<bool>,
    /// The first question made in it, which has no space over it
    /// (agentui's `not-first:mt-3`).
    first_question: Stored<Option<u64>>,
    next_question: Stored<u64>,
}

fn request_state() -> Option<RequestState> {
    use_context::<RequestState>()
}

/// Whether a Questionnaire is inside an AgentRequest: agentui's
/// `AgentRequestContent` styles it (14pt words, 13pt rows bleeding to the
/// card's edge, numbers in grey). Provided by AgentRequest around its
/// content; a Rust Questionnaire reads it with
/// [`request_questionnaire_layout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestQuestionnaireLayout(pub bool);

/// Whether what is being made is inside an AgentRequest's content.
pub fn request_questionnaire_layout() -> bool {
    use_context::<RequestQuestionnaireLayout>().is_some_and(|l| l.0)
}

/// Where hovering is not how a pointer works (agentui's `pointer-coarse`):
/// a phone or a tablet, as the TSX library reads it.
fn touch() -> bool {
    matches!(
        crate::platform::idiom(),
        nsh_core::element::Idiom::Phone | nsh_core::element::Idiom::Pad
    )
}

/// agentui's `max-sm:`: a window narrower than 40rem (a phone), where the
/// conversation's text is larger.
fn small_window() -> bool {
    window().width.0 < 640.0
}

fn suffixed(id: Prop<Option<SharedString>>, part: &str) -> Prop<Option<SharedString>> {
    let id = untracked(|| id.get()).map(|id| SharedString::from(format!("{id}:{part}")));
    Prop::new(id)
}

fn sized(s: StyleRefinement, size: TextSize) -> StyleRefinement {
    s.text_size(px(size.font_size()))
        .line_height(LineHeight::Points(px(size.line_height())))
}

/// agentui's `AgentRequestDecision`: what was asked and what came of it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentRequestDecision {
    /// What was asked and what came of it, in the app's words: "Allowed
    /// git push origin main".
    pub summary: SharedString,
    /// At the row's end: "Once · by you", "Answered". Without it, a
    /// chevron after the summary says the row opens.
    pub meta: Option<SharedString>,
}

/// agentui's `AgentRequestLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentRequestLabels {
    /// The button that folds the card while it asks to its title.
    #[prop(default = AgentRequestLabels::default().collapse)]
    pub collapse: SharedString,
    /// The same button, folded: it opens the card again.
    #[prop(default = AgentRequestLabels::default().expand)]
    pub expand: SharedString,
}

impl Default for AgentRequestLabels {
    fn default() -> Self {
        Self {
            collapse: "Collapse".into(),
            expand: "Expand".into(),
        }
    }
}

/// One of the reader's choices in the card's footer (the TSX library's
/// `AgentRequestAction`); pressed, the request emits `Action` with its
/// place.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentRequestAction {
    /// Its words.
    pub label: SharedString,
    /// Its button's variant (default `"default"`).
    pub variant: Option<ButtonVariant>,
    /// No presses, shown disabled.
    pub disabled: Option<bool>,
    /// Busy: a spinner before its words, no presses.
    pub loading: Option<bool>,
    /// Its button's test id.
    #[prop(rename = "testID")]
    pub test_id: Option<SharedString>,
    /// Its key, shown after the label on a desktop ("Esc", "↵"); the app
    /// handles the key.
    pub shortcut: Option<SharedString>,
}

/// The props of [`AgentRequest`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestProps {
    /// What it asks ("Allow the agent to push?"): the card's name and its
    /// title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Why, and what it does, under the title: the card's description.
    pub description: Prop<Option<SharedString>>,
    /// Beside its title, and first in its decided row.
    pub icon: Prop<Option<IconName>>,
    /// A bar across the card's top in place of its title (an
    /// AgentRequestHeader: "The agent has 4 questions").
    pub header: Prop<Option<Slot>>,
    /// The reader's choices, the default last, across the card's foot.
    #[prop(default)]
    pub actions: Prop<Vec<AgentRequestAction>>,
    /// First in the footer: an AgentRequestStatus ("Asked 4s ago").
    pub status: Prop<Option<Slot>>,
    /// Once the reader has answered: the card is a row.
    pub decision: Prop<Option<AgentRequestDecision>>,
    /// While the card is in the composer's place: a still row in the
    /// conversation ("Waiting for you below"), not its card.
    pub waiting: Prop<Option<AgentRequestDecision>>,
    /// Whether a decided request shows its card (controlled).
    pub open: Prop<Option<bool>>,
    /// Whether a decided request shows its card at first.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Whether the card, while it asks, is folded to its title
    /// (controlled).
    pub collapsed: Prop<Option<bool>>,
    /// Folded at first.
    #[prop(default)]
    pub default_collapsed: Prop<bool>,
    /// Whether it has the chevron that folds it (default true); without, a
    /// notice of one action, short enough not to fold.
    #[prop(default = true)]
    pub collapsible: Prop<bool>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<AgentRequestLabels>,
    /// What it is about: an AgentRequestContent, a Questionnaire, an
    /// AgentRequestReview.
    pub children: Prop<Children>,
    /// Its test id: the card; its parts `:header`, `:footer`,
    /// `:collapse`, `:decision`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentRequest`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentRequestEvent {
    /// The action at `index` of `actions` was pressed.
    #[args(index)]
    Action(f64),
    /// A decided request's card opened or closed.
    #[args(open)]
    OpenChange(bool),
    /// The card was folded to its title or opened again.
    #[args(collapsed)]
    CollapsedChange(bool),
}

/// Where an action's button stands.
#[derive(Clone, Copy, PartialEq)]
enum ActionPlace {
    /// At the end of a one-row card.
    Inline,
    /// In the footer's row.
    Row,
    /// Narrow: the default, across, first.
    Primary,
    /// Narrow: the others, sharing the line under it.
    Secondary,
}

fn action_button(
    actions: Prop<Vec<AgentRequestAction>>,
    index: usize,
    place: ActionPlace,
    emit: impl Fn(usize) + Copy + 'static,
) -> impl IntoElement {
    let action = computed(move || actions.with(|a| a.get(index).cloned()).unwrap_or_default());
    let loading = move || action.with(|a| a.loading.unwrap_or(false));
    let narrow = matches!(place, ActionPlace::Primary | ActionPlace::Secondary);
    let mut button = crate::ui::button::button()
        .size(ButtonSize::Sm)
        .variant(move || action.with(|a| a.variant.unwrap_or_default()))
        .disabled(move || action.with(|a| a.disabled.unwrap_or(false)) || loading())
        .accessibility_label(move || Some(action.with(|a| a.label.clone())))
        .on_press(move || emit(index))
        .style_with(move |s| {
            let s = match place {
                // `data-inline:` buttons: a 28pt line, 14pt words.
                ActionPlace::Inline => sized(s, TextSize::Sm).rounded(px(number::radius_lg())),
                ActionPlace::Row => s,
                ActionPlace::Primary => sized(s, TextSize::Md)
                    .h_11()
                    .w_full()
                    .rounded(px(number::radius_xl())),
                ActionPlace::Secondary => sized(s, TextSize::Md)
                    .h_11()
                    .flex_1()
                    .min_w_0()
                    .rounded(px(number::radius_xl())),
            };
            if touch() { s.h_11() } else { s }
        });
    if let Some(id) = untracked(|| action.with(|a| a.test_id.clone())) {
        button = button.test_id(&id);
    }
    button
        .child(when(loading, || {
            crate::ui::spinner::spinner().flex_shrink_0()
        }))
        .child(text(move || action.with(|a| a.label.clone())))
        .child(when(
            move || !narrow && !touch() && action.with(|a| a.shortcut.is_some()),
            move || {
                // agentui's `Kbd` in a choice: in the button's ink, dimmed.
                text(move || action.with(|a| a.shortcut.clone().unwrap_or_default()))
                    .accessible(false)
                    .h_4()
                    .opacity(0.6)
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(|s| sized(s, TextSize::Xs))
            },
        ))
}

/// The row of a decided or waiting request: its icon, what was asked and
/// what came of it, the meta at its end (or a chevron that turns as it
/// opens).
fn request_row(
    row: impl Fn() -> AgentRequestDecision + Copy + 'static,
    icon: Prop<Option<IconName>>,
    opens: Option<Memo<bool>>,
) -> impl IntoElement {
    let meta = move || row().meta;
    view()
        .flex_row()
        .items_center()
        .min_w_0()
        .flex_1()
        .gap_2()
        .child(when(
            move || icon.with(Option::is_some),
            move || {
                glyph_stroked(move || icon.get().unwrap_or_default(), None, "2")
                    .size(px(16.0))
                    .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground())))
            },
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .min_w_0()
                .flex_1()
                .gap_1()
                .child(
                    text(move || row().summary)
                        .min_w_0()
                        .flex_shrink(1.0)
                        .truncate(),
                )
                .child(when(
                    move || opens.is_some() && meta().is_none(),
                    move || {
                        glyph_stroked(|| IconName::ArrowRight01, Some(IconTone::Subtle), "2")
                            .size(px(12.0))
                            .transition_transform()
                            .style_with(move |s| {
                                if opens.is_some_and(|o| o.get()) {
                                    s.rotate(deg(90.0))
                                } else {
                                    s
                                }
                            })
                    },
                )),
        )
        .child(when(
            move || meta().is_some(),
            move || {
                plain_text(
                    move || meta().unwrap_or_default(),
                    TextSize::Xs,
                    TextTone::Muted,
                    TextWeight::Normal,
                    false,
                )
                .tabular_nums()
                .flex_shrink_0()
            },
        ))
}

/// The row's look: agentui's `rowClassName`, 13pt as a turn's steps (15pt
/// on a phone), out by its padding so its words line up with the text.
fn row_style(s: StyleRefinement) -> StyleRefinement {
    let s = s
        .mx(px(-8.0))
        .px_2()
        .min_w_0()
        .flex_row()
        .items_center()
        .rounded(px(number::radius_md()))
        .text_color(color::muted_foreground())
        .tint_color(color::muted_foreground());
    let s = if touch() { s.min_h_10() } else { s.min_h_7() };
    if small_window() {
        sized(s, TextSize::Md)
    } else {
        sized(s, TextSize::Sm2)
    }
}

/// agentui's `AgentRequest`: while it asks, a card (its icon beside its
/// title, what it is about, the reader's choices across its foot), which
/// a chevron folds to its title; of its title and a choice or two alone,
/// one 44pt row. Given `waiting`, a still row in its place; once
/// `decision` is given, one quiet row that opens to the card as it was,
/// without its choices.
#[component]
pub fn AgentRequest(props: AgentRequestProps, cx: Scope<AgentRequestEvent>) -> impl IntoElement {
    let own_open = signal(untracked(|| props.default_open.get()));
    let own_collapsed = signal(untracked(|| props.default_collapsed.get()));
    let open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let decided = computed(move || props.decision.with(Option::is_some));
    let waiting = computed(move || !decided.get() && props.waiting.with(Option::is_some));
    let actions_len = computed(move || props.actions.with(Vec::len));
    // Its title and a choice or two alone: one row, the choices at its end.
    let inline = computed(move || {
        props.children.with(Children::is_empty)
            && props.description.with(Option::is_none)
            && props.header.with(Option::is_none)
            && (1..=2).contains(&actions_len.get())
    });
    let can_fold = computed(move || !decided.get() && props.collapsible.get() && !inline.get());
    let collapsed = computed(move || {
        can_fold.get() && props.collapsed.get().unwrap_or_else(|| own_collapsed.get())
    });
    let has_header = computed(move || props.header.with(Option::is_some));
    let has_icon = computed(move || props.icon.with(Option::is_some));
    let narrow = signal(false);
    let state = RequestState {
        decided,
        narrow,
        icon: has_icon,
        first_question: stored(None),
        next_question: stored(0),
    };
    provide_context(state);
    provide_context(RequestQuestionnaireLayout(true));
    let set_collapsed = move |next: bool| {
        if collapsed.get_untracked() == next {
            return;
        }
        if props.collapsed.get_untracked().is_none() {
            own_collapsed.set(next);
        }
        cx.emit(AgentRequestEvent::CollapsedChange(next));
    };
    let emit_action = move |index: usize| cx.emit(AgentRequestEvent::Action(index as f64));
    let root = element_ref();
    // A decided card opens and closes in height (agentui's Collapsible),
    // none where motion is reduced.
    let shown_open = stored(untracked(|| open.get()));
    effect(move || {
        let now = open.get();
        if shown_open.replace(now) != now && !reduce_motion() {
            root.animate_layout(LayoutTransition::spring(Spring::new(180.0)));
        }
    });
    let card_hidden = move || waiting.get() || (decided.get() && !open.get());

    let toggle = move || {
        nsh_base::button()
            .part_test_id(suffixed(props.test_id, "collapse"))
            .accessibility_label(move || {
                let l = props.labels.get();
                Some(if collapsed.get() {
                    l.expand
                } else {
                    l.collapse
                })
            })
            .expanded(move || Some(!collapsed.get()))
            .hit_slop(EdgeInsets::all(px(10.0)))
            .on_press(move || set_collapsed(!collapsed.get_untracked()))
            .absolute()
            .z_index(1)
            .right_2()
            .size_6()
            .flex_row()
            .items_center()
            .justify_center()
            .tint_color(color::muted_foreground)
            .transition_colors()
            .style_with(move |s| {
                let s = s.rounded(px(number::radius_md()));
                // Over a header, in its middle.
                if has_header.get() {
                    s.top_2()
                } else {
                    s.top_3()
                }
            })
            .hover(|s| s.style_with(|s| s.bg(color::accent()).tint_color(color::foreground())))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(
                glyph_stroked(|| IconName::ArrowDown01, None, "2")
                    .size(px(16.0))
                    .transition_transform()
                    .style_with(move |s| {
                        if collapsed.get() {
                            s.rotate(deg(180.0))
                        } else {
                            s
                        }
                    }),
            )
    };

    let icon = move || {
        when(
            move || has_icon.get(),
            move || {
                view()
                    .w_4()
                    .h_6()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .accessible(false)
                    .child(
                        glyph_stroked(move || props.icon.get().unwrap_or_default(), None, "2")
                            .size(px(16.0)),
                    )
            },
        )
    };

    let footer = move || {
        view()
            .part_test_id(suffixed(props.test_id, "footer"))
            .mx(px(-16.0))
            .mb(px(-12.0))
            .min_w_0()
            .style_with(move |s| {
                if narrow.get() {
                    // Part of the card, not a band under it.
                    s.mt_4()
                        .flex_col_reverse()
                        .items_stretch()
                        .gap_2()
                        .px_4()
                        .pb_3()
                } else {
                    let s = s
                        .mt_3()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .border_t(px(1.0))
                        .border_color(color::border())
                        .bg(color::muted().opacity(0.5))
                        .dark(|s| s.bg(color::background()))
                        .px_4()
                        .py_2();
                    if touch() { s.pb_3() } else { s }
                }
            })
            .child(
                // The status: first, its room pushing the choices to the
                // end; narrow, a line of its own under them.
                view()
                    .min_w_0()
                    .style_with(move |s| {
                        if narrow.get() {
                            s.items_center()
                        } else {
                            s.flex_1().items_start()
                        }
                    })
                    .child(props.status.place(|e| e)),
            )
            .child(
                when(
                    move || narrow.get(),
                    move || {
                        let last = move || actions_len.get().saturating_sub(1);
                        view()
                            .gap_2()
                            .child(each(
                                move || vec![last()],
                                |i| *i,
                                move |i, _| {
                                    action_button(
                                        props.actions,
                                        i.get_untracked(),
                                        ActionPlace::Primary,
                                        emit_action,
                                    )
                                },
                            ))
                            .child(view().flex_row().gap_2().child(each(
                                move || (0..last()).collect::<Vec<_>>(),
                                |i| *i,
                                move |i, _| {
                                    action_button(
                                        props.actions,
                                        i.get_untracked(),
                                        ActionPlace::Secondary,
                                        emit_action,
                                    )
                                },
                            )))
                    },
                )
                .otherwise(move || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(each(
                            move || (0..actions_len.get()).collect::<Vec<_>>(),
                            |i| *i,
                            move |i, _| {
                                action_button(
                                    props.actions,
                                    i.get_untracked(),
                                    ActionPlace::Row,
                                    emit_action,
                                )
                            },
                        ))
                }),
            )
    };

    let title_row = move || {
        let title_ref = element_ref();
        view()
            .part_test_id(suffixed(props.test_id, "header"))
            .element_ref(&title_ref)
            .flex_row()
            .items_start()
            .gap_2()
            .min_w_0()
            .role(move || {
                if collapsed.get() {
                    AccessibilityRole::Button
                } else {
                    AccessibilityRole::None
                }
            })
            .optional_label(move || collapsed.get().then(|| props.title.get()))
            .focusable(move || collapsed.get())
            .on_press(move || {
                // Folded, its title opens it too, not the chevron alone.
                if collapsed.get_untracked() {
                    set_collapsed(false);
                }
            })
            .style_with(move |s| if has_header.get() { s.hidden() } else { s })
            .child(icon())
            .child(
                text(move || props.title.get())
                    .min_w_0()
                    .flex_1()
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| {
                        let s = s.text_color(color::foreground());
                        // 16pt on a phone, as the conversation's text there.
                        let s = if small_window() {
                            s.text_size(px(number::text_base()))
                        } else {
                            s.text_size(px(number::text_sm()))
                        };
                        let s = s.line_height(LineHeight::Points(px(24.0)));
                        let s = if can_fold.get() { s.pr_6() } else { s };
                        if collapsed.get() { s.truncate() } else { s }
                    }),
            )
    };

    let card = view()
        .role(AccessibilityRole::Group)
        .part_test_id(props.test_id)
        .label(move || props.title.get())
        .optional_accessibility_description(move || props.description.get())
        .relative()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| narrow.set(b.size.width.0 < NARROW))
        .style_with(move |s| {
            let s = sized(
                s.rounded(px(number::radius_xl())).bg(color::background()),
                TextSize::Sm,
            )
            .dark(|s| s.bg(color::card()));
            let s = if decided.get() {
                // Read, not answered: a hairline, no shadow.
                s.border_1().border_color(color::border())
            } else {
                s.shadow(crate::theme::shadow::FLOAT.layers())
                    .dark(|s| s.ring(px(1.0)).ring_color(color::border()))
            };
            if inline.get() {
                // One row, 44pt: the choices at its end, no band.
                s.flex_row().items_center().gap_2().px_4().py_2()
            } else if collapsed.get() && has_header.get() {
                s.px_4().pt_3()
            } else {
                s.px_4().pt_3().pb_3()
            }
        })
        .child(when(
            move || has_header.get(),
            move || {
                // A bar across the card's top: agentui's AgentRequestHeader.
                view()
                    .part_test_id(suffixed(props.test_id, "header"))
                    .mx(px(-16.0))
                    .mt(px(-12.0))
                    .h_10()
                    .min_w_0()
                    .flex_row()
                    .items_center()
                    .px_4()
                    .style_with(move |s| {
                        let s = if can_fold.get() { s.pr_9() } else { s };
                        if collapsed.get() {
                            s
                        } else {
                            s.mb(px(2.0))
                                .border_b(px(1.0))
                                .border_color(color::border())
                        }
                    })
                    .child(props.header.place(|e| e.flex_1().min_w_0()))
            },
        ))
        .child(
            when(
                move || inline.get(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .flex_1()
                        .min_w_0()
                        .child(icon())
                        .child(
                            // One row by design ("a choice or two alone:
                            // one row, 44pt"): a title too long for it ends
                            // in an ellipsis rather than wrap.
                            text(move || props.title.get())
                                .min_w_0()
                                .flex_1()
                                .number_of_lines(1)
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_color(color::foreground())
                                        .line_height(LineHeight::Points(px(24.0)))
                                }),
                        )
                        .child(when(
                            move || !decided.get(),
                            move || {
                                view()
                                    .flex_row()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2()
                                    .child(each(
                                        move || (0..actions_len.get()).collect::<Vec<_>>(),
                                        |i| *i,
                                        move |i, _| {
                                            action_button(
                                                props.actions,
                                                i.get_untracked(),
                                                ActionPlace::Inline,
                                                emit_action,
                                            )
                                        },
                                    ))
                            },
                        ))
                },
            )
            .otherwise(title_row),
        )
        .child(when(
            move || props.description.with(Option::is_some) && !inline.get(),
            move || {
                text(move || props.description.get().unwrap_or_default())
                    .min_w_0()
                    .style_with(move |s| {
                        let s = s.text_color(color::muted_foreground());
                        let s = if small_window() {
                            sized(s, TextSize::Sm)
                        } else {
                            sized(s, TextSize::Sm2)
                        };
                        let s = if has_icon.get() { s.ml_6() } else { s };
                        if collapsed.get() { s.hidden() } else { s }
                    })
            },
        ))
        .child(
            view()
                .min_w_0()
                .mt_2()
                .style_with(move |s| {
                    let s = if has_icon.get() { s.ml_6() } else { s };
                    if collapsed.get() || inline.get() {
                        s.hidden()
                    } else {
                        s
                    }
                })
                .child(props.children),
        )
        .child(when(
            move || !decided.get() && !inline.get() && actions_len.get() > 0,
            move || {
                view()
                    .style_with(move |s| if collapsed.get() { s.hidden() } else { s })
                    .child(footer())
            },
        ))
        // Mounted last and above siblings so native hit-testing reaches the
        // floating fold button instead of the header or title row underneath.
        .child(when(can_fold, toggle));

    let decision_row = move || {
        let summary = move || props.decision.get().unwrap_or_default();
        nsh_base::button()
            .part_test_id(suffixed(props.test_id, "decision"))
            .accessibility_label(move || {
                let d = summary();
                Some(match d.meta {
                    Some(m) if !m.is_empty() => SharedString::from(format!("{} {m}", d.summary)),
                    _ => d.summary,
                })
            })
            .expanded(move || Some(open.get()))
            .on_press(move || {
                let next = !open.get_untracked();
                if props.open.get_untracked().is_none() {
                    own_open.set(next);
                }
                cx.emit(AgentRequestEvent::OpenChange(next));
            })
            .group()
            .transition_colors()
            .style_with(row_style)
            .hover(|s| {
                s.style_with(|s| {
                    s.text_color(color::foreground())
                        .tint_color(color::foreground())
                })
            })
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(request_row(summary, props.icon, Some(open)))
    };

    view()
        .element_ref(&root)
        .min_w_0()
        .w_full()
        .child(when(
            move || waiting.get(),
            move || {
                view().style_with(row_style).child(request_row(
                    move || props.waiting.get().unwrap_or_default(),
                    props.icon,
                    None,
                ))
            },
        ))
        .child(when(move || decided.get(), decision_row))
        .child(
            view()
                .min_w_0()
                .style_with(move |s| {
                    let s = if decided.get() { s.pt_1().pb_2() } else { s };
                    if card_hidden() { s.hidden() } else { s }
                })
                .child(card),
        )
}

/// The props of the text parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestPartProps {
    /// Its words, or other content.
    pub children: Prop<Children>,
}

fn words(children: Prop<Children>) -> Text {
    text("").min_w_0().child(children)
}

/// agentui's `AgentRequestTitle`: what the agent asks, for a card the app
/// composes itself.
#[component]
pub fn AgentRequestTitle(props: AgentRequestPartProps) -> impl IntoElement {
    words(props.children)
        .font_weight(FontWeight::MEDIUM)
        .style_with(|s| {
            s.text_color(color::foreground())
                .line_height(LineHeight::Points(px(24.0)))
        })
}

/// agentui's `AgentRequestDescription`: why, and what it does, 13pt and
/// grey (14pt on a phone).
#[component]
pub fn AgentRequestDescription(props: AgentRequestPartProps) -> impl IntoElement {
    words(props.children).style_with(|s| {
        let s = s.text_color(color::muted_foreground());
        if small_window() {
            sized(s, TextSize::Sm)
        } else {
            sized(s, TextSize::Sm2)
        }
    })
}

/// The props of [`AgentRequestHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestHeaderProps {
    /// Before its words.
    pub icon: Prop<Option<IconName>>,
    /// At its end, in grey: "Draft kept".
    pub note: Prop<Option<SharedString>>,
    /// What the request is: "The agent has 4 questions".
    pub children: Prop<Children>,
}

/// agentui's `AgentRequestHeader`: across a request's top (its `header`),
/// for a request of several parts: its icon, what it is, a note at its
/// end; the request draws the bar.
#[component]
pub fn AgentRequestHeader(props: AgentRequestHeaderProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .min_w_0()
        .flex_1()
        .style_with(|s| sized(s.text_color(color::muted_foreground()), TextSize::Sm2))
        .child(when(
            move || props.icon.with(Option::is_some),
            move || {
                glyph_stroked(
                    move || props.icon.get().unwrap_or_default(),
                    Some(IconTone::Muted),
                    "2",
                )
                .size(px(16.0))
            },
        ))
        .child(
            words(props.children)
                .flex_1()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| s.text_color(color::foreground())),
        )
        .child(when(
            move || props.note.with(Option::is_some),
            move || {
                text(move || props.note.get().unwrap_or_default())
                    .flex_shrink_0()
                    .style_with(|s| s.text_color(color::subtle_foreground()))
            },
        ))
}

/// agentui's `AgentRequestContent`: what the request is about, under its
/// words (a command, a question's choices).
#[component]
pub fn AgentRequestContent(props: AgentRequestPartProps) -> impl IntoElement {
    view().min_w_0().child(props.children)
}

/// agentui's `AgentRequestFooter`: across the card's foot, on a grey
/// band, the reader's choices the app lays out; not shown once decided.
/// Narrow, part of the card, not a band.
#[component]
pub fn AgentRequestFooter(props: AgentRequestPartProps) -> impl IntoElement {
    let state = request_state();
    let narrow = move || state.is_some_and(|s| s.narrow.get());
    view()
        .min_w_0()
        .mb(px(-12.0))
        .mr(px(-16.0))
        .style_with(move |s| {
            // Out to the card's edges, past the icon's column.
            let icon = state.is_some_and(|s| s.icon.get());
            let s = s.ml(px(if icon { -40.0 } else { -16.0 }));
            let s = if state.is_some_and(|s| s.decided.get()) {
                s.hidden()
            } else {
                s
            };
            if narrow() {
                s.mt_4()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .px_4()
                    .pb_3()
            } else {
                s.mt_3()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .border_t(px(1.0))
                    .border_color(color::border())
                    .bg(color::muted().opacity(0.5))
                    .dark(|s| s.bg(color::background()))
                    .px_4()
                    .py_2()
            }
        })
        .child(props.children)
}

/// agentui's `AgentRequestStatus`: first in the footer, small and grey
/// ("Asked 4s ago"); narrow, a line of its own, centred.
#[component]
pub fn AgentRequestStatus(props: AgentRequestPartProps) -> impl IntoElement {
    let state = request_state();
    words(props.children)
        .number_of_lines(1)
        .tabular_nums()
        .style_with(move |s| {
            let s = sized(s.text_color(color::muted_foreground()), TextSize::Xs);
            if state.is_some_and(|s| s.narrow.get()) {
                s.text_center()
            } else {
                s
            }
        })
}

/// agentui's `AgentRequestError`: why the reader's choice did not go
/// through, over the footer, announced as it comes; not shown once
/// decided.
#[component]
pub fn AgentRequestError(props: AgentRequestPartProps) -> impl IntoElement {
    let state = request_state();
    words(props.children)
        .role(AccessibilityRole::Alert)
        .accessibility_live_region(|| LiveRegion::Assertive)
        .style_with(move |s| {
            // 12pt under what is over it, with the content's 8.
            let s = sized(s.text_color(color::destructive()), TextSize::Sm).mt_1();
            let s = if state.is_some_and(|s| s.narrow.get()) {
                s.text_center()
            } else {
                s
            };
            if state.is_some_and(|s| s.decided.get()) {
                s.hidden()
            } else {
                s
            }
        })
}

/// agentui's `AgentRequestAnswer`: the reader's answer, a shade darker.
#[component]
pub fn AgentRequestAnswer(props: AgentRequestPartProps) -> impl IntoElement {
    words(props.children).style_with(|s| s.text_color(color::foreground()))
}

/// The props of [`AgentRequestQuestion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestQuestionProps {
    /// The question: "Where should the release go?".
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// At its line's end: "Skipped".
    pub meta: Prop<Option<SharedString>>,
    /// Its AgentRequestOptions.
    pub children: Prop<Children>,
}

/// agentui's `AgentRequestQuestion`: one of several questions as it was,
/// to read once answered, its words over its options.
#[component]
pub fn AgentRequestQuestion(props: AgentRequestQuestionProps) -> impl IntoElement {
    let state = request_state();
    let first = match state {
        Some(s) => {
            let me = s.next_question.get();
            s.next_question.replace(me + 1);
            if s.first_question.get().is_none() {
                s.first_question.replace(Some(me));
            }
            cleanup(move || {
                if s.first_question.get() == Some(me) {
                    s.first_question.replace(None);
                }
            });
            s.first_question.get() == Some(me)
        }
        None => true,
    };
    view()
        .role(AccessibilityRole::Group)
        .label(move || props.title.get())
        .min_w_0()
        .gap_1()
        .when(!first, |v| v.mt_3())
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap_2()
                .min_w_0()
                .child(
                    text(move || props.title.get())
                        .role(AccessibilityRole::Header)
                        .accessibility_level(3)
                        .min_w_0()
                        .flex_1()
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(|s| {
                            s.text_color(color::foreground())
                                .line_height(LineHeight::Points(px(20.0)))
                        }),
                )
                .child(when(
                    move || props.meta.with(Option::is_some),
                    move || {
                        plain_text(
                            move || props.meta.get().unwrap_or_default(),
                            TextSize::Xs,
                            TextTone::Muted,
                            TextWeight::Normal,
                            false,
                        )
                        .flex_shrink_0()
                    },
                )),
        )
        .child(props.children)
}

/// agentui's `AgentRequestOptions`: a question's choices as they were.
#[component]
pub fn AgentRequestOptions(props: AgentRequestPartProps) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .min_w_0()
        .gap_0p5()
        .child(props.children)
}

/// The props of [`AgentRequestOption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestOptionProps {
    /// The one chosen: on a tint, in the foreground, a check before it.
    #[prop(default)]
    pub chosen: Prop<bool>,
    /// Under its words, smaller: "Recommended · CI runs before merge".
    pub description: Prop<Option<SharedString>>,
    /// Its words.
    pub children: Prop<Children>,
}

/// agentui's `AgentRequestOption`: a choice as it was, the chosen one on a
/// tint with a check, the others muted after a dot.
#[component]
pub fn AgentRequestOption(props: AgentRequestOptionProps) -> impl IntoElement {
    let chosen = props.chosen;
    view()
        .role(AccessibilityRole::None)
        .accessibility_state(move || AccessibilityState {
            current: chosen.get().then_some(AccessibilityCurrent::True),
            ..AccessibilityState::default()
        })
        .flex_row()
        .items_start()
        .gap_2()
        .min_w_0()
        .px_2()
        .py_1()
        .style_with(move |s| {
            let s = s.rounded(px(number::radius_lg()));
            if chosen.get() {
                s.bg(color::muted())
                    .text_color(color::foreground())
                    .dark(|s| s.bg(color::foreground().opacity(0.1)))
            } else {
                s.text_color(color::muted_foreground())
            }
        })
        .child(
            view()
                .w_4()
                .h_5()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .accessible(false)
                .child(
                    when(
                        move || chosen.get(),
                        || {
                            glyph_stroked(|| IconName::Tick02, Some(IconTone::Default), "2")
                                .size(px(14.0))
                        },
                    )
                    .otherwise(|| {
                        view()
                            .size_1()
                            .rounded_full()
                            .style_with(|s| s.bg(color::muted_foreground().opacity(0.6)))
                    }),
                ),
        )
        .child(
            view()
                .min_w_0()
                .flex_1()
                .child(
                    words(props.children)
                        .style_with(|s| s.line_height(LineHeight::Points(px(20.0)))),
                )
                .child(when(
                    move || props.description.with(Option::is_some),
                    move || {
                        plain_text(
                            move || props.description.get().unwrap_or_default(),
                            TextSize::Xs,
                            TextTone::Muted,
                            TextWeight::Normal,
                            false,
                        )
                        .line_height(LineHeight::Points(px(16.0)))
                    },
                )),
        )
}

/// A short fact about an item to review: with a `label` ("Source"), it in
/// grey before the value, said "Source: github".
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentRequestReviewFact {
    /// Its name, in grey before it.
    pub label: Option<SharedString>,
    /// Its value.
    pub value: SharedString,
}

/// agentui's `AgentRequestReviewItem`: one item of a review.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentRequestReviewItem {
    /// Its id, as `selected` holds it.
    pub id: SharedString,
    /// What it is: a tool call, a file, a command.
    pub title: SharedString,
    /// Short facts about it, a line each.
    #[prop(default)]
    pub meta: Vec<AgentRequestReviewFact>,
    /// Not to be chosen (it goes with the rest whatever is chosen): still
    /// read, its state as `selected` has it; not counted by "Select all".
    pub disabled: Option<bool>,
}

impl AgentRequestReviewItem {
    fn disabled(&self) -> bool {
        self.disabled.unwrap_or(false)
    }

    /// Its facts as said: "Source: linux-box, Location: ~/code/app".
    fn described(&self) -> Option<SharedString> {
        (!self.meta.is_empty()).then(|| {
            self.meta
                .iter()
                .map(|f| match &f.label {
                    Some(l) => format!("{l}: {}", f.value),
                    None => f.value.to_string(),
                })
                .collect::<Vec<_>>()
                .join(", ")
                .into()
        })
    }
}

/// agentui's `AgentRequestReviewLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentRequestReviewLabels {
    /// The box that chooses every item, or none.
    #[prop(default = AgentRequestReviewLabels::default().select_all)]
    pub select_all: SharedString,
    /// How many are chosen: "3 of 12 selected".
    #[prop(default = AgentRequestReviewLabels::default().count)]
    pub count: Func<dyn Fn(f64, f64) -> SharedString>,
    /// A chosen item, once decided.
    #[prop(default = AgentRequestReviewLabels::default().selected)]
    pub selected: SharedString,
    /// An item not chosen, once decided.
    #[prop(default = AgentRequestReviewLabels::default().not_selected)]
    pub not_selected: SharedString,
    /// Said after an item's state once decided (agentui's
    /// `aria-readonly`).
    #[prop(default = AgentRequestReviewLabels::default().read_only)]
    pub read_only: SharedString,
}

impl Default for AgentRequestReviewLabels {
    fn default() -> Self {
        Self {
            select_all: "Select all".into(),
            count: Func(Rc::new(|selected: f64, total: f64| {
                SharedString::from(format!("{selected} of {total} selected"))
            })),
            selected: "Selected".into(),
            not_selected: "Not selected".into(),
            read_only: "Read only".into(),
        }
    }
}

/// The props of [`AgentRequestReview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentRequestReviewProps {
    /// The list's name, for a screen reader: "Tool calls".
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// What to review.
    #[prop(default)]
    pub items: Prop<Vec<AgentRequestReviewItem>>,
    /// The ids chosen; none given, a list to read with no checkboxes.
    pub selected: Prop<Option<Vec<SharedString>>>,
    /// Only to read; by default once its request is decided.
    pub read_only: Prop<Option<bool>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentRequestReviewLabels>,
    /// How many are chosen, said (a TSX `labels.count`); else `labels`'.
    pub count_label: Prop<Option<SharedString>>,
    /// Its test id: the list; `:all`, `:scroll` and `:<item id>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentRequestReview`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentRequestReviewEvent {
    /// The reader chose: the ids chosen, in the items' order.
    #[args(selected)]
    SelectedChange(Vec<SharedString>),
}

/// agentui's `ReviewMark`: a checkbox's look for a row that is one.
fn review_mark(state: impl Fn() -> Checked + Copy + 'static) -> impl IntoElement {
    let on = move || state() != Checked::False;
    view()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .border_1()
        .accessible(false)
        .transition_colors()
        .style_with(move |s| {
            let s = s.rounded(px(4.0));
            if on() {
                s.border_color(color::primary()).bg(color::primary())
            } else {
                s.border_color(color::input())
                    .dark(|s| s.bg(color::input().opacity(0.3)))
            }
        })
        .child(when(on, move || {
            glyph_stroked(
                move || {
                    if state() == Checked::Mixed {
                        IconName::MinusSign
                    } else {
                        IconName::Tick02
                    }
                },
                Some(IconTone::PrimaryForeground),
                "2",
            )
            .size(px(14.0))
        }))
}

/// agentui's `AgentRequestReview`: many items to review at once, in a
/// request's content. As high as its items up to 320pt or 40% of what the
/// window shows (a keyboard's room taken off), then it scrolls. Given
/// `selected`, each item is a checkbox, a row over the list chooses all
/// or none and says how many are chosen; the list is one stop for Tab:
/// ↑↓ Home End go through it, Space chooses, ⌘A or Ctrl+A all, again none.
/// Once its request is decided (or `read_only`), the choice as it was.
#[component]
pub fn AgentRequestReview(
    props: AgentRequestReviewProps,
    cx: Scope<AgentRequestReviewEvent>,
) -> impl IntoElement {
    let state = request_state();
    let read_only = computed(move || {
        props
            .read_only
            .get()
            .unwrap_or_else(|| state.is_some_and(|s| s.decided.get()))
    });
    let choosing = computed(move || props.selected.with(Option::is_some));
    let chosen = computed(move || {
        props
            .selected
            .with(|s| s.iter().flatten().cloned().collect::<HashSet<_>>())
    });
    let total = computed(move || props.items.with(Vec::len));
    let all = computed(move || {
        props.items.with(|items| {
            chosen.with(|c| {
                let open = items.iter().filter(|i| !i.disabled());
                let (n, picked) = open.fold((0, 0), |(n, p), i| {
                    (n + 1, p + usize::from(c.contains(&i.id)))
                });
                if n > 0 && picked == n {
                    Checked::True
                } else if picked > 0 {
                    Checked::Mixed
                } else {
                    Checked::False
                }
            })
        })
    });
    let count = computed(move || {
        props
            .items
            .with(|items| chosen.with(|c| items.iter().filter(|i| c.contains(&i.id)).count()))
    });
    let set = move |next: HashSet<SharedString>| {
        let ids = props.items.with_untracked(|items| {
            items
                .iter()
                .filter(|i| next.contains(&i.id))
                .map(|i| i.id.clone())
                .collect::<Vec<_>>()
        });
        cx.emit(AgentRequestReviewEvent::SelectedChange(ids));
    };
    let toggle_all = move || {
        if read_only.get_untracked() || !choosing.get_untracked() {
            return;
        }
        let mut next = chosen.get_untracked();
        let remove = all.get_untracked() == Checked::True;
        props.items.with_untracked(|items| {
            for i in items.iter().filter(|i| !i.disabled()) {
                if remove {
                    next.remove(&i.id);
                } else {
                    next.insert(i.id.clone());
                }
            }
        });
        set(next);
    };
    let toggle = move |index: usize| {
        if read_only.get_untracked() || !choosing.get_untracked() {
            return;
        }
        let Some(item) = props
            .items
            .with_untracked(|items| items.get(index).cloned())
        else {
            return;
        };
        if item.disabled() {
            return;
        }
        let mut next = chosen.get_untracked();
        if !next.remove(&item.id) {
            next.insert(item.id);
        }
        set(next);
    };
    // The row Tab comes to: the last one the keys were on.
    let active = signal(0usize);
    let focused = signal(false);
    let at = move || active.get().min(total.get().saturating_sub(1));
    let rows: Rc<RefCell<HashMap<SharedString, ElementRef>>> = Rc::default();
    let list = element_ref();
    list.on_focus_in(move || focused.set(true));
    list.on_focus_out(move || focused.set(false));
    let go = {
        let rows = rows.clone();
        move |index: isize| {
            let n = total.get_untracked() as isize;
            if n == 0 {
                return;
            }
            let index = index.clamp(0, n - 1) as usize;
            active.set(index);
            let id = props.items.with_untracked(|items| items[index].id.clone());
            let r = rows.borrow().get(&id).copied();
            if let Some(r) = r {
                if choosing.get_untracked() {
                    r.focus();
                }
                r.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .animated(false),
                );
            }
        }
    };
    {
        let go = go.clone();
        effect(move || {
            if !focused.get() {
                return;
            }
            let options = KeyOptions {
                for_focus: true,
                over_focused: OverFocused::Always,
                ..Default::default()
            };
            let at = move || {
                active
                    .get_untracked()
                    .min(total.get_untracked().saturating_sub(1)) as isize
            };
            let is_choosing = choosing.get();
            untracked(|| {
                let (a, b, c, d) = (go.clone(), go.clone(), go.clone(), go.clone());
                on_key_with("down", options, move |_| a(at() + 1));
                on_key_with("up", options, move |_| b(at() - 1));
                on_key_with("home", options, move |_| c(0));
                on_key_with("end", options, move |_| d(isize::MAX));
                if is_choosing {
                    on_key_with("space", options, move |_| toggle(at() as usize));
                    on_key_with("mod+a", options, move |_| toggle_all());
                    on_key_with("ctrl+a", options, move |_| toggle_all());
                }
            });
        });
    }
    let height = move || {
        let room = (window().height.0 - keyboard_height().0).max(0.0);
        (room * 0.4).round().min(320.0)
    };
    let content_height = signal(0.0f32);
    let overflows = move || content_height.get() > height() + 0.5;
    let labels = move || props.labels.get();
    let row = {
        let rows = rows.clone();
        move |item: ReadSignal<AgentRequestReviewItem>, index: ReadSignal<usize>| {
            let r = element_ref();
            let id = untracked(|| item.with(|i| i.id.clone()));
            rows.borrow_mut().insert(id.clone(), r);
            {
                let rows = rows.clone();
                cleanup(move || {
                    let mut rows = rows.borrow_mut();
                    if rows.get(&id) == Some(&r) {
                        rows.remove(&id);
                    }
                });
            }
            let is_chosen = computed(move || item.with(|i| chosen.with(|c| c.contains(&i.id))));
            let disabled = computed(move || item.with(AgentRequestReviewItem::disabled));
            let mut v = view();
            if let Some(tid) = untracked(|| props.test_id.get()) {
                v = v.test_id(&format!(
                    "{tid}:{}",
                    untracked(|| item.with(|i| i.id.clone()))
                ));
            }
            v.element_ref(&r)
                .role(move || {
                    if choosing.get() {
                        AccessibilityRole::Checkbox
                    } else {
                        AccessibilityRole::None
                    }
                })
                .label(move || item.with(|i| i.title.clone()))
                .optional_accessibility_description(move || {
                    item.with(AgentRequestReviewItem::described)
                })
                .accessibility_state(move || AccessibilityState {
                    checked: choosing.get().then(|| {
                        if is_chosen.get() {
                            Checked::True
                        } else {
                            Checked::False
                        }
                    }),
                    disabled: choosing.get() && disabled.get(),
                    ..AccessibilityState::default()
                })
                .optional_hint(move || {
                    (choosing.get() && read_only.get()).then(|| {
                        let l = labels();
                        let state = if is_chosen.get() {
                            l.selected
                        } else {
                            l.not_selected
                        };
                        SharedString::from(format!("{state}. {}", l.read_only))
                    })
                })
                // agentui roving tabindex: only the active row is a Tab stop.
                .focusable(move || choosing.get() && at() == index.get())
                .on_focus(move |_: &()| {
                    if choosing.get_untracked() {
                        active.set(index.get_untracked());
                    }
                })
                .on_press(move |_: &PressEvent| {
                    if !choosing.get_untracked() {
                        return;
                    }
                    let idx = index.get_untracked();
                    active.set(idx);
                    r.focus();
                    toggle(idx);
                })
                .flex_row()
                .items_start()
                .gap_2()
                .min_w_0()
                .px_2()
                .style_with(move |s| {
                    let s = s.rounded(px(number::radius_md()));
                    let s = if touch() && choosing.get() {
                        s.min_h_11().py_2()
                    } else {
                        s.py_1()
                    };
                    let quiet = disabled.get() || (read_only.get() && !is_chosen.get());
                    if quiet && choosing.get() {
                        s.text_color(color::muted_foreground())
                    } else {
                        s.text_color(color::foreground())
                    }
                })
                .focus_visible(|s| {
                    s.style_with(move |s| {
                        if choosing.get() {
                            s.ring(px(3.0))
                                .ring_inset()
                                .ring_color(color::ring().opacity(0.5))
                        } else {
                            s
                        }
                    })
                })
                .hover(|s| {
                    s.style_with(move |s| {
                        if choosing.get() && !read_only.get() && !disabled.get() {
                            s.bg(color::muted())
                        } else {
                            s
                        }
                    })
                })
                .child(when(
                    move || choosing.get(),
                    move || {
                        view()
                            .h_5()
                            .flex_shrink_0()
                            .justify_center()
                            .child(review_mark(move || {
                                if is_chosen.get() {
                                    Checked::True
                                } else {
                                    Checked::False
                                }
                            }))
                    },
                ))
                .child(
                    view()
                        .min_w_0()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            text(move || item.with(|i| i.title.clone()))
                                .min_w_0()
                                .accessible(false)
                                .style_with(|s| {
                                    sized(s, TextSize::Sm2)
                                        .line_height(LineHeight::Points(px(20.0)))
                                }),
                        )
                        .child(when(
                            move || item.with(|i| !i.meta.is_empty()),
                            move || {
                                view().min_w_0().accessible(false).child(each(
                                    move || item.with(|i| i.meta.clone()),
                                    |f| (f.label.clone(), f.value.clone()),
                                    |fact, _| {
                                        text("")
                                            .min_w_0()
                                            .style_with(|s| {
                                                sized(
                                                    s.text_color(color::muted_foreground()),
                                                    TextSize::Xs,
                                                )
                                                .line_height(LineHeight::Points(px(16.0)))
                                            })
                                            .child(when(
                                                move || fact.with(|f| f.label.is_some()),
                                                move || {
                                                    text(move || {
                                                        fact.with(|f| {
                                                            SharedString::from(format!(
                                                                "{} ",
                                                                f.label.clone().unwrap_or_default()
                                                            ))
                                                        })
                                                    })
                                                    .style_with(|s| {
                                                        s.text_color(color::subtle_foreground())
                                                    })
                                                },
                                            ))
                                            .child(text(move || fact.with(|f| f.value.clone())))
                                    },
                                ))
                            },
                        )),
                )
        }
    };
    view()
        .role(AccessibilityRole::Group)
        .label(move || props.label.get())
        .min_w_0()
        .child(when(
            move || choosing.get(),
            move || {
                view()
                    .mx(px(-8.0))
                    .px_2()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .style_with(|s| if touch() { s.min_h_11() } else { s.min_h_8() })
                    .child(when(
                        move || !read_only.get(),
                        move || {
                            view()
                                .part_test_id(suffixed(props.test_id, "all"))
                                .role(AccessibilityRole::Checkbox)
                                .label(move || labels().select_all)
                                .accessibility_state(move || AccessibilityState {
                                    checked: Some(all.get()),
                                    ..AccessibilityState::default()
                                })
                                .on_press(move |_: &PressEvent| toggle_all())
                                .mx(px(-4.0))
                                .px_1()
                                .py_1()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .style_with(|s| s.rounded(px(number::radius_md())))
                                .focus_visible(|s| {
                                    s.ring(px(3.0))
                                        .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                                })
                                .child(review_mark(move || all.get()))
                                .child(
                                    text(move || labels().select_all)
                                        .accessible(false)
                                        .style_with(|s| {
                                            sized(s.text_color(color::foreground()), TextSize::Sm2)
                                        }),
                                )
                        },
                    ))
                    .child(
                        text(move || {
                            props.count_label.get().unwrap_or_else(|| {
                                (labels().count)(count.get() as f64, total.get() as f64)
                            })
                        })
                        .accessibility_live_region(|| LiveRegion::Polite)
                        .flex_1()
                        .text_right()
                        .tabular_nums()
                        .style_with(|s| {
                            sized(s.text_color(color::muted_foreground()), TextSize::Xs)
                        }),
                    )
            },
        ))
        .child(
            view()
                .part_test_id(props.test_id)
                .element_ref(&list)
                .role(move || {
                    if choosing.get() {
                        AccessibilityRole::Group
                    } else {
                        AccessibilityRole::List
                    }
                })
                .label(move || props.label.get())
                // A list without checkboxes: reached by Tab only to scroll.
                .focusable(move || !choosing.get() && overflows())
                .mx(px(-8.0))
                .py_1()
                .min_w_0()
                .style_with(|s| s.rounded(px(number::radius_md())))
                .focus_visible(|s| {
                    s.style_with(move |s| {
                        if choosing.get() {
                            s
                        } else {
                            s.ring(px(3.0))
                                .ring_inset()
                                .ring_color(color::ring().opacity(0.5))
                        }
                    })
                })
                .child(
                    scroll()
                        .part_test_id(suffixed(props.test_id, "scroll"))
                        .min_w_0()
                        .style_with(move |s| s.max_h(px(height())))
                        .child(
                            view()
                                .min_w_0()
                                .gap_0p5()
                                .on_layout(move |b: &Bounds<Points>| {
                                    content_height.set(b.size.height.0)
                                })
                                .child(each(
                                    move || props.items.get(),
                                    |i: &AgentRequestReviewItem| i.id.clone(),
                                    row,
                                )),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facts_are_said_with_their_names() {
        let item = AgentRequestReviewItem {
            id: "a".into(),
            title: "Read".into(),
            meta: vec![
                AgentRequestReviewFact {
                    label: Some("Source".into()),
                    value: "linux-box".into(),
                },
                AgentRequestReviewFact {
                    label: None,
                    value: "read".into(),
                },
            ],
            disabled: None,
        };
        assert_eq!(item.described().as_deref(), Some("Source: linux-box, read"));
        assert_eq!(
            AgentRequestReviewItem::default().described(),
            None::<SharedString>
        );
    }

    #[test]
    fn the_count_reads_as_agentui_says_it() {
        let labels = AgentRequestReviewLabels::default();
        assert_eq!(
            (labels.count)(3.0, 12.0),
            SharedString::from("3 of 12 selected")
        );
    }
}
