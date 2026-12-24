//! ProjectPicker, ProjectName, ComposerContextButton, ComposerContext:
//! agentui's `src/components/agent-app/project-picker.tsx`, written by hand
//!. agentui composes base-ui's
//! Combobox parts (a trigger button, a popup holding a search input and a
//! list of render functions); here the popup is crate::ui::popover's held
//! Popover and the search and list are nsh-base's `Command` (a search field
//! over a virtualized list of keyed rows, sections, a footer), unfiltered:
//! the picker filters as agentui's `filter` does. The look is agentui's
//! combobox's (rows, labels, separators, the muted search row).
//!
//! Project names (`projectNames`) are computed once per change of the
//! projects, in O(n) with a map of names (agentui's array spreads per
//! project are O(k²) for k projects of one name), never per row.
// tsx2rs-override: src/components/agent-app/project-picker.tsx#ProjectPicker
// source-sha256: 3cdd196eddda944e76f438e6627eb92be8ac8a72ee421577fa5ba553e0232254
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/project-picker.tsx#LoadMore
// source-sha256: a3609564a7a1ef89946c674cd62fda614f4252ea088f7fa4607aa34769da9110
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/project-picker.tsx#ProjectName
// source-sha256: c7cebd6ce45350fb73813c02dca31a1c1acd9f56d62836fb4f4934117f4d5544
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/project-picker.tsx#ComposerContextButton
// source-sha256: 52c3703d4d95a6e7b90e7d4624d2b789cbe5278df6aed0c3b309bf2e5b6f33f8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/project-picker.tsx#ComposerContext
// source-sha256: 299c2316f54aa085fa0ad479ed1f914246c40981f6355d3d116bcc3b6cb76df0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/project-picker.tsx#projectNames
// source-sha256: a961b190a47c28d695ee876fadc73949c2b5fdc7ce69ce100c3f04a3aacc77e7
// source-rev: 00d0a93

use std::{collections::HashMap, rc::Rc};

use nsh_base::{CommandEntry, CommandGroup, CommandItem};
use nsh_core::{element::Idiom, prelude::*};
// The idiom JS sees: over the prelude's.
use crate::platform::idiom;

use crate::func::Func;
use crate::ui::{
    button::ButtonVariant,
    icon::{IconName, glyph_stroked},
    input_group::InputGroupAddonAlign,
    popover::PopoverAlign,
};

/// agentui's `AppProject`: the directory its conversations start in.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppProject {
    /// Its id, unique among the projects (across groups).
    pub id: SharedString,
    /// Its directory: `"~/code/app"`.
    pub path: SharedString,
    /// Its name, if not its directory's.
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// After its name, fainter, what tells it apart; by default, where two
    /// projects share a name, the directories above it.
    #[prop(skip_none)]
    pub hint: Option<SharedString>,
    /// Why it cannot be used now, if it cannot.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// At the row's end, small and grey, what the app knows of it (a
    /// branch, when it was last used); read with the row.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
}

/// agentui's `ProjectPickerGroup`: projects in a labelled place.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ProjectPickerGroup {
    /// The place's unique id.
    pub id: SharedString,
    /// The place's name, shown in the list and the trigger.
    pub label: SharedString,
    /// An icon beside its heading.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Why the whole group cannot be used now: `"Offline"`.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// Its projects, in the order to show them.
    #[prop(default)]
    pub projects: Vec<AppProject>,
}

/// A project's shown name, and what tells it apart from others of the
/// same name (agentui's `{ name, hint }`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectNameParts {
    /// Its name: its own, or its directory's.
    pub name: SharedString,
    /// The directories above it that tell it apart, or the app's hint.
    pub hint: Option<SharedString>,
}

/// A project's own name: `name`, else its directory's last part, else its path.
pub fn own_name(project: &AppProject) -> SharedString {
    project.name.clone().unwrap_or_else(|| {
        segments(&project.path)
            .last()
            .map(|s| SharedString::from(s.to_string()))
            .unwrap_or_else(|| project.path.clone())
    })
}

fn segments(path: &str) -> Vec<&str> {
    path.split(['/', '\\']).filter(|s| !s.is_empty()).collect()
}

/// agentui's `projectNames`: each project's name (its directory's), and
/// where two have the same, as few directories above it as tell them all
/// apart (`hint`); the app's own `hint` wins. In the projects' order. One
/// pass over the projects with a map of names, then per name shared by k
/// projects at most `depth` rounds of k (agentui's result, without its
/// per-project array copies).
pub fn project_names(projects: &[AppProject]) -> Vec<ProjectNameParts> {
    let mut out: Vec<ProjectNameParts> = projects
        .iter()
        .map(|p| ProjectNameParts {
            name: own_name(p),
            hint: None,
        })
        .collect();
    let mut by_name: HashMap<SharedString, Vec<usize>> = HashMap::with_capacity(projects.len());
    for (i, n) in out.iter().enumerate() {
        by_name.entry(n.name.clone()).or_default().push(i);
    }
    for same in by_name.values() {
        if same.len() < 2 {
            continue;
        }
        let parents: Vec<Vec<&str>> = same
            .iter()
            .map(|&i| {
                let mut s = segments(&projects[i].path);
                s.pop();
                s
            })
            .collect();
        let longest = parents.iter().map(Vec::len).max().unwrap_or(0);
        for depth in 1..=longest {
            let hints: Vec<String> = parents
                .iter()
                .map(|p| p[p.len().saturating_sub(depth)..].join("/"))
                .collect();
            let mut seen = std::collections::HashSet::with_capacity(hints.len());
            let unique = hints.iter().all(|h| seen.insert(h.as_str()));
            if unique || depth == longest {
                for (k, &i) in same.iter().enumerate() {
                    if !hints[k].is_empty() {
                        out[i].hint = Some(hints[k].clone().into());
                    }
                }
                break;
            }
        }
    }
    for (i, p) in projects.iter().enumerate() {
        if p.hint.is_some() {
            out[i].hint = p.hint.clone();
        }
    }
    out
}

