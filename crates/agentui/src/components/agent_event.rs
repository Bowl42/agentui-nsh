//! AgentEvent: agentui's `src/components/agent-event.tsx`, written by hand
//!. Its details
//! are its children (agentui's `details`): a Rust caller's `.child(..)`.
// tsx2rs-override: src/components/agent-event.tsx#AgentEvent
// source-sha256: 041442fbd3cc7ce39961bf49c84f4c07264851b07a9329e7e1755fce460e36bb
// source-rev: 00d0a93

use nsh_core::{
    LineHeight,
    element::{Idiom, StyleRefinement},
    prelude::*,
};

use crate::scroll::scroll;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `AgentEventKind`: where an event came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentEventKind {
    /// `"monitor"`: a stream the agent watches (a log, a deploy, CI).
    #[default]
    Monitor,
    /// `"task"`: a task it ran in the background.
    Task,
    /// `"wake"`: a wake-up it had set.
    Wake,
}

/// agentui's `AgentEventStatus`: how what it tells of ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentEventStatus {
    /// `"done"`.
    #[default]
    Done,
    /// `"failed"`.
    Failed,
    /// `"stopped"`.
    Stopped,
}

/// agentui's `AgentEventLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentEventLabels {
    /// A monitor's word, where the app gives no `source`.
    #[prop(default = "Monitor".into())]
    pub monitor: SharedString,
    /// A task's word.
    #[prop(default = "Background task".into())]
    pub task: SharedString,
    /// A wake-up's word.
    #[prop(default = "Wake-up".into())]
    pub wake: SharedString,
    /// After its words, where it failed.
    #[prop(default = "Failed".into())]
    pub failed: SharedString,
    /// After its words, where it was stopped.
    #[prop(default = "Stopped".into())]
    pub stopped: SharedString,
}

impl Default for AgentEventLabels {
    fn default() -> Self {
        Self {
            monitor: "Monitor".into(),
            task: "Background task".into(),
            wake: "Wake-up".into(),
            failed: "Failed".into(),
            stopped: "Stopped".into(),
        }
    }
}

/// The props of [`AgentEvent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentEventProps {
    /// Where it came from, for its icon and its source's word.
    pub kind: Prop<Option<AgentEventKind>>,
    /// Where it came from, in the app's words; its kind's word without it.
    pub source: Prop<Option<SharedString>>,
    /// Before its source; its kind's icon without it.
    pub icon: Prop<Option<IconName>>,
    /// What it said, one line.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it came ("14:32"), at the line's end.
    pub time: Prop<Option<SharedString>>,
    /// How it ended.
    #[prop(default)]
    pub status: Prop<AgentEventStatus>,
    /// What it cost ("12 tool uses · 3m 20s"): under its details, or at
    /// the line's end with none.
    pub meta: Prop<Option<SharedString>>,
    /// Opened at first.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Controlled open state (uncontrolled when absent).
    pub open: Prop<Option<bool>>,
    /// Key for remembering the disclosure across remounts in a FoldProvider.
    pub fold_key: Prop<Option<SharedString>>,
    /// ConversationFind item containing the event.
    pub find_id: Prop<Option<SharedString>>,
    /// UTF-16 start of the details within the item when the same words recur.
    pub find_start: Prop<Option<usize>>,
    /// Searchable details, also displayed when no rich children are supplied.
    pub details_text: Prop<Option<SharedString>>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<AgentEventLabels>,
    /// Its details (agentui's `details`): the line opens to show them.
    pub children: Prop<Children>,
    /// Custom icon element, over `icon` / `kind`.
    pub icon_slot: Prop<Option<Slot>>,
    /// Custom source element, over `source` / `kind`.
    pub source_slot: Prop<Option<Slot>>,
    /// Custom title element, over `title`.
    pub title_slot: Prop<Option<Slot>>,
    /// Custom time element, over `time`.
    pub time_slot: Prop<Option<Slot>>,
    /// Custom meta element, over `meta`.
    pub meta_slot: Prop<Option<Slot>>,
    /// Its test id (placed on the pill); `<id>:icon` and `<id>:title` name its parts.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Extra layout classes on the outer column.
    pub class: Prop<Option<SharedString>>,
}

