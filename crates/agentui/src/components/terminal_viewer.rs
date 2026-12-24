//! TerminalViewer, TerminalTab, TerminalOutput: agentui's
//! `src/components/terminal-viewer.tsx`, hand-overridden to expose
//! [`TerminalViewerMethods`] (`text()`), the `terminal-emulator` viewport
//! test id, the running status dot fill, and screen-reader running/exited
//! labels on session tabs.
// tsx2rs-override: src/components/terminal-viewer.tsx#TerminalViewer
// source-sha256: 924f7712813feb71b461d8a27948f8d3015e3f949c788c889a6aa31a68842a02
// source-rev: af666c4

use nsh_core::{LineHeight, prelude::*};

use super::viewer::ViewerLabels;
use crate::scroll::{scroll, virtual_list};
use crate::ui::icon::{IconName, glyph_stroked};

use crate::theme::{color, number};

/// agentui's `TerminalViewerLabels`: its text and the functions that say a count, each agentui's `defaultLabels` and `ViewerLabels`'s unless given (a TSX caller's partial object, or a Rust caller's `..Default::default()`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TerminalViewerLabels {
    /// Its `sessions` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().sessions)]
    pub sessions: SharedString,
    /// Its `running` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().running)]
    pub running: SharedString,
    /// Its `exited` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().exited)]
    pub exited: SharedString,
    /// Its `newSession` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().new_session)]
    pub new_session: SharedString,
    /// Its `stop` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().stop)]
    pub stop: SharedString,
    /// Its `clear` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().clear)]
    pub clear: SharedString,
    /// Its `sendToChat` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().send_to_chat)]
    pub send_to_chat: SharedString,
    /// Its `jumpToEnd` (agentui's `defaultLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().jump_to_end)]
    pub jump_to_end: SharedString,
    /// Its `back` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().back)]
    pub back: SharedString,
    /// Its `forward` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().forward)]
    pub forward: SharedString,
    /// Its `path` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().path)]
    pub path: SharedString,
    /// Its `pathAbove` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().path_above)]
    pub path_above: SharedString,
    /// Its `addToChat` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().add_to_chat)]
    pub add_to_chat: SharedString,
    /// Its `download` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().download)]
    pub download: SharedString,
    /// Its `more` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().more)]
    pub more: SharedString,
    /// Its `zoomIn` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().zoom_in)]
    pub zoom_in: SharedString,
    /// Its `zoomOut` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().zoom_out)]
    pub zoom_out: SharedString,
    /// Its `zoom` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().zoom)]
    pub zoom: SharedString,
    /// Its `fit` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().fit)]
    pub fit: SharedString,
    /// Its `filter` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().filter)]
    pub filter: SharedString,
    /// Its `clearFilter` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().clear_filter)]
    pub clear_filter: SharedString,
    /// Its `find` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().find)]
    pub find: SharedString,
    /// Its `previousMatch` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().previous_match)]
    pub previous_match: SharedString,
    /// Its `nextMatch` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().next_match)]
    pub next_match: SharedString,
    /// Its `closeFind` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().close_find)]
    pub close_find: SharedString,
    /// Its `unsupported` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().unsupported)]
    pub unsupported: SharedString,
    /// Its `unsupportedDescription` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().unsupported_description)]
    pub unsupported_description: SharedString,
    /// Its `previous` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().previous)]
    pub previous: SharedString,
    /// Its `next` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().next)]
    pub next: SharedString,
    /// Its `among` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().among)]
    pub among: crate::func::Func<dyn Fn(f64, f64) -> SharedString>,
    /// Its `edits` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().edits)]
    pub edits: SharedString,
    /// Its `moveEdits` (agentui's `ViewerLabels`'s by default).
    #[prop(default = TerminalViewerLabels::default().move_edits)]
    pub move_edits: SharedString,
}