/// agentui's `ProjectPickerLabels`: its words, each agentui's unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ProjectPickerLabels {
    /// The picker's name, with the project picked: `"Project: app"`.
    #[prop(default = ProjectPickerLabels::default().picker)]
    pub picker: Func<dyn Fn(SharedString) -> SharedString>,
    /// The name of a group's none row with more than one group.
    #[prop(default = ProjectPickerLabels::default().none_in)]
    pub none_in: Func<dyn Fn(SharedString) -> SharedString>,
    /// The name of a group's add row with more than one group.
    #[prop(default = ProjectPickerLabels::default().add_in)]
    pub add_in: Func<dyn Fn(SharedString) -> SharedString>,
    /// Between a project and its group, or a heading and its reason.
    #[prop(default = ProjectPickerLabels::default().separator)]
    pub separator: SharedString,
    /// Its `none` (`"No project"`).
    #[prop(default = ProjectPickerLabels::default().none)]
    pub none: SharedString,
    /// Its `search` (`"Search projects"`).
    #[prop(default = ProjectPickerLabels::default().search)]
    pub search: SharedString,
    /// Its `empty` (`"No projects found"`).
    #[prop(default = ProjectPickerLabels::default().empty)]
    pub empty: SharedString,
    /// Its `add` (`"Add project…"`).
    #[prop(default = ProjectPickerLabels::default().add)]
    pub add: SharedString,
    /// While projects load, a search's or the next ones.
    #[prop(default = ProjectPickerLabels::default().loading)]
    pub loading: SharedString,
}

impl Default for ProjectPickerLabels {
    fn default() -> Self {
        let f = |f: fn(SharedString) -> String| {
            Func(Rc::new(move |s: SharedString| SharedString::from(f(s)))
                as Rc<dyn Fn(SharedString) -> SharedString>)
        };
        Self {
            picker: f(|p| format!("Project: {p}")),
            none_in: f(|g| format!("No project on {g}")),
            add_in: f(|g| format!("Add project on {g}")),
            separator: " · ".into(),
            none: "No project".into(),
            search: "Search projects".into(),
            empty: "No projects found".into(),
            add: "Add project…".into(),
            loading: "Loading projects…".into(),
        }
    }
}

/// A ProjectPicker's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ProjectPickerVariant {
    /// `"ghost"`: a pill in an input group's addon (a composer's).
    #[default]
    Ghost,
    /// `"outline"`: a form's field, as wide as it.
    Outline,
}

// No project's id starts with a NUL (agentui's `NUL`).
const NONE: &str = "\u{0}none";
const ADD: &str = "\u{0}add";

fn none_of(id: &str) -> SharedString {
    format!("{NONE}\u{0}{id}").into()
}

fn add_of(id: &str) -> SharedString {
    format!("{ADD}\u{0}{id}").into()
}

/// What a row's id stands for.
#[derive(Debug, Clone, PartialEq)]
enum Row {
    Project(usize),
    /// "No project", of a group's (its place's index) or the list's.
    None(Option<usize>),
    /// "Add project…", of a group's or the list's.
    Add(Option<usize>),
}

/// A place projects are in: a group, or the list's one place of `projects`.
#[derive(Debug, Clone, PartialEq)]
struct Place {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    unavailable: Option<SharedString>,
    projects: std::ops::Range<usize>,
}

/// What the picker knows of its projects, made once per change of them:
/// the projects in order, their names, their places, and the maps by id.
#[derive(Debug, Default)]
struct Known {
    grouped: bool,
    places: Vec<Place>,
    projects: Vec<AppProject>,
    names: Vec<ProjectNameParts>,
    place_of: Vec<usize>,
    by_id: HashMap<SharedString, usize>,
    place_by_id: HashMap<SharedString, usize>,
}

/// [`Known`] behind an `Rc`, equal by pointer: a memo's value.
#[derive(Debug, Clone, Default)]
struct Model(Rc<Known>);

