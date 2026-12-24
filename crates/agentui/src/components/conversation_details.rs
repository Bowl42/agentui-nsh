//! ConversationDetails and its parts: agentui's
//! `src/components/conversation-details.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): a conversation's details
//! (its project, its work, its files), in a popover from the header's
//! button, or pinned beside the conversation.
// tsx2rs-override: src/components/conversation-details.tsx#ConversationDetails
// source-sha256: 1437ac43009b96e729490ea57262749af4ab8cc1b3f1dfa6cfd047fba2af68dc
// source-rev: 00d0a93
// tsx2rs-override: src/components/conversation-details.tsx#ConversationDetailsSection
// source-sha256: 7359a78f176c78f862b41686c7b03bbc87d0dbf7b5f340de7ed107e4c6f93830
// source-rev: 00d0a93
// tsx2rs-override: src/components/conversation-details.tsx#ConversationDetailsRow
// source-sha256: 95f909b04579c23675b144bde8a2d0072c001a116167bb546f533b1431308a8e
// source-rev: 00d0a93
// tsx2rs-override: src/components/conversation-details.tsx#ConversationDetailsAction
// source-sha256: 37f27be32493bf6d76df1694fb671267bb750759347cb17bbce652342bd803a1
// source-rev: 00d0a93

use nsh_core::{LineHeight, prelude::*};

use crate::components::status_mark::{StatusMarkTone, status_mark};
use crate::popup::PopupParts;
use crate::scroll::scroll;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

#[derive(Clone, Copy)]
pub(crate) struct DetailsColumn(pub Signal<Option<f32>>);

/// agentui's `ConversationDetailsLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ConversationDetailsLabels {
    /// The details' name, its button's and its card's: "Details".
    #[prop(default = ConversationDetailsLabels::default().title)]
    pub title: SharedString,
}

impl Default for ConversationDetailsLabels {
    fn default() -> Self {
        Self {
            title: "Details".into(),
        }
    }
}

/// The props of [`ConversationDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationDetailsProps {
    /// The details: ConversationDetailsSections.
    pub details: Prop<Option<Slot>>,
    /// The conversation, beside a pinned card.
    pub children: Prop<Children>,
    /// A card beside the conversation; else a popover from the button.
    #[prop(default)]
    pub pinned: Prop<bool>,
    /// Pinned card open (controlled).
    pub open: Prop<Option<bool>>,
    /// Initial pinned card state (open by default).
    pub default_open: Prop<Option<bool>>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<ConversationDetailsLabels>,
}

/// The events of a [`ConversationDetails`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationDetailsEvent {
    /// It opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `ConversationDetails` with its trigger and area: the details'
