//! PlanCard: agentui's `src/components/plan-card.tsx`, written by hand
//!: a proposed
//! plan in a card (its Markdown folded from twice its line limit, copy, the caller's
//! actions, Implement and Revise), and once decided one quiet row that
//! opens to it. Its icon, actions and meta are slots; whether the app
//! listens to Accept and Revise is `has_accept` and `has_revise` (a TSX
//! face sets them).
// tsx2rs-override: src/components/plan-card.tsx#PlanCard
// source-sha256: 84e00af2e6d7f23f77948af359233faa743678185e5f1c4205ff4328ff382c21
// source-rev: 00d0a93
// tsx2rs-override: src/components/plan-card.tsx#PlanBody
// source-sha256: 752abd122d41f5dc3123d8703d748cac20724ed8783e923fb76c41e4fb4d00e5
// source-rev: 00d0a93

use nsh_core::{element::Idiom, prelude::*};

use crate::components::copy_button::CopyButtonLabels;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, IconTone, glyph};
use crate::ui::text::{TextSize, TextTone, TextWeight, plain_text};

/// Where a plan is (agentui's `PlanCardStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum PlanCardStatus {
    /// `"proposed"`: waiting for the reader's choice.
    #[default]
    Proposed,
    /// `"accepted"`.
    Accepted,
    /// `"revising"`.
    Revising,
    /// `"rejected"`.
    Rejected,
}

/// agentui's `PlanCardLabels`, flat.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PlanCardLabels {
    /// Its title when the app gives none.
    #[prop(default = PlanCardLabels::default().title)]
    pub title: SharedString,
    /// The default choice.
    #[prop(default = PlanCardLabels::default().accept)]
    pub accept: SharedString,
    /// The other.
    #[prop(default = PlanCardLabels::default().revise)]
    pub revise: SharedString,
    /// Decided: accepted.
    #[prop(default = PlanCardLabels::default().accepted)]
    pub accepted: SharedString,
    /// Decided: revising.
    #[prop(default = PlanCardLabels::default().revising)]
    pub revising: SharedString,
    /// Decided: rejected.
    #[prop(default = PlanCardLabels::default().rejected)]
    pub rejected: SharedString,
    /// The copy button's words.
    #[prop(default = PlanCardLabels::default().copy)]
    pub copy: CopyButtonLabels,
    /// The fold's: "Show all".
    #[prop(default = PlanCardLabels::default().more)]
    pub more: SharedString,
    /// The fold's: "Show less".
    #[prop(default = PlanCardLabels::default().less)]
    pub less: SharedString,
    /// The reading bar's collapse button.
    #[prop(default = PlanCardLabels::default().collapse)]
    pub collapse: SharedString,
}

impl Default for PlanCardLabels {
    fn default() -> Self {
        Self {
            title: "Proposed plan".into(),
            accept: "Implement".into(),
            revise: "Revise".into(),
            accepted: "Implemented".into(),
            revising: "Revised".into(),
            rejected: "Rejected".into(),
            copy: CopyButtonLabels {
                copy: "Copy plan".into(),
                ..Default::default()
            },
            more: "Show all".into(),
            less: "Show less".into(),
            collapse: "Collapse".into(),
        }
    }
}

/// The props of [`PlanCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlanCardProps {
    /// Its title; the labels' without it.
    pub title: Prop<Option<SharedString>>,
    /// The plan, Markdown (copied as it is).
    #[prop(default)]
    pub children: Prop<SharedString>,
    /// Where it is.
    #[prop(default)]
    pub status: Prop<PlanCardStatus>,
    /// The caller's actions, after copy.
    pub actions: Prop<Option<Slot>>,
    /// The app listens to `Accept`.
    #[prop(default)]
    pub has_accept: Prop<bool>,
    /// The app listens to `Revise`.
    #[prop(default)]
    pub has_revise: Prop<bool>,
    /// After its status in the decided row, as text.
    pub meta: Prop<Option<SharedString>>,
    /// After its status in the decided row, an element.
    pub meta_slot: Prop<Option<Slot>>,
    /// The plan as the app renders it, in place of its Markdown.
    pub body: Prop<Option<Slot>>,
    /// Lines shown before it folds (default 12).
    pub lines: Prop<Option<f64>>,
    /// Custom length labels supplied after measuring the plan.
    pub lines_label: Prop<Option<SharedString>>,
    /// Custom word count label for the plan text.
    pub words_label: Prop<Option<SharedString>>,
    /// Its icon (a checklist by default).
    pub icon: Prop<Option<Slot>>,
    /// The decided row open (controlled).
    pub open: Prop<Option<bool>>,
    /// The decided row open at first.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<PlanCardLabels>,
    /// Its footer's test id (TSX's `<testID>:footer`).
    pub footer_id: Prop<Option<SharedString>>,
}

