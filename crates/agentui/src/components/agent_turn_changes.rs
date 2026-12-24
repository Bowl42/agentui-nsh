//! AgentTurnChanges and its parts: agentui's
//! `src/components/agent-turn-changes.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): the files a turn changed
//! under its answer, opened from its footer, and the pages it drew on.
// tsx2rs-override: src/components/agent-turn-changes.tsx#AgentTurnChangesProvider
// source-sha256: d51b0120705934cbe8df015228936f530bb2ba153e3264ae91c0c39329ac97e0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-changes.tsx#AgentTurnChanges
// source-sha256: b361f98e66963404b87c2bc294535af9a93ce99d814dbcdf5c10650763ac538b
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-changes.tsx#AgentTurnChangesTrigger
// source-sha256: 2a6e1477e4ac2b82a0cef3ad9ddc177c806f4bbc563bfce2be0db5d088e99fd3
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-changes.tsx#AgentTurnSources
// source-sha256: bf47b2d8301981f6e683b7d76821e0c8b4a6d05aa26d1088701bd3888243db3b
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{LineHeight, prelude::*};

use crate::components::diff_block::{
    DiffBlockLabels, DiffFile, DiffFileSummary, DiffLabels, DiffNumbers, DiffStatus, diff_block,
    diff_files_card, diff_totals, parse_unified_diff,
};
use crate::func::Func;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `diffFiles`: the files `files` gives, else those `diff` reads.
fn files_of(diff: &str, files: Option<Vec<DiffFile>>) -> Vec<DiffFile> {
    files.unwrap_or_else(|| parse_unified_diff(diff))
}

fn summaries(files: &[DiffFile]) -> Vec<DiffFileSummary> {
    files.iter().map(DiffFileSummary::from).collect()
}

/// What an [`AgentTurnChangesProvider`] shares with its card and its
/// trigger.
#[derive(Clone)]
struct Changes {
    files: Memo<Vec<DiffFile>>,
    open: Memo<bool>,
    set_open: Rc<dyn Fn(bool)>,
    /// The card, for the trigger's `aria-controls`.
    region: ElementRef,
}

/// The props of [`AgentTurnChangesProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnChangesProviderProps {
    /// The diff's text, read as a unified diff (where `files` is not given).
    #[prop(default)]
    pub diff: Prop<SharedString>,
    /// The files `parse_unified_diff` read, over `diff`.
    pub files: Prop<Option<Vec<DiffFile>>>,
    /// Whether the card is open, where the app keeps it.
    pub open: Prop<Option<bool>>,
    /// Open at first; closed by default.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The turn and its footer, with an AgentTurnChanges and an
    /// AgentTurnChangesTrigger among them.
    pub children: Prop<Children>,
}

/// The events of an [`AgentTurnChangesProvider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnChangesProviderEvent {
    /// It opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `AgentTurnChangesProvider`: a turn's changes opened from its
/// footer. Around the turn and its footer, it shows only them; its
/// AgentTurnChanges under the answer is shown while open, its
/// AgentTurnChangesTrigger in the footer opens and closes it.
#[component]
pub fn AgentTurnChangesProvider(
    props: AgentTurnChangesProviderProps,
    cx: Scope<AgentTurnChangesProviderEvent>,
) -> impl IntoElement {
    let own = signal(untracked(|| props.default_open.get()));
    provide_context(Changes {
        files: computed(move || props.diff.with(|d| files_of(d, props.files.get()))),
        open: computed(move || props.open.get().unwrap_or_else(|| own.get())),
        set_open: Rc::new(move |next| {
            own.set(next);
            cx.emit(AgentTurnChangesProviderEvent::OpenChange(next));
        }),
        region: element_ref(),
    });
    view().min_w_0().child(props.children)
}

/// A label of one number.
type Count = Func<dyn Fn(f64) -> SharedString>;
/// A label of two numbers.
type Two = Func<dyn Fn(f64, f64) -> SharedString>;

