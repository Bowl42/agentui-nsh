//! AgentTurn: agentui's `src/components/agent-turn.tsx`, written by hand
//!. Its steps, rows, folds,
//! failures, live calls and segments are agentui's, as the TSX library
//! lays them out on nsh: a turn's work folds under one line ("Worked for
//! 2m"), a run of steps under its line ("Explored 3 files, ran a command"),
//! reads in a row under theirs, a file's edits into one; a live call keeps
//! its run's line, a failure its outcome; a steer starts a new segment.
//!
//! Its parts are data (`conversation::turn::AgentTurnPart`), each a row
//! keyed by its id reading its own part: a part that changes wakes its own
//! row only, and a streamed text its own text. What agentui takes as a
//! `ReactNode` is text, or an element its `render_slot` makes.
// tsx2rs-override: src/components/agent-turn.tsx#AgentTurn
// source-sha256: c9397cbc1736914dcddec7efd5d41dc643f773cf464e792b58658a239848c478
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Segment
// source-sha256: b900025a42ac3339baac547cbef5600a7c283135597d0955240423a5709742de
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Step
// source-sha256: db4c16cb8c34016aa20ed215843971f9a18403974e77031d5105259db20b1364
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Work
// source-sha256: 6b16eb6c80ff1053be9316eceec2a1a6fb90c25778f2ecd6b6105abf55c4a7cb
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#TurnWork
// source-sha256: 7ec4f761f67f5f4396bcc9130dcdd55794b8e083fea5f32c89f3f61075d2087a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Reasoning
// source-sha256: c921a330ebf8e45a78917cb3457e9295a036812d14315238248d802d7aa17894
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#ToolCall
// source-sha256: ccc58b3a75f7e4032a84e70ab434bcfcdca802524cb4a003a996b3d32f71009a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#CommandDetails
// source-sha256: d927a2342ffcdfd5556cc36b9b72bcf90678dd636cd8c19aea78fcc2e242c707
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Steer
// source-sha256: 37d2e422045bb7177591746c6b054556c518b6ca3606a7ebd45643844dbad329
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#SupersededAttempt
// source-sha256: af552d2ae53d8499d5369e86a159c2337a59b393fc4d982bba831510e9ffc675
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Connection
// source-sha256: c9f9be487ff035fd1df6dbc4d9927d73e52cc51516708c2d937edd01291646f8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#Pending
// source-sha256: 5387600174916740a5af24c5a3a4cb05c5c11ac8ea685fd0b714db3d881aed6b
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn.tsx#agentTurnFolds
// source-sha256: 53d69b9ff5dae1bb6042793ae00aeaf568ed28e96340c84960fb938c9f11b66a
// source-rev: 00d0a93

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Duration,
};

use nsh_core::{
    LineHeight, LiveRegion, RevealOptions, ScrollAlignment,
    element::{Idiom, StyleRefinement},
    prelude::*,
};

use crate::components::agent_event::{AgentEventKind, AgentEventStatus};
pub use crate::conversation::turn::{
    AgentKindWords, AgentLabelPair, AgentMediaLayout, AgentOutputCut, AgentPartStatus,
    AgentPartType, AgentTurnLabelOverrides, AgentTurnLabels, AgentTurnPart, AgentTurnSteps,
    OutputTone,
};
use crate::conversation::turn::{
    EditGroup, Exploration, Run, ToolKind, contains_part, diff_files_of, keep_step,
    merged_edit_diff, output_tone, summarize_run, thought_line, tool_kind, tool_title, turn_edits,
    turn_explorations, turn_runs, unresolved_failures,
};
use crate::func::Func;
use crate::scroll::scroll;

/// A custom line-tone classifier for command output (`agentui`'s `outputTone`).
pub type OutputToneFn = Func<dyn Fn(&str, &AgentTurnPart) -> OutputTone>;
use crate::conversation::unified_diff::{DiffFile, DiffLineType};
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, IconTone, glyph};
use crate::ui::text::{TextSize, TextTone, TextWeight, plain_text};

/// A turn's state (agentui's `status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentTurnStatus {
    /// `"running"`.
    #[default]
    Running,
    /// `"done"`.
    Done,
    /// `"error"`.
    Error,
    /// `"stopped"`.
    Stopped,
}

/// The turn's link to the agent, lost (agentui's `connection`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentConnection {
    /// Trying again: this attempt.
    pub attempt: Option<f64>,
    /// Of how many.
    pub attempts: Option<f64>,
    /// No longer trying.
    #[prop(default)]
    pub offline: bool,
}

/// What a turn asks its `render_slot` for: a part's field given as an
/// element (`"<part>:<field>"` is its key), or the turn's own (`part` its
/// id: `"metrics"`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentTurnSlot {
    /// The part's id.
    pub part: SharedString,
    /// The field.
    pub field: SharedString,
}

/// A fold the reader set: open or closed, by key (`"<turn>:work"`,
/// `"<part>:run"`, `"<part>:look"`, a step's id).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentFold {
    /// Its key.
    pub key: SharedString,
    /// Open.
    #[prop(default)]
    pub open: bool,
}

/// A fold the turn asks its host to make (`host_folds`): the host keeps
/// the reader's place around it, then calls `apply_fold`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentFoldRequest {
    /// Its key.
    pub key: SharedString,
    /// Open.
    #[prop(default)]
    pub open: bool,
    /// The work folding by itself (its answer came), not the reader.
    #[prop(default)]
    pub auto: bool,
}

/// The props of [`AgentTurn`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnProps {
    /// Its id: its work's fold is `"<id>:work"`.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Its state.
    #[prop(default)]
    pub status: Prop<AgentTurnStatus>,
    /// Its parts, in order; keep each part's id and type for its life.
    #[prop(default = vec![])]
    pub parts: Prop<Vec<AgentTurnPart>>,
    /// How long it took, in the app's words.
    pub duration: Prop<Option<SharedString>>,
    /// When it started (ms since the epoch): its running title counts.
    pub started_at: Prop<Option<f64>>,
    /// What it used so far, beside the spinner between steps.
    pub metrics: Prop<Option<SharedString>>,
    /// The metrics are an element (`render_slot`'s `"<id>:metrics"`).
    #[prop(default)]
    pub metrics_slot: Prop<bool>,
    /// Its steps not here yet.
    pub steps: Prop<Option<AgentTurnSteps>>,
    /// Its link to the agent, lost.
    pub connection: Prop<Option<AgentConnection>>,
    /// Words of the app's own kinds of call.
    #[prop(default = vec![])]
    pub kinds: Prop<Vec<AgentKindWords>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentTurnLabels>,
    /// Precomputed overrides for function fields of `labels` (TSX bridge).
    pub label_overrides: Prop<Option<AgentTurnLabelOverrides>>,
    /// Classifies each line of command output (default: [`output_tone`]).
    pub output_tone: Prop<Option<OutputToneFn>>,
    /// Folds as the reader left them (`FoldsChange` tells them).
    #[prop(default = vec![])]
    pub default_folds: Prop<Vec<AgentFold>>,
    /// The app opens a call in its own view (`Expand`).
    #[prop(default)]
    pub expandable: Prop<bool>,
    /// The host keeps the reader's place around folds: a fold is a `Fold`
    /// request, made by `apply_fold`.
    #[prop(default)]
    pub host_folds: Prop<bool>,
    /// Shown as a call's details (a subagent's turn): its parts only.
    #[prop(default)]
    pub nested_details: Prop<bool>,
    /// Makes the fields given as elements.
    pub render_slot: Prop<Option<Renderer<AgentTurnSlot>>>,
}

/// The events of an [`AgentTurn`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnEvent {
    /// The reader's folds changed.
    #[args(folds)]
    FoldsChange(Vec<AgentFold>),
    /// A fold to make (`host_folds`).
    #[args(fold)]
    Fold(AgentFoldRequest),
    /// A fold was made (the host puts the reader back).
    AfterFold,
    /// Its deferred steps are wanted, or tried again.
    LoadSteps,
    /// A superseded attempt's steps are wanted.
    #[args(id)]
    AttemptLoadSteps(SharedString),
    /// The app's view of a call is asked for.
    #[args(id)]
    Expand(SharedString),
    /// A part was revealed: the host scrolls to its message.
    #[args(id)]
    RevealPart(SharedString),
    /// The width of the column media sits in (a media slot sizes its
    /// cards by it, `report_media_width`).
    #[args(width)]
    MediaColumn(f64),
}

/// Context provided by an [`AgentTurn`] (or [`AgentTurnStep`]) so nested
/// [`AgentTurnResult`] and [`AgentTurnStep`] elements inherit its labels and
/// output tone classifier.
#[derive(Clone, Copy)]
struct TurnContext {
    labels: Memo<AgentTurnLabels>,
    output_tone: Memo<Option<OutputToneFn>>,
}

/// False inside a button (a fold's line): an [`AgentTurnTarget`] there renders
/// as plain text instead of a link.
#[derive(Clone, Copy)]
struct TargetLinks(bool);

/// True inside a call's details slot: nested [`AgentTurn`]s render their parts
/// directly without another work header.
#[derive(Clone, Copy)]
struct NestedTurnDetails(bool);

/// What a turn shares with its rows and its attempts' turns.
#[derive(Clone, Copy)]
struct Shared {
    folds: Signal<HashMap<SharedString, bool>>,
    /// The work's folds as they fold by themselves, by key.
    defaults: Signal<HashMap<SharedString, bool>>,
    pending: Signal<HashMap<SharedString, bool>>,
    /// The width a call's media card asks for, by call.
    cards: Signal<HashMap<SharedString, f32>>,
    host: Prop<bool>,
    kinds: Prop<Vec<AgentKindWords>>,
    render: Prop<Option<Renderer<AgentTurnSlot>>>,
    nodes: Stored<HashMap<SharedString, ElementRef>>,
    cx: Option<Scope<AgentTurnEvent>>,
    step_cx: Option<Scope<AgentTurnStepEvent>>,
}

impl Shared {
    fn emit(&self, event: AgentTurnEvent) {
        if let Some(cx) = self.cx {
            cx.emit(event);
        } else if let Some(cx) = self.step_cx {
            match event {
                AgentTurnEvent::Expand(id) => cx.emit(AgentTurnStepEvent::Expand(id)),
                AgentTurnEvent::MediaColumn(w) => cx.emit(AgentTurnStepEvent::MediaColumn(w)),
                _ => {}
            }
        }
    }

    fn fold(&self, key: &str, fallback: bool) -> bool {
        self.folds.with(|f| f.get(key).copied()).unwrap_or(fallback)
    }

    fn set_fold(&self, key: SharedString, open: bool) {
        self.folds.update(|f| {
            f.insert(key, open);
        });
        let folds = self.folds.with_untracked(|f| {
            let mut v: Vec<AgentFold> = f
                .iter()
                .map(|(k, o)| AgentFold {
                    key: k.clone(),
                    open: *o,
                })
                .collect();
            v.sort_by(|a, b| a.key.cmp(&b.key));
            v
        });
        self.emit(AgentTurnEvent::FoldsChange(folds));
    }

    /// The reader folds `key`: through the host when it keeps the place.
    fn request(&self, key: SharedString, open: bool) {
        if self.host.get_untracked() {
            self.emit(AgentTurnEvent::Fold(AgentFoldRequest {
                key,
                open,
                auto: false,
            }));
        } else {
            self.set_fold(key, open);
            self.emit(AgentTurnEvent::AfterFold);
        }
    }

    fn apply(&self, key: SharedString, open: bool, auto: bool) {
        if auto {
            self.pending.update(|p| {
                p.remove(&key);
            });
            self.defaults.update(|d| {
                d.insert(key, open);
            });
        } else {
            self.set_fold(key, open);
        }
    }