impl PartialEq for Model {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Known {
    fn new(projects: &[AppProject], groups: Option<&[ProjectPickerGroup]>) -> Self {
        let mut k = Known {
            grouped: groups.is_some(),
            ..Default::default()
        };
        let own = [ProjectPickerGroup {
            projects: projects.to_vec(),
            ..Default::default()
        }];
        let groups = groups.unwrap_or(&own);
        for g in groups {
            let start = k.projects.len();
            // Names tell apart the projects of one place (agentui's per group).
            k.names.extend(project_names(&g.projects));
            k.projects.extend(g.projects.iter().cloned());
            k.place_by_id.insert(g.id.clone(), k.places.len());
            k.place_of
                .extend(std::iter::repeat_n(k.places.len(), g.projects.len()));
            k.places.push(Place {
                id: g.id.clone(),
                label: g.label.clone(),
                icon: g.icon,
                unavailable: g.unavailable.clone(),
                projects: start..k.projects.len(),
            });
        }
        k.by_id = k
            .projects
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.clone(), i))
            .collect();
        k
    }

    /// What `id` (a row's) stands for.
    fn row(&self, id: &str) -> Option<Row> {
        let place = |rest: &str| -> Option<Option<usize>> {
            if rest.is_empty() {
                Some(None)
            } else {
                rest.strip_prefix('\u{0}')
                    .map(|g| self.place_by_id.get(g).copied())
            }
        };
        if let Some(rest) = id.strip_prefix(NONE) {
            return place(rest).map(Row::None);
        }
        if let Some(rest) = id.strip_prefix(ADD) {
            return place(rest).map(Row::Add);
        }
        self.by_id.get(id).map(|&i| Row::Project(i))
    }

    /// The words a project's row is read and searched by: its name, its
    /// hint, its path line and its detail (agentui's row's text).
    fn label(&self, i: usize, place: &Place) -> String {
        let p = &self.projects[i];
        let n = &self.names[i];
        let mut words = vec![n.name.to_string()];
        words.extend(n.hint.iter().map(|h| h.to_string()));
        words.push(
            p.unavailable
                .clone()
                .or_else(|| place.unavailable.clone())
                .unwrap_or_else(|| p.path.clone())
                .to_string(),
        );
        words.extend(p.detail.iter().map(|d| d.to_string()));
        words.join(" ")
    }

    /// agentui's `matches`: a project's name, hint and path, or "No
    /// project", with its place's label, holds `query` (lower case).
    fn matches(&self, row: &Row, query: &str, none: &str) -> bool {
        let (text, place) = match *row {
            Row::Project(i) => {
                let n = &self.names[i];
                (
                    format!(
                        "{}{} {}",
                        n.name,
                        n.hint.as_ref().map(|h| format!(" {h}")).unwrap_or_default(),
                        self.projects[i].path
                    ),
                    Some(self.place_of[i]),
                )
            }
            Row::None(place) | Row::Add(place) => (none.to_string(), place),
        };
        let place = place.map(|p| self.places[p].label.as_str()).unwrap_or("");
        format!("{text} {place}").to_lowercase().contains(query)
    }

    /// Whether a place shows a heading: with more than one, or one that
    /// cannot be used.
    fn heading(&self, place: usize) -> bool {
        self.grouped && (self.places.len() > 1 || self.places[place].unavailable.is_some())
    }
}

/// The props of [`ProjectPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProjectPickerProps {
    /// In the order to show them (without `groups`).
    #[prop(default)]
    pub projects: Prop<Vec<AppProject>>,
    /// The places projects live, each a labelled group; project ids are
    /// unique across them.
    pub groups: Prop<Option<Vec<ProjectPickerGroup>>>,
    /// The group picked for none; ignored when a known project is picked.
    pub group: Prop<Option<SharedString>>,
    /// The project picked; `None` for none.
    pub value: Prop<Option<SharedString>>,
    /// The project picked where `projects` may not have it (searched by
    /// the app): the trigger shows it. By default the last of `projects`
    /// it was seen among.
    pub selected: Prop<Option<AppProject>>,
    /// Whether "No project" is offered (each group's, in groups).
    #[prop(default = true)]
    pub none: Prop<bool>,
    /// "Add project…" is offered (agentui's `onAddProject` given).
    #[prop(default)]
    pub addable: Prop<bool>,
    /// The app searches (agentui's `onQueryChange` given): its projects
    /// are the results, not filtered again.
    #[prop(default)]
    pub remote: Prop<bool>,
    /// There are more to load as the list's end shows (agentui's
    /// `onLoadMore` given).
    #[prop(default)]
    pub more: Prop<bool>,
    /// While projects load, a search's or the next ones.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The app's own content under the list (a folder browser).
    pub footer: Prop<Option<Slot>>,
    /// agentui's `detail` as a node (a branch's icon beside its name): a
    /// project's detail drawn by it where the project has one (its text
    /// `detail` then names it to a screen reader and the search).
    pub render_detail: Prop<Option<Renderer<AppProject>>>,
    /// Its list open (controlled; the app's, e.g. opened from a shortcut).
    pub open: Prop<Option<bool>>,
    /// agentui's `variant` (default `"ghost"`).
    #[prop(default)]
    pub variant: Prop<ProjectPickerVariant>,
    /// agentui's `labels`: its words, agentui's unless given.
    #[prop(default)]
    pub labels: Prop<ProjectPickerLabels>,
    /// What screen readers call it in a form (its field's label); else
    /// `labels.picker` of the project picked.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Classes for its trigger (agentui's `className`).
    pub class: Prop<Option<SharedString>>,
    /// Its test id, on its trigger; its list's is `<testID>:list`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`ProjectPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProjectPickerEvent {
    /// A project (`Some`) or none was picked, with its group
    /// (`onValueChange`).
    #[args(project, group)]
    ValueChange(Option<SharedString>, Option<SharedString>),
    /// "Add project…" was chosen: its group and what was searched
    /// (`onAddProject`).
    #[args(group, query)]
    AddProject(Option<SharedString>, SharedString),
    /// The search, as it is typed (`onQueryChange`).
    #[args(query)]
    QueryChange(SharedString),
    /// The list's end came into view (`onLoadMore`).
    LoadMore,
    /// Its list opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `contextPill`: a pill of a composer's context row, 28pt, no
/// edge (a fill on hover), 12pt, its 14pt icon a grey lighter than its
/// value; 36pt and 14pt on a finger's screen (`pointer-coarse:`).
const CONTEXT_PILL: &str = "h-7 gap-1 rounded-md px-2 text-xs font-normal text-muted-foreground hover:text-foreground min-w-0";
const CONTEXT_PILL_COARSE: &str = "h-9 gap-1 rounded-md px-2 text-sm font-normal text-muted-foreground hover:text-foreground min-w-0";

