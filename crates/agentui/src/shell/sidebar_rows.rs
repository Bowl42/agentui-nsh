//! agentui's AgentAppSidebar as rows: the app's projects, groups and
//! conversations, where the reader is and what they folded, made into the
//! one flat list of rows the sidebar draws (its headings, projects,
//! conversations a level in or more, "Show all", empty notes). Computed
//! once per change of any of them, in one pass (O(n) in the rows, never
//! a row's work per row): a keyed virtualized list then rebinds only the
//! rows whose data differ. Pure, tested here; crate::components::
//! agent_app_sidebar draws the rows.

use std::collections::HashMap;

use nsh_core::prelude::SharedString;

use crate::components::agent_app_sidebar::{
    AppConversation, AppCurrent, AppProjectOpen, AppSidebarGroup, AppSidebarProject, AppTarget,
    ConversationStatus,
};
use crate::components::project_picker::{AppProject, ProjectNameParts, project_names};
use crate::ui::icon::IconName;

/// agentui's `pressing`: the most pressing status first.
pub const PRESSING: [ConversationStatus; 4] = [
    ConversationStatus::Waiting,
    ConversationStatus::Error,
    ConversationStatus::Running,
    ConversationStatus::Unread,
];

/// A section's heading of the flat sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// "Projects", with the add button where the app adds them.
    Projects,
    /// "Conversations": those in no project, or the app's.
    Conversations,
}

/// What a row says where a list is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// A project with no conversations: "No conversations yet".
    NoConversations,
    /// A group with nothing in it: "Nothing here yet".
    GroupEmpty,
}

/// Under another conversation: ├ with more after it, └ the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    /// More follow it.
    Middle,
    /// The last.
    Last,
}

/// A section's heading.
#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    /// Which.
    pub section: Section,
    /// The add button (the projects' heading, where the app adds them).
    pub add: bool,
    /// The sidebar's first row.
    pub first: bool,
}

/// A group's heading, which folds it.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupHead {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its icon.
    pub icon: Option<IconName>,
    /// Why it cannot be used.
    pub unavailable: Option<SharedString>,
    /// Open.
    pub open: bool,
    /// Its most pressing status (shown while it is closed).
    pub status: Option<ConversationStatus>,
    /// Its add button.
    pub add: bool,
    /// Room for an add button: some group has one.
    pub room: bool,
    /// The sidebar's first row.
    pub first: bool,
}

/// A project's row.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectHead {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// What tells it apart from another of its name.
    pub hint: Option<SharedString>,
    /// Why it cannot be used.
    pub unavailable: Option<SharedString>,
    /// A `tree`'s row, which folds its conversations; else a link to its page.
    pub tree: bool,
    /// Open (a tree's).
    pub open: bool,
    /// The reader is on its page.
    pub page: bool,
    /// Its conversations' most pressing status.
    pub status: Option<ConversationStatus>,
    /// At its end: its count or the app's `meta`, where no status takes its place.
    pub count: Option<SharedString>,
    /// Its new conversation button.
    pub new_here: bool,
    /// Its menu button.
    pub menu: bool,
    /// The first of its list (no 16pt before it).
    pub first: bool,
}

/// A conversation's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Its id.
    pub id: SharedString,
    /// Its title.
    pub title: SharedString,
    /// Its icon.
    pub icon: Option<IconName>,
    /// Its second line.
    pub detail: Option<SharedString>,
    /// When it was last active.
    pub time: Option<SharedString>,
    /// The app's mark before its time: an icon and its name.
    pub mark: Option<(IconName, SharedString)>,
    /// Its status, or folded the most pressing of those it hides too.
    pub status: Option<ConversationStatus>,
    /// How deep: 0 at the top.
    pub depth: u8,
    /// Its elbow, under another.
    pub branch: Option<Branch>,
    /// The levels (bit `l` for level `l`, from 1) whose line goes on past it.
    pub rails: u32,
    /// In a project: its title under the project's name.
    pub nested: bool,
    /// Its list has times: a column for one.
    pub timed: bool,
    /// The reader is in it.
    pub active: bool,
    /// It has conversations of its own.
    pub parent: bool,
    /// Its own shown.
    pub open: bool,
    /// How many are under it, at any depth.
    pub descendants: u32,
    /// Its menu button.
    pub menu: bool,
}