    fn slot(&self, part: SharedString, field: &'static str) -> AnyElement {
        let render = untracked(|| self.render.get());
        match render {
            Some(r) => r
                .render(
                    format!("{part}:{field}"),
                    AgentTurnSlot {
                        part,
                        field: field.into(),
                    },
                )
                .into_element(),
            None => view().into_element(),
        }
    }
}

/// One turn's own state (an attempt's turn has its own).
#[derive(Clone, Copy)]
struct Turn {
    shared: Shared,
    labels: Memo<AgentTurnLabels>,
    output_tone: Memo<Option<OutputToneFn>>,
    stalled: Memo<bool>,
    ended: Memo<bool>,
    can_expand: Memo<bool>,
    unresolved: Memo<HashSet<SharedString>>,
    nested_details: Memo<bool>,
    /// Every part of the turn, its attempts' included.
    all: Memo<Vec<AgentTurnPart>>,
    /// The segment a step is in, to keep it open when the reader acts in it
    /// while it runs (agentui's `touch`).
    touch: Option<(Memo<SharedString>, Memo<bool>)>,
}

impl Turn {
    fn touch(&self) {
        if let Some((key, running)) = self.touch
            && running.get_untracked()
        {
            self.shared.set_fold(key.get_untracked(), true);
        }
    }

    fn toggle(&self, key: SharedString, open: bool) {
        self.touch();
        self.shared.request(key, open);
    }
}

/// The methods of an [`AgentTurn`]'s ref (agentui's handle).
pub struct AgentTurnMethods {
    shared: Shared,
    parts: Memo<Vec<AgentTurnPart>>,
    id: Prop<SharedString>,
}

#[methods]
impl AgentTurnMethods {
    /// Opens or closes a fold.
    pub fn set_fold(&self, key: SharedString, open: bool) {
        self.shared.set_fold(key, open);
    }

    /// Makes a fold the turn asked for (`Fold`), after the host kept the
    /// reader's place.
    pub fn apply_fold(&self, key: SharedString, open: bool, auto: bool) {
        self.shared.apply(key, open, auto);
    }

    /// The width a call's media card takes while folded (its natural
    /// width); none for a collection on a row of its own.
    pub fn report_media_width(&self, id: SharedString, width: Option<f64>) {
        self.shared.cards.update(|c| match width {
            Some(w) => {
                c.insert(id, w as f32);
            }
            None => {
                c.remove(&id);
            }
        });
    }

    /// Opens the folds a part is under and brings it into view
    /// (`RevealPart` tells the host first).
    pub fn reveal_part(&self, id: SharedString) {
        let parts = self.parts.get_untracked();
        if !contains_part(&parts, &id) {
            return;
        }
        let turn = self.id.get_untracked();
        for key in crate::conversation::turn::agent_turn_folds(&turn, &parts, &id) {
            self.shared.set_fold(key, true);
        }
        self.shared.emit(AgentTurnEvent::RevealPart(id.clone()));
        let target = crate::conversation::turn::edit_target(&parts, &id);
        let nodes = self.shared.nodes;
        set_timeout(Duration::ZERO, move || {
            if let Some(node) = nodes.with(|n| n.get(&target).copied()) {
                let mut o = RevealOptions::default();
                o.vertical = ScrollAlignment::Nearest;
                o.animated = false;
                node.reveal(o);
            }
        });
    }
}

