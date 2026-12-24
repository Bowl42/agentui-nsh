//! AgentLaunch, AgentLaunchList and AgentLaunchControls: agentui's
//! `src/components/agent-launch.tsx`, written by hand (tools/tsx2rs rules.md
//! 11.2, "The turn's family by hand"). agentui composes a proposal of parts
//! (its title, meta items, message and editor) laid on its grid; here the
//! proposal is one component taking them as data and slots (the cheapest
//! shape, the TSX library's): its title and message are text, its meta items
//! text with a `fixed` flag, the title's editor a slot, the editor its
//! children. Its look and states are agentui's: the include checkbox and the
//! edit toggle beside the title, everything else on the title's column.
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunch
// source-sha256: 291efd93b1022f831447d5edcaffa559bcfafa2a89af58fab34869f7d3a3e738
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchList
// source-sha256: 39edd516d0e9ba32459ba0aa67b330f9c03e17ea4a28c60f843359c8ad1fc26b
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchTitle
// source-sha256: 6b6c714cf296b1495d22b55b00e1e98e9923b19002dedb041d1e360284ca2e8f
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchMeta
// source-sha256: 7777df88b6c37cd7f9ed9ab0bd2fcfc8b7292b6590c224b2cc9c5e1108684c2a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchMetaItem
// source-sha256: eeb97e6ae5e213c0ec762c47e0405a71047311a696db0e6914a19090765d5ebb
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchMessage
// source-sha256: d7dfdf07f977b4e42309f9f49db7905aef4ea1ada140347c4b8d1825c3c22932
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchEdit
// source-sha256: ad50020dbfaeedf74f20c5df23a4e733154c7db0f1eda1dbe1fd5d0ff5ad6a2d
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-launch.tsx#AgentLaunchControls
// source-sha256: 758fbfa114370566adefa487b87d6fc9dd1a75ef422379a946091c04959484b7
// source-rev: 00d0a93

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, glyph_stroked};

/// agentui's `AgentLaunchLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentLaunchLabels {
    /// The edit toggle's name.
    #[prop(default = AgentLaunchLabels::default().edit)]
    pub edit: SharedString,
    /// The toggle's words while editing.
    #[prop(default = AgentLaunchLabels::default().done)]
    pub done: SharedString,
    /// Before the title, the checkbox's name: "Start Review the app".
    #[prop(default = AgentLaunchLabels::default().include)]
    pub include: SharedString,
}

impl Default for AgentLaunchLabels {
    fn default() -> Self {
        Self {
            edit: "Edit".into(),
            done: "Done".into(),
            include: "Start".into(),
        }
    }
}

/// agentui's `AgentLaunchMetaItem`: a fact of the proposal (a project, a
/// machine, a folder, its permissions); a fixed one stays while editing.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentLaunchMetaEntry {
    /// Its words.
    #[prop(default)]
    pub label: SharedString,
    /// It cannot be edited: shown while editing too.
    #[prop(default)]
    pub fixed: bool,
}

/// The props of [`AgentLaunch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentLaunchProps {
    /// Its title (agentui's `AgentLaunchTitle`).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its first message (agentui's `AgentLaunchMessage`).
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Its facts (agentui's `AgentLaunchMeta` of items).
    #[prop(default = vec![])]
    pub meta: Prop<Vec<AgentLaunchMetaEntry>>,
    /// Whether it is started with the others: a checkbox; none without.
    pub included: Prop<Option<bool>>,
    /// Editing (controlled; `default_editing` without it).
    pub editing: Prop<Option<bool>>,
    /// Editing at first, uncontrolled.
    #[prop(default)]
    pub default_editing: Prop<bool>,
    /// It can be edited: the edit toggle (default yes).
    #[prop(default = true)]
    pub editable: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentLaunchLabels>,
    /// The title's editor (an input), shown while editing.
    pub title_editor: Prop<Option<Slot>>,
    /// A rule above it (a proposal after another in an AgentLaunchList,
    /// agentui's `divide-y`).
    #[prop(default)]
    pub separated: Prop<bool>,
    /// Its editor (agentui's `AgentLaunchEdit`), shown while editing.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of an [`AgentLaunch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentLaunchEvent {
    /// The checkbox changed (`onIncludedChange`).
    #[args(included)]
    IncludedChange(bool),
    /// Editing began or ended (`onEditingChange`).
    #[args(editing)]
    EditingChange(bool),
}