/// button (an icon, its name in a tooltip), and the details in a popover
/// from it, or `pinned`, in a card beside the conversation that scrolls
/// within the room the conversation has.
#[component]
pub fn ConversationDetails(
    props: ConversationDetailsProps,
    cx: Scope<ConversationDetailsEvent>,
) -> impl IntoElement {
    let column = signal(None::<f32>);
    provide_context(DetailsColumn(column));
    crate::places::provide::<ConversationDetails>(|_, style| style);
    let width = signal(0.0f32);
    let pinned = computed(move || {
        let margin = column
            .get()
            .map_or(width.get(), |content| (width.get() - content) / 2.0 + 16.0);
        props.pinned.get() || (!props.children.get().is_empty() && margin >= 216.0)
    });
    let own = signal(props.default_open.get_untracked().unwrap_or(true));
    let floating = signal(false);
    let open = computed(move || {
        if pinned.get() {
            props.open.get().unwrap_or_else(|| own.get())
        } else {
            floating.get()
        }
    });
    effect(move || {
        if pinned.get() {
            floating.set(false);
        }
    });
    let change = move |next: bool| {
        if !pinned.get_untracked() {
            floating.set(next);
        } else if open.get_untracked() != next {
            if props.open.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(ConversationDetailsEvent::OpenChange(next));
        }
    };
    let title = move || props.labels.with(|l| l.title.clone());
    let popup = crate::popup::Popup::held(
        move || Some(floating.get()),
        false,
        move |next| floating.set(next),
        false,
    );
    // A phone sheet's modal restores its previous focus after the exit animation.
    let phone = matches!(crate::platform::idiom(), nsh_core::element::Idiom::Phone);
    if !phone {
        let was_open = stored(false);
        effect(move || {
            let now = floating.get();
            if was_open.replace(now) && !now && !pinned.get_untracked() {
                untracked(|| popup.anchor.focus());
            }
        });
    }
    let available = signal(320.0f32);
    // agentui's ghost icon-sm Button, its name in a tooltip.
    let trigger = nsh_base::button()
        .element_ref(&popup.anchor)
        .expanded(move || Some(open.get()))
        .has_popup(move || !pinned.get())
        .accessibility_label(move || Some(title()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(title)))
        .on_press(move || change(!open.get_untracked()))
        .self_start()
        .size_8()
        .items_center()
        .justify_center()
        .style_with(|s| s.rounded(px(number::radius_lg())))
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(glyph_stroked(|| IconName::TextAlignJustifyRight, None, "2").size_4());
    view()
        .style_with(move |style| {
            if props.children.get().is_empty() {
                style
            } else {
                style.flex_1().min_h_0()
            }
        })
        .child(trigger)
        .child(when(
            move || !pinned.get(),
            move || {
                if phone {
                    return crate::popup::phone_sheet_content(
                        popup,
                        move |_| Some(title()),
                        Prop::new(None),
                        scroll().child(view().flex_shrink_0().child(props.details.place(|e| e))),
                    );
                }
                crate::popup::positioner(
                    Some(popup),
                    None,
                    || {},
                    move |o| {
                        o.placement(|| Placement::Bottom)
                            .align(|| Align::End)
                            .offset(|| px(4.0))
                            .z_index(50)
                            .child(
                                scroll()
                                    .popup_dialog()
                                    .optional_label(move || Some(title()))
                                    .z_index(50)
                                    .w_48()
                                    .shadow_md()
                                    .max_h(crate::popup::available_height())
                                    .max_w(crate::popup::available_width())
                                    .style_with(|s| {
                                        s.rounded(px(number::radius_2xl()))
                                            .bg(color::popover())
                                            .text_color(color::popover_foreground())
                                    })
                                    .child(
                                        view().flex_shrink_0().child(props.details.place(|e| e)),
                                    ),
                            )
                    },
                )
            },
        ))
        .child(
            view()
                .flex_row()
                .flex_1()
                .min_h_0()
                .relative()
                .on_layout(move |bounds: &Bounds<Points>| {
                    available.set((bounds.size.height.0 - 24.0).max(0.0));
                    width.set(bounds.size.width.0);
                })
                .child(view().flex_1().min_w_0().child(props.children))
                .child(when(
                    move || pinned.get() && open.get(),
                    move || {
                        scroll()
                            .role(AccessibilityRole::Region)
                            .optional_label(move || Some(title()))
                            .w_48()
                            .absolute()
                            .top_3()
                            .style_with(|s| {
                                if crate::ui::use_direction() == crate::ui::Direction::Rtl {
                                    s.left_3()
                                } else {
                                    s.right_3()
                                }
                            })
                            .max_h(move || px(available.get()))
                            .style_with(|s| {
                                s.rounded(px(number::radius_2xl()))
                                    .bg(color::popover())
                                    .text_color(color::popover_foreground())
                                    .shadow(crate::theme::shadow::FLOAT.layers())
                            })
                            .child(view().flex_shrink_0().child(props.details.place(|e| e)))
                    },
                )),
        )
}