/// An accessibility state saying `busy()`.
fn busy_state(busy: impl Fn() -> bool + 'static) -> impl Fn() -> AccessibilityState + 'static {
    move || AccessibilityState {
        busy: busy(),
        ..AccessibilityState::default()
    }
}

fn phone() -> bool {
    matches!(idiom(), Idiom::Phone)
}

fn txt(
    content: impl IntoReactive<SharedString>,
    size: TextSize,
    tone: TextTone,
    weight: TextWeight,
) -> nsh_core::prelude::Text {
    plain_text(content, size, tone, weight, false)
}

fn mono(t: nsh_core::prelude::Text) -> nsh_core::prelude::Text {
    t.font_family(crate::ui::text::mono_family())
}

fn icon(name: impl Fn() -> IconName + 'static, size: f32, tone: Option<IconTone>) -> AnyElement {
    glyph(name, tone).size(px(size)).into_element()
}

/// The TSX library's Spinner: a turning Loading03, "Loading".
fn spinner(size: f32) -> AnyElement {
    view()
        .role(AccessibilityRole::Progressbar)
        .optional_label(|| Some("Loading".into()))
        .animate_spin()
        .child(glyph(|| IconName::Loading03, None).size(px(size)))
        .into_element()
}

fn kind_icon(kind: ToolKind) -> IconName {
    match kind {
        ToolKind::Read => IconName::BookOpen01,
        ToolKind::Search => IconName::Search01,
        ToolKind::List => IconName::Folder01,
        ToolKind::Edit | ToolKind::Write => IconName::PencilEdit01,
        ToolKind::Command => IconName::CommandLine,
    }
}

/// A call's icon when it shows no spinner: its own, a shield while it
/// waits, its kind's, else a wrench.
fn call_icon(shared: Shared, part: Memo<AgentTurnPart>) -> AnyElement {
    when(
        move || part.with(|p| p.slot("icon")),
        move || shared.slot(part.with_untracked(|p| p.id.clone()), "icon"),
    )
    .otherwise(move || {
        icon(
            move || {
                part.with(|p| {
                    if p.state() == AgentPartStatus::Waiting {
                        IconName::SecurityCheck
                    } else if p.kind.as_deref().is_some_and(|k| {
                        matches!(k, "read" | "search" | "list" | "edit" | "write" | "command")
                    }) {
                        kind_icon(tool_kind(p))
                    } else {
                        IconName::Wrench01
                    }
                })
            },
            16.0,
            None,
        )
    })
    .into_element()
}

fn ring(s: StyleRefinement) -> StyleRefinement {
    s.ring(px(2.0)).style_with(|s| s.ring_color(color::ring()))
}

/// "Working · 6s": its first words shimmer while the turn runs.
fn working_text(
    active: impl Fn() -> SharedString + Copy + 'static,
    title: impl Fn() -> SharedString + Copy + 'static,
    test_id: Option<String>,
) -> AnyElement {
    let mut v = view()
        .flex_row()
        .items_center()
        .accessibility_state(busy_state(|| true))
        .child(crate::shimmer::shimmer(
            || true,
            13.0,
            txt(active, TextSize::Sm2, TextTone::Muted, TextWeight::Normal),
        ))
        .child(txt(
            move || {
                let a = active();
                let t = title();
                SharedString::from(t.get(a.len()..).unwrap_or("").to_string())
            },
            TextSize::Sm2,
            TextTone::Muted,
            TextWeight::Normal,
        ));
    if let Some(id) = test_id {
        v = v.test_id(&id);
    }
    v.into_element()
}

/// A fold's line (the TSX library's `FoldSummary`): its words in the
/// summary's own type, a chevron after them.
fn fold_summary(
    test_id: impl Fn() -> SharedString + Copy + 'static,
    title: impl Fn() -> SharedString + Copy + 'static,
    active: Option<Memo<Option<SharedString>>>,
    description: Option<Memo<Option<SharedString>>>,
    icon_el: Option<AnyElement>,
    expanded: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
) -> AnyElement {
    let id = untracked(test_id);
    let active_id = format!("{id}:active");
    let words = match active {
        Some(active) => when(
            move || active.with(Option::is_some),
            move || {
                working_text(
                    move || active.get().unwrap_or_default(),
                    title,
                    Some(active_id.clone()),
                )
            },
        )
        .otherwise(move || txt(title, TextSize::Sm2, TextTone::Muted, TextWeight::Normal))
        .into_element(),
        None => txt(title, TextSize::Sm2, TextTone::Muted, TextWeight::Normal).into_element(),
    };
    let mut b = nsh_base::button()
        .test_id(&id)
        .expanded(move || Some(expanded()))
        .on_press(press)
        .self_start()
        .flex_row()
        .items_center()
        .gap_2()
        .min_h_8()
        .px_0()
        .style_with(|s| s.rounded(px(number::radius_md())))
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .focus_visible(ring);
    if let Some(d) = description {
        b = b.accessibility_description(move || d.get().unwrap_or_default());
    }
    if let Some(i) = icon_el {
        b = b.child(i);
    }
    b.child(words)
        .child(icon(
            move || {
                if expanded() {
                    IconName::ArrowDown01
                } else {
                    IconName::ArrowRight01
                }
            },
            14.0,
            Some(IconTone::Muted),
        ))
        .into_element()
}

/// The parts of a disclosure line (the TSX library's `Disclosure`).
struct Disclosure {
    test_id: Option<SharedString>,
    title: AnyElement,
    icon: AnyElement,
    meta: Option<AnyElement>,
    detail: Option<Rc<dyn Fn() -> AnyElement>>,
    can_open: Memo<bool>,
    progress: Option<(Memo<bool>, AnyElement, Memo<bool>)>,
    duration: Option<Memo<Option<SharedString>>>,
    /// What screen readers say after its name (a call's progress, as text).
    description: Option<Memo<Option<SharedString>>>,
    tool: bool,
}

fn disclosure(turn: Turn, d: Disclosure) -> AnyElement {
    let hovered = signal(false);
    let local = signal(false);
    let shared = turn.shared;
    let key = d.test_id.clone();
    let open = {
        let key = key.clone();
        computed(move || match &key {
            Some(k) => shared.fold(k, local.get()),
            None => local.get(),
        })
    };
    let can_open = d.can_open;
    let tool = d.tool;
    let mut button = nsh_base::button()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .disabled(move || !can_open.get())
        .role(move || {
            if can_open.get() {
                AccessibilityRole::Button
            } else {
                AccessibilityRole::Group
            }
        })
        .expanded(move || can_open.get().then(|| open.get()))
        .on_press({
            let key = key.clone();
            move || {
                turn.touch();
                let next = !open.get_untracked();
                local.set(next);
                if let Some(k) = &key {
                    shared.request(k.clone(), next);
                }
            }
        })
        .flex_row()
        .items_center()
        .gap_2()
        .min_h_8()
        .style_with(move |s| {
            let s = s.rounded(px(number::radius_md()));
            if tool {
                if phone() { s.min_h_9() } else { s.min_h_7() }
            } else {
                s
            }
        })
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .focus_visible(ring);
    if let Some(description) = d.description {
        button = button.accessibility_description(move || description.get().unwrap_or_default());
    }
    if let Some(k) = &key {
        button = button.test_id(k);
    }
    let mut icon_box = view().w_4().items_center().justify_center();
    if let Some(k) = &key {
        icon_box = icon_box.test_id(&format!("{k}:icon"));
    }
    let mut title = view().flex_1().min_w_0().child(crate::node::provided(
        || provide_context(TargetLinks(false)),
        move || d.title,
    ));
    if let Some(k) = &key {
        title = title.test_id(&format!("{k}:title"));
    }
    button = button.child(icon_box.child(d.icon)).child(title);
    if let Some(duration) = d.duration {
        let k = key.clone();
        button = button.child(when(
            move || duration.with(Option::is_some),
            move || {
                let mut v = view()
                    .opacity(move || if hovered.get() { 1.0f32 } else { 0.0 })
                    .child(txt(
                        move || duration.get().unwrap_or_default(),
                        TextSize::Xs,
                        TextTone::Subtle,
                        TextWeight::Normal,
                    ));
                if let Some(k) = &k {
                    v = v.test_id(&format!("{k}:duration"));
                }
                v
            },
        ));
    }
    if let Some(meta) = d.meta {
        button = button.child(meta);
    }
    button = button.child(when(can_open, move || {
        icon(
            move || {
                if open.get() {
                    IconName::ArrowUp01
                } else {
                    IconName::ArrowDown01
                }
            },
            12.0,
            None,
        )
    }));
    let mut root = view().child(button);
    if let Some((has, progress, running)) = d.progress {
        let k = key.clone();
        let line = {
            let mut t = view().min_w_0().child(progress);
            if let Some(k) = &k {
                t = t.test_id(&format!("{k}:progress"));
            }
            view()
                .flex_row()
                .items_center()
                .min_w_0()
                .gap_2()
                .pl_6()
                .accessibility_state(busy_state(move || running.get()))
                .child(crate::shimmer::shimmer(move || running.get(), 14.0, t))
        };
        root = root.child(
            view()
                .style_when(move || open.get() || !has.get(), |s| s.hidden())
                .child(line),
        );
    }
    if let Some(detail) = d.detail {
        root = root.child(when(open, move || {
            let detail = detail.clone();
            crate::node::provided(
                || provide_context(NestedTurnDetails(true)),
                move || view().gap_2().pl_6().py_2().child(detail()),
            )
        }));
    }
    root.into_element()
}

/// agentui's `AgentTurn`: a turn of the agent's work and answer.
#[component(methods = AgentTurnMethods)]
pub fn AgentTurn(props: AgentTurnProps, cx: Scope<AgentTurnEvent>) -> impl IntoElement {
    let initial: HashMap<SharedString, bool> = untracked(|| {
        props
            .default_folds
            .get()
            .into_iter()
            .map(|f| (f.key, f.open))
            .collect()
    });
    let shared = Shared {
        folds: signal(initial),
        defaults: signal(HashMap::new()),
        pending: signal(HashMap::new()),
        cards: signal(HashMap::new()),
        host: props.host_folds,
        kinds: props.kinds,
        render: props.render_slot,
        nodes: stored(HashMap::new()),
        cx: Some(cx),
        step_cx: None,
    };
    let parts = computed(move || props.parts.get());
    cx.methods(AgentTurnMethods {
        shared,
        parts,
        id: props.id,
    });
    let top = computed(move || {
        parts.with(|p| {
            p.iter()
                .filter(|q| q.attempt.is_none())
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let labels = computed(move || {
        let base = props.labels.get();
        match props.label_overrides.get() {
            Some(ov) => ov.apply(base),
            None => base,
        }
    });
    let outer_tone = use_context::<TurnContext>().map(|c| c.output_tone);
    let output_tone = computed(move || {
        props
            .output_tone
            .get()
            .or_else(|| outer_tone.and_then(|t| t.get()))
    });
    let in_details = use_context::<NestedTurnDetails>().is_some_and(|n| n.0);
    provide_context(TurnContext {
        labels,
        output_tone,
    });
    let turn = Turn {
        shared,
        labels,
        output_tone,
        stalled: computed(move || props.connection.with(Option::is_some)),
        ended: computed(move || {
            matches!(
                props.status.get(),
                AgentTurnStatus::Error | AgentTurnStatus::Stopped
            )
        }),
        can_expand: computed(move || props.expandable.get()),
        unresolved: computed(move || top.with(|p| unresolved_failures(p))),
        nested_details: computed(move || in_details || props.nested_details.get()),
        all: parts,
        touch: None,
    };
    turn_body(
        turn,
        TurnInput {
            id: computed(move || props.id.get()),
            status: computed(move || props.status.get()),
            top,
            duration: computed(move || props.duration.get()),
            started_at: computed(move || props.started_at.get()),
            steps: computed(move || props.steps.get()),
            connection: computed(move || props.connection.get()),
            metrics: computed(move || props.metrics.get()),
            metrics_slot: computed(move || props.metrics_slot.get()),
            load_steps: Rc::new(move || cx.emit(AgentTurnEvent::LoadSteps)),
        },
    )
}

/// What a turn's body reads (the turn's own props, or an attempt's).
#[derive(Clone)]
struct TurnInput {
    id: Memo<SharedString>,
    status: Memo<AgentTurnStatus>,
    /// This turn's own parts.
    top: Memo<Vec<AgentTurnPart>>,
    duration: Memo<Option<SharedString>>,
    started_at: Memo<Option<f64>>,
    steps: Memo<Option<AgentTurnSteps>>,
    connection: Memo<Option<AgentConnection>>,
    metrics: Memo<Option<SharedString>>,
    metrics_slot: Memo<bool>,
    load_steps: Rc<dyn Fn()>,
}

/// A segment of a turn: the work before the first steer, or after one.
#[derive(Debug, Clone, PartialEq)]
struct Group {
    id: SharedString,
    steer: Option<usize>,
    parts: Vec<AgentTurnPart>,
    duration: Option<SharedString>,
    started_at: Option<f64>,
}

fn turn_body(turn: Turn, input: TurnInput) -> AnyElement {
    let TurnInput {
        id,
        status,
        top,
        duration,
        started_at,
        ..
    } = input.clone();
    let groups = computed(move || {
        let id = id.get();
        let labels = turn.labels.get();
        top.with(|top| {
            let mut out = vec![Group {
                id: id.clone(),
                steer: None,
                parts: Vec::new(),
                duration: top
                    .iter()
                    .find(|p| p.kind_of == AgentPartType::Steer)
                    .and_then(|s| s.before.clone())
                    .or_else(|| duration.get()),
                started_at: started_at.get(),
            }];
            for (index, part) in top.iter().enumerate() {
                if part.kind_of == AgentPartType::Steer {
                    out.push(Group {
                        id: part.id.clone(),
                        steer: Some(index),
                        parts: Vec::new(),
                        duration: part.duration.clone(),
                        started_at: part.started_at,
                    });
                } else {
                    let mut p = part.clone();
                    if p.kind_of == AgentPartType::Superseded
                        && p.reason.is_none()
                        && !p.slot("reason")
                        && top
                            .get(index + 1)
                            .is_some_and(|n| n.kind_of == AgentPartType::Steer)
                    {
                        p.reason = Some(labels.cut_off_by_steer.clone());
                    }
                    out.last_mut().expect("a group").parts.push(p);
                }
            }
            out
        })
    });
    let count = computed(move || groups.with(Vec::len));
    let answered = computed(move || {
        top.with(|p| {
            p.last()
                .is_some_and(|l| l.kind_of == AgentPartType::Content)
        })
    });
    let input = Rc::new(input);
    view()
        .min_w_0()
        .gap_2()
        .child(each(
            move || groups.get(),
            |g: &Group| g.id.clone(),
            move |group, index| {
                let input = input.clone();
                let conn = input.connection;
                let steer = computed(move || {
                    group
                        .with(|g| g.steer)
                        .and_then(|i| top.with(|t| t.get(i).cloned()))
                });
                let last = computed(move || index.get() + 1 == count.get());
                let seg = SegmentInput {
                    id: computed(move || group.with(|g| g.id.clone())),
                    parts: computed(move || group.with(|g| g.parts.clone())),
                    status: computed(move || {
                        if last.get() {
                            status.get()
                        } else {
                            AgentTurnStatus::Done
                        }
                    }),
                    duration: computed(move || group.with(|g| g.duration.clone())),
                    started_at: computed(move || group.with(|g| g.started_at)),
                    connection: computed(move || if last.get() { conn.get() } else { None }),
                    steps: input.steps,
                    metrics: input.metrics,
                    metrics_slot: input.metrics_slot,
                    answered,
                    continued: computed(move || index.get() > 0),
                    load_steps: input.load_steps.clone(),
                };
                view()
                    .min_w_0()
                    .gap_2()
                    .child(when(
                        move || steer.with(Option::is_some),
                        move || steer_view(turn, steer),
                    ))
                    .child(segment(turn, seg))
            },
        ))
        .into_element()
}

struct SegmentInput {
    id: Memo<SharedString>,
    parts: Memo<Vec<AgentTurnPart>>,

    status: Memo<AgentTurnStatus>,
    duration: Memo<Option<SharedString>>,
    started_at: Memo<Option<f64>>,
    connection: Memo<Option<AgentConnection>>,
    steps: Memo<Option<AgentTurnSteps>>,
    metrics: Memo<Option<SharedString>>,
    metrics_slot: Memo<bool>,
    answered: Memo<bool>,
    continued: Memo<bool>,
    load_steps: Rc<dyn Fn()>,
}

/// What a segment knows of its parts' places: runs, explorations, merged
/// edits, by part id (structure only: a streamed text leaves it equal).
#[derive(Debug, Clone, PartialEq, Default)]
struct Shape {
    runs: Vec<Run>,
    run_of: HashMap<SharedString, usize>,
    looks: Vec<Exploration>,
    look_of: HashMap<SharedString, usize>,
    edits: Vec<EditGroup>,
    edit_of: HashMap<SharedString, usize>,
    ids: Vec<SharedString>,
    /// Each part's kind, state, kept, media flags.
    rows: Vec<RowShape>,
    last_work: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct RowShape {
    kind_of: AgentPartType,
    status: AgentPartStatus,
    keep: bool,
    media: bool,
    image: bool,
    agent_live: bool,
}

fn shape_of(parts: &[AgentTurnPart], nested: bool) -> Shape {
    let looks_all = turn_explorations(parts);
    let runs: Vec<Run> = turn_runs(parts)
        .into_iter()
        .filter(|run| {
            !turn_explorations(
                &run.parts
                    .iter()
                    .map(|&i| parts[i].clone())
                    .collect::<Vec<_>>(),
            )
            .iter()
            .any(|g| g.parts.len() == run.parts.len())
                && !run.parts.iter().any(|&i| {
                    let p = &parts[i];
                    p.is_tool()
                        && p.kind.as_deref() == Some("agent")
                        && matches!(
                            p.state(),
                            AgentPartStatus::Running | AgentPartStatus::Waiting
                        )
                })
        })
        .collect();
    let looks = if nested { Vec::new() } else { looks_all };
    let edits = if nested {
        Vec::new()
    } else {
        turn_edits(parts)
    };
    let mut s = Shape {
        ids: parts.iter().map(|p| p.id.clone()).collect(),
        rows: parts
            .iter()
            .map(|p| RowShape {
                kind_of: p.kind_of,
                status: p.state(),
                keep: keep_step(p),
                media: p.has_media(),
                image: p.has_media()
                    && p.media_layout == Some(crate::conversation::turn::AgentMediaLayout::Image),
                agent_live: false,
            })
            .collect(),
        last_work: parts
            .iter()
            .rposition(|p| !matches!(p.kind_of, AgentPartType::Content | AgentPartType::Event)),
        ..Default::default()
    };
    for (r, run) in runs.iter().enumerate() {
        for &i in &run.parts {
            s.run_of.insert(parts[i].id.clone(), r);
        }
    }
    for (g, look) in looks.iter().enumerate() {
        for &i in &look.parts {
            s.look_of.insert(parts[i].id.clone(), g);
        }
    }
    for (g, edit) in edits.iter().enumerate() {
        for &i in &edit.calls {
            s.edit_of.insert(parts[i].id.clone(), g);
        }
    }
    s.runs = runs;
    s.looks = looks;
    s.edits = edits;
    s
}

/// How a part's row sits in the segment.
#[derive(Debug, Clone, Copy, PartialEq)]
enum RowLook {
    Hidden,
    MediaSingle,
    MediaCard(f32),
    AdjacentEvent,
    Plain,
    Answer,
}

fn segment(turn: Turn, input: SegmentInput) -> AnyElement {
    let shared = turn.shared;
    let SegmentInput {
        id,
        parts,
        status,
        duration,
        started_at,
        connection,
        steps,
        metrics,
        metrics_slot,
        answered,
        continued,
        load_steps,
    } = input;
    let nested = turn.nested_details;
    let work_key = computed(move || {
        SharedString::from(format!(
            "{}:{}",
            id.get(),
            if continued.get() { "continued" } else { "work" }
        ))
    });
    let turn = Turn {
        touch: Some((
            work_key,
            computed(move || status.get() == AgentTurnStatus::Running),
        )),
        ..turn
    };
    let next_default = computed(move || {
        status.get() != AgentTurnStatus::Done
            || !answered.get()
            || steps.get() == Some(AgentTurnSteps::Error)
    });
    let initial_default = untracked(|| next_default.get());
    let default_open = computed(move || {
        let key = work_key.get();
        shared
            .defaults
            .with(|d| d.get(&key).copied())
            .unwrap_or(initial_default)
    });
    let open = computed(move || nested.get() || shared.fold(&work_key.get(), default_open.get()));
    // The work folds by itself as its answer comes; a fold the reader made stays.
    effect(move || {
        let next = next_default.get();
        let key = work_key.get();
        if next == default_open.get() {
            return;
        }
        untracked(|| {
            if open.get() == shared.fold(&key, next) {
                shared.defaults.update(|d| {
                    d.insert(key, next);
                });
            } else if shared.host.get() {
                if shared.pending.with(|p| p.get(&key) == Some(&next)) {
                    return;
                }
                shared.pending.update(|p| {
                    p.insert(key.clone(), next);
                });
                shared.emit(AgentTurnEvent::Fold(AgentFoldRequest {
                    key,
                    open: next,
                    auto: true,
                }));
            } else {
                shared.defaults.update(|d| {
                    d.insert(key, next);
                });
                shared.emit(AgentTurnEvent::AfterFold);
            }
        });
    });
    {
        let load = load_steps.clone();
        effect(move || {
            if open.get() && steps.get() == Some(AgentTurnSteps::Deferred) {
                untracked(|| load());
            }
        });
    }
    let shape = computed(move || parts.with(|p| shape_of(p, nested.get())));
    let now = signal(nsh_core::time::unix_ms());
    effect(move || {
        if status.get() != AgentTurnStatus::Running
            || started_at.get().is_none()
            || connection.with(Option::is_some)
        {
            return;
        }
        let timer = set_interval(Duration::from_secs(1), move || {
            now.set(nsh_core::time::unix_ms())
        });
        cleanup(move || timer.cancel());
    });
    let thought_only = computed(move || {
        !continued.get()
            && steps.get().is_none()
            && status.get() == AgentTurnStatus::Done
            && shape.with(|s| {
                s.last_work.is_some_and(|l| {
                    s.rows[..=l].iter().all(|r| {
                        matches!(r.kind_of, AgentPartType::Reasoning | AgentPartType::Content)
                    })
                })
            })
    });
    let time = computed(move || {
        if status.get() == AgentTurnStatus::Running
            && let Some(start) = started_at.get()
        {
            let secs = ((now.get() - start) / 1000.0).floor().max(0.0);
            Some((turn.labels.get().elapsed)(secs))
        } else {
            duration.get()
        }
    });
    let title = computed(move || {
        let l = turn.labels.get();
        match status.get() {
            AgentTurnStatus::Running => {
                let mut s = l.working.to_string();
                if let Some(t) = time.get().filter(|t| !t.is_empty()) {
                    s.push_str(" · ");
                    s.push_str(&t);
                }
                SharedString::from(s)
            }
            AgentTurnStatus::Error => (l.failed)(time.get()),
            AgentTurnStatus::Stopped => (l.stopped)(time.get()),
            AgentTurnStatus::Done => (l.worked)(time.get()),
        }
    });
    let failures = computed(move || {
        let un = turn.unresolved.get();
        shape.with(|s| s.ids.iter().filter(|i| un.contains(*i)).count())
    });
    let header = computed(move || {
        !thought_only.get()
            && !nested.get()
            && (shape.with(|s| s.last_work.is_some())
                || steps.get().is_some()
                || (status.get() == AgentTurnStatus::Running
                    && (continued.get() || parts.with(|p| !p.is_empty()))))
    });
    let closed_failures = computed(move || {
        let n = failures.get();
        (!open.get() && n > 0).then(|| (turn.labels.get().failures)(n as f64))
    });
    let active = computed(move || {
        (status.get() == AgentTurnStatus::Running).then(|| turn.labels.get().working)
    });
    let row = SegRow {
        turn,
        parts,
        shape,
        open,
        thought_only,
        nested,
        failures_in: computed(move || turn.unresolved.get()),
        width: signal(0.0),
    };
    let row = Rc::new(row);
    let pending = computed(move || {
        status.get() == AgentTurnStatus::Running
            && connection.with(Option::is_none)
            && !parts.with(|p| {
                p.iter().any(|q| {
                    q.kind_of == AgentPartType::Content
                        || (matches!(q.kind_of, AgentPartType::Tool | AgentPartType::Reasoning)
                            && q.state() == AgentPartStatus::Running)
                        || (q.is_tool() && q.state() == AgentPartStatus::Waiting)
                })
            })
    });
    let first_pending =
        computed(move || parts.with(Vec::is_empty) && !continued.get() && steps.get().is_none());
    let loading = computed(move || open.get() && steps.get() == Some(AgentTurnSteps::Loading));
    let failed = computed(move || open.get() && steps.get() == Some(AgentTurnSteps::Error));
    view()
        .min_w_0()
        .gap_2()
        .child(when(header, move || {
            let key = work_key.get_untracked();
            view()
                .test_id(&format!("{key}:header"))
                .flex_row()
                .items_center()
                .justify_between()
                .child(fold_summary(
                    move || work_key.get(),
                    move || title.get(),
                    Some(active),
                    Some(closed_failures),
                    None,
                    move || open.get(),
                    move || turn.toggle(work_key.get_untracked(), !open.get_untracked()),
                ))
                .child(when(
                    move || closed_failures.with(Option::is_some),
                    move || {
                        txt(
                            move || closed_failures.get().unwrap_or_default(),
                            TextSize::Sm2,
                            TextTone::Muted,
                            TextWeight::Medium,
                        )
                        .test_id(&format!("{}:failures", work_key.get_untracked()))
                    },
                ))
        }))
        .child(when(
            move || connection.with(Option::is_some),
            move || {
                let words = computed(move || {
                    let l = turn.labels.get();
                    match connection.get() {
                        Some(c) if !c.offline => {
                            (l.reconnecting)(c.attempt.unwrap_or(1.0), c.attempts)
                        }
                        _ => l.offline,
                    }
                });
                let running = move || connection.with(|c| c.as_ref().is_some_and(|c| !c.offline));
                view()
                    .role(AccessibilityRole::Group)
                    .optional_label(move || Some(words.get()))
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_h_8()
                    .child(icon(|| IconName::Wifi01, 16.0, None))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .min_w_0()
                            .accessibility_state(busy_state(running))
                            .child(crate::shimmer::shimmer(
                                running,
                                14.0,
                                txt(
                                    move || words.get(),
                                    TextSize::Sm,
                                    TextTone::Muted,
                                    TextWeight::Normal,
                                ),
                            )),
                    )
            },
        ))
        .child(when(loading, move || {
            let key = id.get_untracked();
            view()
                .role(AccessibilityRole::Group)
                .optional_label(move || Some(turn.labels.get().loading_steps))
                .accessibility_live_region(|| LiveRegion::Polite)
                .accessibility_state(busy_state(|| true))
                .child(skeleton_lines(&format!("{key}:loading")))
        }))
        .child(when(failed, {
            let load = load_steps.clone();
            move || {
                let load = load.clone();
                view()
                    .role(AccessibilityRole::Alert)
                    .child(txt(
                        move || turn.labels.get().steps_failed,
                        TextSize::Sm,
                        TextTone::Default,
                        TextWeight::Normal,
                    ))
                    .child(
                        crate::ui::button::button()
                            .variant(ButtonVariant::Ghost)
                            .on_press(move || load())
                            .child(text(move || turn.labels.get().retry)),
                    )
            }
        }))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_y_3()
                .style_when(move || parts.with(Vec::is_empty), |s| s.hidden())
                .style_when(
                    move || {
                        let ids = shape.with(|s| s.ids.clone());
                        shared.cards.with(|c| ids.iter().any(|i| c.contains_key(i)))
                    },
                    |s| s.gap_x_4(),
                )
                .on_layout({
                    let w = row.width;
                    move |b: &Bounds<Points>| {
                        let width = b.size.width.0;
                        if w.get_untracked() != width {
                            w.set(width);
                            if shape.with_untracked(|s| s.rows.iter().any(|r| r.media)) {
                                shared.emit(AgentTurnEvent::MediaColumn(width as f64));
                            }
                        }
                    }
                })
                .child(each(
                    move || shape.with(|s| s.ids.clone()),
                    |id: &SharedString| id.clone(),
                    {
                        let row = row.clone();
                        move |id, index| part_row(row.clone(), id.get_untracked(), index)
                    },
                )),
        )
        .child(when(pending, move || {
            when(first_pending, move || {
                view()
                    .test_id(&format!("{}:pending", work_key.get_untracked()))
                    .accessibility_state(busy_state(|| true))
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .h_7()
                    .child(
                        view()
                            .w_4()
                            .items_center()
                            .justify_center()
                            .child(spinner(14.0)),
                    )
                    .child(working_text(
                        move || turn.labels.get().working,
                        move || title.get(),
                        None,
                    ))
            })
            .otherwise(move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_h_8()
                    .child(spinner(16.0))
                    .child(
                        when(metrics_slot, move || {
                            shared.slot(
                                SharedString::from(format!("{}", id.get_untracked())),
                                "metrics",
                            )
                        })
                        .otherwise(move || {
                            txt(
                                move || metrics.get().unwrap_or_default(),
                                TextSize::Sm,
                                TextTone::Muted,
                                TextWeight::Normal,
                            )
                        }),
                    )
            })
        }))
        .into_element()
}

/// The TSX library's `SkeletonLines` (size sm): three bars on 20pt lines.
fn skeleton_lines(test_id: &str) -> AnyElement {
    let mut v = view().accessible(false).accessibility_elements_hidden(true);
    for (i, w) in [0.8f32, 0.6, 2.0 / 3.0].into_iter().enumerate() {
        v = v.child(
            view()
                .test_id(&format!("{test_id}:line:{i}"))
                .justify_center()
                .h(px(number::leading_sm()))
                .child(
                    view()
                        .h(px(10.0))
                        .w(relative(w))
                        .rounded_full()
                        .animate_pulse()
                        .style_with(|s| s.bg(color::muted())),
                ),
        );
    }
    v.test_id(test_id).into_element()
}

/// What a segment's rows share.
struct SegRow {
    turn: Turn,
    parts: Memo<Vec<AgentTurnPart>>,
    shape: Memo<Shape>,
    open: Memo<bool>,
    thought_only: Memo<bool>,
    nested: Memo<bool>,
    failures_in: Memo<HashSet<SharedString>>,
    width: Signal<f32>,
}

fn part_row(row: Rc<SegRow>, id: SharedString, index: ReadSignal<usize>) -> AnyElement {
    let SegRow {
        turn,
        parts,
        shape,
        open,
        thought_only,
        nested,
        failures_in,
        width,
    } = *row;
    let shared = turn.shared;
    // The row's part: woken only when it changes.
    let part = {
        let id = id.clone();
        computed(move || {
            let i = index.get();
            parts.with(|p| {
                p.get(i)
                    .filter(|q| q.id == id)
                    .or_else(|| p.iter().find(|q| q.id == id))
                    .cloned()
                    .unwrap_or_default()
            })
        })
    };
    let run = {
        let id = id.clone();
        computed(move || shape.with(|s| s.run_of.get(&id).map(|&r| s.runs[r].clone())))
    };
    let look = {
        let id = id.clone();
        computed(move || shape.with(|s| s.look_of.get(&id).map(|&g| s.looks[g].clone())))
    };
    let edit = {
        let id = id.clone();
        computed(move || shape.with(|s| s.edit_of.get(&id).map(|&g| s.edits[g].clone())))
    };
    let me = {
        let id = id.clone();
        computed(move || {
            let i = index.get();
            shape.with(|s| {
                s.rows
                    .get(i)
                    .cloned()
                    .filter(|_| s.ids.get(i) == Some(&id))
                    .unwrap_or_default()
            })
        })
    };
    let first_of_run = {
        let id = id.clone();
        computed(move || {
            run.with(|r| {
                r.as_ref().is_some_and(|r| {
                    r.parts
                        .first()
                        .is_some_and(|&i| parts.with(|p| p.get(i).is_some_and(|q| q.id == id)))
                })
            })
        })
    };
    let run_fold = computed(move || run.with(|r| r.as_ref().map(|r| r.key.clone())));
    let run_open = computed(move || run_fold.get().is_some_and(|k| shared.fold(&k, false)));
    let hidden_in_run = computed(move || {
        !thought_only.get()
            && !nested.get()
            && run.with(|r| r.as_ref().is_some_and(|r| r.parts.len() > 1))
            && !run_open.get()
            && (open.get() || !me.with(|m| m.keep))
    });
    let look_closed = computed(move || {
        look.with(|l| l.as_ref().map(|l| l.key.clone()))
            .is_some_and(|k| !shared.fold(&k, false))
    });
    let first_of_look = {
        let id = id.clone();
        computed(move || {
            look.with(|l| {
                l.as_ref().is_some_and(|l| {
                    l.parts
                        .first()
                        .is_some_and(|&i| parts.with(|p| p.get(i).is_some_and(|q| q.id == id)))
                })
            })
        })
    };
    let merged_away = {
        let id = id.clone();
        computed(move || edit.with(|e| e.as_ref().is_some_and(|e| e.key != id)))
    };
    let last_work = computed(move || shape.with(|s| s.last_work));
    let is_tool = computed(move || me.with(|m| m.kind_of == AgentPartType::Tool));
    let media = computed(move || me.with(|m| m.media));
    let card_id = id.clone();
    let look_row = computed(move || {
        let i = index.get();
        let m = me.get();
        let prev = shape.with(|s| {
            i.checked_sub(1)
                .and_then(|j| s.rows.get(j))
                .map(|r| r.kind_of)
        });
        if merged_away.get() {
            return RowLook::Hidden;
        }
        if open.get()
            && ((hidden_in_run.get()
                && (m.kind_of == AgentPartType::Tool || !m.keep)
                && !first_of_run.get())
                || (look_closed.get() && !first_of_look.get()))
            && !m.media
        {
            return RowLook::Hidden;
        }
        if last_work.get().is_some_and(|l| i <= l)
            && !open.get()
            && !thought_only.get()
            && !m.keep
            && !m.media
        {
            return RowLook::Hidden;
        }
        if !open.get() && m.image {
            return RowLook::MediaSingle;
        }
        if (!open.get() || hidden_in_run.get())
            && let Some(w) = shared.cards.with(|c| c.get(&card_id).copied())
        {
            return RowLook::MediaCard(w);
        }
        if m.kind_of == AgentPartType::Event && prev == Some(AgentPartType::Event) {
            return RowLook::AdjacentEvent;
        }
        if m.kind_of == AgentPartType::Content && i > 0 && prev != Some(AgentPartType::Content) {
            return RowLook::Plain;
        }
        RowLook::Answer
    });
    let folded = computed(move || {
        let i = index.get();
        let m = me.get();
        (last_work.get().is_some_and(|l| i <= l) && !open.get() && !thought_only.get() && !m.keep)
            || hidden_in_run.get()
            || look_closed.get()
    });
    let node = element_ref();
    shared.nodes.with(|n| {
        n.insert(id.clone(), node);
    });
    {
        let id = id.clone();
        // The turn's shared state may go first (the whole list unmounted).
        cleanup(move || {
            shared.nodes.try_with(|n| {
                if n.get(&id) == Some(&node) {
                    n.remove(&id);
                }
            });
        });
    }
    // The run's line, on its first step while the work is open.
    let run_line = computed(move || {
        !thought_only.get()
            && !nested.get()
            && open.get()
            && first_of_run.get()
            && run.with(|r| {
                r.as_ref().is_some_and(|r| {
                    r.parts.len() > 1 && shape.with(|s| r.parts.iter().any(|&i| !s.rows[i].keep))
                })
            })
    });
    let live = computed(move || {
        run.with(|r| {
            r.as_ref().and_then(|r| {
                parts.with(|p| {
                    r.parts
                        .iter()
                        .rev()
                        .map(|&i| &p[i])
                        .find(|q| {
                            q.is_tool()
                                && matches!(
                                    q.state(),
                                    AgentPartStatus::Running | AgentPartStatus::Waiting
                                )
                        })
                        .cloned()
                })
            })
        })
    });
    let run_title = computed(move || {
        let labels = turn.labels.get();
        let un = failures_in.get();
        let Some(r) = run.get() else {
            return SharedString::default();
        };
        let n = parts.with(|p| r.parts.iter().filter(|&&i| un.contains(&p[i].id)).count());
        let fail = (n > 0).then(|| (labels.failures)(n as f64));
        let live = live.get();
        let closed = !run_open.get();
        let base = match (&live, closed) {
            (Some(l), true) => tool_title(l, &labels, turn.ended.get()),
            _ => {
                let kinds = shared.kinds.get();
                parts.with(|p| {
                    let steps: Vec<&AgentTurnPart> = r
                        .parts
                        .iter()
                        .map(|&i| &p[i])
                        .filter(|q| live.as_ref().is_none_or(|l| l.id != q.id))
                        .collect();
                    summarize_run(&steps, &labels, &kinds)
                })
            }
        };
        match fail {
            Some(f) => format!("{base} · {f}").into(),
            None => base,
        }
    });
    let look_line = computed(move || open.get() && !hidden_in_run.get() && first_of_look.get());
    let displayed = {
        computed(move || {
            let p = part.get();
            let Some(group) = edit.get().filter(|g| g.key == p.id) else {
                return p;
            };
            let labels = turn.labels.get();
            parts.with(|all| {
                let calls: Vec<&AgentTurnPart> = group.calls.iter().map(|&i| &all[i]).collect();
                let added: f64 = calls.iter().map(|c| c.added.unwrap_or(0.0)).sum();
                let removed: f64 = calls.iter().map(|c| c.removed.unwrap_or(0.0)).sum();
                let name = group
                    .path
                    .rsplit('/')
                    .next()
                    .unwrap_or(&group.path)
                    .to_string();
                AgentTurnPart {
                    kind: Some("edit".into()),
                    path: Some(group.path.clone()),
                    title: Some(
                        format!(
                            "{} {name}",
                            (labels.verb)(
                                ToolKind::Edit,
                                crate::conversation::turn::StepState::Done
                            )
                        )
                        .into(),
                    ),
                    status: Some(
                        if calls.iter().any(|c| c.state() == AgentPartStatus::Error) {
                            AgentPartStatus::Error
                        } else {
                            AgentPartStatus::Done
                        },
                    ),
                    outcome: Some(
                        format!(
                            "{} · {}",
                            (labels.edits)(calls.len() as f64),
                            (labels.changes)(added, removed)
                        )
                        .into(),
                    ),
                    diff: None,
                    diff_files: Some(merged_edit_diff(all, &group)),
                    command: None,
                    output: None,
                    slots: calls[0]
                        .slots
                        .iter()
                        .filter(|s| !matches!(s.as_ref(), "title" | "outcome"))
                        .cloned()
                        .collect(),
                    ..calls[0].clone()
                }
            })
        })
    };
    let run_icon = computed(move || !run_open.get() && live.with(Option::is_some));
    view()
        .element_ref(&node)
        .test_id(&format!("{id}:part"))
        .style_with(move |s| match look_row.get() {
            RowLook::Hidden => s.hidden(),
            RowLook::MediaSingle => s.w(px((width.get() / 6.0).floor())),
            RowLook::MediaCard(w) => s.min_w_0().gap_3().w(px(w)),
            RowLook::AdjacentEvent => s.min_w_0().w_full().mt(px(-8.0)),
            RowLook::Plain => s.min_w_0().w_full(),
            RowLook::Answer => s.min_w_0().w_full().gap_3(),
        })
        .child(when(run_line, move || {
            let key = move || run_fold.get().unwrap_or_default();
            fold_summary(
                key,
                move || run_title.get(),
                None,
                None,
                Some(
                    when(run_icon, move || {
                        when(
                            move || {
                                !turn.stalled.get()
                                    && live.with(|l| {
                                        l.as_ref()
                                            .is_some_and(|l| l.state() == AgentPartStatus::Running)
                                    })
                            },
                            || spinner(14.0),
                        )
                        .otherwise(move || {
                            let lp = computed(move || live.get().unwrap_or_default());
                            call_icon(shared, lp)
                        })
                    })
                    .into_element(),
                ),
                move || run_open.get(),
                move || turn.toggle(key(), !run_open.get_untracked()),
            )
        }))
        .child(when(look_line, move || {
            let key = computed(move || {
                look.with(|l| l.as_ref().map(|l| l.key.clone()).unwrap_or_default())
            });
            fold_summary(
                move || key.get(),
                move || {
                    let labels = turn.labels.get();
                    look.with(|l| {
                        l.as_ref()
                            .map(|l| (labels.looked)(l.count))
                            .unwrap_or_default()
                    })
                },
                None,
                None,
                Some(
                    view()
                        .w_4()
                        .items_center()
                        .child(icon(|| IconName::BookOpen01, 14.0, None))
                        .into_element(),
                ),
                move || !look_closed.get(),
                move || turn.toggle(key.get_untracked(), look_closed.get_untracked()),
            )
        }))
        .child(
            view()
                .style_with(move |s| {
                    if (hidden_in_run.get()
                        && (is_tool.get() || !me.with(|m| m.keep))
                        && !media.get())
                        || look_closed.get()
                    {
                        s.hidden()
                    } else if look.with(Option::is_some) {
                        s.pl_6()
                    } else {
                        s
                    }
                })
                .child(part_view(turn, displayed, folded)),
        )
        .into_element()
}

/// A part, as its type shows it.
fn part_view(turn: Turn, part: Memo<AgentTurnPart>, folded: Memo<bool>) -> AnyElement {
    let kind = untracked(|| part.with(|p| p.kind_of));
    let shared = turn.shared;
    match kind {
        AgentPartType::Content => view()
            .style_with(move |s| {
                if turn.ended.get() {
                    s.text_color(color::muted_foreground())
                } else {
                    s
                }
            })
            .child(
                when(
                    move || part.with(|p| p.slot("content")),
                    move || shared.slot(part.with_untracked(|p| p.id.clone()), "content"),
                )
                .otherwise(move || {
                    txt(
                        move || part.with(|p| p.text.clone().unwrap_or_default()),
                        TextSize::Base,
                        TextTone::Default,
                        TextWeight::Normal,
                    )
                }),
            )
            .into_element(),
        AgentPartType::Tool => tool_call(turn, part, folded),
        AgentPartType::Reasoning => reasoning(turn, part),
        AgentPartType::Event => event_view(turn, part),
        AgentPartType::Decision => decision(turn, part),
        AgentPartType::Superseded => superseded(turn, part),
        AgentPartType::Steer => view().into_element(),
    }
}

fn text_or_slot(
    shared: Shared,
    part: Memo<AgentTurnPart>,
    field: &'static str,
    text_of: impl Fn(&AgentTurnPart) -> Option<SharedString> + Copy + 'static,
    size: TextSize,
    tone: TextTone,
) -> AnyElement {
    when(
        move || part.with(|p| p.slot(field)),
        move || shared.slot(part.with_untracked(|p| p.id.clone()), field),
    )
    .otherwise(move || {
        when(
            move || part.with(|p| text_of(p).is_some()),
            move || {
                txt(
                    move || part.with(|p| text_of(p).unwrap_or_default()),
                    size,
                    tone,
                    TextWeight::Normal,
                )
            },
        )
    })
    .into_element()
}

fn reasoning(turn: Turn, part: Memo<AgentTurnPart>) -> AnyElement {
    let id = part.with_untracked(|p| p.id.clone());
    let running = computed(move || part.with(|p| p.state() == AgentPartStatus::Running));
    let title = computed(move || {
        let l = turn.labels.get();
        if running.get() && !turn.ended.get() {
            let line = part.with(|p| thought_line(p.text.as_deref().unwrap_or("")));
            if line.is_empty() {
                l.thinking
            } else {
                line.into()
            }
        } else {
            (l.thought)(part.with(|p| p.duration.clone()))
        }
    });
    let paragraphs = computed(move || {
        part.with(|p| {
            let t = p.text.as_deref().unwrap_or("").trim().to_string();
            static SPLIT: std::sync::LazyLock<regex::Regex> =
                std::sync::LazyLock::new(|| regex::Regex::new(r"\n\s*\n").unwrap());
            SPLIT
                .split(&t)
                .map(|s| SharedString::from(s.to_string()))
                .collect::<Vec<_>>()
        })
    });
    let body_id = id.clone();
    disclosure(
        turn,
        Disclosure {
            test_id: Some(id),
            title: txt(
                move || title.get(),
                TextSize::Sm2,
                TextTone::Muted,
                TextWeight::Normal,
            )
            .into_element(),
            icon: when(
                move || running.get() && !turn.stalled.get() && !turn.ended.get(),
                || spinner(14.0),
            )
            .otherwise(|| icon(|| IconName::AiBrain01, 16.0, None))
            .into_element(),
            meta: None,
            detail: Some(Rc::new(move || {
                view()
                    .test_id(&format!("{body_id}:body"))
                    .relative()
                    .ml(px(-16.0))
                    .pl_4()
                    .gap_2()
                    .child(
                        view()
                            .test_id(&format!("{body_id}:rule"))
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(1.0))
                            .style_with(|s| s.bg(color::border())),
                    )
                    .child(each(
                        move || paragraphs.get().into_iter().enumerate().collect::<Vec<_>>(),
                        |(i, _): &(usize, SharedString)| *i,
                        |p, _| {
                            txt(
                                move || p.with(|(_, t)| t.clone()),
                                TextSize::Sm2,
                                TextTone::Default,
                                TextWeight::Normal,
                            )
                        },
                    ))
                    .into_element()
            })),
            can_open: computed(|| true),
            progress: None,
            duration: None,
            description: None,
            tool: false,
        },
    )
}

fn decision(turn: Turn, part: Memo<AgentTurnPart>) -> AnyElement {
    let shared = turn.shared;
    let has_details = computed(move || part.with(|p| p.slot("details")));
    disclosure(
        turn,
        Disclosure {
            test_id: None,
            title: text_or_slot(
                shared,
                part,
                "title",
                |p| p.title.clone(),
                TextSize::Sm2,
                TextTone::Muted,
            ),
            icon: when(
                move || part.with(|p| p.slot("icon")),
                move || shared.slot(part.with_untracked(|p| p.id.clone()), "icon"),
            )
            .into_element(),
            meta: Some(text_or_slot(
                shared,
                part,
                "meta",
                |p| p.meta.clone(),
                TextSize::Xs,
                TextTone::Subtle,
            )),
            detail: Some(Rc::new(move || {
                shared.slot(part.with_untracked(|p| p.id.clone()), "details")
            })),
            can_open: has_details,
            progress: None,
            duration: None,
            description: None,
            tool: false,
        },
    )
}

fn superseded(turn: Turn, part: Memo<AgentTurnPart>) -> AnyElement {
    let shared = turn.shared;
    let id = part.with_untracked(|p| p.id.clone());
    let requested = stored(false);
    let detail_id = id.clone();
    disclosure(
        turn,
        Disclosure {
            test_id: Some(id),
            title: txt(
                move || turn.labels.get().superseded,
                TextSize::Sm2,
                TextTone::Muted,
                TextWeight::Normal,
            )
            .into_element(),
            icon: view().into_element(),
            meta: Some(text_or_slot(
                shared,
                part,
                "reason",
                |p| p.reason.clone(),
                TextSize::Xs,
                TextTone::Subtle,
            )),
            detail: Some(Rc::new(move || {
                let id = detail_id.clone();
                let all = attempt_parts(turn, id.clone());
                let steps = computed(move || part.with(|p| p.steps));
                let work = SharedString::from(format!("{id}:work"));
                if !shared.folds.with_untracked(|f| f.contains_key(&work)) {
                    shared.folds.update(|f| {
                        f.insert(work.clone(), true);
                    });
                }
                let load_id = id.clone();
                let load: Rc<dyn Fn()> = Rc::new(move || {
                    if part.with_untracked(|p| p.steps) == Some(AgentTurnSteps::Deferred)
                        && requested.get()
                    {
                        return;
                    }
                    requested.replace(true);
                    shared.emit(AgentTurnEvent::AttemptLoadSteps(load_id.clone()));
                });
                let inner = Turn {
                    shared,
                    labels: turn.labels,
                    output_tone: turn.output_tone,
                    stalled: computed(|| false),
                    ended: computed(|| false),
                    can_expand: computed(|| false),
                    unresolved: computed(move || all.with(|p| unresolved_failures(p))),
                    nested_details: computed(|| false),
                    all,
                    touch: None,
                };
                let tid = id.clone();
                view()
                    .test_id(&format!("{tid}:turn"))
                    .min_w_0()
                    .gap_2()
                    .child(turn_body(
                        inner,
                        TurnInput {
                            id: computed(move || id.clone()),
                            status: computed(|| AgentTurnStatus::Done),
                            top: computed(move || {
                                all.with(|p| {
                                    p.iter().filter(|q| q.attempt.is_none()).cloned().collect()
                                })
                            }),
                            duration: computed(|| None),
                            started_at: computed(|| None),
                            steps,
                            connection: computed(|| None),
                            metrics: computed(|| None),
                            metrics_slot: computed(|| false),
                            load_steps: load,
                        },
                    ))
                    .into_element()
            })),
            can_open: computed(|| true),
            progress: None,
            duration: None,
            description: None,
            tool: false,
        },
    )
}

/// An attempt's parts, from the turn's: its own (each names it in
/// `attempt`) at its top, and the parts of the attempts below them (an
/// attempt within an attempt), which still name theirs.
fn attempt_parts(turn: Turn, id: SharedString) -> Memo<Vec<AgentTurnPart>> {
    let all = turn.all;
    computed(move || {
        all.with(|p| {
            // The attempts below this one: those its parts (or theirs) hold.
            let mut below: Vec<&SharedString> = vec![&id];
            let mut at = 0;
            while at < below.len() {
                let of = below[at].clone();
                for q in p.iter().filter(|q| q.attempt.as_ref() == Some(&of)) {
                    if q.kind_of == AgentPartType::Superseded {
                        below.push(&q.id);
                    }
                }
                at += 1;
            }
            p.iter()
                .filter(|q| q.attempt.as_ref().is_some_and(|a| below.contains(&a)))
                .cloned()
                .map(|mut q| {
                    if q.attempt.as_ref() == Some(&id) {
                        q.attempt = None;
                    }
                    q
                })
                .collect()
        })
    })
}

fn event_view(turn: Turn, part: Memo<AgentTurnPart>) -> AnyElement {
    let shared = turn.shared;
    let id = part.with_untracked(|p| p.id.clone());
    let mut line = crate::components::agent_event::agent_event()
        .fold_key(Some(format!("{id}:event").into()))
        .on_open_change(move |_: &bool| turn.touch())
        .find_id(move || Some(part.with(|p| p.id.clone())))
        .details_text(move || part.with(|p| p.text.clone()))
        .kind(move || {
            part.with(|p| match p.kind.as_deref() {
                Some("monitor") => Some(AgentEventKind::Monitor),
                Some("task") => Some(AgentEventKind::Task),
                Some("wake") => Some(AgentEventKind::Wake),
                _ => None,
            })
        })
        .source(move || part.with(|p| p.source.clone()))
        .title(move || part.with(|p| p.title.clone().unwrap_or_default()))
        .time(move || part.with(|p| p.time.clone()))
        .meta(move || part.with(|p| p.meta.clone()))
        .status(move || match part.with(|p| p.state()) {
            AgentPartStatus::Failed | AgentPartStatus::Error => AgentEventStatus::Failed,
            AgentPartStatus::Stopped => AgentEventStatus::Stopped,
            _ => AgentEventStatus::Done,
        })
        .labels(move || part.with(|p| p.event_labels.clone()).unwrap_or_default());
    if part.with_untracked(|p| p.slot("details")) {
        line = line.child(shared.slot(id.clone(), "details"));
    }
    if part.with_untracked(|p| p.slot("icon")) {
        line = line.icon_slot(shared.slot(id.clone(), "icon"));
    }
    if part.with_untracked(|p| p.slot("source")) {
        line = line.source_slot(shared.slot(id.clone(), "source"));
    }
    if part.with_untracked(|p| p.slot("title")) {
        line = line.title_slot(shared.slot(id.clone(), "title"));
    }
    if part.with_untracked(|p| p.slot("time")) {
        line = line.time_slot(shared.slot(id.clone(), "time"));
    }
    if part.with_untracked(|p| p.slot("meta")) {
        line = line.meta_slot(shared.slot(id, "meta"));
    }
    line.into_element()
}

fn tool_call(turn: Turn, part: Memo<AgentTurnPart>, folded: Memo<bool>) -> AnyElement {
    let shared = turn.shared;
    let id = part.with_untracked(|p| p.id.clone());
    let running = computed(move || {
        part.with(|p| p.state() == AgentPartStatus::Running)
            && !turn.stalled.get()
            && !turn.ended.get()
    });
    let title =
        computed(move || part.with(|p| tool_title(p, &turn.labels.get(), turn.ended.get())));
    let meta_text = computed(move || {
        let l = turn.labels.get();
        part.with(|p| {
            if let Some(o) = &p.outcome {
                return Some(o.clone());
            }
            if p.state() == AgentPartStatus::Waiting {
                Some(l.waiting.clone())
            } else if let Some(code) = p.exit_code.filter(|c| *c != 0.0) {
                Some((l.exit)(code))
            } else if p.state() == AgentPartStatus::Error {
                Some(l.error.clone())
            } else {
                p.added.map(|a| (l.changes)(a, p.removed.unwrap_or(0.0)))
            }
        })
    });
    let has_detail = computed(move || {
        part.with(|p| {
            p.slot("details")
                || p.command.is_some()
                || p.output.is_some()
                || p.diff.is_some()
                || p.diff_files.is_some()
                || p.output_loading
        }) || turn.can_expand.get()
    });
    let detail_id = id.clone();
    let line = move || {
        let detail_id = detail_id.clone();
        disclosure(
            turn,
            Disclosure {
                test_id: Some(part.with_untracked(|p| p.id.clone())),
                title: when(
                    move || part.with(|p| p.slot("title")),
                    move || shared.slot(part.with_untracked(|p| p.id.clone()), "title"),
                )
                .otherwise(move || {
                    txt(
                        move || title.get(),
                        if phone() { TextSize::Md } else { TextSize::Sm2 },
                        TextTone::Muted,
                        TextWeight::Normal,
                    )
                })
                .into_element(),
                icon: when(running, || spinner(14.0))
                    .otherwise(move || call_icon(shared, part))
                    .into_element(),
                meta: Some(
                    when(
                        move || part.with(|p| p.slot("outcome")),
                        move || shared.slot(part.with_untracked(|p| p.id.clone()), "outcome"),
                    )
                    .otherwise(move || {
                        txt(
                            move || meta_text.get().unwrap_or_default(),
                            TextSize::Xs,
                            TextTone::Subtle,
                            TextWeight::Normal,
                        )
                    })
                    .into_element(),
                ),
                detail: Some(Rc::new(move || {
                    let id = detail_id.clone();
                    when(
                        move || part.with(|p| p.slot("details")),
                        move || shared.slot(part.with_untracked(|p| p.id.clone()), "details"),
                    )
                    .otherwise(move || call_details(turn, part, id.clone()))
                    .into_element()
                })),
                can_open: has_detail,
                progress: Some((
                    computed(move || part.with(|p| p.progress.is_some() || p.slot("progress"))),
                    text_or_slot(
                        shared,
                        part,
                        "progress",
                        |p| p.progress.clone(),
                        TextSize::Sm,
                        TextTone::Muted,
                    ),
                    running,
                )),
                duration: Some(computed(move || part.with(|p| p.duration.clone()))),
                description: Some(computed(move || part.with(|p| p.progress.clone()))),
                tool: true,
            },
        )
    };
    view()
        .gap_1()
        .child(when(move || !folded.get(), line))
        .child(when(
            move || part.with(|p| p.slot("media")),
            move || shared.slot(part.with_untracked(|p| p.id.clone()), "media"),
        ))
        .into_element()
}

/// A call's details: its command and output in a well, its diff, the
/// app's view.
fn call_details(turn: Turn, part: Memo<AgentTurnPart>, id: SharedString) -> AnyElement {
    let expanded = signal(false);
    let has_command = computed(move || part.with(|p| p.command.is_some()));
    let lines = computed(move || {
        part.with(|p| {
            let o = p.output.as_deref().unwrap_or("");
            let o = o.strip_suffix('\n').unwrap_or(o);
            o.split('\n')
                .map(|l| SharedString::from(l.to_string()))
                .collect::<Vec<_>>()
        })
    });
    let shown = computed(move || {
        let all = lines.get();
        if expanded.get() {
            part.with(|p| {
                p.output
                    .as_deref()
                    .unwrap_or("")
                    .split('\n')
                    .enumerate()
                    .map(|(i, l)| (i, SharedString::from(l.to_string())))
                    .collect::<Vec<_>>()
            })
        } else {
            let start = all.len().saturating_sub(4);
            all[start..]
                .iter()
                .enumerate()
                .map(|(i, l)| (start + i, l.clone()))
                .collect::<Vec<_>>()
        }
    });
    let kind = computed(move || part.with(tool_kind));
    let described = computed(move || part.with(|p| p.description.is_some()));
    let cid = id.clone();
    let oid = id.clone();
    let did = id.clone();
    view()
        .style_with(move |s| {
            if has_command.get() {
                s.gap_0()
                    .border_1()
                    .rounded(px(number::radius_md()))
                    .overflow_hidden()
                    .style_with(|s| s.border_color(color::border()).bg(color::sidebar()))
                    .dark(|s| s.bg(AdaptiveColor::TRANSPARENT))
            } else {
                s.gap_1()
            }
        })
        .child(when(has_command, move || {
            let cid = cid.clone();
            view().test_id(&format!("{cid}:command")).child(
                view()
                    .test_id(&format!("{cid}:command-header"))
                    .h_8()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .border_b(px(1.0))
                    .style_with(|s| s.border_color(color::border()))
                    .child(icon(|| IconName::CommandLine, 12.0, Some(IconTone::Subtle)))
                    .child({
                        let t = txt(
                            move || part.with(|p| p.command.clone().unwrap_or_default()),
                            TextSize::Xs,
                            TextTone::Subtle,
                            TextWeight::Normal,
                        )
                        .flex_1()
                        .min_w_0();
                        t.style_with(move |s| {
                            if kind.get() != ToolKind::Command || described.get() {
                                s.font_family(crate::ui::text::mono_family())
                            } else {
                                s
                            }
                        })
                    })
                    .child(
                        crate::components::copy_button::copy_button()
                            .value(move || part.with(|p| p.command.clone().unwrap_or_default()))
                            .size(ButtonSize::IconXs)
                            .labels(move || {
                                let l = turn.labels.get();
                                crate::components::copy_button::CopyButtonLabels {
                                    copy: l.copy,
                                    copied: l.copied,
                                    ..Default::default()
                                }
                            }),
                    ),
            )
        }))
        .child(when(
            move || part.with(|p| p.output_loading),
            move || {
                txt(
                    move || turn.labels.get().loading_output,
                    TextSize::Sm,
                    TextTone::Default,
                    TextWeight::Normal,
                )
                .role(AccessibilityRole::Group)
                .accessibility_live_region(|| LiveRegion::Polite)
            },
        ))
        .child(when(
            move || part.with(|p| !p.output_loading && p.output.is_some()),
            move || {
                let oid = oid.clone();
                view()
                    .child(when(
                        move || {
                            expanded.get()
                                && part.with(|p| {
                                    p.output_truncated
                                        == Some(crate::conversation::turn::AgentOutputCut::Start)
                                })
                        },
                        move || {
                            txt(
                                move || turn.labels.get().output_truncated_start,
                                TextSize::Sm,
                                TextTone::Subtle,
                                TextWeight::Normal,
                            )
                        },
                    ))
                    .child(when(
                        move || lines.with(Vec::len) > 4 && !expanded.get(),
                        move || {
                            crate::ui::button::button()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(move || expanded.set(true))
                                .child(text(move || {
                                    (turn.labels.get().earlier_lines)(
                                        (lines.with(Vec::len) - 4) as f64,
                                    )
                                }))
                        },
                    ))
                    .child(
                        scroll()
                            .test_id(&format!("{oid}:output"))
                            .max_h(px(320.0))
                            .px_3()
                            .py_2()
                            .child(
                                view()
                                    .selectable(true)
                                    .child(output_text(turn, part, shown)),
                            ),
                    )
                    .child(when(
                        move || {
                            part.with(|p| {
                                p.output_truncated
                                    == Some(crate::conversation::turn::AgentOutputCut::End)
                            })
                        },
                        move || {
                            txt(
                                move || turn.labels.get().output_truncated_end,
                                TextSize::Sm,
                                TextTone::Subtle,
                                TextWeight::Normal,
                            )
                        },
                    ))
            },
        ))
        .child(when(
            move || {
                part.with(|p| {
                    !p.output_loading
                        && p.output.as_deref().is_none_or(str::is_empty)
                        && p.state() == AgentPartStatus::Done
                        && p.command.as_deref().is_some_and(|c| !c.is_empty())
                })
            },
            move || {
                txt(
                    move || turn.labels.get().no_output,
                    TextSize::Sm,
                    TextTone::Subtle,
                    TextWeight::Normal,
                )
            },
        ))
        .child(when(
            move || {
                part.with(|p| {
                    p.diff.as_deref().is_some_and(|d| !d.is_empty()) || p.diff_files.is_some()
                })
            },
            move || {
                let did = did.clone();
                edit_diff(
                    turn,
                    computed(move || part.with(|p| diff_files_of(p, "change"))),
                    &format!("turn-diff:{did}"),
                )
            },
        ))
        .child(when(turn.can_expand, move || {
            let id = id.clone();
            crate::ui::button::button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .on_press(move || turn.shared.emit(AgentTurnEvent::Expand(id.clone())))
                .child(text(move || turn.labels.get().expand))
        }))
        .into_element()
}

/// The output's lines in one text, each in its tone.
fn output_text(
    turn: Turn,
    part: Memo<AgentTurnPart>,
    lines: Memo<Vec<(usize, SharedString)>>,
) -> AnyElement {
    let base = mono(txt("", TextSize::Xs, TextTone::Default, TextWeight::Normal));
    base.child(each(
        move || {
            let l = lines.get();
            let n = l.len();
            l.into_iter()
                .enumerate()
                .map(|(i, (orig, t))| (i, orig, t, i + 1 < n))
                .collect::<Vec<_>>()
        },
        |(i, _, _, _): &(usize, usize, SharedString, bool)| *i,
        move |line, _| {
            let tone = computed(move || {
                line.with(|(_, orig, t, _)| {
                    part.with(|p| {
                        if let Some(tones) = &p.output_tones
                            && let Some(&custom) = tones.get(*orig)
                        {
                            return custom;
                        }
                        if let Some(f) = turn.output_tone.get() {
                            return (f)(t, p);
                        }
                        output_tone(t)
                    })
                })
            });
            text(move || {
                line.with(|(_, _, t, more)| {
                    if *more {
                        SharedString::from(format!("{t}\n"))
                    } else {
                        t.clone()
                    }
                })
            })
            .style_with(move |s| {
                let s = s.font_family(crate::ui::text::mono_family());
                match tone.get() {
                    OutputTone::Faint => s.text_color(color::subtle_foreground()),
                    OutputTone::Plain => s.text_color(color::muted_foreground()),
                    OutputTone::Strong => s
                        .text_color(color::foreground())
                        .font_weight(FontWeight::SEMIBOLD),
                }
            })
        },
    ))
    .into_element()
}

/// The TSX library's `TurnEditDiff`: a compact diff, five lines until shown all.
fn edit_diff(turn: Turn, files: Memo<Vec<DiffFile>>, test_id: &str) -> AnyElement {
    let expanded = signal(false);
    let count = computed(move || {
        files.with(|f| {
            f.iter()
                .map(|f| f.hunks.iter().map(|h| h.lines.len()).sum::<usize>())
                .sum::<usize>()
        })
    });
    #[derive(Clone, PartialEq)]
    enum DiffRow {
        Header(SharedString),
        Line(DiffLineType, Option<u32>, SharedString),
    }
    let rows = computed(move || {
        let mut left = if expanded.get() { usize::MAX } else { 5 };
        let mut out: Vec<(String, DiffRow)> = Vec::new();
        files.with(|files| {
            for (fi, file) in files.iter().enumerate() {
                for (hi, hunk) in file.hunks.iter().enumerate() {
                    if left == 0 {
                        return;
                    }
                    let take = hunk.lines.len().min(left);
                    left -= take;
                    let header = match &hunk.section {
                        Some(s) => format!("@@ {} {s}", hunk.new_start),
                        None => format!("@@ {}", hunk.new_start),
                    };
                    out.push((format!("{fi}:{hi}:header"), DiffRow::Header(header.into())));
                    for (li, line) in hunk.lines[..take].iter().enumerate() {
                        out.push((
                            format!("{fi}:{hi}:{li}"),
                            DiffRow::Line(
                                line.kind,
                                line.new_line.or(line.old_line),
                                line.text.clone(),
                            ),
                        ));
                    }
                }
            }
        });
        out
    });
    view()
        .test_id(test_id)
        .overflow_hidden()
        .border_1()
        .rounded(px(number::radius_md()))
        .style_with(|s| s.border_color(color::border()).bg(color::background()))
        .child(view().selectable(true).child(each(
            move || rows.get(),
            |(k, _): &(String, DiffRow)| k.clone(),
            |row, _| {
                let r = untracked(|| row.with(|(_, r)| r.clone()));
                match r {
                    DiffRow::Header(_) => mono(txt(
                        move || {
                            row.with(|(_, r)| {
                                if let DiffRow::Header(h) = r {
                                    h.clone()
                                } else {
                                    SharedString::default()
                                }
                            })
                        },
                        TextSize::Xs,
                        TextTone::Muted,
                        TextWeight::Normal,
                    ))
                    .px_2()
                    .style_with(|s| s.bg(color::sidebar()))
                    .into_element(),
                    DiffRow::Line(kind, _, _) => {
                        let get = move || {
                            row.with(|(_, r)| {
                                if let DiffRow::Line(k, n, t) = r {
                                    (*k, *n, t.clone())
                                } else {
                                    (DiffLineType::Context, None, SharedString::default())
                                }
                            })
                        };
                        view()
                            .flex_row()
                            .min_w_0()
                            .style_with(move |s| match kind {
                                DiffLineType::Added => s.bg(color::muted()),
                                DiffLineType::Removed => s.bg(color::muted().opacity(0.5)),
                                DiffLineType::Context => s,
                            })
                            .child(
                                mono(txt(
                                    move || {
                                        get()
                                            .1
                                            .map(|n| SharedString::from(n.to_string()))
                                            .unwrap_or_default()
                                    },
                                    TextSize::Xs,
                                    TextTone::Subtle,
                                    TextWeight::Normal,
                                ))
                                .w_10()
                                .flex_shrink_0()
                                .text_right()
                                .pr_2(),
                            )
                            .child(
                                mono(txt(
                                    move || match get().0 {
                                        DiffLineType::Added => SharedString::from("+"),
                                        DiffLineType::Removed => "−".into(),
                                        DiffLineType::Context => " ".into(),
                                    },
                                    TextSize::Xs,
                                    TextTone::Subtle,
                                    TextWeight::Normal,
                                ))
                                .w_4()
                                .flex_shrink_0(),
                            )
                            .child(
                                mono(txt(
                                    move || get().2,
                                    TextSize::Xs,
                                    TextTone::Default,
                                    TextWeight::Normal,
                                ))
                                .flex_1()
                                .min_w_0(),
                            )
                            .into_element()
                    }
                }
            },
        )))
        .child(when(
            move || !expanded.get() && count.get() > 5,
            move || {
                crate::ui::button::button()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .self_start()
                    .on_press(move || expanded.set(true))
                    .child(text(move || {
                        (turn.labels.get().all_lines)(count.get() as f64)
                    }))
            },
        ))
        .into_element()
}

/// agentui's grid: twelve columns, 16pt gutters.
const GUTTER: f32 = 16.0;

/// A steer: the user's words in their bubble at the end of the column, a
/// heading for screen readers, folded to six lines from twelve (the TSX library's
/// UserMessage and UserMessageText).
fn steer_view(turn: Turn, steer: Memo<Option<AgentTurnPart>>) -> AnyElement {
    let shared = turn.shared;
    let id = steer.with_untracked(|s| s.as_ref().map(|s| s.id.clone()).unwrap_or_default());
    let width = signal(0.0f32);
    let long = signal(false);
    let is_slot = computed(move || steer.with(|s| s.as_ref().is_some_and(|s| s.slot("content"))));
    let content = computed(move || steer.with(|s| s.as_ref().and_then(|s| s.text.clone())));
    let bubble = super::clamp::clamp()
        .test_id(Some(format!("{id}:bubble").into()))
        .display_leading(true)
        .lines(6.0)
        .title(move || Some(turn.labels.get().steer))
        .plain(move || content.get())
        .labels(move || {
            let labels = turn.labels.get();
            super::clamp::ClampLabels {
                more: labels.steer_more,
                less: labels.steer_less,
                lines: labels.steer_lines,
                words: labels.steer_words,
                collapse: labels.steer_collapse,
            }
        })
        .on_clamped_change(move |clamped: &bool| long.set(*clamped))
        .child(
            when(is_slot, move || shared.slot(id.clone(), "content")).otherwise(move || {
                txt(
                    move || content.get().unwrap_or_default(),
                    TextSize::Base,
                    TextTone::Default,
                    TextWeight::Normal,
                )
                .flex_shrink_0()
                .line_height(move || LineHeight::Points(px(number::leading_display())))
            }),
        )
        .style_with(move |s| {
            let w = width.get();
            let cols = if long.get() { 10.0 } else { 9.0 };
            let s = if w > 0.0 {
                s.max_w(px(((w + GUTTER) * cols / 12.0 - GUTTER).max(0.0)))
            } else {
                s.max_w(relative(if long.get() { 0.83333 } else { 0.75 }))
            };
            s.self_end()
                .min_w_0()
                .gap_1()
                .rounded(px(number::radius_xl()))
                .border_1()
                .border_color(AdaptiveColor::TRANSPARENT)
                .bg(color::muted())
                .px_3()
                .py_2()
        });
    view()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .w_full()
        .min_w_0()
        .items_end()
        .py_3()
        .child(
            view()
                .role(AccessibilityRole::Header)
                .accessibility_level(3)
                .optional_label(move || Some(turn.labels.get().steer))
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
                .child(view().flex_1().min_w_0().gap_1().items_end().child(bubble)),
        )
        .into_element()
}

/// The props of [`AgentTurnTarget`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnTargetProps {
    /// Marks a command target (`data-code`).
    #[prop(default)]
    pub code: Prop<bool>,
    /// Marks a file target with a dotted underline (`data-file`).
    #[prop(default)]
    pub file: Prop<bool>,
    /// Optional link destination (rendered as plain text inside a button/fold line).
    pub href: Prop<Option<SharedString>>,
    /// Plain text content when not using `children`.
    pub text: Prop<Option<SharedString>>,
    /// Inline children.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Events of [`AgentTurnTarget`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnTargetEvent {
    /// The link target was pressed.
    Press,
}

/// agentui's `AgentTurnTarget`: what a tool call acted on in its title (a file,
/// page, or command). Renders as a link when `href` is set and not inside a
/// fold button; otherwise inline text a step lighter than its verb.
#[component]
pub fn AgentTurnTarget(
    props: AgentTurnTargetProps,
    cx: Scope<AgentTurnTargetEvent>,
) -> impl IntoElement {
    let links_allowed = use_context::<TargetLinks>().is_none_or(|t| t.0);
    let content = move || {
        let mut t = text(move || props.text.get().unwrap_or_default()).style_with(move |s| {
            let s = s
                .text_size(px(if phone() {
                    number::text_md()
                } else {
                    number::text_2sm()
                }))
                .line_height(LineHeight::Points(px(if phone() {
                    number::leading_md()
                } else {
                    number::leading_2sm()
                })))
                .text_color(color::subtle_foreground());
            if props.file.get() || (props.href.with(Option::is_some) && links_allowed) {
                s.underline()
            } else {
                s
            }
        });
        t = t.child(props.children.get());
        t
    };
    when(
        move || links_allowed && props.href.with(Option::is_some),
        move || {
            nsh_base::button()
                .role(AccessibilityRole::Link)
                .on_press(move || {
                    cx.emit(AgentTurnTargetEvent::Press);
                })
                .focus_visible(ring)
                .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                .child(content())
        },
    )
    .otherwise(content)
}

/// The props of [`AgentTurnResult`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnResultProps {
    /// Over the result; defaults to the enclosing turn's `labels.result` (`"Result"`).
    pub label: Prop<Option<SharedString>>,
    /// Element label slot when the label is not plain text.
    pub label_slot: Prop<Option<Slot>>,
    /// Lines shown until expanded (default 6).
    pub lines: Prop<Option<f64>>,
    /// Show all content unclamped (agentui's `lines={false}`).
    #[prop(default)]
    pub unclamped: Prop<bool>,
    /// Clamp labels ("Show all", "Show less", counts).
    #[prop(default)]
    pub clamp_labels: Prop<crate::components::clamp::ClampLabels>,
    /// Precomputed lines count label override (TSX bridge).
    pub clamp_lines_label: Prop<Option<SharedString>>,
    /// Precomputed words count label override (TSX bridge).
    pub clamp_words_label: Prop<Option<SharedString>>,
    /// Plain text result content.
    pub text: Prop<Option<SharedString>>,
    /// Rich result content.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Optional test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// Events of [`AgentTurnResult`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnResultEvent {
    /// Measured total line count of the clamped result.
    #[args(lines)]
    Measure(f64),
}