fn context_pill() -> &'static str {
    if matches!(idiom(), Idiom::Desktop) {
        CONTEXT_PILL
    } else {
        CONTEXT_PILL_COARSE
    }
}

/// agentui's ComboboxItem's classes (`indicator="check"`).
const ITEM_CLASS: &str = "relative w-full justify-center min-h-8 rounded-md py-1 pr-8 pl-2 text-sm focus:bg-accent focus:text-accent-foreground disabled:opacity-50 group";
/// agentui's ComboboxLabel's, with the heading's icon beside it.
const GROUP_CLASS: &str = "flex-row items-center gap-1 px-2 py-1 text-xs text-muted-foreground";
/// agentui's ComboboxSeparator's.
const SEPARATOR_CLASS: &str = "mx-2 my-1 h-px bg-border";
/// agentui's ComboboxInput in a popup: a row's height on a muted ground,
/// 4pt in from the popup's edges, a search icon before it.
const SEARCH_BAR_CLASS: &str = "m-1 mb-0 h-8 flex-row items-center gap-2 rounded-md bg-muted pl-3";
const SEARCH_CLASS: &str =
    "h-8 min-w-0 flex-1 pr-2 text-sm bg-transparent placeholder:text-muted-foreground";
/// agentui's ComboboxList's: at most 18rem less the search row, 4pt in.
const LIST_CLASS: &str = "max-h-[252px] p-1";

/// Its icon: 16pt (the item's `[&_svg]:size-4`), stroke 2.
fn icon(name: IconName) -> impl IntoElement {
    glyph_stroked(move || name, None, "2")
        .accessible(false)
        .size_4()
}