/// The props of [`ConversationDetailsSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationDetailsSectionProps {
    /// Its heading: "Project".
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its heading only names it, for screen readers.
    #[prop(default)]
    pub hide_title: Prop<bool>,
    /// After its heading: " · 3".
    pub meta: Prop<Option<SharedString>>,
    /// At its heading's end.
    pub actions: Prop<Option<Slot>>,
    /// Its rows; none, it is left out.
    pub children: Prop<Children>,
}

/// agentui's `ConversationDetailsSection`: a group of rows under a small
/// heading, a region named by it; an empty one is left out.
#[component]
pub fn ConversationDetailsSection(props: ConversationDetailsSectionProps) -> impl IntoElement {
    when(
        move || !props.children.get().is_empty(),
        move || {
            let node = element_ref();
            let place = crate::places::take::<ConversationDetails>(Some(node), || 0, false);
            view()
                .element_ref(&node)
                .role(AccessibilityRole::Region)
                .optional_label(move || Some(props.title.get()))
                .p_2()
                .style_with(move |s| {
                    if place.as_ref().is_some_and(|(place, _)| !place.first()) {
                        s.border_t(px(1.0)).border_color(color::border())
                    } else {
                        s
                    }
                })
                .child(when(
                    move || !props.hide_title.get(),
                    move || {
                        view()
                            .flex_row()
                            .h_8()
                            .items_center()
                            .gap_2()
                            .ps_2()
                            .pe_1()
                            .child(
                                text(move || {
                                    let t = props.title.get();
                                    match props.meta.get() {
                                        Some(m) => SharedString::from(format!("{t} · {m}")),
                                        None => t,
                                    }
                                })
                                .role(AccessibilityRole::Header)
                                .accessible(false)
                                .min_w_0()
                                .flex_1()
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(number::leading_xs())))
                                        .text_color(color::muted_foreground())
                                }),
                            )
                            .child(
                                props
                                    .actions
                                    .place(|e| e.flex_row().flex_shrink_0().items_center()),
                            )
                    },
                ))
                .child(view().flex_col().child(props.children))
        },
    )
}

/// A row's status: a mark and its words.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ConversationDetailsStatus {
    /// Its tone.
    pub tone: Option<StatusMarkTone>,
    /// Working: the mark turns.
    #[prop(default)]
    pub busy: bool,
    /// What it says, for screen readers.
    pub label: SharedString,
}