/// "Show all (N)".
#[derive(Debug, Clone, PartialEq)]
pub struct ShowAll {
    /// Whose list it ends (a project's id, or the group's).
    pub of: SharedString,
    /// Where it goes.
    pub target: AppTarget,
    /// How many there are.
    pub total: f64,
    /// The reader is on that page.
    pub here: bool,
    /// Under a project's name.
    pub nested: bool,
}

/// An empty list's words.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    /// Whose (a project's id, a group's).
    pub of: SharedString,
    /// What it says.
    pub kind: NoteKind,
    /// Under a project's name.
    pub nested: bool,
}

/// A row of the sidebar.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// A section's heading.
    Heading(Heading),
    /// A group's heading.
    Group(GroupHead),
    /// A project.
    Project(ProjectHead),
    /// A conversation.
    Line(Line),
    /// "Show all (N)".
    ShowAll(ShowAll),
    /// An empty list's words.
    Note(Note),
}

/// A row's identity among the rows: its kind and its id.
pub type RowKey = (u8, SharedString);

impl Row {
    /// Its identity among the rows.
    pub fn key(&self) -> RowKey {
        match self {
            Row::Heading(h) => (
                0,
                if h.section == Section::Projects {
                    "p"
                } else {
                    "c"
                }
                .into(),
            ),
            Row::Group(g) => (1, g.id.clone()),
            Row::Project(p) => (2, p.id.clone()),
            Row::Line(l) => (3, l.id.clone()),
            Row::ShowAll(s) => (4, s.of.clone()),
            Row::Note(n) => (5, n.of.clone()),
        }
    }
}

/// What the rows are made of: the AgentAppSidebar's props as they are.
pub struct Input<'a> {
    /// `projects`.
    pub projects: Option<&'a [AppSidebarProject]>,
    /// `groups`.
    pub groups: Option<&'a [AppSidebarGroup]>,
    /// `conversations`.
    pub conversations: Option<&'a [AppConversation]>,
    /// `conversationCount`.
    pub conversation_count: Option<f64>,
    /// `conversationsTarget`.
    pub conversations_target: &'a AppTarget,
    /// By group (more than one group, and `groupBy` "group").
    pub grouped: bool,
    /// `layout="tree"`.
    pub tree: bool,
    /// `shown`.
    pub shown: f64,
    /// `current`.
    pub current: Option<&'a AppCurrent>,
    /// `projectsOpen`.
    pub projects_open: Option<&'a [AppProjectOpen]>,
    /// `defaultProjectsOpen`.
    pub default_open: bool,
    /// The reader's folds by key (agentui's `useFold`), with the default.
    pub fold: &'a dyn Fn(&str, bool) -> bool,
    /// The app takes new conversations.
    pub new_conversation: bool,
    /// The app adds projects.
    pub addable: bool,
    /// The app gives projects a menu.
    pub project_menu: bool,
    /// The app gives conversations a menu.
    pub conversation_menu: bool,
}

/// Projects' names by id (agentui's `projectNames`, one O(n) pass): of
/// the flat list, or of each group's own.
pub fn names(
    projects: Option<&[AppSidebarProject]>,
    groups: Option<&[AppSidebarGroup]>,
    grouped: bool,
) -> HashMap<SharedString, ProjectNameParts> {
    let mut out = HashMap::new();
    let mut add = |list: &mut dyn Iterator<Item = &AppSidebarProject>| {
        let list: Vec<&AppSidebarProject> = list.collect();
        let plain: Vec<AppProject> = list.iter().map(|p| p.project()).collect();
        for (p, n) in list.iter().zip(project_names(&plain)) {
            out.insert(p.id.clone(), n);
        }
    };
    match (projects, groups) {
        (_, Some(groups)) if grouped => {
            for g in groups {
                add(&mut g.projects.iter());
            }
        }
        (Some(projects), _) => add(&mut projects.iter()),
        (None, Some(groups)) => add(&mut groups.iter().flat_map(|g| g.projects.iter())),
        (None, None) => {}
    }
    out
}

/// Whether a list holds a conversation, at any depth.
pub fn holds(conversations: &[AppConversation], id: Option<&str>) -> bool {
    let Some(id) = id else { return false };
    conversations
        .iter()
        .any(|c| c.id == id || holds(&c.children, Some(id)))
}

/// Whether a conversation in a list, or one under it, has a status.
fn showing(conversations: &[AppConversation], status: ConversationStatus) -> bool {
    conversations
        .iter()
        .any(|c| c.status == Some(status) || showing(&c.children, status))
}