/// agentui's `ProjectPicker`: a button with the project's name that opens
/// a list to search, a project or none to pick, "Add project…" to call the
/// app. Projects may come in labelled groups, each with its own none and
/// add rows; an unavailable group's rows are disabled.
#[component]
pub fn ProjectPicker(props: ProjectPickerProps, cx: Scope<ProjectPickerEvent>) -> impl IntoElement {
    let labels = move || props.labels.get();
    let query = signal(SharedString::default());
    let searched = computed(move || query.with(|q| q.trim().to_lowercase()));
    // Once per change of the projects: names, places and maps (never per row).
    let model = computed(move || {
        Model(Rc::new(props.projects.with(|projects| {
            props
                .groups
                .with(|groups| Known::new(projects, groups.as_deref()))
        })))
    });
    let named = computed(move || model.with(|m| m.0.grouped && m.0.places.len() > 1));

    // The picked one as last seen among the projects: searched by the
    // app, its results may not have it.
    let seen = signal(None::<AppProject>);
    let listed = computed(move || {
        let value = props.value.get()?;
        model.with(|m| m.0.by_id.get(&value).map(|&i| m.0.projects[i].clone()))
    });
    effect(move || {
        if let Some(l) = listed.get()
            && seen.with_untracked(|s| s.as_ref() != Some(&l))
        {
            seen.set(Some(l));
        }
    });
    let known = computed(move || {
        let value = props.value.get()?;
        listed
            .get()
            .or_else(|| props.selected.get().filter(|s| s.id == value))
            .or_else(|| seen.get().filter(|s| s.id == value))
    });
    let picked_place = computed(move || {
        model.with(|m| {
            let m = &m.0;
            if !m.grouped {
                return None;
            }
            known
                .with(|k| {
                    k.as_ref()
                        .and_then(|k| m.by_id.get(&k.id))
                        .map(|&i| m.place_of[i])
                })
                .or_else(|| {
                    props
                        .group
                        .with(|g| m.place_by_id.get(g.as_deref().unwrap_or("")).copied())
                })
                .or((!m.places.is_empty()).then_some(0))
        })
    });
    // The row checked: the project, or the none row of its place.
    let picked = computed(move || -> Option<SharedString> {
        if let Some(k) = known.get() {
            return Some(k.id);
        }
        if !props.none.get() {
            return None;
        }
        Some(match picked_place.get() {
            Some(p) => model.with(|m| none_of(&m.0.places[p].id)),
            None => NONE.into(),
        })
    });
    let shown = move || -> SharedString {
        match known.get() {
            Some(k) => model.with(|m| {
                m.0.by_id
                    .get(&k.id)
                    .map(|&i| m.0.names[i].name.clone())
                    .unwrap_or_else(|| own_name(&k))
            }),
            None => labels().none,
        }
    };
    let shown_group = move || -> Option<SharedString> {
        if !named.get() {
            return None;
        }
        picked_place
            .get()
            .map(|p| model.with(|m| m.0.places[p].label.clone()))
    };

    // The rows the list shows: agentui's items through its filter, made
    // again as the projects, the search or the pick change.
    let rows = computed(move || -> Vec<CommandItem> {
        let q = searched.get();
        let none = props.none.get();
        let addable = props.addable.get();
        let remote = props.remote.get();
        let picked = picked.get();
        let l = labels();
        let named = named.get();
        model.with(|m| {
            let m = &m.0;
            let mut out = Vec::with_capacity(m.projects.len() + 2 * m.places.len());
            let keep = |row: &Row| remote || q.is_empty() || m.matches(row, &q, &l.none);
            for (pi, place) in m.places.iter().enumerate() {
                let heading = m.heading(pi).then(|| {
                    SharedString::from(match &place.unavailable {
                        Some(u) => format!("{}{}{u}", place.label, l.separator),
                        None => place.label.to_string(),
                    })
                });
                let group_unavailable = place.unavailable.is_some();
                let item = |id: SharedString, label: String, disabled: bool| {
                    let mut it = CommandItem::new(id.clone(), label).disabled(disabled);
                    if let Some(h) = &heading {
                        it = it.group(h.clone());
                    }
                    it.checked(picked.as_ref() == Some(&id))
                };
                // Searched by the app, "No project" is not among its results.
                let offers_none = if m.grouped {
                    none
                } else {
                    none && !(remote && !q.is_empty())
                };
                if offers_none {
                    let row = Row::None(m.grouped.then_some(pi));
                    if keep(&row) {
                        let id = if m.grouped {
                            none_of(&place.id)
                        } else {
                            NONE.into()
                        };
                        let label = if named {
                            (l.none_in)(place.label.clone())
                        } else {
                            l.none.clone()
                        };
                        out.push(item(id, label.to_string(), group_unavailable));
                    }
                }
                for i in place.projects.clone() {
                    if !keep(&Row::Project(i)) {
                        continue;
                    }
                    let p = &m.projects[i];
                    out.push(item(
                        p.id.clone(),
                        m.label(i, place),
                        p.unavailable.is_some() || group_unavailable,
                    ));
                }
                // A heading's add row is its last; without headings it is apart, at the foot.
                if addable && heading.is_some() {
                    let shows = remote
                        || q.is_empty()
                        || (none && m.matches(&Row::None(Some(pi)), &q, &l.none))
                        || place
                            .projects
                            .clone()
                            .any(|i| m.matches(&Row::Project(i), &q, &l.none));
                    if shows {
                        let label = if named {
                            (l.add_in)(place.label.clone())
                        } else {
                            l.add.clone()
                        };
                        out.push(item(
                            add_of(&place.id),
                            label.to_string(),
                            group_unavailable,
                        ));
                    }
                }
            }
            out
        })
    });
    // Searched, none of its projects found: its own line.
    let found = computed(move || {
        let q = searched.get();
        let remote = props.remote.get();
        let none = labels().none;
        model.with(|m| {
            let m = &m.0;
            if remote {
                return !m.projects.is_empty();
            }
            (0..m.projects.len()).any(|i| m.matches(&Row::Project(i), &q, &none))
        })
    });
    // The add row apart at the foot (no headings), and its place.
    let foot_add = computed(move || -> Option<Option<usize>> {
        if !props.addable.get() {
            return None;
        }
        model.with(|m| {
            let m = &m.0;
            if m.places.is_empty() || m.heading(0) {
                return None;
            }
            Some(m.grouped.then_some(0))
        })
    });

    let open_own = signal(false);
    let open = computed(move || props.open.get().unwrap_or_else(|| open_own.get()));
    let set_open = move |next: bool| {
        if open.get_untracked() != next {
            open_own.set(next);
            cx.emit(ProjectPickerEvent::OpenChange(next));
        }
        if !next {
            query.set(SharedString::default());
            // base-ui's Combobox empties its input as its list closes, and
            // says so (agentui's `onInputValueChange`): an app that searches
            // shows its first projects again.
            if untracked(|| props.remote.get()) {
                cx.emit(ProjectPickerEvent::QueryChange(SharedString::default()));
            }
        }
    };
    let choose = move |id: SharedString| {
        let row = model.with_untracked(|m| m.0.row(&id));
        let place_id =
            |p: Option<usize>| p.map(|p| model.with_untracked(|m| m.0.places[p].id.clone()));
        match row {
            Some(Row::Add(p)) => cx.emit(ProjectPickerEvent::AddProject(
                place_id(p),
                query.get_untracked(),
            )),
            Some(Row::None(p)) => cx.emit(ProjectPickerEvent::ValueChange(None, place_id(p))),
            Some(Row::Project(i)) => {
                let group = model.with_untracked(|m| {
                    m.0.grouped.then(|| m.0.places[m.0.place_of[i]].id.clone())
                });
                cx.emit(ProjectPickerEvent::ValueChange(Some(id), group))
            }
            None => {}
        }
        set_open(false);
    };

    // LoadMore: the last project's row drawn is the list's end in view (the
    // list makes the rows near its viewport): asked once per last row.
    let asked = stored(None::<SharedString>);
    let last_project = computed(move || model.with(|m| m.0.projects.last().map(|p| p.id.clone())));
    let reached = move |id: &SharedString| {
        if !props.more.get_untracked()
            || props.loading.get_untracked()
            || last_project.with_untracked(|l| l.as_ref() != Some(id))
            || asked.with(|a| a.as_ref() == Some(id))
        {
            return;
        }
        asked.replace(Some(id.clone()));
        set_timeout(std::time::Duration::ZERO, move || {
            cx.emit(ProjectPickerEvent::LoadMore)
        });
    };

    let render_item = move |entry: &CommandEntry| -> AnyElement {
        let row = model.with_untracked(|m| m.0.row(&entry.id));
        let checked = entry.checked;
        let tick_id = SharedString::from(format!("project-tick:{}", entry.id));
        let tick = move || {
            let tick_id = tick_id.clone();
            when(
                move || checked,
                move || {
                    view()
                        .test_id(&tick_id)
                        .absolute()
                        // In the row's end padding (`absolute right-2` of the row, `pr-8`).
                        .right(px(-24.0))
                        .size_4()
                        .items_center()
                        .justify_center()
                        .app_class(Some(SharedString::from("text-muted-foreground")))
                        .child(icon(IconName::Tick02))
                },
            )
        };
        match row {
            Some(Row::Project(i)) => {
                reached(&entry.id);
                let (p, n, place) = model.with_untracked(|m| {
                    let m = &m.0;
                    (
                        m.projects[i].clone(),
                        m.names[i].clone(),
                        m.places[m.place_of[i]].clone(),
                    )
                });
                let second = p
                    .unavailable
                    .clone()
                    .or(place.unavailable.clone())
                    .unwrap_or(p.path.clone());
                view()
                    .flex_1()
                    .min_w_0()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .accessible(false)
                    .child(icon(IconName::Folder01))
                    .child(
                        view()
                            .flex_1()
                            .min_w_0()
                            .child(
                                // The chosen one's name a step bolder, beside its tick.
                                text(n.name.clone())
                                    .app_class(Some(SharedString::from(if checked {
                                        "truncate font-medium"
                                    } else {
                                        "truncate"
                                    })))
                                    .when_some(n.hint.clone(), |t, h| {
                                        t.child(" ").child(
                                            text(h).app_class(Some(SharedString::from(
                                                "text-muted-foreground font-normal",
                                            ))),
                                        )
                                    }),
                            )
                            .child(text(second).app_class(Some(SharedString::from(
                                "truncate text-xs text-muted-foreground",
                            )))),
                    )
                    .when_some(p.detail.clone(), |v, d| {
                        let id = format!("project-detail:{}", p.id);
                        match props.render_detail.get() {
                            // The app's node in the detail's place, as wide as it at most.
                            Some(render) => v.child(
                                view()
                                    .test_id(&id)
                                    .flex_row()
                                    .min_w_0()
                                    .app_class(Some(SharedString::from(
                                        "ms-auto max-w-2/5 shrink-0 text-xs text-muted-foreground",
                                    )))
                                    .child(render.render(id.clone(), p.clone()).min_w_0().flex_1()),
                            ),
                            None => v.child(
                                text(d)
                                    .test_id(&id)
                                    .app_class(Some(SharedString::from(
                                        "ms-auto max-w-2/5 shrink-0 truncate text-xs text-muted-foreground",
                                    ))),
                            ),
                        }
                    })
                    .child(tick())
                    .into_element()
            }
            Some(Row::Add(_)) | Some(Row::None(_)) => {
                let add = matches!(row, Some(Row::Add(_)));
                let l = labels();
                view()
                    .flex_1()
                    .min_w_0()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .accessible(false)
                    .child(icon(if add {
                        IconName::FolderAdd
                    } else {
                        IconName::FolderRemove
                    }))
                    .child(
                        text(if add { l.add } else { l.none })
                            .app_class(Some(SharedString::from("truncate"))),
                    )
                    .child(tick())
                    .into_element()
            }
            None => view().into_element(),
        }
    };
    let render_group = move |group: &CommandGroup| -> AnyElement {
        let icon_of = model.with_untracked(|m| {
            m.0.places
                .iter()
                .find(|p| group.heading.starts_with(p.label.as_str()))
                .and_then(|p| p.icon)
        });
        view()
            .flex_row()
            .items_center()
            .gap_1()
            .when_some(icon_of, |v, name| {
                v.child(
                    glyph_stroked(move || name, None, "2")
                        .accessible(false)
                        .size_3p5(),
                )
            })
            .child(text(group.heading.clone()))
            .into_element()
    };

    // Under the rows: the empty line, the loading line, and "Add project…" apart.
    let foot = move || {
        view()
            .child(when(
                move || !searched.with(String::is_empty) && !found.get() && !props.loading.get(),
                move || {
                    text(move || labels().empty)
                        .test_id("project-picker-empty")
                        .app_class(Some(SharedString::from("px-3 py-2 text-sm text-muted-foreground")))
                },
            ))
            .child(when(props.loading, move || {
                view()
                    .role(AccessibilityRole::Progressbar)
                    .optional_label(move || Some(labels().loading))
                    .app_class(Some(SharedString::from(
                        "min-h-8 flex-row items-center gap-2 px-3 text-sm text-muted-foreground",
                    )))
                    .child(crate::ui::spinner::spinner())
                    .child(text(move || labels().loading))
            }))
            .child(when(
                move || foot_add.with(Option::is_some),
                move || {
                    let place = move || foot_add.get().flatten();
                    let unavailable = move || {
                        place().is_some_and(|p| model.with(|m| m.0.places[p].unavailable.is_some()))
                    };
                    view()
                        .test_id("project-picker-add")
                        .p_1()
                        .border_t_1()
                        .app_class(Some(SharedString::from("border-border")))
                        .child(
                            nsh_base::button()
                                .app_class(Some(SharedString::from(
                                    "w-full flex-row items-center gap-2 min-h-8 rounded-md py-1 pr-8 pl-2 text-sm hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent disabled:opacity-50",
                                )))
                                .disabled(unavailable)
                                .accessibility_label(move || {
                                    let l = labels();
                                    Some(match place() {
                                        Some(p) if named.get() => {
                                            (l.add_in)(model.with(|m| m.0.places[p].label.clone()))
                                        }
                                        _ => l.add,
                                    })
                                })
                                .on_press(move || {
                                    let id = match place() {
                                        Some(p) => add_of(&model.with_untracked(|m| m.0.places[p].id.clone())),
                                        None => ADD.into(),
                                    };
                                    choose(id)
                                })
                                .child(icon(IconName::FolderAdd))
                                .child(text(move || labels().add)),
                        )
                },
            ))
            .child(props.footer.place(|f| {
                f.p_1()
                    .border_t_1()
                    .app_class(Some(SharedString::from("border-border")))
            }))
    };

    let anchor_width = signal(0.0f32);
    let trigger_children = move || {
        (
            glyph_stroked(
                move || {
                    if known.with(Option::is_none) && props.none.get() {
                        IconName::FolderRemove
                    } else {
                        IconName::Folder01
                    }
                },
                None,
                "2",
            )
            .accessible(false),
            text(shown)
                .flex_1()
                .min_w_0()
                .text_left()
                .app_class(Some(SharedString::from("truncate")))
                .child(when(
                    move || shown_group().is_some(),
                    move || {
                        text(move || {
                            SharedString::from(format!(
                                "{}{}",
                                labels().separator,
                                shown_group().unwrap_or_default()
                            ))
                        })
                        .app_class(Some(SharedString::from("text-muted-foreground")))
                    },
                )),
        )
    };
    let name = move || {
        props.accessibility_label.get().or_else(|| {
            let full = match shown_group() {
                Some(g) => format!("{}{}{g}", shown(), labels().separator),
                None => shown().to_string(),
            };
            Some((labels().picker)(full.into()))
        })
    };
    let trigger = move || -> AnyElement {
        let (glyph, words) = trigger_children();
        let b = crate::ui::button::button()
            .accessibility_label(name)
            .disabled(props.disabled)
            .on_layout(move |b: &Bounds<Points>| anchor_width.set(b.size.width.0))
            .when_some(untracked(|| props.test_id.get()), |b, id| b.test_id(&id));
        match untracked(|| props.variant.get()) {
            ProjectPickerVariant::Outline => b
                .variant(ButtonVariant::Outline)
                .app_class(move || {
                    Some(SharedString::from(match props.class.get() {
                        Some(c) => format!("w-full min-w-0 justify-start font-normal {c}"),
                        None => "w-full min-w-0 justify-start font-normal".into(),
                    }))
                })
                .child(glyph.size_4())
                .child(words)
                .into_element(),
            ProjectPickerVariant::Ghost => b
                .variant(ButtonVariant::Ghost)
                .app_class(move || {
                    Some(SharedString::from(match props.class.get() {
                        Some(c) => format!("{} {c}", context_pill()),
                        None => context_pill().into(),
                    }))
                })
                // Its icon 14pt, a grey lighter than its value (`[&>svg:not(:last-child)]`).
                .child(
                    glyph
                        .size_3p5()
                        .app_class(Some(SharedString::from("text-subtle-foreground"))),
                )
                .child(words)
                .into_element(),
        }
    };

    crate::ui::popover::popover()
        .align(PopoverAlign::Start)
        .side_offset(6.0)
        .open(move || Some(open.get()))
        .on_open_change(move |o: &bool| set_open(*o))
        .class(move || {
            Some(SharedString::from(match props.variant.get() {
                // As wide as the field, at least 18rem.
                ProjectPickerVariant::Outline => {
                    format!("gap-0 p-0 min-w-72 w-[{}px]", anchor_width.get().max(288.0))
                }
                ProjectPickerVariant::Ghost => "w-72 gap-0 p-0".to_string(),
            }))
        })
        .trigger(trigger())
        .child(
            nsh_base::command()
                .items(move || rows.get())
                .filterable(false)
                .query(move || Some(query.get()))
                .auto_focus(true)
                .loading(props.loading)
                .placeholder(move || Some(labels().search))
                .accessibility_label(move || Some(labels().search))
                .search_bar_class(Some(SharedString::from(SEARCH_BAR_CLASS)))
                .search_prefix(
                    glyph_stroked(|| IconName::Search01, None, "2")
                        .accessible(false)
                        .size_4()
                        .app_class(Some(SharedString::from("text-muted-foreground"))),
                )
                .search_class(Some(SharedString::from(SEARCH_CLASS)))
                .list_class(Some(SharedString::from(LIST_CLASS)))
                .item_class(Some(SharedString::from(ITEM_CLASS)))
                .group_class(Some(SharedString::from(GROUP_CLASS)))
                .separator_class(Some(SharedString::from(SEPARATOR_CLASS)))
                .render_item(render_item)
                .render_group(render_group)
                .footer(foot())
                .on_query_change(move |q: &SharedString| {
                    query.set(q.clone());
                    cx.emit(ProjectPickerEvent::QueryChange(q.clone()));
                })
                .on_select(move |id: &SharedString| choose(id.clone()))
                .on_cancel(move || set_open(false))
                .when_some(untracked(|| props.test_id.get()), |c, id| {
                    c.test_id(&format!("{id}:list"))
                }),
        )
}