/// agentui's `AgentTurnResult`: what a subagent handed back, under a small
/// subtle label set off by a start border rule, clamped to 6 lines by default.
#[component]
pub fn AgentTurnResult(
    props: AgentTurnResultProps,
    cx: Scope<AgentTurnResultEvent>,
) -> impl IntoElement {
    let outer = use_context::<TurnContext>();
    let heading = computed(move || {
        props.label.get().unwrap_or_else(|| {
            outer
                .map(|c| c.labels.get().result)
                .unwrap_or_else(|| SharedString::from("Result"))
        })
    });
    let body = move || {
        when(
            move || props.text.with(Option::is_some),
            move || {
                txt(
                    move || props.text.get().unwrap_or_default(),
                    if phone() { TextSize::Md } else { TextSize::Sm2 },
                    TextTone::Muted,
                    TextWeight::Normal,
                )
            },
        )
        .otherwise(move || props.children.get())
    };
    view()
        .when_some(untracked(|| props.test_id.get()), |e, id| e.test_id(&id))
        .min_w_0()
        .flex_col()
        .my(px(2.0))
        .gap_1()
        .border_l(px(2.0))
        .pl_3()
        .style_with(|s| s.border_color(color::border()))
        .child(
            when(
                move || props.label_slot.with(Option::is_some),
                move || props.label_slot.place(|e| e),
            )
            .otherwise(move || {
                txt(
                    move || heading.get(),
                    TextSize::Xs,
                    TextTone::Subtle,
                    TextWeight::Medium,
                )
            }),
        )
        .child(
            when(move || props.unclamped.get(), move || view().child(body())).otherwise(
                move || {
                    crate::components::clamp::clamp()
                        .lines(move || props.lines.get().unwrap_or(6.0))
                        .title(move || Some(heading.get()))
                        .plain(move || props.text.get())
                        .labels(move || props.clamp_labels.get())
                        .lines_label(move || props.clamp_lines_label.get())
                        .words_label(move || props.clamp_words_label.get())
                        .on_measure(move |n: &f64| cx.emit(AgentTurnResultEvent::Measure(*n)))
                        .child(body())
                },
            ),
        )
}