/// agentui's `AgentTurnChangesLabels` (`DiffBlockLabels` and "View
/// all"): a diff's words, its fold's, and the card's button.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentTurnChangesLabels {
    /// What a file adds and removes: "+3 −1".
    #[prop(default = AgentTurnChangesLabels::default().changes)]
    pub changes: Two,
    /// How many files changed: "3 files changed".
    #[prop(default = AgentTurnChangesLabels::default().files_changed)]
    pub files_changed: Count,
    /// A file's status, for a screen reader.
    #[prop(default = AgentTurnChangesLabels::default().status)]
    pub status: Func<dyn Fn(crate::components::diff_block::DiffStatus) -> SharedString>,
    /// A renamed or copied file's name.
    #[prop(default = AgentTurnChangesLabels::default().moved)]
    pub moved: Func<dyn Fn(SharedString, SharedString) -> SharedString>,
    /// The unified view label over a file.
    #[prop(default = AgentTurnChangesLabels::default().unified)]
    pub unified: SharedString,
    /// In place of the lines of a binary file.
    #[prop(default = AgentTurnChangesLabels::default().binary)]
    pub binary: SharedString,
    /// In place of the lines of a file whose lines did not change.
    #[prop(default = AgentTurnChangesLabels::default().unchanged)]
    pub unchanged: SharedString,
    /// The fold's bar, closed.
    #[prop(default = AgentTurnChangesLabels::default().more)]
    pub more: SharedString,
    /// The fold's bar, open.
    #[prop(default = AgentTurnChangesLabels::default().less)]
    pub less: SharedString,
    /// How many lines a file has.
    #[prop(default = AgentTurnChangesLabels::default().lines)]
    pub lines: Count,
    /// The header's button that folds a file again.
    #[prop(default = AgentTurnChangesLabels::default().collapse)]
    pub collapse: SharedString,
    /// The card's button that opens them all: "View all".
    #[prop(default = AgentTurnChangesLabels::default().view_all)]
    pub view_all: SharedString,
}

impl Default for AgentTurnChangesLabels {
    fn default() -> Self {
        let d = DiffBlockLabels::default();
        Self {
            changes: d.changes,
            files_changed: d.files_changed,
            status: d.status,
            moved: d.moved,
            unified: d.unified,
            binary: d.binary,
            unchanged: d.unchanged,
            more: d.more,
            less: d.less,
            lines: d.lines,
            collapse: d.collapse,
            view_all: "View all".into(),
        }
    }
}

impl AgentTurnChangesLabels {
    /// Its diff's and fold's words.
    pub fn block(&self) -> DiffBlockLabels {
        DiffBlockLabels {
            changes: self.changes.clone(),
            files_changed: self.files_changed.clone(),
            status: self.status.clone(),
            moved: self.moved.clone(),
            unified: self.unified.clone(),
            binary: self.binary.clone(),
            unchanged: self.unchanged.clone(),
            more: self.more.clone(),
            less: self.less.clone(),
            lines: self.lines.clone(),
            collapse: self.collapse.clone(),
        }
    }
}

/// A count's words said by the TSX face (its function labels cannot
/// cross): `said[n]`, else the label's own.
fn said_count(said: Vec<SharedString>, own: Count) -> Count {
    Func(Rc::new(move |n: f64| {
        said.get(n as usize)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| own(n))
    }) as Rc<dyn Fn(f64) -> SharedString>)
}

/// The labels with the words a face said in place of their functions.
fn with_said(
    mut labels: DiffBlockLabels,
    files_changed: Option<SharedString>,
    changes: Option<SharedString>,
    lines: Vec<SharedString>,
) -> DiffBlockLabels {
    if let Some(t) = files_changed {
        labels.files_changed =
            Func(Rc::new(move |_: f64| t.clone()) as Rc<dyn Fn(f64) -> SharedString>);
    }
    if let Some(t) = changes {
        labels.changes =
            Func(Rc::new(move |_: f64, _: f64| t.clone()) as Rc<dyn Fn(f64, f64) -> SharedString>);
    }
    if !lines.is_empty() {
        labels.lines = said_count(lines, labels.lines);
    }
    labels
}