/// How many conversations are under one, at any depth.
pub fn descendants(conversation: &AppConversation) -> u32 {
    conversation
        .children
        .iter()
        .map(|c| 1 + descendants(c))
        .sum()
}

/// agentui's `projectFacts`: how many conversations a project has, their
/// most pressing status and what its row ends with.
pub fn facts(
    project: &AppSidebarProject,
) -> (f64, Option<ConversationStatus>, Option<SharedString>) {
    let total = project.count.unwrap_or(project.conversations.len() as f64);
    let status = project.status.or_else(|| {
        PRESSING
            .into_iter()
            .find(|s| showing(&project.conversations, *s))
    });
    let meta = match &project.meta {
        None => (total != 0.0).then(|| SharedString::from(format!("{total}"))),
        // `null`, `""`: nothing.
        Some(m) if m.is_empty() => None,
        Some(m) => Some(m.clone()),
    };
    (total, status, meta)
}

/// Whether the reader is at a target: its row is the current one.
pub fn is_at(current: Option<&AppCurrent>, target: &AppTarget) -> bool {
    if let Some(c) = &target.conversation {
        return current.and_then(|c| c.conversation.as_ref()) == Some(c);
    }
    if let Some(p) = &target.project {
        return current.and_then(|c| c.project.as_ref()) == Some(p);
    }
    current.is_some_and(|c| c.no_project && c.group == target.group)
}

impl Input<'_> {
    fn open_project(&self, id: &SharedString) -> bool {
        self.projects_open
            .and_then(|o| o.iter().find(|o| &o.project == id).map(|o| o.open))
            .unwrap_or_else(|| (self.fold)(&format!("{id}:project"), self.default_open))
    }

    fn current_conversation(&self) -> Option<&str> {
        self.current.and_then(|c| c.conversation.as_deref())
    }

    /// The flat projects: `projects`, else the groups'.
    fn all_projects(&self) -> Vec<&AppSidebarProject> {
        match (self.projects, self.groups) {
            (Some(p), _) => p.iter().collect(),
            (None, Some(g)) => g.iter().flat_map(|g| g.projects.iter()).collect(),
            (None, None) => Vec::new(),
        }
    }

    /// The conversations in no project: `conversations`, else the groups'.
    fn loose(&self) -> Vec<&AppConversation> {
        match (self.conversations, self.groups) {
            (Some(c), _) => c.iter().collect(),
            (None, Some(g)) => g.iter().flat_map(|g| g.conversations.iter()).collect(),
            (None, None) => Vec::new(),
        }
    }

    fn loose_total(&self, loose: usize) -> f64 {
        self.conversation_count
            .unwrap_or_else(|| match (self.conversations, self.groups) {
                (None, Some(groups)) => groups
                    .iter()
                    .map(|g| g.conversation_count.unwrap_or(g.conversations.len() as f64))
                    .sum(),
                _ => loose as f64,
            })
    }
}

/// Shown of a list of `len` given: the first `shown` of them.
fn take(shown: f64, len: usize) -> usize {
    if shown.is_finite() {
        (shown.max(0.0) as usize).min(len)
    } else {
        len
    }
}

/// The sidebar's rows.
pub fn rows(input: &Input<'_>, names: &HashMap<SharedString, ProjectNameParts>) -> Vec<Row> {
    let mut out = Vec::new();
    if input.grouped
        && let Some(groups) = input.groups
    {
        for (i, g) in groups.iter().enumerate() {
            group(input, names, g, i == 0, &mut out);
        }
        return out;
    }
    out.push(Row::Heading(Heading {
        section: Section::Projects,
        add: input.addable,
        first: true,
    }));
    for (i, p) in input.all_projects().into_iter().enumerate() {
        project(input, names, p, i == 0, false, &mut out);
    }
    let loose = input.loose();
    let total = input.loose_total(loose.len());
    if total > 0.0 {
        out.push(Row::Heading(Heading {
            section: Section::Conversations,
            add: false,
            first: false,
        }));
        lines_of(input, loose.iter().copied(), false, &mut out);
        if total > take(input.shown, loose.len()) as f64 {
            out.push(Row::ShowAll(ShowAll {
                of: "\u{0}conversations".into(),
                target: input.conversations_target.clone(),
                total,
                here: is_at(input.current, input.conversations_target),
                nested: false,
            }));
        }
    }
    out
}