/// The events of an [`AgentEvent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentEventEvent {
    /// It opened or closed.
    #[args(open)]
    OpenChange(bool),
}

fn phone() -> bool {
    matches!(idiom(), Idiom::Phone)
}

/// agentui's `AgentEvent`: what came to the agent from outside (a line of
/// a stream it watches, a background task's end, a wake-up): a light grey
/// pill of one line at the start edge (its icon, its source, what it said,
/// when); one with details opens, its report under it. A failed or
/// stopped one says so after its words, by weight and shade.
#[component]
pub fn AgentEvent(props: AgentEventProps, cx: Scope<AgentEventEvent>) -> impl IntoElement {
    let own_open = signal(untracked(|| props.default_open.get()));
    let store = crate::shell::fold::use_fold_store();
    let is_open = move || {
        props
            .open
            .get()
            .or_else(|| props.fold_key.get().and_then(|key| store.get(&key)))
            .unwrap_or_else(|| own_open.get())
    };
    let set_open = move |next| {
        if props.open.get_untracked().is_none() {
            if let Some(key) = props.fold_key.get_untracked() {
                store.set(key, next);
            } else {
                own_open.set(next);
            }
        }
        cx.emit(AgentEventEvent::OpenChange(next));
    };
    let find = crate::shell::fold::use_fold_match();
    effect(move || {
        let Some(found) = find(props.find_id.get().as_deref()) else {
            return;
        };
        let Some(details) = props.details_text.get() else {
            return;
        };
        // Details follow the summary, which can repeat the same words.
        let start = match props.find_start.get() {
            Some(at) => found
                .text
                .encode_utf16()
                .skip(at)
                .take(details.encode_utf16().count())
                .eq(details.encode_utf16())
                .then_some(at),
            None => found
                .text
                .rfind(details.as_str())
                .map(|at| found.text[..at].encode_utf16().count()),
        };
        if let Some(start) = start
            && start <= found.start as usize
            && found.end as usize <= start.saturating_add(details.encode_utf16().count())
            && !untracked(is_open)
        {
            untracked(|| set_open(true));
        }
    });
    let opens =
        move || !props.children.with(|c| c.is_empty()) || props.details_text.get().is_some();
    let ended = move || props.status.get() != AgentEventStatus::Done;
    let small = move |s: StyleRefinement| s.size(px(if phone() { 16.0 } else { 14.0 }));
    let has_meta =
        move || props.meta.with(Option::is_some) || props.meta_slot.with(Option::is_some);
    let has_time =
        move || props.time.with(Option::is_some) || props.time_slot.with(Option::is_some);
    let width = signal(0.0_f32);
    let source_text = move || {
        props.source.get().unwrap_or_else(|| {
            let l = props.labels.get();
            match props.kind.get() {
                Some(AgentEventKind::Monitor) => l.monitor,
                Some(AgentEventKind::Task) => l.task,
                Some(AgentEventKind::Wake) => l.wake,
                None => SharedString::default(),
            }
        })
    };
    let pill_label = move || {
        let mut parts: Vec<SharedString> = Vec::with_capacity(4);
        let src = source_text();
        if !src.is_empty() {
            parts.push(src);
        }
        let title = props.title.get();
        if !title.is_empty() {
            parts.push(title);
        }
        match props.status.get() {
            AgentEventStatus::Failed => {
                let w = props.labels.get().failed;
                if !w.is_empty() {
                    parts.push(w);
                }
            }
            AgentEventStatus::Stopped => {
                let w = props.labels.get().stopped;
                if !w.is_empty() {
                    parts.push(w);
                }
            }
            AgentEventStatus::Done => {}
        }
        if let Some(t) = props.time.get()
            && !t.is_empty()
        {
            parts.push(t);
        }
        if parts.is_empty() {
            None
        } else {
            Some(SharedString::from(
                parts
                    .iter()
                    .map(|p| p.as_ref())
                    .collect::<Vec<_>>()
                    .join(" "),
            ))
        }
    };
    let line = move || {
        let base_tid = untracked(|| props.test_id.get());
        let icon_tid = base_tid.as_ref().map(|id| format!("{id}:icon"));
        let title_tid = base_tid.as_ref().map(|id| format!("{id}:title"));
        let title_tid_slot = title_tid.clone();
        view()
            .flex_row()
            .flex_shrink(1.0)
            .overflow_hidden()
            .items_center()
            .gap_2()
            .min_w_0()
            .child(
                view()
                    .when_some(icon_tid, |e, id| e.test_id(&id))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(
                        when(
                            move || props.icon_slot.with(Option::is_some),
                            move || props.icon_slot.place(|e| e),
                        )
                        .otherwise(move || {
                            glyph_stroked(
                                move || {
                                    props.icon.get().unwrap_or(match props.kind.get() {
                                        Some(AgentEventKind::Task) => IconName::TaskDone01,
                                        Some(AgentEventKind::Wake) => IconName::AlarmClock,
                                        _ => IconName::Activity01,
                                    })
                                },
                                Some(IconTone::Subtle),
                                "2",
                            )
                            .flex_shrink_0()
                            .style_with(small)
                        }),
                    ),
            )
            // On a phone its icon says its source; its label keeps the word.
            .child(when(
                move || !phone(),
                move || {
                    when(
                        move || props.source_slot.with(Option::is_some),
                        move || {
                            view()
                                .flex_shrink_0()
                                .style_with(|s| s.text_color(color::foreground()))
                                .child(props.source_slot.place(|e| e))
                        },
                    )
                    .otherwise(move || {
                        text(source_text)
                            .flex_shrink_0()
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(|s| s.text_color(color::foreground()))
                    })
                },
            ))
            .child(
                when(
                    move || props.title_slot.with(Option::is_some),
                    move || {
                        view()
                            .when_some(title_tid_slot.clone(), |e, id| e.test_id(&id))
                            .flex_shrink(1.0)
                            .min_w_0()
                            .child(props.title_slot.place(|e| e))
                    },
                )
                .otherwise(move || {
                    text(move || props.title.get())
                        .when_some(title_tid.clone(), |e, id| e.test_id(&id))
                        .flex_shrink(1.0)
                        .min_w_0()
                        .truncate()
                }),
            )
            .child(when(ended, move || {
                let failed = move || props.status.get() == AgentEventStatus::Failed;
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .child(
                        glyph_stroked(
                            move || {
                                if failed() {
                                    IconName::Alert02
                                } else {
                                    IconName::StopCircle
                                }
                            },
                            None,
                            "2",
                        )
                        .size_3p5(),
                    )
                    .child(
                        text(move || {
                            let l = props.labels.get();
                            if failed() { l.failed } else { l.stopped }
                        })
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(|s| s.text_color(color::foreground())),
                    )
            }))
            .child(when(
                move || has_meta() && !opens() && !phone(),
                move || {
                    when(
                        move || props.meta_slot.with(Option::is_some),
                        move || view().flex_shrink_0().child(props.meta_slot.place(|e| e)),
                    )
                    .otherwise(move || {
                        text(move || props.meta.get().unwrap_or_default())
                            .flex_shrink_0()
                            .tabular_nums()
                    })
                },
            ))
            .child(when(has_time, move || {
                when(
                    move || props.time_slot.with(Option::is_some),
                    move || view().flex_shrink_0().child(props.time_slot.place(|e| e)),
                )
                .otherwise(move || {
                    text(move || props.time.get().unwrap_or_default())
                        .flex_shrink_0()
                        .tabular_nums()
                })
            }))
            .child(when(opens, move || {
                glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Subtle), "2")
                    .size_3p5()
                    .flex_shrink_0()
                    .style_with(move |s| {
                        let s = s
                            .transition_transform()
                            .duration(crate::theme::motion::FADE);
                        if is_open() { s } else { s.rotate(deg(-90.0)) }
                    })
            }))
    };
    // The pill: its icon on a step's icon column, out past it by its padding.
    let pill = move |s: StyleRefinement| {
        let s = s
            .flex_row()
            .items_center()
            .min_w_0()
            .rounded_full()
            .px_3()
            .ml(px(-12.0))
            .bg(color::muted())
            .text_color(color::muted_foreground())
            .h(px(if phone() { 36.0 } else { 28.0 }));
        let w = width.get();
        if w > 0.0 { s.max_w(px(w + 12.0)) } else { s }
    };
    let details = move || {
        nsh_base::collapsible()
            .open(is_open)
            .reveal(true)
            .content(when(is_open, move || {
                view()
                    .mt_2()
                    .max_h_96()
                    .min_w_0()
                    .rounded(px(number::radius_lg()))
                    .border_1()
                    .px_4()
                    .py_3()
                    .style_with(|s| {
                        s.border_color(color::border())
                            .text_color(color::foreground())
                            .text_size(px(if phone() {
                                number::text_base()
                            } else {
                                number::text_sm()
                            }))
                    })
                    .child(
                        scroll()
                            .max_h_96()
                            .child(view().child(props.children).child(when(
                                move || props.children.get().is_empty(),
                                move || text(move || props.details_text.get().unwrap_or_default()),
                            ))),
                    )
                    .child(when(has_meta, move || {
                        when(
                            move || props.meta_slot.with(Option::is_some),
                            move || {
                                view()
                                    .mt_2()
                                    .style_with(|s| {
                                        s.text_size(px(if phone() {
                                            number::text_sm()
                                        } else {
                                            number::text_xs()
                                        }))
                                        .text_color(color::subtle_foreground())
                                    })
                                    .child(props.meta_slot.place(|e| e))
                            },
                        )
                        .otherwise(move || {
                            text(move || props.meta.get().unwrap_or_default())
                                .mt_2()
                                .tabular_nums()
                                .style_with(|s| {
                                    s.text_size(px(if phone() {
                                        number::text_sm()
                                    } else {
                                        number::text_xs()
                                    }))
                                    .text_color(color::subtle_foreground())
                                })
                        })
                    }))
            }))
    };
    view()
        .flex_col()
        .min_w_0()
        .items_start()
        .app_class(props.class)
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .style_with(|s| {
            let (size, leading) = if phone() {
                (number::text_md(), number::leading_md())
            } else {
                (number::text_2sm(), number::leading_2sm())
            };
            s.text_size(px(size))
                .line_height(LineHeight::Points(px(leading)))
        })
        .child(
            when(opens, move || {
                view()
                    .flex_col()
                    .min_w_0()
                    .items_start()
                    .child(
                        nsh_base::button()
                            .part_test_id(props.test_id)
                            .accessibility_label(pill_label)
                            .expanded(move || Some(is_open()))
                            .tooltip(
                                crate::ui::tooltip::tooltip()
                                    .child(text(move || props.title.get())),
                            )
                            .on_press(move || set_open(!untracked(is_open)))
                            .style_with(pill)
                            .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                            .focus_visible(|s| {
                                s.ring(px(3.0))
                                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                            })
                            .child(line()),
                    )
                    .child(details())
            })
            .otherwise(move || {
                view()
                    .part_test_id(props.test_id)
                    .role(AccessibilityRole::Group)
                    .optional_label(pill_label)
                    .tooltip(crate::ui::tooltip::tooltip().child(text(move || props.title.get())))
                    .style_with(pill)
                    .child(line())
            }),
        )
}