impl Default for TerminalViewerLabels {
    fn default() -> Self {
        Self {
            sessions: SharedString::from("Terminals"),
            running: SharedString::from("Running"),
            exited: SharedString::from("Exited"),
            new_session: SharedString::from("New terminal"),
            stop: SharedString::from("Stop"),
            clear: SharedString::from("Clear"),
            send_to_chat: SharedString::from("Send output to chat"),
            jump_to_end: SharedString::from("Jump to end"),
            back: super::viewer::ViewerLabels::default().back,
            forward: super::viewer::ViewerLabels::default().forward,
            path: super::viewer::ViewerLabels::default().path,
            path_above: super::viewer::ViewerLabels::default().path_above,
            add_to_chat: super::viewer::ViewerLabels::default().add_to_chat,
            download: super::viewer::ViewerLabels::default().download,
            more: super::viewer::ViewerLabels::default().more,
            zoom_in: super::viewer::ViewerLabels::default().zoom_in,
            zoom_out: super::viewer::ViewerLabels::default().zoom_out,
            zoom: super::viewer::ViewerLabels::default().zoom,
            fit: super::viewer::ViewerLabels::default().fit,
            filter: super::viewer::ViewerLabels::default().filter,
            clear_filter: super::viewer::ViewerLabels::default().clear_filter,
            find: super::viewer::ViewerLabels::default().find,
            previous_match: super::viewer::ViewerLabels::default().previous_match,
            next_match: super::viewer::ViewerLabels::default().next_match,
            close_find: super::viewer::ViewerLabels::default().close_find,
            unsupported: super::viewer::ViewerLabels::default().unsupported,
            unsupported_description: super::viewer::ViewerLabels::default().unsupported_description,
            previous: super::viewer::ViewerLabels::default().previous,
            next: super::viewer::ViewerLabels::default().next,
            among: super::viewer::ViewerLabels::default().among,
            edits: super::viewer::ViewerLabels::default().edits,
            move_edits: super::viewer::ViewerLabels::default().move_edits,
        }
    }
}

/// A `sessions` entry of [`TerminalViewer`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TerminalSession {
    /// Its `id`.
    pub id: SharedString,
    /// Its `title`.
    pub title: SharedString,
    /// Its `output`.
    pub output: SharedString,
    /// Its `running`.
    pub running: Option<bool>,
    /// Its `status`.
    pub status: Option<crate::node::Content>,
}