/// The props of [`ProjectName`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProjectNameProps {
    /// The project.
    pub project: Prop<AppProject>,
    /// Its folder before its name; none where the name is a path's part.
    #[prop(default = true)]
    pub icon: Prop<bool>,
}

/// agentui's `ProjectName`: a project's name and folder, its directory in
/// a hint, a stop of the keyboard so the keyboard can show it (agentui's
/// `tabIndex={0}` span). agentui's `render` (a breadcrumb's link) has no
/// Rust form: the app's link holds a ProjectName.
#[component]
pub fn ProjectName(props: ProjectNameProps) -> impl IntoElement {
    let name = move || props.project.with(own_name);
    let path = move || props.project.with(|p| p.path.clone());
    view()
        .focusable(true)
        .flex_row()
        .items_center()
        .gap_2()
        .min_w_0()
        .rounded_md()
        .app_class(Some(SharedString::from(
            "focus-visible:ring-3 focus-visible:ring-ring/50",
        )))
        .role(AccessibilityRole::Text)
        .optional_label(move || Some(SharedString::from(format!("{}, {}", name(), path()))))
        .tooltip(crate::ui::tooltip::tooltip().child(text(path)))
        .child(when(props.icon, || icon(IconName::Folder01)))
        .child(
            text(name)
                .min_w_0()
                .app_class(Some(SharedString::from("truncate"))),
        )
}