/// agentui's `AgentLaunch`: an agent the app proposes to start, before it
/// starts: its title, facts and first message, edited in place (the edit
/// toggle never starts it), and, among several, a checkbox to leave it out.
#[component]
pub fn AgentLaunch(props: AgentLaunchProps, cx: Scope<AgentLaunchEvent>) -> impl IntoElement {
    let state = signal(untracked(|| props.default_editing.get()));
    let editing = move || props.editing.get().unwrap_or_else(|| state.get());
    let excluded = move || props.included.get() == Some(false);
    let has_check = move || props.included.get().is_some();
    let title_editing = move || editing() && props.title_editor.with(Option::is_some);
    let meta_shown = move || {
        let e = editing();
        props.meta.with(|m| m.iter().any(|i| !e || i.fixed))
    };
    let title_style = move |s: StyleRefinement| {
        s.line_height(LineHeight::Points(px(20.0)))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if excluded() {
                color::muted_foreground()
            } else {
                color::foreground()
            })
    };
    let title = view().flex_1().min_w_0().self_center().child(
        when(title_editing, move || {
            // Named by its words even while its input shows.
            view()
                .child(
                    view()
                        .absolute()
                        .w(px(1.0))
                        .h(px(1.0))
                        .overflow_hidden()
                        .opacity(0.0)
                        .child(text(move || props.title.get())),
                )
                .child(props.title_editor.place(|e| e))
        })
        .otherwise(move || {
            text(move || props.title.get())
                .number_of_lines(1)
                .style_with(title_style)
        }),
    );
    let toggle = move || {
        crate::ui::button::button()
            .variant(ButtonVariant::Ghost)
            .size(move || {
                if editing() {
                    ButtonSize::Sm
                } else {
                    ButtonSize::IconSm
                }
            })
            .accessibility_label(move || (!editing()).then(|| props.labels.get().edit))
            .accessibility_description(move || props.title.get())
            .on_press(move || {
                let next = !editing();
                state.set(next);
                cx.emit(AgentLaunchEvent::EditingChange(next));
            })
            .ml_2()
            .self_center()
            .style_with(move |s| {
                if editing() {
                    s.text_color(color::muted_foreground())
                } else {
                    s.my(px(-4.0)).text_color(color::subtle_foreground())
                }
            })
            .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
            .child(
                when(editing, move || text(move || props.labels.get().done))
                    .otherwise(|| glyph_stroked(|| IconName::PencilEdit02, None, "2")),
            )
    };
    let check = move || {
        crate::ui::checkbox::checkbox()
            .checked(move || props.included.get())
            .accessibility_label(move || {
                Some(SharedString::from(format!(
                    "{} {}",
                    props.labels.get().include,
                    props.title.get()
                )))
            })
            .on_checked_change(move |c: &bool| cx.emit(AgentLaunchEvent::IncludedChange(*c)))
            .mr_2()
            .self_center()
    };
    // The meta items, joined by agentui's `·` (its `before:` content, subtle, 4pt either side).
    let meta = move || {
        let e = editing();
        let items: Vec<SharedString> = props.meta.with(|m| {
            m.iter()
                .filter(|i| !e || i.fixed)
                .map(|i| i.label.clone())
                .collect()
        });
        let mut t = text("").number_of_lines(1).style_with(move |s| {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(20.0)))
                .text_color(color::muted_foreground())
        });
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 {
                t = t
                    .child(text(" "))
                    .child(text("·").style_with(|s| s.text_color(color::subtle_foreground())))
                    .child(text(" "));
            }
            t = t.child(text(item));
        }
        t
    };
    view()
        .flex_col()
        .min_w_0()
        .style_with(move |s| {
            let s = s
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())));
            if props.separated.get() {
                s.border_t_1().border_color(color::border()).pt_3()
            } else {
                s
            }
        })
        .child(
            view()
                .flex_row()
                .min_w_0()
                .items_center()
                .child(when(has_check, check))
                .child(title)
                .child(when(move || props.editable.get(), toggle)),
        )
        .child(
            // agentui's `col-[2/-1]`: the title's column to the end.
            view()
                .flex_col()
                .min_w_0()
                .style_with(move |s| if has_check() { s.pl(px(24.0)) } else { s })
                .child(when(meta_shown, move || {
                    view()
                        .min_w_0()
                        .style_with(move |s| if editing() { s.mt_2() } else { s.mt_0p5() })
                        .child(dynamic(meta))
                }))
                .child(
                    when(editing, move || {
                        view().mt_2().min_w_0().child(props.children)
                    })
                    .otherwise(move || {
                        text(move || props.message.get())
                            .mt_1()
                            .min_w_0()
                            .number_of_lines(2)
                            .style_with(move |s| {
                                s.text_size(px(number::text_2sm()))
                                    .line_height(LineHeight::Points(px(20.0)))
                                    .text_color(if excluded() {
                                        color::muted_foreground()
                                    } else {
                                        color::foreground().opacity(0.8)
                                    })
                            })
                    }),
                ),
        )
}

/// The props of [`AgentLaunchList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentLaunchListProps {
    /// Its proposals.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// agentui's `AgentLaunchList`: proposals started together, one under
/// another, a rule between them (each after the first `separated`).
#[component]
pub fn AgentLaunchList(props: AgentLaunchListProps) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .flex_col()
        .min_w_0()
        .gap_3()
        .child(props.children)
}

/// The props of [`AgentLaunchControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentLaunchControlsProps {
    /// Its controls (a mode picker, a model picker).
    #[prop(default)]
    pub children: Prop<Children>,
}

/// agentui's `AgentLaunchControls`: the quiet controls at the foot of the
/// editor, as a composer's.
#[component]
pub fn AgentLaunchControls(props: AgentLaunchControlsProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_1()
        .flex_wrap()
        .min_w_0()
        .items_center()
        .gap_0p5()
        .ml(px(-8.0))
        .child(props.children)
}