fn group(
    input: &Input<'_>,
    names: &HashMap<SharedString, ProjectNameParts>,
    g: &AppSidebarGroup,
    first: bool,
    out: &mut Vec<Row>,
) {
    let target = AppTarget {
        no_project: true,
        group: Some(g.id.clone()),
        ..Default::default()
    };
    let conversation = input.current_conversation();
    let here = is_at(input.current, &target)
        || holds(&g.conversations, conversation)
        || g.projects.iter().any(|p| {
            input.current.and_then(|c| c.project.as_ref()) == Some(&p.id)
                || holds(&p.conversations, conversation)
        });
    // Where the reader is, it stays open (agentui's effect opens it again).
    let open = here || (input.fold)(&format!("{}:group", g.id), true);
    let status = PRESSING.into_iter().find(|s| {
        g.projects.iter().any(|p| facts(p).1 == Some(*s)) || showing(&g.conversations, *s)
    });
    out.push(Row::Group(GroupHead {
        id: g.id.clone(),
        label: g.label.clone(),
        icon: g.icon,
        unavailable: g.unavailable.clone(),
        open,
        status,
        add: input.addable && g.unavailable.is_none(),
        room: input.addable,
        first,
    }));
    if !open {
        return;
    }
    for (i, p) in g.projects.iter().enumerate() {
        project(input, names, p, i == 0, g.unavailable.is_some(), out);
    }
    let total = g.conversation_count.unwrap_or(g.conversations.len() as f64);
    lines_of(input, g.conversations.iter(), false, out);
    if total > take(input.shown, g.conversations.len()) as f64 {
        out.push(Row::ShowAll(ShowAll {
            of: format!("\u{0}group:{}", g.id).into(),
            here: is_at(input.current, &target),
            target,
            total,
            nested: false,
        }));
    }
    if g.projects.is_empty() && total == 0.0 && g.conversations.is_empty() {
        out.push(Row::Note(Note {
            of: format!("\u{0}group:{}", g.id).into(),
            kind: NoteKind::GroupEmpty,
            nested: false,
        }));
    }
}

fn project(
    input: &Input<'_>,
    names: &HashMap<SharedString, ProjectNameParts>,
    p: &AppSidebarProject,
    first: bool,
    unavailable_group: bool,
    out: &mut Vec<Row>,
) {
    let name = names
        .get(&p.id)
        .cloned()
        .unwrap_or_else(|| ProjectNameParts {
            name: p.name.clone().unwrap_or_else(|| p.path.clone()),
            hint: None,
        });
    let (total, status, meta) = facts(p);
    let page = input.current.and_then(|c| c.project.as_ref()) == Some(&p.id);
    let open = input.tree && input.open_project(&p.id);
    let count = if input.tree {
        // Closed, its status in the count's place.
        meta.filter(|_| !(!open && status.is_some()))
    } else {
        meta.filter(|_| status.is_none())
    };
    out.push(Row::Project(ProjectHead {
        id: p.id.clone(),
        name: name.name,
        hint: name.hint,
        unavailable: p.unavailable.clone(),
        tree: input.tree,
        open,
        page,
        status,
        count,
        new_here: input.tree
            && input.new_conversation
            && !unavailable_group
            && p.unavailable.is_none(),
        menu: input.project_menu,
        first,
    }));
    if !open {
        return;
    }
    lines_of(input, p.conversations.iter(), true, out);
    if total == 0.0 {
        out.push(Row::Note(Note {
            of: p.id.clone(),
            kind: NoteKind::NoConversations,
            nested: true,
        }));
    }
    if total > take(input.shown, p.conversations.len()) as f64 {
        out.push(Row::ShowAll(ShowAll {
            of: p.id.clone(),
            target: AppTarget {
                project: Some(p.id.clone()),
                ..Default::default()
            },
            total,
            here: page,
            nested: true,
        }));
    }
}

/// A list's first `shown` conversations, each with its own under it.
fn lines_of<'a>(
    input: &Input<'_>,
    list: impl Iterator<Item = &'a AppConversation> + Clone,
    nested: bool,
    out: &mut Vec<Row>,
) {
    let all: Vec<&AppConversation> = list.collect();
    let timed = all.iter().any(|c| c.time.is_some());
    for c in all.iter().take(take(input.shown, all.len())) {
        line(input, c, 0, None, 0, nested, timed, out);
    }
}