/// The props of [`ComposerContextButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerContextButtonProps {
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its content: an icon, its value, a chevron.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerContextButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerContextButtonEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `ComposerContextButton`: a pill of a composer's context row,
/// the project picker's look, for the app's own pickers beside it.
#[component]
pub fn ComposerContextButton(
    props: ComposerContextButtonProps,
    cx: Scope<ComposerContextButtonEvent>,
) -> impl IntoElement {
    crate::ui::button::button()
        .variant(ButtonVariant::Ghost)
        .accessibility_label(props.accessibility_label)
        .disabled(props.disabled)
        .on_press(move || cx.emit(ComposerContextButtonEvent::Press))
        .app_class(Some(SharedString::from(context_pill())))
        .child(props.children)
}

/// The props of [`ComposerContext`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerContextProps {
    /// Whether its conversation has started: its project is fixed, shown
    /// (`project`), not picked.
    #[prop(default)]
    pub started: Prop<bool>,
    /// The project picker, while it has not started (agentui's picker
    /// props: the app's ProjectPicker), drawn by its renderer: it is placed
    /// in the row's addon, another component, where an app's slot would
    /// not be placed (nsh).
    pub picker: Prop<Option<Renderer<PickerAt>>>,
    /// The project shown once it has started.
    pub project: Prop<Option<AppProject>>,
    /// The app's other context (agentui's `children`): pills, a short line
    /// between each.
    pub children: Prop<Children>,
    /// Whether the app gives other context (`children`): started without
    /// it, the row is gone.
    #[prop(default)]
    pub more: Prop<bool>,
}