/// Localized status for a changed file.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ChangeStatusLabel {
    /// File status to name.
    pub status: DiffStatus,
    /// Accessible name for the status.
    pub label: SharedString,
}

/// Localized path pair for a moved file.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ChangeMoveLabel {
    /// Previous path.
    pub from: SharedString,
    /// Current path.
    pub to: SharedString,
    /// Display name for the pair.
    pub label: SharedString,
}

/// The props of [`AgentTurnChanges`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnChangesProps {
    /// Its diff's text; in a provider, the provider's.
    pub diff: Prop<Option<SharedString>>,
    /// The files `parse_unified_diff` read, over `diff`.
    pub files: Prop<Option<Vec<DiffFile>>>,
    /// Its rows open their file (agentui's `onOpen` given: a TSX face sets
    /// it).
    #[prop(default)]
    pub openable: Prop<bool>,
    /// The card's "View all" (agentui's `onViewAll` given: a TSX face sets
    /// it).
    #[prop(default)]
    pub view_all: Prop<bool>,
    /// The file open beside, by its name: its row is marked.
    pub current: Prop<Option<SharedString>>,
    /// In a single file's header: e.g. a copy button.
    pub actions: Prop<Option<Renderer<DiffFile>>>,
    /// A single file's line numbers: one column, or old and new.
    #[prop(default)]
    pub numbers: Prop<DiffNumbers>,
    /// A single file's lines shown before the rest is asked for.
    pub lines: Prop<Option<usize>>,
    /// Its words, the fold's too.
    #[prop(default)]
    pub labels: Prop<AgentTurnChangesLabels>,
    /// "3 files changed", said by a face for a function label.
    pub files_changed_label: Prop<Option<SharedString>>,
    /// "+3 −1" (all its files'), said by a face for a function label.
    pub changes_label: Prop<Option<SharedString>>,
    /// A file's length in the fold's words, by count, said by a face for a
    /// function label.
    #[prop(default)]
    pub lines_labels: Prop<Vec<SharedString>>,
    /// Preformatted status labels for callers passing values.
    #[prop(default)]
    pub status_labels: Prop<Vec<ChangeStatusLabel>>,
    /// Preformatted move labels for callers passing values.
    #[prop(default)]
    pub moved_labels: Prop<Vec<ChangeMoveLabel>>,
    /// Its test id; a single file's diff is `<testID>:diff`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentTurnChanges`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnChangesEvent {
    /// A file's row was pressed, by its name.
    #[args(name)]
    Open(SharedString),
    /// "View all" was pressed.
    ViewAll,
}