#[allow(clippy::too_many_arguments)]
fn line(
    input: &Input<'_>,
    c: &AppConversation,
    depth: u8,
    branch: Option<Branch>,
    rails: u32,
    nested: bool,
    timed: bool,
    out: &mut Vec<Row>,
) {
    let parent = !c.children.is_empty();
    let open = !parent || (input.fold)(&format!("{}:children", c.id), true);
    let below = if parent { descendants(c) } else { 0 };
    // Folded, its mark the most pressing of its own and those it hides.
    let status = if parent && !open {
        PRESSING
            .into_iter()
            .find(|s| c.status == Some(*s) || showing(&c.children, *s))
            .or(c.status)
    } else {
        c.status
    };
    out.push(Row::Line(Line {
        id: c.id.clone(),
        title: c.title.clone(),
        icon: c.icon,
        detail: c.detail.clone(),
        time: c.time.clone(),
        mark: c.mark.as_ref().map(|m| (m.icon, m.label.clone())),
        status,
        depth,
        branch,
        rails,
        nested,
        timed,
        active: input.current_conversation() == Some(c.id.as_str()),
        parent,
        open,
        descendants: below,
        menu: input.conversation_menu,
    }));
    if !(parent && open) {
        return;
    }
    // Its line goes on past its own, to its next.
    let through = if depth > 0 && branch == Some(Branch::Middle) {
        rails | (1 << depth)
    } else {
        rails
    };
    let n = c.children.len();
    for (i, child) in c.children.iter().enumerate() {
        let b = if i + 1 == n {
            Branch::Last
        } else {
            Branch::Middle
        };
        line(input, child, depth + 1, Some(b), through, false, timed, out);
    }
}