/// The props of [`TerminalViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TerminalViewerProps {
    /// agentui's `menu`.
    pub menu: Prop<Option<Slot>>,
    /// agentui's `actions`.
    pub actions: Prop<Option<Slot>>,
    /// Whether the app listens to `onBack` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// Whether the app listens to `onForward` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// agentui's `sessions`.
    pub sessions: Prop<Vec<TerminalSession>>,
    /// Session status content supplied by a JSX caller, keyed by session ID.
    pub render_status: Prop<Option<Renderer<SharedString>>>,
    /// agentui's `active`.
    pub active: Prop<Option<SharedString>>,
    /// Whether the app listens to `onNew` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_new: Prop<bool>,
    /// Whether the app listens to `onStop` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_stop: Prop<bool>,
    /// Whether the app listens to `onClear` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_clear: Prop<bool>,
    /// Whether the app listens to `onSendToChat` (agentui shows its control only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_send_to_chat: Prop<bool>,
    /// agentui's `labels`: its words, agentui's `defaultLabels` unless given.
    #[prop(default)]
    pub labels: Prop<TerminalViewerLabels>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of a [`TerminalViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalViewerEvent {
    /// agentui's `onActiveChange`.
    #[args(value)]
    ActiveChange(SharedString),
    /// agentui's `onBack`.
    Back,
    /// agentui's `onForward`.
    Forward,
    /// agentui's `onNew`.
    New,
    /// agentui's `onStop`.
    #[args(value)]
    Stop(TerminalSession),
    /// agentui's `onClear`.
    #[args(value)]
    Clear(TerminalSession),
    /// agentui's `onSendToChat`.
    #[args(value)]
    SendToChat(TerminalSession),
}

/// Methods exposed on a [`TerminalViewer`] ref.
pub struct TerminalViewerMethods {
    active_output: Memo<SharedString>,
}

#[methods]
impl TerminalViewerMethods {
    /// Returns the active session's plain text output with ANSI escapes stripped.
    pub fn text(&self) -> String {
        self.active_output.with(|raw| {
            raw.split('\n')
                .map(|line| {
                    crate::viewers::ansi::AnsiLine::parse(line)
                        .text()
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
}

/// agentui's `TerminalViewer`.
#[component(methods = TerminalViewerMethods)]
pub fn TerminalViewer(
    props: TerminalViewerProps,
    cx: Scope<TerminalViewerEvent>,
) -> impl IntoElement {
    let labels = move || -> TerminalViewerLabels { props.labels.get() };
    let own = signal::<SharedString>(untracked(|| {
        props
            .sessions
            .get()
            .first()
            .cloned()
            .as_ref()
            .map(|v| v.id.clone())
            .unwrap_or_default()
    }));
    let active = move || -> Option<TerminalSession> {
        (props.sessions.with(|w| {
            w.iter()
                .find(|session| {
                    let session = *session;
                    session.id.clone() == (props.active.get().unwrap_or(own.get()))
                })
                .cloned()
        }))
        .or(props.sessions.get().first().cloned())
    };
    let active_output = computed(move || active().map(|s| s.output).unwrap_or_default());
    cx.methods(TerminalViewerMethods { active_output });
    crate::ui::tabs::tabs()
        .value(move || (active().as_ref().map(|v| v.id.clone())).or(None))
        .on_value_change(move |v: &SharedString| {
            own.set(v.clone());
            cx.emit(TerminalViewerEvent::ActiveChange(v.clone()));
        })
        .flex_1()
        .min_h_0()
        .gap_0()
        .child(
            super::viewer::viewer_frame()
                .flex_1()
                .min_h_0()
                .name(move || {
                    (active().as_ref().map(|v| v.title.clone())).unwrap_or(labels().sessions)
                })
                .labels(move || {
                    let v = props.labels.get();
                    ViewerLabels {
                        back: v.back.clone(),
                        forward: v.forward.clone(),
                        path: v.path.clone(),
                        path_above: v.path_above.clone(),
                        add_to_chat: v.add_to_chat.clone(),
                        download: v.download.clone(),
                        more: v.more.clone(),
                        zoom_in: v.zoom_in.clone(),
                        zoom_out: v.zoom_out.clone(),
                        zoom: v.zoom.clone(),
                        fit: v.fit.clone(),
                        filter: v.filter.clone(),
                        clear_filter: v.clear_filter.clone(),
                        find: v.find.clone(),
                        previous_match: v.previous_match.clone(),
                        next_match: v.next_match.clone(),
                        close_find: v.close_find.clone(),
                        unsupported: v.unsupported.clone(),
                        unsupported_description: v.unsupported_description.clone(),
                        previous: v.previous.clone(),
                        next: v.next.clone(),
                        among: v.among.clone(),
                        edits: v.edits.clone(),
                        move_edits: v.move_edits.clone(),
                    }
                })
                .facts(move || {
                    vec![
                        (active().as_ref().and_then(|v| v.status.clone()))
                            .map(|c| c.text())
                            .unwrap_or_default(),
                    ]
                })
                .slot_nodes({
                    let slot_start = crate::node::Node::new(move || {
                        [
                            when(
                                move || props.has_back.get(),
                                move || {
                                    super::viewer::viewer_back()
                                        .label(move || props.labels.get().back)
                                        .on_press(move || cx.emit(TerminalViewerEvent::Back))
                                },
                            )
                            .into_element(),
                            when(
                                move || props.has_forward.get(),
                                move || {
                                    super::viewer::viewer_forward()
                                        .label(move || props.labels.get().forward)
                                        .on_press(move || cx.emit(TerminalViewerEvent::Forward))
                                },
                            )
                            .into_element(),
                            crate::ui::tabs::tabs_list()
                                .accessibility_label(move || Some(labels().sessions))
                                .h(Length::Auto)
                                .min_w_0()
                                .flex_1()
                                .justify_start()
                                .gap_0p5()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .p_0()
                                .ps_1()
                                .child(each(
                                    move || props.sessions.get(),
                                    |it: &TerminalSession| it.id.clone(),
                                    move |session, _| {
                                        crate::ui::tabs::tabs_trigger()
                                            .value(move || session.with(|v| v.id.clone()))
                                            .disabled(props.disabled)
                                            .accessibility_label(move || {
                                                props.accessibility_label.get().or_else(|| {
                                                    let l = labels();
                                                    let title = session.with(|v| v.title.clone());
                                                    let state = if session.with(|v| v.running)
                                                        == Some(true)
                                                    {
                                                        l.running
                                                    } else {
                                                        l.exited
                                                    };
                                                    Some(SharedString::from(format!(
                                                        "{title}, {state}"
                                                    )))
                                                })
                                            })
                                            .h_7()
                                            .flex_none()
                                            .basis(Length::Auto)
                                            .gap_1()
                                            .px_3()
                                            .font_weight(FontWeight::NORMAL)
                                            .dark(|s| {
                                                s.selected(|s| {
                                                    s.border_color(AdaptiveColor::TRANSPARENT)
                                                })
                                            })
                                            .style_with(move |s| {
                                                s.rounded(px(number::radius_lg()))
                                                    .text_size(px(number::text_2sm()))
                                                    .line_height(LineHeight::Points(px(
                                                        number::leading_2sm(),
                                                    )))
                                                    .selected(|s| s.bg(color::muted()))
                                                    .dark(|s| s.selected(|s| s.bg(color::muted())))
                                            })
                                            .child(
                                                view()
                                                    .accessible(false)
                                                    .size_1p5()
                                                    .flex_shrink_0()
                                                    .rounded_full()
                                                    .style_with(move |s| {
                                                        if session.with(|v| v.running) == Some(true)
                                                        {
                                                            s.bg(color::foreground())
                                                        } else {
                                                            s.ring(px(1.0)).ring_inset().ring_color(
                                                                color::muted_foreground(),
                                                            )
                                                        }
                                                    }),
                                            )
                                            .child(nsh_core::prelude::text(move || {
                                                session.with(|v| v.title.clone())
                                            }))
                                    },
                                ))
                                .into_element(),
                        ]
                    });
                    let slot_tools = crate::node::shown(
                        move || props.has_new.get(),
                        move || {
                            super::viewer::viewer_tool()
                                .label(move || labels().new_session)
                                .on_press(move || cx.emit(TerminalViewerEvent::New))
                                .child(
                                    glyph_stroked(move || IconName::PlusSign, None, "2")
                                        .size(px(16.0)),
                                )
                        },
                    );
                    let rich_status = computed(move || {
                        let session = active()?;
                        match session.status? {
                            crate::node::Content::Node(node) => Some(node),
                            crate::node::Content::None => props.render_status.get().map(|render| {
                                crate::node::Node::new(move || {
                                    render.render(
                                        format!("status:{}", session.id),
                                        session.id.clone(),
                                    )
                                })
                            }),
                            crate::node::Content::Text(_) => None,
                        }
                    });
                    let slot_controls = crate::node::shown(
                        move || {
                            if active().is_some() {
                                props.has_stop.get()
                                    || props.has_clear.get()
                                    || props.has_send_to_chat.get()
                            } else {
                                false
                            }
                        },
                        move || {
                            [
                                when(
                                    move || props.has_stop.get(),
                                    move || {
                                        super::viewer::viewer_status_button()
                                            .disabled(move || {
                                                !(active().unwrap_or_default().running
                                                    == Some(true))
                                            })
                                            .on_press(move || {
                                                cx.emit(TerminalViewerEvent::Stop(
                                                    active().unwrap_or_default(),
                                                ));
                                            })
                                            .child(
                                                glyph_stroked(move || IconName::Stop, None, "2")
                                                    .size(px(16.0)),
                                            )
                                            .child(nsh_core::prelude::text(move || labels().stop))
                                    },
                                )
                                .into_element(),
                                when(
                                    move || props.has_clear.get(),
                                    move || {
                                        [
                                            when(
                                                move || props.has_stop.get(),
                                                super::viewer::viewer_status_separator,
                                            )
                                            .into_element(),
                                            super::viewer::viewer_status_button()
                                                .on_press(move || {
                                                    cx.emit(TerminalViewerEvent::Clear(
                                                        active().unwrap_or_default(),
                                                    ));
                                                })
                                                .child(nsh_core::prelude::text(move || {
                                                    labels().clear
                                                }))
                                                .into_element(),
                                        ]
                                    },
                                )
                                .into_element(),
                                when(
                                    move || props.has_send_to_chat.get(),
                                    move || {
                                        [
                                            when(
                                                move || {
                                                    props.has_stop.get() || props.has_clear.get()
                                                },
                                                super::viewer::viewer_status_separator,
                                            )
                                            .into_element(),
                                            super::viewer::viewer_status_button()
                                                .on_press(move || {
                                                    cx.emit(TerminalViewerEvent::SendToChat(
                                                        active().unwrap_or_default(),
                                                    ));
                                                })
                                                .child(
                                                    glyph_stroked(move || IconName::At, None, "2")
                                                        .size(px(16.0)),
                                                )
                                                .child(nsh_core::prelude::text(move || {
                                                    labels().send_to_chat
                                                }))
                                                .into_element(),
                                        ]
                                    },
                                )
                                .into_element(),
                            ]
                        },
                    );
                    move || {
                        crate::node::Nodes::of([
                            ("start", Some(slot_start.clone())),
                            ("tools", slot_tools.get()),
                            ("controls", slot_controls.get()),
                            ("facts", rich_status.get()),
                        ])
                    }
                })
                .menu(props.menu.place(|e| e))
                .actions(props.actions.place(|e| e))
                .child(each(
                    move || props.sessions.get(),
                    |it: &TerminalSession| it.id.clone(),
                    move |session, _| {
                        crate::ui::tabs::tabs_content()
                            .value(move || session.with(|v| v.id.clone()))
                            .relative()
                            .flex_row()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .child(
                                self::terminal_output()
                                    .output(move || session.with(|v| v.output.clone()))
                                    .running(move || session.with(|v| v.running) == Some(true))
                                    .label(move || session.with(|v| v.title.clone()))
                                    .jump_to_end(move || labels().jump_to_end),
                            )
                    },
                )),
        )
}

/// The props of [`TerminalTab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TerminalTabProps {
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The value it stands for in its Tabs (selected while the Tabs' value is it).
    pub value: Prop<SharedString>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `TerminalTab`.
#[component]
pub fn TerminalTab(props: TerminalTabProps) -> impl IntoElement {
    crate::ui::tabs::tabs_trigger()
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .value(props.value)
        .h_7()
        .flex_none()
        .basis(Length::Auto)
        .gap_1()
        .px_3()
        .font_weight(FontWeight::NORMAL)
        .dark(|s| s.selected(|s| s.border_color(AdaptiveColor::TRANSPARENT)))
        .style_with(move |s| {
            s.rounded(px(number::radius_lg()))
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
                .selected(|s| s.bg(color::muted()))
                .dark(|s| s.selected(|s| s.bg(color::muted())))
        })
        .child(props.children)
}

/// The props of [`TerminalOutput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TerminalOutputProps {
    /// agentui's `output`.
    pub output: Prop<SharedString>,
    /// agentui's `running`.
    #[prop(default)]
    pub running: Prop<bool>,
    /// agentui's `label`.
    pub label: Prop<SharedString>,
    /// agentui's `jumpToEnd`.
    pub jump_to_end: Prop<SharedString>,
}

/// agentui's `TerminalOutput`: a `pre` that scrolls both ways and takes the
/// focus. nsh's scroll views scroll one way (nsh-core 0.8.1
/// `element/host.rs:320`, `Scroll::horizontal` at `:962`), so the lines are a
/// virtualized list (following the end) inside a horizontal scroll as wide as
/// the widest line; while it has the focus the arrows, Page Up and Down, Space,
/// Home and End scroll it (a browser's keys for a focused scroller).
#[component]
pub fn TerminalOutput(props: TerminalOutputProps) -> impl IntoElement {
    let lines = crate::viewers::ansi::use_ansi_lines(move || props.output.get());
    let follow = crate::viewers::follow::FollowEnd::new();
    let scroll_to_end = move || follow.scroll_to_end();
    let sideways = element_ref();
    // The output's room (its laid-out box) and where each way is scrolled.
    let room = signal((0.0f32, 0.0f32));
    let offsets = stored((0.0f32, 0.0f32));
    let widest = widest_line(lines);
    // agentui's px-3 on both sides, and the running cursor after the text.
    let content_width = move || {
        let (w, _) = room.get();
        w.max(widest.get() + 24.0 + 8.0)
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            let down = move |by: f32| {
                let y = (offsets.get().1 + by).max(0.0);
                follow.list.scroll_to_offset(px(y), false);
            };
            let across = move |by: f32| {
                let max = (content_width() - room.get_untracked().0).max(0.0);
                let x = (offsets.get().0 + by).clamp(0.0, max);
                sideways.scroll_to(point(px(x), px(0.0)), false);
            };
            let page = move || (room.get_untracked().1 - LINE).max(LINE);
            on_key_with("down", keys, move |_| down(STEP));
            on_key_with("up", keys, move |_| down(-STEP));
            on_key_with("right", keys, move |_| across(STEP));
            on_key_with("left", keys, move |_| across(-STEP));
            on_key_with("pagedown", keys, move |_| down(page()));
            on_key_with("space", keys, move |_| down(page()));
            on_key_with("pageup", keys, move |_| down(-page()));
            on_key_with("shift+space", keys, move |_| down(-page()));
            on_key_with("home", keys, move |_| {
                follow.list.scroll_to_offset(px(0.0), false)
            });
            on_key_with("end", keys, move |_| follow.scroll_to_end());
        });
    });
    view()
        .relative()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .child(
            view()
                .test_id("terminal-emulator")
                .whitespace_nowrap()
                .optional_label(move || Some(props.label.get()))
                // agentui's `pre`: its text selects and copies (plain, the
                // ANSI codes parsed out); a virtual list keeps the selection
                // of rows it recycles (nsh-core 0.8.1 `selection.rs:1036`).
                .selectable(true)
                .focusable(true)
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .on_layout(move |b: &Bounds<Points>| room.set((b.size.width.0, b.size.height.0)))
                .min_h_0()
                .flex_1()
                .font_family(crate::ui::text::mono_family())
                .outline_none()
                .style_with(move |s| {
                    s.bg(color::background())
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .line_height(LineHeight::Points(px(LINE)))
                        .text_color(color::muted_foreground())
                })
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .ring_inset()
                        .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
                })
                // Made once the output has its room, so the list opens at its
                // end in its own height (an empty viewport follows nothing).
                .child(when(
                    move || room.get().1 > 0.0,
                    move || {
                        scroll()
                            .horizontal()
                            .test_id("terminal-output-scroll")
                            .element_ref(&sideways)
                            .on_scroll(move |e: &ScrollEvent| {
                                offsets.with(|a| a.0 = e.offset.x.0);
                            })
                            .flex_1()
                            .min_h_0()
                            .child(
                                view()
                                    .test_id("terminal-output-content")
                                    .style_with(move |s| {
                                        s.w(px(content_width())).h(px(room.get().1))
                                    })
                                    .child(
                                        virtual_list(
                                            move || lines.with(|l| l.len()),
                                            move |at| {
                                                view()
                                                    .flex_row()
                                                    .child(dynamic(move || {
                                                        lines
                                                            .with(|l| l[at.index()].clone())
                                                            .place()
                                                    }))
                                                    .child(when(
                                                        move || {
                                                            props.running.get()
                                                                && (at.index() as f64)
                                                                    == (lines
                                                                        .with(|w| w.len() as f64))
                                                                        - 1.0
                                                        },
                                                        move || {
                                                            view()
                                                                .accessible(false)
                                                                .relative()
                                                                .top_0p5()
                                                                .ms(px(1.0))
                                                                .h_3p5()
                                                                .w(px(7.0))
                                                                .flex_shrink_0()
                                                                .style_with(move |s| {
                                                                    s.bg(color::foreground())
                                                                })
                                                        },
                                                    ))
                                            },
                                        )
                                        .content_padding_x(px(12.0))
                                        .content_padding_y(px(12.0))
                                        .element_ref(&follow.list)
                                        .follow_end(px(crate::viewers::follow::THRESHOLD))
                                        .initial_scroll_at_end()
                                        .on_scroll(move |e: &ScrollEvent| {
                                            offsets.with(|a| a.1 = e.offset.y.0);
                                            follow.scrolled(e)
                                        })
                                        .flex_1()
                                        .min_h_0(),
                                    ),
                            )
                    },
                )),
        )
        .child(when(
            move || !follow.at_end(),
            move || {
                super::floating_button::floating_button()
                    .on_press(scroll_to_end)
                    .absolute()
                    .bottom_3()
                    .left(relative(0.5))
                    .translate_x(relative(-0.5))
                    .child(glyph_stroked(move || IconName::ArrowDown02, None, "2").size(px(16.0)))
                    .child(nsh_core::prelude::text(move || props.jump_to_end.get()))
            },
        ))
}