/// What a ComposerContext's `picker` renderer is given: always the same, so
/// the picker is made once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, JsObject)]
pub struct PickerAt {}

fn pill_line(at: usize) -> impl IntoElement {
    crate::ui::separator::separator()
        .test_id(&format!("composer-context-line:{at}"))
        .orientation(crate::ui::separator::SeparatorOrientation::Vertical)
        .mx_0p5()
        .h_4()
        .self_center()
}

/// agentui's `ComposerContext`: the row at the top of a Composer that says
/// where its conversation runs: its project picked here for a new one;
/// once started, its project shown, or the row gone unless the app has
/// more to show in it.
#[component]
pub fn ComposerContext(props: ComposerContextProps) -> impl IntoElement {
    let lead = computed(move || {
        if props.started.get() {
            props.project.with(Option::is_some)
        } else {
            props.picker.with(Option::is_some)
        }
    });
    when(
        move || !props.started.get() || props.more.get(),
        move || {
            crate::ui::input_group::input_group_addon()
                .test_id("composer-context")
                .align(InputGroupAddonAlign::BlockStart)
                .app_class(Some(SharedString::from(
                    "gap-1 px-2 pt-2 pb-0 text-xs text-muted-foreground",
                )))
                .child(
                    when(
                        move || !props.started.get(),
                        move || {
                            dynamic(move || {
                                props.picker.get().map(|r| r.render("picker", PickerAt {}))
                            })
                        },
                    )
                    .otherwise(move || {
                        when(
                            move || props.project.with(Option::is_some),
                            move || {
                                project_name()
                                    .project(move || props.project.get().unwrap_or_default())
                            },
                        )
                    }),
                )
                .children_each(props.children, move |child, at| {
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(when(
                            move || lead.get() || at.index() > 0,
                            move || pill_line(untracked(|| at.index())),
                        ))
                        .child(child.into_element())
                })
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str, path: &str) -> AppProject {
        AppProject {
            id: id.to_string().into(),
            path: path.to_string().into(),
            ..Default::default()
        }
    }

    #[test]
    fn names_tell_apart_projects_of_one_name_by_the_fewest_directories() {
        let names = project_names(&[
            p("a", "~/code/app"),
            p("b", "~/work/app"),
            p("c", "~/code/docs"),
            p("d", "/srv/x/code/app"),
        ]);
        assert_eq!(names[0].name, "app");
        // `code` is shared by a and d: two directories tell them apart.
        assert_eq!(names[0].hint.as_deref(), Some("~/code"));
        assert_eq!(names[1].hint.as_deref(), Some("~/work"));
        assert_eq!(names[3].hint.as_deref(), Some("x/code"));
        assert_eq!(
            names[2],
            ProjectNameParts {
                name: "docs".into(),
                hint: None
            }
        );
    }

    #[test]
    fn the_apps_own_name_and_hint_win() {
        let mut a = p("a", "~/code/app");
        a.name = Some("App".into());
        a.hint = Some("Worker".into());
        let names = project_names(&[a, p("b", "~/code/App")]);
        assert_eq!(
            names[0],
            ProjectNameParts {
                name: "App".into(),
                hint: Some("Worker".into())
            }
        );
        assert_eq!(names[1].hint.as_deref(), Some("~/code"));
    }

    #[test]
    fn many_projects_of_one_name_are_named_in_linear_time() {
        let projects: Vec<_> = (0..20_000)
            .map(|i| p(&format!("p{i}"), &format!("~/w{i}/app")))
            .collect();
        let started = std::time::Instant::now();
        let names = project_names(&projects);
        assert_eq!(names[19_999].hint.as_deref(), Some("w19999"));
        // agentui's spreads would copy 2·10⁸ entries; this is one pass.
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }
}