/// agentui's `AgentTurnChanges`: the files a turn changed, under its
/// answer once it has ended: one file as its diff, several as a card of
/// them ("3 files changed +18 −3"), each row opening its file and "View
/// all" all of them. A dotted rule separates it from the answer; in an
/// AgentTurnChangesProvider, no rule, and it shows only while the footer's
/// trigger has it open.
#[component]
pub fn AgentTurnChanges(
    props: AgentTurnChangesProps,
    cx: Scope<AgentTurnChangesEvent>,
) -> impl IntoElement {
    let shared = use_context::<Changes>();
    let shared_files = shared.as_ref().map(|s| s.files);
    let files = computed(move || match (props.diff.get(), props.files.get()) {
        (None, None) => shared_files.map(|f| f.get()).unwrap_or_default(),
        (diff, files) => files_of(&diff.unwrap_or_default(), files),
    });
    let labels = computed(move || {
        let mut l = props.labels.get();
        let statuses = props.status_labels.get();
        if !statuses.is_empty() {
            let fallback = l.status;
            l.status = Func(Rc::new(move |status: DiffStatus| {
                statuses
                    .iter()
                    .find(|entry| entry.status == status)
                    .map_or_else(|| fallback(status), |entry| entry.label.clone())
            }));
        }
        let moves = props.moved_labels.get();
        if !moves.is_empty() {
            let fallback = l.moved;
            l.moved = Func(Rc::new(move |from: SharedString, to: SharedString| {
                moves
                    .iter()
                    .find(|entry| entry.from == from && entry.to == to)
                    .map_or_else(|| fallback(from, to), |entry| entry.label.clone())
            }));
        }
        with_said(
            l.block(),
            props.files_changed_label.get(),
            props.changes_label.get(),
            props.lines_labels.get(),
        )
    });
    let region = shared.as_ref().map(|s| s.region);
    let content = move || {
        let diff_id = untracked(|| props.test_id.get()).map_or_else(
            || SharedString::from("changes-diff"),
            |id| format!("{id}:diff").into(),
        );
        view()
            .min_w_0()
            .part_test_id(props.test_id)
            .when_some(region, |e, r| e.element_ref(&r).pt_3())
            .child(
                when(
                    move || files.with(Vec::len) == 1,
                    move || {
                        let block = diff_block()
                            .test_id(&diff_id)
                            .files(move || Some(files.get()))
                            .lines(move || props.lines.get())
                            .numbers(props.numbers)
                            .labels(move || labels.get());
                        // The app's actions, rendered by its own renderer.
                        match untracked(|| props.actions.get()) {
                            Some(_) => block.actions(move |f: &DiffFile| {
                                let r = untracked(|| props.actions.get());
                                view().children(r.map(|r| r.render(f.name.clone(), f.clone())))
                            }),
                            None => block,
                        }
                    },
                )
                .otherwise(move || {
                    let card_labels = move || labels.get().diff();
                    diff_files_card()
                        .files(move || files.with(|f| summaries(f)))
                        .current(props.current)
                        .pressable(props.openable)
                        .labels(card_labels)
                        .on_select(move |name: &SharedString| {
                            cx.emit(AgentTurnChangesEvent::Open(name.clone()))
                        })
                        .action(when(
                            move || props.view_all.get(),
                            move || {
                                crate::ui::button::button()
                                    .variant(crate::ui::button::ButtonVariant::Outline)
                                    .size(crate::ui::button::ButtonSize::Xs)
                                    .on_press(move || cx.emit(AgentTurnChangesEvent::ViewAll))
                                    .child(text(move || props.labels.get().view_all))
                            },
                        ))
                }),
            )
    };
    let open = shared.as_ref().map(|s| s.open);
    view()
        .min_w_0()
        .style_with(move |s| {
            if files.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(match open {
            // Closed, nothing of the card is made.
            Some(open) => when(move || open.get(), content).into_element(),
            None => view()
                .min_w_0()
                .child(
                    view()
                        .accessible(false)
                        .my_4()
                        .border_t_1()
                        .border_dotted()
                        .style_with(|s| s.border_color(color::border())),
                )
                .child(content())
                .into_element(),
        })
}

/// The props of [`AgentTurnChangesTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnChangesTriggerProps {
    /// Its words: `files_changed` and `changes`.
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
    /// "3 files changed", said by a face for a function label.
    pub files_changed_label: Prop<Option<SharedString>>,
    /// "+3 −1", said by a face for a function label.
    pub changes_label: Prop<Option<SharedString>>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentTurnChangesTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnChangesTriggerEvent {
    /// It was pressed (and opens or closes the card).
    Press,
}

/// agentui's `AgentTurnChangesTrigger`: a fact of the turn in its
/// AgentTurnInfo, the first: "3 files changed +6 −1" and a small chevron,
/// in the facts' size and grey; hovered, in the text's colour. It opens its
/// provider's card under the answer. Where the footer is narrow it stays
/// with the last fact, its words cut first.
#[component]
pub fn AgentTurnChangesTrigger(
    props: AgentTurnChangesTriggerProps,
    cx: Scope<AgentTurnChangesTriggerEvent>,
) -> impl IntoElement {
    let shared = use_context::<Changes>();
    let narrow = crate::components::agent_turn_footer::footer_narrow();
    let (files, open, region) = match &shared {
        Some(s) => (Some(s.files), Some(s.open), Some(s.region)),
        None => (None, None, None),
    };
    let set_open = shared.map(|s| s.set_open);
    let count = move || files.map_or(0, |f| f.with(Vec::len));
    let is_open = move || open.is_some_and(|o| o.get());
    let title = move || {
        props
            .files_changed_label
            .get()
            .unwrap_or_else(|| (props.labels.get().files_changed)(count() as f64))
    };
    let stat = move || {
        props.changes_label.get().unwrap_or_else(|| {
            let (a, r) = files.map_or((0, 0), |f| f.with(|f| diff_totals(&summaries(f))));
            (props.labels.get().changes)(a as f64, r as f64)
        })
    };
    let size = move |s: nsh_core::element::StyleRefinement| {
        if narrow.is_some_and(|n| n.get()) {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        } else {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
        }
    };
    view()
        .flex_row()
        .min_w_0()
        .flex_shrink(1.0)
        .style_with(move |s| if count() == 0 { s.hidden() } else { s })
        .child(when(
            move || count() > 0,
            move || {
                let set_open = set_open.clone();
                nsh_base::button()
                    .part_test_id(props.test_id)
                    .expanded(move || Some(is_open()))
                    .accessibility_controls(move || if is_open() { region } else { None })
                    .hit_slop(EdgeInsets::all(px(if is_desktop() { 0.0 } else { 10.0 })))
                    .on_press(move || {
                        cx.emit(AgentTurnChangesTriggerEvent::Press);
                        if let Some(set) = &set_open {
                            set(!untracked(is_open));
                        }
                    })
                    .group()
                    .flex_row()
                    .h_6()
                    .min_w_0()
                    .flex_shrink(1.0)
                    .items_center()
                    .gap_1()
                    .whitespace_nowrap()
                    .transition_colors()
                    .style_with(move |s| {
                        size(s)
                            .rounded(px(number::radius_sm()))
                            .text_color(color::subtle_foreground())
                    })
                    .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                    })
                    .child(text(title).min_w_0().flex_shrink(1.0).truncate())
                    .child(text(stat).flex_shrink_0().tabular_nums())
                    .child(
                        glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Subtle), "2")
                            .size_3()
                            .ms(px(-2.0))
                            .flex_shrink_0()
                            .transition_transform()
                            .duration(crate::theme::motion::FADE)
                            .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground())))
                            .style_with(move |s| if is_open() { s } else { s.rotate(deg(-90.0)) }),
                    )
            },
        ))
}