/// The props of [`ConversationDetailsRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationDetailsRowProps {
    /// A fact, not a button.
    #[prop(default)]
    pub plain: Prop<bool>,
    /// Before its value, muted: "Name".
    pub label: Prop<Option<SharedString>>,
    /// Its icon.
    pub icon: Prop<Option<IconName>>,
    /// Its status, in place of an icon.
    pub status: Prop<Option<ConversationDetailsStatus>>,
    /// At its end: "3", "+12 −4".
    pub meta: Prop<Option<SharedString>>,
    /// A chevron at its end: it opens something.
    #[prop(default)]
    pub chevron: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A button beside it, over its end.
    pub action: Prop<Option<Slot>>,
    /// Its value.
    pub children: Prop<Children>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`ConversationDetailsRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationDetailsRowEvent {
    /// It was pressed.
    Press,
}

/// agentui's `ConversationDetailsRow`: a row of the details, 32pt: its
/// icon or status, its label and value, its meta and chevron; a button,
/// or `plain`, a fact.
#[component]
pub fn ConversationDetailsRow(
    props: ConversationDetailsRowProps,
    cx: Scope<ConversationDetailsRowEvent>,
) -> impl IntoElement {
    use crate::style::PartTestId;
    let muted = |s: nsh_core::element::StyleRefinement| s.text_color(color::muted_foreground());
    let content = move |row: View| {
        row.flex_row()
            .h_8()
            .min_w_0()
            .flex_1()
            .items_center()
            .gap_2()
            .px_2()
            .child(when(
                move || props.icon.with(Option::is_some) || props.status.with(Option::is_some),
                move || {
                    view()
                        .size_4()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .child(
                            when(
                                move || props.status.with(Option::is_some),
                                move || {
                                    let s = move || props.status.get().unwrap_or_default();
                                    status_mark()
                                        .label(move || s().label)
                                        .tone(move || s().tone.unwrap_or_default())
                                        .busy(move || s().busy)
                                },
                            )
                            .otherwise(move || {
                                glyph_stroked(
                                    move || props.icon.get().unwrap_or_default(),
                                    Some(IconTone::Muted),
                                    "2",
                                )
                                .size_4()
                            }),
                        )
                },
            ))
            .child(when(
                move || props.label.with(Option::is_some),
                move || {
                    text(move || props.label.get().unwrap_or_default())
                        .flex_shrink_0()
                        .style_with(muted)
                },
            ))
            .child(
                text("")
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .children_each(props.children, |child, _| child),
            )
            .child(when(
                move || props.meta.with(Option::is_some),
                move || {
                    crate::ui::text::text()
                        .mono(true)
                        .child(text(move || props.meta.get().unwrap_or_default()))
                        .flex_shrink_0()
                        .tabular_nums()
                        .style_with(|s| {
                            s.text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                                .text_color(color::muted_foreground())
                        })
                },
            ))
            .child(when(
                move || !props.plain.get() && props.chevron.get(),
                || {
                    glyph_stroked(|| IconName::ArrowRight01, Some(IconTone::Muted), "2")
                        .size_4()
                        .flex_shrink_0()
                },
            ))
    };
    view()
        .relative()
        .flex_row()
        .min_w_0()
        .items_center()
        .style_with(|s| {
            s.text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
        })
        .child(
            when(
                move || props.plain.get(),
                move || {
                    content(view().part_test_id(props.test_id))
                        .style_with(|s| s.text_color(color::foreground()))
                },
            )
            .otherwise(move || {
                nsh_base::button()
                    .part_test_id(props.test_id)
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(ConversationDetailsRowEvent::Press))
                    .flex_1()
                    .min_w_0()
                    .style_with(|s| {
                        s.rounded(px(number::radius_lg()))
                            .text_color(color::foreground().opacity(0.8))
                    })
                    .hover(|s| {
                        s.style_with(|s| s.bg(color::muted()).text_color(color::foreground()))
                    })
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                    })
                    .disabled_style(|s| {
                        s.pointer_events(PointerEvents::None)
                            .style_with(|s| s.text_color(color::muted_foreground()))
                    })
                    .child(content(view()))
            }),
        )
        .child(
            props
                .action
                .place(|e| e.absolute().right(px(4.0)).flex_row().items_center()),
        )
}

/// The props of [`ConversationDetailsAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationDetailsActionProps {
    /// Its name: its tooltip with an icon, its words without.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Its icon: agentui's 24pt icon button.
    pub icon: Prop<Option<IconName>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ConversationDetailsAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationDetailsActionEvent {
    /// It was pressed.
    Press,
}

/// agentui's `ConversationDetailsAction`: a section's or a row's small
/// ghost button, its name in a tooltip (without an icon, its words).
#[component]
pub fn ConversationDetailsAction(
    props: ConversationDetailsActionProps,
    cx: Scope<ConversationDetailsActionEvent>,
) -> impl IntoElement {
    let iconic = move || props.icon.with(Option::is_some);
    button()
        .variant(ButtonVariant::Ghost)
        .size(move || {
            if iconic() {
                ButtonSize::IconXs
            } else {
                ButtonSize::Sm
            }
        })
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .tooltip(
            crate::ui::tooltip::tooltip()
                .disabled(move || !iconic())
                .child(text(move || props.label.get())),
        )
        .on_press(move || cx.emit(ConversationDetailsActionEvent::Press))
        .child(
            when(iconic, move || {
                glyph_stroked(move || props.icon.get().unwrap_or_default(), None, "2").size_3p5()
            })
            .otherwise(move || text(move || props.label.get())),
        )
}