/// Where the reader arrives (`current`): the projects to open (agentui's
/// ProjectRow effect: one folded there opens; folded again, it stays) and
/// the conversations whose own hold it (ConversationRow's).
pub fn arrivals(input: &Input<'_>) -> (Vec<SharedString>, Vec<SharedString>) {
    let mut projects = Vec::new();
    let mut parents = Vec::new();
    let Some(current) = input.current else {
        return (projects, parents);
    };
    let conversation = current.conversation.as_deref();
    fn ancestors(list: &[AppConversation], id: &str, out: &mut Vec<SharedString>) -> bool {
        for c in list {
            if c.id == id {
                return true;
            }
            if ancestors(&c.children, id, out) {
                out.push(c.id.clone());
                return true;
            }
        }
        false
    }
    for p in input.all_projects() {
        let held = conversation.is_some_and(|id| ancestors(&p.conversations, id, &mut parents));
        if held || current.project.as_ref() == Some(&p.id) {
            projects.push(p.id.clone());
        }
    }
    if let Some(id) = conversation {
        for c in input.loose() {
            ancestors(std::slice::from_ref(c), id, &mut parents);
        }
    }
    (projects, parents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::agent_app_sidebar::AppConversation as C;

    fn conv(id: &str, status: Option<ConversationStatus>, children: Vec<C>) -> C {
        C {
            id: SharedString::from(id.to_string()),
            title: format!("Title {id}").into(),
            status,
            children,
            ..Default::default()
        }
    }

    fn project(id: &str, conversations: Vec<C>) -> AppSidebarProject {
        AppSidebarProject {
            id: SharedString::from(id.to_string()),
            path: format!("~/code/{id}").into(),
            conversations,
            ..Default::default()
        }
    }

    fn input<'a>(
        projects: &'a [AppSidebarProject],
        target: &'a AppTarget,
        fold: &'a dyn Fn(&str, bool) -> bool,
    ) -> Input<'a> {
        Input {
            projects: Some(projects),
            groups: None,
            conversations: None,
            conversation_count: None,
            conversations_target: target,
            grouped: false,
            tree: true,
            shown: 5.0,
            current: None,
            projects_open: None,
            default_open: true,
            fold,
            new_conversation: true,
            addable: false,
            project_menu: false,
            conversation_menu: false,
        }
    }

    fn kinds(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|r| match r {
                Row::Heading(h) => format!("heading {:?}", h.section),
                Row::Group(g) => format!("group {}", g.id),
                Row::Project(p) => format!("project {} {}", p.id, p.open),
                Row::Line(l) => format!("line {} {}", l.id, l.depth),
                Row::ShowAll(s) => format!("all {} {}", s.of, s.total),
                Row::Note(n) => format!("note {}", n.of),
            })
            .collect()
    }

    #[test]
    fn a_tree_lists_each_projects_first_conversations_then_show_all() {
        let projects = [
            project(
                "app",
                (0..7)
                    .map(|i| conv(&format!("a{i}"), None, vec![]))
                    .collect(),
            ),
            project("docs", vec![]),
        ];
        let target = AppTarget::default();
        let fold = |_: &str, d: bool| d;
        let i = input(&projects, &target, &fold);
        let rows = super::rows(&i, &names(i.projects, None, false));
        assert_eq!(
            kinds(&rows),
            [
                "heading Projects",
                "project app true",
                "line a0 0",
                "line a1 0",
                "line a2 0",
                "line a3 0",
                "line a4 0",
                "all app 7",
                "project docs true",
                "note docs",
            ]
        );
    }

    #[test]
    fn a_closed_project_shows_its_status_in_its_counts_place() {
        let projects = [project(
            "app",
            vec![
                conv("a", Some(ConversationStatus::Running), vec![]),
                conv(
                    "b",
                    None,
                    vec![conv("c", Some(ConversationStatus::Waiting), vec![])],
                ),
            ],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let i = input(&projects, &target, &open);
        let Row::Project(p) = &super::rows(&i, &HashMap::new())[1] else {
            panic!()
        };
        assert_eq!(p.count.as_deref(), Some("2"));
        assert_eq!(p.status, Some(ConversationStatus::Waiting));
        let closed = |k: &str, d: bool| if k == "app:project" { false } else { d };
        let i = input(&projects, &target, &closed);
        let rows = super::rows(&i, &HashMap::new());
        let Row::Project(p) = &rows[1] else { panic!() };
        assert_eq!(p.count, None);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn children_branch_and_fold_with_the_pressing_status() {
        let projects = [project(
            "app",
            vec![conv(
                "p",
                Some(ConversationStatus::Running),
                vec![
                    conv(
                        "c1",
                        None,
                        vec![conv("g", Some(ConversationStatus::Waiting), vec![])],
                    ),
                    conv("c2", None, vec![]),
                ],
            )],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let i = input(&projects, &target, &open);
        let rows = super::rows(&i, &HashMap::new());
        let lines: Vec<&Line> = rows
            .iter()
            .filter_map(|r| if let Row::Line(l) = r { Some(l) } else { None })
            .collect();
        assert_eq!(lines.len(), 4);
        assert_eq!((lines[1].depth, lines[1].branch), (1, Some(Branch::Middle)));
        // The grandchild: c1's line goes on past it to c2.
        assert_eq!((lines[2].depth, lines[2].rails), (2, 1 << 1));
        assert_eq!(lines[3].branch, Some(Branch::Last));
        assert_eq!(lines[0].descendants, 3);
        let folded = |k: &str, d: bool| if k == "p:children" { false } else { d };
        let i = input(&projects, &target, &folded);
        let rows = super::rows(&i, &HashMap::new());
        let Row::Line(p) = &rows[2] else { panic!() };
        assert_eq!(p.status, Some(ConversationStatus::Waiting));
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn arriving_opens_the_project_and_the_conversations_above() {
        let projects = [project(
            "app",
            vec![conv(
                "p",
                None,
                vec![conv("c", None, vec![conv("g", None, vec![])])],
            )],
        )];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let current = AppCurrent {
            conversation: Some("g".into()),
            ..Default::default()
        };
        let mut i = input(&projects, &target, &open);
        i.current = Some(&current);
        let (p, parents) = arrivals(&i);
        assert_eq!(p, ["app"]);
        assert_eq!(parents, ["c", "p"]);
    }

    #[test]
    fn groups_say_why_they_are_unavailable_and_add_only_where_usable() {
        let groups = [
            AppSidebarGroup {
                id: "local".into(),
                label: "Local".into(),
                projects: vec![project("app", vec![])],
                ..Default::default()
            },
            AppSidebarGroup {
                id: "off".into(),
                label: "Offline place".into(),
                unavailable: Some("Offline".into()),
                ..Default::default()
            },
        ];
        let target = AppTarget::default();
        let open = |_: &str, d: bool| d;
        let mut i = input(&[], &target, &open);
        i.projects = None;
        i.groups = Some(&groups);
        i.grouped = true;
        i.addable = true;
        let rows = super::rows(&i, &names(None, Some(&groups), true));
        assert_eq!(
            kinds(&rows),
            [
                "group local",
                "project app true",
                "note app",
                "group off",
                "note \u{0}group:off"
            ]
        );
        let Row::Group(off) = &rows[3] else { panic!() };
        assert!(!off.add && off.room);
    }
}
