//! ConversationMinimap: agentui's `src/components/conversation-minimap.tsx`,
//! written by hand: a
//! conversation's turns as a column of ticks beside it, a dock's falloff
//! round the current turn (or the one pointed at), each turn's reply's
//! sections a shorter tick under it, a card of the turn on hover or focus,
//! and the previous and next turn.
// tsx2rs-override: src/components/conversation-minimap.tsx#ConversationMinimap
// source-sha256: ffa90e21748a68e8490eae31852d3ef187c1f41e9506950d92944396738f4595
// source-rev: 00d0a93

use nsh_core::{
    LineHeight,
    element::{Idiom, KeyOptions},
    keymap::{OverFocused, When},
    prelude::*,
};

use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `ConversationMinimapLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ConversationMinimapLabels {
    /// The navigation's name: "Conversation map".
    #[prop(default = ConversationMinimapLabels::default().title)]
    pub title: SharedString,
    /// "Previous turn".
    #[prop(default = ConversationMinimapLabels::default().previous)]
    pub previous: SharedString,
    /// "Next turn".
    #[prop(default = ConversationMinimapLabels::default().next)]
    pub next: SharedString,
    /// Before a failed turn's name: "Failed".
    #[prop(default = ConversationMinimapLabels::default().failed)]
    pub failed: SharedString,
}

impl Default for ConversationMinimapLabels {
    fn default() -> Self {
        Self {
            title: "Conversation map".into(),
            previous: "Previous turn".into(),
            next: "Next turn".into(),
            failed: "Failed".into(),
        }
    }
}

/// A turn's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ConversationMinimapKind {
    /// `"message"`: a full tick.
    #[default]
    Message,
    /// `"mark"`: an app's mark, a step shorter.
    Mark,
    /// `"error"`: a failed turn, a diamond.
    Error,
}

/// A turn of the conversation.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ConversationMinimapItem {
    /// The message's id.
    pub id: SharedString,
    /// Its first non-empty line names the tick.
    pub label: SharedString,
    /// A full tick, a shorter mark, or a failed turn.
    pub kind: Option<ConversationMinimapKind>,
    /// The reply's opening, under the question in its card.
    pub reply: Option<SharedString>,
    /// Its attachments' names, in its card.
    #[prop(default)]
    pub attachments: Vec<SharedString>,
    /// Its reply's headings: two or more, shorter ticks under its own.
    #[prop(default)]
    pub sections: Vec<SharedString>,
}

/// The viewport's side the map sits at; its cards open towards the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ConversationMinimapSide {
    /// `"start"`.
    Start,
    /// `"end"`.
    #[default]
    End,
}

/// How it looks until the pointer or the focus is on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ConversationMinimapResting {
    /// `"full"`.
    #[default]
    Full,
    /// `"quiet"`: its ticks short and faint.
    Quiet,
}

/// The props of [`ConversationMinimap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationMinimapProps {
    /// The turns, in order.
    #[prop(default)]
    pub items: Prop<Vec<ConversationMinimapItem>>,
    /// The current turn's id.
    pub active_id: Prop<Option<SharedString>>,
    /// The section of the current turn's reply being read.
    pub active_section: Prop<Option<f64>>,
    /// The conversation overflows: false hides the map.
    #[prop(default = true)]
    pub scrollable: Prop<bool>,
    /// Shown (the caller's room for it).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// The side it sits at.
    #[prop(default)]
    pub side: Prop<ConversationMinimapSide>,
    /// Until the pointer or focus is on it.
    #[prop(default)]
    pub resting: Prop<ConversationMinimapResting>,
    /// A section's tick is its own choice ([`ConversationMinimapEvent::SectionSelect`]); else its turn's.
    #[prop(default)]
    pub section_selectable: Prop<bool>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<ConversationMinimapLabels>,
    /// Its test id; its ticks' `<id>:tick:<key>`, the turn buttons' `<id>:previous`/`<id>:next`,
    /// the card `<id>:preview`, their hints `<id>:direction-hint`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`ConversationMinimap`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationMinimapEvent {
    /// A turn was chosen: go to its message.
    #[args(id)]
    Select(SharedString),
    /// A section of a turn's reply was chosen (with `sectionSelectable`).
    #[args(id, section)]
    SectionSelect(SharedString, f64),
}