/// A page a turn's answer drew on.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentTurnSource {
    /// Its address.
    pub href: SharedString,
    /// Position supplied to the renderers by AgentTurnSources, including repeated addresses.
    pub index: Option<usize>,
    /// What the chip says: by default the address's host ("example.com").
    pub title: Option<SharedString>,
    /// Before it: by default a globe.
    pub icon: Option<IconName>,
    /// Set false to use the native title even when another chip uses a renderer.
    pub custom_title: Option<bool>,
    /// Set false to use the native icon even when another chip uses a renderer.
    pub custom_icon: Option<bool>,
}

impl AgentTurnSource {
    fn key(&self) -> SharedString {
        format!("{}:{}", self.index.unwrap_or_default(), self.href).into()
    }
}

/// agentui's `host`: an address's host without `www.`, else the address.
fn host(href: &str) -> SharedString {
    let rest = href.split_once("://").map(|(_, r)| r);
    match rest.and_then(|r| r.split(['/', '?', '#']).next()) {
        Some(h) if !h.is_empty() => {
            let h = h.rsplit('@').next().unwrap_or(h);
            let h = h.split(':').next().unwrap_or(h).to_lowercase();
            SharedString::from(h.strip_prefix("www.").unwrap_or(&h).to_string())
        }
        _ => SharedString::from(href.to_string()),
    }
}

/// The props of [`AgentTurnSources`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnSourcesProps {
    /// The pages.
    #[prop(default)]
    pub sources: Prop<Vec<AgentTurnSource>>,
    /// Custom content for a source link.
    pub render_title: Prop<Option<Renderer<AgentTurnSource>>>,
    /// Custom leading graphic for a source link.
    pub render_icon: Prop<Option<Renderer<AgentTurnSource>>>,
    /// The list's name, for a screen reader (default "Sources").
    pub label: Prop<Option<SharedString>>,
}