/// The props of [`AgentTurnStep`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnStepProps {
    /// The tool call part to render as a standalone step.
    pub part: Prop<AgentTurnPart>,
    /// Optional label overrides merged over any enclosing turn's labels.
    pub labels: Prop<Option<AgentTurnLabels>>,
    /// Precomputed function-label overrides (TSX bridge).
    pub label_overrides: Prop<Option<AgentTurnLabelOverrides>>,
    /// Whether the step exposes an Expand action.
    #[prop(default)]
    pub expandable: Prop<bool>,
    /// Optional custom command output line tone classifier.
    pub output_tone: Prop<Option<OutputToneFn>>,
    /// Slot renderer for element fields (`icon`, `title`, `outcome`, `progress`, `details`, `media`).
    pub render_slot: Prop<Option<Renderer<AgentTurnSlot>>>,
}

/// Events of [`AgentTurnStep`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnStepEvent {
    /// The app's view of the call was requested.
    #[args(id)]
    Expand(SharedString),
    /// The width of the column media sits in.
    #[args(width)]
    MediaColumn(f64),
}

/// agentui's `AgentTurnStep`: a tool call's line alone, as a turn renders it,
/// outside a turn. Its details open under it.
#[component]
pub fn AgentTurnStep(props: AgentTurnStepProps, cx: Scope<AgentTurnStepEvent>) -> impl IntoElement {
    let outer = use_context::<TurnContext>();
    let labels = computed(move || {
        let base = props
            .labels
            .get()
            .or_else(|| outer.map(|c| c.labels.get()))
            .unwrap_or_default();
        match props.label_overrides.get() {
            Some(ov) => ov.apply(base),
            None => base,
        }
    });
    let output_tone = computed(move || {
        props
            .output_tone
            .get()
            .or_else(|| outer.and_then(|c| c.output_tone.get()))
    });
    provide_context(TurnContext {
        labels,
        output_tone,
    });
    let shared = Shared {
        folds: signal(HashMap::new()),
        defaults: signal(HashMap::new()),
        pending: signal(HashMap::new()),
        cards: signal(HashMap::new()),
        host: Prop::from(false),
        kinds: Prop::from(Vec::<AgentKindWords>::new()),
        render: props.render_slot,
        nodes: stored(HashMap::new()),
        cx: None,
        step_cx: Some(cx),
    };
    let part = computed(move || props.part.get());
    let all = computed(move || vec![part.get()]);
    let turn = Turn {
        shared,
        labels,
        output_tone,
        stalled: computed(|| false),
        ended: computed(|| false),
        can_expand: computed(move || props.expandable.get()),
        unresolved: computed(HashSet::new),
        nested_details: computed(|| false),
        all,
        touch: None,
    };
    view()
        .min_w_0()
        .flex_col()
        .child(tool_call(turn, part, computed(|| false)))
}