/// A tick's length by its step from the falloff's centre; quiet, half.
const FALLOFF: [f32; 5] = [24.0, 18.0, 14.0, 11.0, 8.0];
const QUIET_FALLOFF: [f32; 5] = [12.0, 9.0, 7.0, 6.0, 4.0];

/// A tick's grey by the same steps.
fn ink(step: usize, quiet: bool) -> AdaptiveColor {
    if quiet {
        color::muted_foreground().opacity([0.7, 0.5, 0.4, 0.3, 0.2][step])
    } else {
        match step {
            0 => color::foreground(),
            1 => color::foreground().opacity(0.7),
            2 => color::foreground().opacity(0.5),
            3 => color::muted_foreground().opacity(0.6),
            _ => color::muted_foreground().opacity(0.4),
        }
    }
}

/// A row of the map: a turn, or a section of its reply.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    key: SharedString,
    turn: usize,
    item: ConversationMinimapItem,
    section: Option<usize>,
}

fn first_line(label: &str) -> SharedString {
    label
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
        .into()
}

fn suffixed(id: Option<SharedString>, suffix: &str) -> Option<String> {
    id.map(|id| format!("{id}:{suffix}"))
}

/// agentui's `ConversationMinimap`, placed by its caller: the previous
/// turn's button, a tick per turn (and per section of its reply), the
/// next turn's button. Not on phones and tablets, nor while the
/// conversation fits.
#[component]
pub fn ConversationMinimap(
    props: ConversationMinimapProps,
    cx: Scope<ConversationMinimapEvent>,
) -> impl IntoElement {
    let touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let hover = signal::<Option<usize>>(None);
    let focus = signal::<Option<usize>>(None);
    let inside = signal(false);
    let focused = signal(false);
    let rows = computed(move || {
        props.items.with(|items| {
            items
                .iter()
                .enumerate()
                .flat_map(|(turn, item)| {
                    let mut rows = vec![Row {
                        key: item.id.clone(),
                        turn,
                        item: item.clone(),
                        section: None,
                    }];
                    if item.sections.len() >= 2 {
                        rows.extend((0..item.sections.len()).map(|s| Row {
                            key: format!("{}:section:{s}", item.id).into(),
                            turn,
                            item: item.clone(),
                            section: Some(s),
                        }));
                    }
                    rows
                })
                .collect::<Vec<_>>()
        })
    });
    let active_row = computed(move || {
        let id = props.active_id.get();
        let section = props.active_section.get().map(|s| s as usize);
        rows.with(|rows| {
            rows.iter()
                .position(|r| Some(&r.item.id) == id.as_ref() && r.section == section)
                .unwrap_or(0)
        })
    });
    let active_turn = computed(move || {
        let id = props.active_id.get();
        props.items.with(|items| {
            items
                .iter()
                .position(|i| Some(&i.id) == id.as_ref())
                .unwrap_or(0)
        })
    });
    let centre = computed(move || {
        hover
            .get()
            .or(focus.get())
            .unwrap_or_else(|| active_row.get())
    });
    let awake = move || inside.get() || focused.get();
    let quiet = move || props.resting.get() == ConversationMinimapResting::Quiet && !awake();
    let shown = move || {
        !touch
            && props.visible.get()
            && props.scrollable.get()
            && props.items.with(|i| i.len() >= 2)
    };
    let refs: std::rc::Rc<std::cell::RefCell<Vec<ElementRef>>> = Default::default();
    let select_turn = move |turn: usize| {
        if let Some(item) = props.items.with_untracked(|i| i.get(turn).cloned()) {
            cx.emit(ConversationMinimapEvent::Select(item.id));
        }
    };
    let select = move |at: usize| {
        let Some(row) = rows.with_untracked(|r| r.get(at).cloned()) else {
            return;
        };
        match row.section {
            Some(s) if props.section_selectable.get_untracked() => cx.emit(
                ConversationMinimapEvent::SectionSelect(row.item.id, s as f64),
            ),
            _ => select_turn(row.turn),
        }
    };
    let move_to = {
        let refs = refs.clone();
        move |at: isize| {
            let n = rows.with_untracked(Vec::len) as isize;
            if n == 0 {
                return;
            }
            let at = at.clamp(0, n - 1) as usize;
            focus.set(Some(at));
            let r = refs.borrow().get(at).copied();
            if let Some(r) = r {
                r.focus();
            }
        }
    };
    // Up, Down, Home and End move between the ticks while one has the focus.
    {
        let move_to = move_to.clone();
        effect(move || {
            if focus.get().is_none() {
                return;
            }
            let options = KeyOptions {
                when: When::NotEditing,
                over_focused: OverFocused::Always,
                ..Default::default()
            };
            let (a, b, c, d) = (
                move_to.clone(),
                move_to.clone(),
                move_to.clone(),
                move_to.clone(),
            );
            untracked(|| {
                on_key_with("up", options, move |_| {
                    a(focus.get_untracked().unwrap_or(0) as isize - 1)
                });
                on_key_with("down", options, move |_| {
                    b(focus.get_untracked().unwrap_or(0) as isize + 1)
                });
                on_key_with("home", options, move |_| c(0));
                on_key_with("end", options, move |_| d(isize::MAX));
            });
        });
    }
    let card_side = move || match props.side.get() {
        ConversationMinimapSide::Start => Placement::Right,
        ConversationMinimapSide::End => Placement::Left,
    };
    let labels = move || props.labels.get();
    let turn_button = move |next: bool| {
        let label = move || {
            if next {
                labels().next
            } else {
                labels().previous
            }
        };
        let disabled = move || {
            if next {
                active_turn.get() + 1 >= props.items.with(Vec::len)
            } else {
                active_turn.get() == 0
            }
        };
        let mut v = view()
            .flex_shrink_0()
            .style_with(move |s| {
                s.opacity(if !awake() {
                    0.0
                } else if disabled() {
                    0.5
                } else {
                    1.0
                })
            })
            .child(
                button()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .accessibility_label(move || Some(label()))
                    .tooltip(direction_hint(props.test_id, card_side, label))
                    .disabled(disabled)
                    .on_press(move || {
                        let at = active_turn.get_untracked();
                        select_turn(if next { at + 1 } else { at.wrapping_sub(1) })
                    })
                    .group()
                    .style_with(|s| s.size_6())
                    .child(
                        glyph_stroked(
                            move || {
                                if next {
                                    IconName::ArrowDown02
                                } else {
                                    IconName::ArrowUp02
                                }
                            },
                            Some(IconTone::Subtle),
                            "2",
                        )
                        .size_3p5()
                        .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground()))),
                    ),
            );
        if let Some(id) = suffixed(
            untracked(|| props.test_id.get()),
            if next { "next" } else { "previous" },
        ) {
            v = v.test_id(&id);
        }
        v
    };
    let root = view()
        .role(AccessibilityRole::Navigation)
        .optional_label(move || Some(labels().title))
        .w_6()
        .items_center()
        .style_with(move |s| if shown() { s } else { s.hidden() })
        .on_mouse_enter(move |_: &MouseEvent| inside.set(true))
        .on_mouse_leave(move |_: &MouseEvent| {
            inside.set(false);
            hover.set(None);
        });
    let root_ref = element_ref();
    root_ref.on_focus_in(move || focused.set(true));
    root_ref.on_focus_out(move || focused.set(false));
    let root = match untracked(|| props.test_id.get()) {
        Some(id) => root.test_id(&id),
        None => root,
    };
    root.element_ref(&root_ref)
        .child(turn_button(false))
        .child(view().min_h_0().child(each(
            move || rows.get(),
            |r: &Row| r.key.clone(),
            move |row, i| {
                let r = element_ref();
                {
                    let mut refs = refs.borrow_mut();
                    let at = i.get_untracked();
                    if refs.len() <= at {
                        refs.resize(at + 1, r);
                    }
                    refs[at] = r;
                }
                let refs = refs.clone();
                effect(move || {
                    let at = i.get();
                    let mut refs = refs.borrow_mut();
                    if refs.len() <= at {
                        refs.resize(at + 1, r);
                    }
                    refs[at] = r;
                });
                r.on_focus_in(move || focus.set(Some(i.get_untracked())));
                r.on_focus_out(move || focus.set(None));
                let section = move || row.with(|r| r.section);
                let error = move || {
                    row.with(|r| r.item.kind == Some(ConversationMinimapKind::Error))
                        && section().is_none()
                };
                let step = move || {
                    let behind = row.with(|r| {
                        r.section.is_some() || r.item.kind == Some(ConversationMinimapKind::Mark)
                    });
                    ((i.get() as isize - centre.get() as isize).unsigned_abs()
                        + usize::from(behind))
                    .min(4)
                };
                let name = move || {
                    row.with(|r| match r.section {
                        Some(s) => r.item.sections.get(s).cloned().unwrap_or_default(),
                        None if r.item.kind == Some(ConversationMinimapKind::Error) => {
                            format!("{}: {}", labels().failed, first_line(&r.item.label)).into()
                        }
                        None => first_line(&r.item.label),
                    })
                };
                let current = move || {
                    let id = props.active_id.get();
                    let s = props.active_section.get().map(|s| s as usize);
                    row.with(|r| Some(&r.item.id) == id.as_ref() && r.section == s)
                };
                let tick_id = row.with_untracked(|r| {
                    suffixed(
                        untracked(|| props.test_id.get()),
                        &format!("tick:{}", r.key),
                    )
                });
                let mut tick = view().accessible(false).style_with(move |s| {
                    let quiet = quiet();
                    if error() {
                        s.size_1p5()
                            .rotate(Radians(std::f32::consts::FRAC_PI_4))
                            .bg(if quiet {
                                color::muted_foreground().opacity(0.7)
                            } else {
                                color::foreground()
                            })
                    } else {
                        let step = step();
                        s.h_0p5()
                            .rounded_full()
                            .w(px(if quiet {
                                QUIET_FALLOFF[step]
                            } else {
                                FALLOFF[step]
                            }))
                            .bg(ink(step, quiet))
                    }
                });
                if let Some(id) = tick_id {
                    tick = tick.test_id(&id);
                }
                let open = move || hover.get() == Some(i.get()) || focus.get() == Some(i.get());
                view()
                    .on_mouse_enter(move |_: &MouseEvent| hover.set(Some(i.get_untracked())))
                    .on_mouse_leave(move |_: &MouseEvent| hover.set(None))
                    .child(
                        nsh_base::button()
                            .element_ref(&r)
                            .accessibility_label(move || Some(name()))
                            .selected(current)
                            .on_press(move || {
                                focus.set(Some(i.get_untracked()));
                                r.focus();
                                select(i.get_untracked());
                            })
                            .flex_row()
                            .w_6()
                            .items_center()
                            .style_with(move |s| {
                                let s = s.rounded(px(number::radius_sm()));
                                let s = if section().is_some() {
                                    s.h_1p5()
                                } else {
                                    s.h_2()
                                };
                                match props.side.get() {
                                    ConversationMinimapSide::Start => s.justify_start(),
                                    ConversationMinimapSide::End => s.justify_end(),
                                }
                            })
                            .focus_visible(|s| {
                                s.ring(px(3.0))
                                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                            })
                            .child(tick),
                    )
                    .child(when(open, move || {
                        overlay()
                            .anchor(&r)
                            .pointer_events(PointerEvents::None)
                            .whitespace_normal()
                            .placement(card_side)
                            .align(|| Align::Center)
                            .offset(|| px(8.0))
                            .z_index(50)
                            .child(card(props.test_id, row, labels))
                    }))
            },
        )))
        .child(turn_button(true))
}