/// agentui's `AgentTurnSources`: the pages a turn's answer drew on, as a
/// row of chips under it, each a link: its icon and its site.
#[component]
pub fn AgentTurnSources(props: AgentTurnSourcesProps) -> impl IntoElement {
    crate::ink::provide_size(14.0);
    view()
        .role(AccessibilityRole::List)
        .optional_label(move || Some(props.label.get().unwrap_or_else(|| "Sources".into())))
        .flex_row()
        .min_w_0()
        .flex_wrap()
        .gap_1()
        .style_with(move |s| {
            let s = s.text_color(color::foreground());
            if props.sources.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(each(
            move || {
                let mut sources = props.sources.get();
                for (index, source) in sources.iter_mut().enumerate() {
                    source.index = Some(index);
                }
                sources
            },
            AgentTurnSource::key,
            move |source, _| {
                let name =
                    move || source.with(|s| s.title.clone().unwrap_or_else(|| host(&s.href)));
                let rich_title = move || {
                    props.render_title.get().is_some()
                        && source.with(|s| s.custom_title.unwrap_or(true))
                };
                let title_ref = element_ref();
                let title_label = signal(None::<SharedString>);
                view().min_w_0().child(
                    // agentui's outline chip, size md.
                    nsh_base::link()
                        .href(move || Some(source.with(|s| s.href.clone())))
                        .accessibility_label(move || {
                            if rich_title() {
                                title_label.get()
                            } else {
                                Some(name())
                            }
                        })
                        .hit_slop(EdgeInsets::all(px(if is_desktop() { 0.0 } else { 8.0 })))
                        .flex_row()
                        .h_7()
                        .max_w_64()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .overflow_hidden()
                        .ps_2()
                        .pe_3()
                        .whitespace_nowrap()
                        .inset_ring(px(1.0))
                        .style_with(|s| {
                            s.rounded(px(number::radius_md()))
                                .text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(28.0)))
                                .text_color(color::muted_foreground())
                                .inset_ring_color(color::border())
                        })
                        .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                        })
                        .child(
                            when(
                                move || {
                                    props.render_icon.get().is_some()
                                        && source.with(|s| s.custom_icon.unwrap_or(true))
                                },
                                move || {
                                    dynamic(move || {
                                        let value = source.get();
                                        props
                                            .render_icon
                                            .get()
                                            .map(|renderer| renderer.render(value.key(), value))
                                    })
                                },
                            )
                            .otherwise(move || {
                                glyph_stroked(
                                    move || source.with(|s| s.icon.unwrap_or(IconName::Globe02)),
                                    None,
                                    "2",
                                )
                                .size(px(14.0))
                            }),
                        )
                        .child(
                            when(rich_title, move || {
                                // Only the title names the link, even with a text icon.
                                view()
                                    .element_ref(&title_ref)
                                    .min_w_0()
                                    .flex_shrink(1.0)
                                    .truncate()
                                    .on_layout(move |_: &Bounds<Points>| {
                                        let words = title_ref.text_content();
                                        spawn(async move {
                                            let words = words.await;
                                            let title = words.trim();
                                            title_label
                                                .set((!title.is_empty()).then(|| {
                                                    SharedString::from(title.to_string())
                                                }));
                                        });
                                    })
                                    .child(dynamic(move || {
                                        let value = source.get();
                                        props
                                            .render_title
                                            .get()
                                            .map(|renderer| renderer.render(value.key(), value))
                                    }))
                            })
                            .otherwise(move || text(name).min_w_0().flex_shrink(1.0).truncate()),
                        ),
                )
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::host;

    #[test]
    fn a_host_drops_www_and_keeps_an_address_it_cannot_read() {
        assert_eq!(
            host("https://www.example.com/guide").as_ref(),
            "example.com"
        );
        assert_eq!(
            host("https://acme.example.com/docs?q=1").as_ref(),
            "acme.example.com"
        );
        assert_eq!(host("not a url").as_ref(), "not a url");
    }
}