/// A line's height (agentui's `leading-5`).
const LINE: f32 = 20.0;
/// What an arrow scrolls (a browser's step for a focused scroller).
const STEP: f32 = 40.0;

/// The widest line's width in the output's font, by the platform's text
/// engine ([`nsh_core::element::measure_text`]): as the line is drawn, its
/// combining marks, joined emoji, wide characters and tabs as they show.
/// Each line is measured once: complete lines keep their values as the
/// output grows ([`crate::viewers::ansi::use_ansi_lines`]), and a new font
/// measures them all again.
fn widest_line(lines: Memo<Vec<crate::viewers::ansi::AnsiLine>>) -> Memo<f32> {
    // The font last measured in, and each line as last measured, with its
    // width.
    type Measured = (String, Vec<(crate::viewers::ansi::AnsiLine, f32)>);
    let measured: std::rc::Rc<std::cell::RefCell<Measured>> = std::rc::Rc::default();
    let font =
        computed(move || format!("{}px {}", number::text_xs(), crate::ui::text::mono_family()));
    computed(move || {
        font.with(|font| {
            lines.with(|lines| {
                let mut m = measured.borrow_mut();
                let (kept_font, kept) = &mut *m;
                if kept_font != font {
                    font.clone_into(kept_font);
                    kept.clear();
                }
                kept.truncate(lines.len());
                let mut widest = 0.0f32;
                for (i, line) in lines.iter().enumerate() {
                    let w = match kept.get(i) {
                        Some((same, w)) if same == line => *w,
                        _ => {
                            let w = nsh_core::element::measure_text(font, line.text()).0;
                            if i < kept.len() {
                                kept[i] = (line.clone(), w);
                            } else {
                                kept.push((line.clone(), w));
                            }
                            w
                        }
                    };
                    widest = widest.max(w);
                }
                // A text's box is laid out in whole points.
                widest.ceil()
            })
        })
    })
}