/// A turn's card: its question, its reply's opening, its attachments and
/// its reply's sections (the one of the tick marked).
fn card(
    test_id: Prop<Option<SharedString>>,
    row: ReadSignal<Row>,
    labels: impl Fn() -> ConversationMinimapLabels + Copy + 'static,
) -> View {
    let xs = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
    };
    let mut v = view()
        .z_index(50)
        .w_72()
        .flex_col()
        .gap_1()
        .p_3()
        .shadow_md()
        .style_with(|s| {
            s.rounded(px(number::radius_lg()))
                .bg(color::popover())
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .text_color(color::popover_foreground())
        });
    if let Some(id) = suffixed(untracked(|| test_id.get()), "preview") {
        v = v.test_id(&id);
    }
    v.child(
        text(move || {
            row.with(|r| {
                let q = first_line(&r.item.label);
                if r.item.kind == Some(ConversationMinimapKind::Error) {
                    format!("{}: {q}", labels().failed).into()
                } else {
                    q
                }
            })
        })
        .number_of_lines(2)
        .font_weight(FontWeight::MEDIUM),
    )
    .child(when(
        move || row.with(|r| r.item.reply.is_some()),
        move || {
            text(move || row.with(|r| r.item.reply.clone().unwrap_or_default()))
                .number_of_lines(2)
                .style_with(move |s| xs(s).text_color(color::muted_foreground()))
        },
    ))
    .child(when(
        move || row.with(|r| !r.item.attachments.is_empty()),
        move || {
            view()
                .flex_row()
                .min_w_0()
                .items_center()
                .gap_1()
                .child(
                    glyph_stroked(|| IconName::Attachment01, Some(IconTone::Subtle), "2").size_3(),
                )
                .child(
                    text(move || row.with(|r| SharedString::from(r.item.attachments.join(", "))))
                        .min_w_0()
                        .truncate()
                        .style_with(move |s| xs(s).text_color(color::subtle_foreground())),
                )
        },
    ))
    .child(when(
        move || row.with(|r| r.item.sections.len() >= 2),
        move || {
            view()
                .role(AccessibilityRole::List)
                .mt_1()
                .flex_col()
                .gap_0p5()
                .border_t(px(1.0))
                .pt_2()
                .style_with(|s| s.border_color(color::border()))
                .child(each(
                    move || row.with(|r| r.item.sections.clone()),
                    |s: &SharedString| s.clone(),
                    move |section, at| {
                        let marked = move || row.with(|r| r.section == Some(at.get()));
                        text(move || section.get()).truncate().style_with(move |s| {
                            let s = xs(s).text_color(color::muted_foreground());
                            if marked() {
                                s.font_weight(FontWeight::MEDIUM)
                                    .text_color(color::foreground())
                            } else {
                                s
                            }
                        })
                    },
                ))
        },
    ))
}

/// A turn button's name as a hint towards the conversation (agentui's
/// Tooltip), its words' test id `<id>:direction-hint`.
fn direction_hint(
    test_id: Prop<Option<SharedString>>,
    side: impl Fn() -> Placement + Copy + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
) -> impl nsh_core::element::IntoTooltip {
    let words = view().child(text(label));
    let words = match suffixed(untracked(|| test_id.get()), "direction-hint") {
        Some(id) => words.test_id(&id),
        None => words,
    };
    crate::ui::tooltip::tooltip()
        .side(move || match side() {
            Placement::Right => crate::ui::tooltip::TooltipSide::Right,
            _ => crate::ui::tooltip::TooltipSide::Left,
        })
        .child(words)
}