/// The events of a [`PlanCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlanCardEvent {
    /// The full length used for the fold label.
    #[args(lines)]
    Measure(f64),
    /// Implement was pressed.
    Accept,
    /// Revise was pressed.
    Revise,
    /// The decided row opened or closed.
    #[args(open)]
    OpenChange(bool),
}

fn phone() -> bool {
    !matches!(idiom(), Idiom::Desktop)
}

/// agentui's `PlanCard`.
#[component]
pub fn PlanCard(props: PlanCardProps, cx: Scope<PlanCardEvent>) -> impl IntoElement {
    let local = signal(untracked(|| props.default_open.get()));
    let open = computed(move || props.open.get().unwrap_or_else(|| local.get()));
    let title = computed(move || {
        props
            .title
            .get()
            .unwrap_or_else(|| props.labels.get().title)
    });
    let row = element_ref();
    let focused = stored(false);
    let previous = stored(untracked(|| props.status.get()));
    effect(move || {
        let next = props.status.get();
        if previous.get() == PlanCardStatus::Proposed
            && next != PlanCardStatus::Proposed
            && focused.get()
        {
            set_timeout(std::time::Duration::ZERO, move || row.focus());
        }
        previous.replace(next);
    });
    let toggle = move || {
        let next = !open.get_untracked();
        if props.open.get_untracked().is_none() {
            local.set(next);
        }
        cx.emit(PlanCardEvent::OpenChange(next));
    };
    let icon = move || {
        when(
            move || props.icon.with(Option::is_some),
            move || props.icon.place(|e| e),
        )
        .otherwise(|| glyph(|| IconName::CheckList, None).size(px(16.0)))
    };
    let actions = move || {
        view()
            .flex_row()
            .items_center()
            .gap_1()
            .flex_shrink_0()
            .child(
                crate::components::copy_button::copy_button()
                    .value(props.children)
                    .size(ButtonSize::IconSm)
                    .labels(move || props.labels.get().copy),
            )
            .child(props.actions.place(|e| e))
    };
    let heading = move || {
        plain_text(
            move || title.get(),
            TextSize::Sm,
            TextTone::Default,
            TextWeight::Medium,
            false,
        )
        .min_w_0()
        .flex_1()
        .number_of_lines(1)
    };
    let plan_body = move || {
        view().min_w_0().pb_3().child(
            super::clamp::clamp()
                .display_leading(true)
                .lines(move || props.lines.get().unwrap_or(12.0))
                .title(move || Some(title.get()))
                .plain(move || Some(props.children.get()))
                .labels(move || {
                    let labels = props.labels.get();
                    super::clamp::ClampLabels {
                        more: labels.more,
                        less: labels.less,
                        collapse: labels.collapse,
                        ..Default::default()
                    }
                })
                .lines_label(props.lines_label)
                .words_label(props.words_label)
                .on_measure(move |n: &f64| cx.emit(PlanCardEvent::Measure(*n)))
                .child(
                    when(
                        move || props.body.with(Option::is_some),
                        move || props.body.place(|e| e),
                    )
                    .otherwise(move || {
                        crate::components::markdown::markdown()
                            .heading_offset(3.0)
                            .children(props.children)
                    }),
                ),
        )
    };
    let proposed = move || {
        view()
            .role(AccessibilityRole::Region)
            .optional_label(move || Some(title.get()))
            .overflow_hidden()
            .rounded(px(number::radius_xl()))
            .border_1()
            .px_3()
            .border_color(color::border())
            .bg(color::background())
            .dark(|s| s.bg(color::card()))
            .child(
                view()
                    .flex_row()
                    .min_h_10()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .child(icon())
                    .child(
                        heading()
                            .role(AccessibilityRole::Header)
                            .accessibility_level(3),
                    )
                    .child(actions()),
            )
            .child(plan_body())
            .child(when(
                move || props.has_accept.get() || props.has_revise.get(),
                move || {
                    let mut footer = view();
                    if let Some(id) = props.footer_id.get_untracked() {
                        footer = footer.test_id(&id);
                    }
                    footer
                        .style_with(move |s| {
                            if phone() {
                                s.mx(px(-12.0))
                                    .flex_col_reverse()
                                    .items_stretch()
                                    .gap_2()
                                    .px_3()
                                    .pb_3()
                            } else {
                                s.mx(px(-12.0))
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_end()
                                    .gap_2()
                                    .border_t(px(1.0))
                                    .border_color(color::border())
                                    .bg(color::muted().opacity(0.5))
                                    .dark(|s| s.bg(color::background()))
                                    .px_3()
                                    .py_2()
                            }
                        })
                        .child(when(props.has_revise, move || {
                            crate::ui::button::button()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_press(move || cx.emit(PlanCardEvent::Revise))
                                .style_with(|s| if phone() { s.h_11().w_full() } else { s })
                                .child(text(move || props.labels.get().revise))
                        }))
                        .child(when(props.has_accept, move || {
                            crate::ui::button::button()
                                .size(ButtonSize::Sm)
                                .on_press(move || cx.emit(PlanCardEvent::Accept))
                                .style_with(|s| if phone() { s.h_11().w_full() } else { s })
                                .child(text(move || props.labels.get().accept))
                        }))
                },
            ))
    };
    let decided = move || {
        let status_words = move || {
            let l = props.labels.get();
            match props.status.get() {
                PlanCardStatus::Accepted | PlanCardStatus::Proposed => l.accepted,
                PlanCardStatus::Revising => l.revising,
                PlanCardStatus::Rejected => l.rejected,
            }
        };
        view()
            .child(
                nsh_base::button()
                    .element_ref(&row)
                    .expanded(move || Some(open.get()))
                    .on_press(toggle)
                    .accessibility_label(move || Some(title.get()))
                    .min_h_11()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .style_with(|s| s.rounded(px(number::radius_lg())))
                    .hover(|s| s.style_with(|s| s.bg(color::muted())))
                    .active(|s| s.style_with(|s| s.bg(color::muted())))
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                    })
                    .child(icon())
                    .child(heading())
                    .child(plain_text(
                        move || match props.meta.get() {
                            Some(m) => SharedString::from(format!("{} · {m}", status_words())),
                            None => status_words(),
                        },
                        TextSize::Xs,
                        TextTone::Muted,
                        TextWeight::Normal,
                        false,
                    ))
                    .child(when(
                        move || props.meta_slot.with(Option::is_some),
                        move || {
                            view()
                                .flex_row()
                                .items_center()
                                .child(plain_text(
                                    " · ",
                                    TextSize::Xs,
                                    TextTone::Muted,
                                    TextWeight::Normal,
                                    false,
                                ))
                                .child(props.meta_slot.place(|e| e))
                        },
                    ))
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
                        .size(px(14.0)),
                    ),
            )
            .child(when(open, move || {
                view()
                    .gap_2()
                    .pt_2()
                    .px_3()
                    .child(
                        view()
                            .flex_row()
                            .min_h_10()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .child(heading())
                            .child(actions()),
                    )
                    .child(plan_body())
            }))
    };
    let within = element_ref();
    within.on_focus_in(move || {
        focused.replace(true);
    });
    within.on_focus_out(move || {
        focused.replace(false);
    });
    view().element_ref(&within).w_full().min_w_0().child(
        when(
            move || props.status.get() == PlanCardStatus::Proposed,
            proposed,
        )
        .otherwise(decided),
    )
}
