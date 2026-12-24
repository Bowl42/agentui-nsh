//! AgentAppSidebar and its parts: agentui's `src/components/agent-app/agent-app-sidebar.tsx`,
//! written by hand. The
//! rows are one flat list (crate::shell::sidebar_rows: headings, projects,
//! conversations a level in or more, "Show all", empty notes), a memo of
//! the app's data, where the reader is and what they folded, made once per
//! change in one pass; the list is nsh's virtualized list keyed by each
//! row's id, a cell reading its row through a memo of it, so a change
//! rebinds only the rows whose data differ (an equal row is not
//! rebound). Folds are crate::shell::fold's store, by id. Row actions show
//! on hover or focus by their row's group state, with no state per row.
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppSidebar
// source-sha256: 4efd0a33e4dfea3e5a0740a9b3848907a37c65d07ddbe56fdf553f824b724e14
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#SidebarShell
// source-sha256: dc68aef5af4bd7c8d84a57df834d1f0393389ce9e4c02b4f6e58769d236d0fe5
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#SidebarEdge
// source-sha256: c64ccb0b48f81cbc8f10e9fa95f35663027ca4c52711edd3cdb8dafb9082e0ad
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppAreaSidebar
// source-sha256: c9a337b00bbe0ef619fe5e5e34dce5f7ec9a6b793b572dd4a9720d11c3b35d08
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AreaRow
// source-sha256: 149b3de58d1a80b0018ecb8579dcead3fa14617b479f24e779b255aee6c991ed
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#AgentAppSidebarTitle
// source-sha256: 722fe2d772cb391f5054259eaca3d245cfaa50ae2fadacf13b598bd6e83d205e
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRows
// source-sha256: 7b21e9d9c98bcd5b90f56ab451ee78169020979769b5c16512b299544c82b13c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRow
// source-sha256: 17da6b47ea039254b48e67f05a00191275b9212809c38252c96d6e1e3dbd497f
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectListRow
// source-sha256: 95ff4d799430cab373e80117c76b687ee0ad402032743264c3abb2bddcc49145
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ProjectRowName
// source-sha256: 40c314233696325f0a8e4f3cb1f683f3ce24998f8837cf8db62ae07e493377b8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#LooseRows
// source-sha256: 939dca1bd2429cbeb2f778a45cf52ec3a9c5a320fea263c64a1b125babe45fa7
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#GroupSection
// source-sha256: 382562e955ac7cccf925a910f34df4c5f7cc641b28d47871d16ed0e2bfb7f440
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ConversationRow
// source-sha256: 1f0badd31ae998082ba81d00e659545b15dd5407d79e4f88ca3b0febcc01ba86
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#ShowAllRow
// source-sha256: 7dec5db63b4fc44f6c9df035d869a0198bfe5f8d37d4080a5bd3cab6d9134dae
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#RowMenu
// source-sha256: aa865cca405f8359881e98caffa81679f47e5ab7545defbc7c5e48248418d638
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#RowAction
// source-sha256: 9b338835e11d67a98da29adb09424dd02ebfb92b0c740ea30773727638891d03
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#useGo
// source-sha256: e9f903d4b2e8bc30706cb945c95588984d05f755a7010d97491dc1263778ad83
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#isAt
// source-sha256: fe1bc5a1335ca121b14e7891c62162c9bec0d7e192241498ea9706b4fd9efdae
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#projectFacts
// source-sha256: 51b3042987d8650ce925c0042cd62ecc949e1e021a3f25309caa2d868c0d538a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#hasMeta
// source-sha256: cbaa6aded15be40253e417b0431e1cbc1850eb726f76f0fc847c8d5b164cd981
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#statusesBelow
// source-sha256: 203a62ad4f26d5118471ce4a748275a238ee75393c13dd6174c8344732aff3a0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#holds
// source-sha256: 1aa0ef0f4d4bfe22f8aa114abd5123db6b330984c42ccbdb8c288db632af9bd8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#showing
// source-sha256: 755babdb8e8b7d9e7047dbf5bc06cb04acf6f926961911d8d2fe72c09f8a327c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#descendants
// source-sha256: d8d344c2e8436c066905a01cff35beb8c8259ad1c0d8947a2ee90f24060d95a5
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#stands
// source-sha256: 69409427125eb687d40f302d2244eaa2dc3e2656737d4602b38099c45a1c3141
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-sidebar.tsx#defaultLabels
// source-sha256: fd0968cf39264f3684b8cc5f64a7f268d2026674a78a2a3ed7212ace96463f34
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{AccessibilityValue, element::Idiom, keymap::When, platform::Os, prelude::*};
// The idiom JS sees: over the prelude's.
use crate::platform::idiom;
use crate::scroll::{scroll, virtual_list};

use super::agent_app::{SidebarAction, SidebarActions, use_agent_app_layout, use_sidebar_width};
use super::agent_app_rail::agent_app_rail_menu;
use super::conversation_status::conversation_status_mark;
use super::project_picker::AppProject;
use crate::func::Func;
use crate::shared::Shared;
use crate::shell::fold::use_fold_store;
use crate::shell::sidebar_rows::{
    self as model, Branch, GroupHead, Heading, Line, Note, NoteKind, ProjectHead, Row, Section,
    ShowAll,
};
use crate::ui::{
    button::{ButtonSize, ButtonVariant},
    icon::{IconName, IconTone, glyph_stroked},
    sheet::SheetSide,
    sidebar::{SidebarCollapsible, SidebarContext, SidebarVariant, State},
};

pub use super::conversation_status::ConversationStatusMarkStatus as ConversationStatus;

/// The app's mark before a conversation's time (agentui's `mark`, a node):
/// an icon, named.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppConversationMark {
    /// Its icon (14pt, in grey).
    pub icon: IconName,
    /// What it means, for screen readers.
    pub label: SharedString,
}

/// agentui's `AppConversation`. Its nodes are data here:
/// an icon by name, text for `detail`, `time` and `description`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppConversation {
    /// Its id.
    pub id: SharedString,
    /// Its title.
    pub title: SharedString,
    /// What the reader should know of it from the list.
    #[prop(skip_none)]
    pub status: Option<ConversationStatus>,
    /// On a project's page, under its title.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// On a project's page, its facts in columns; `None` leaves one empty.
    #[prop(default)]
    pub meta: Vec<Option<SharedString>>,
    /// Before its title: what it is (16pt, in grey).
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// On a project's page, its icon drawn by the list's `renderIcon`
    /// (agentui's `icon` a node: an agent's mark), in place of a named one.
    #[prop(default)]
    pub drawn_icon: bool,
    /// In the sidebar, a second line under its title.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// When it was last active, short, at its row's end.
    #[prop(skip_none)]
    pub time: Option<SharedString>,
    /// A mark of the app's before its time.
    #[prop(skip_none)]
    pub mark: Option<AppConversationMark>,
    /// The conversations started from it, under it.
    #[prop(default)]
    pub children: Vec<AppConversation>,
}

/// agentui's `AppSidebarProject`: an [`AppProject`] with its latest
/// conversations.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppSidebarProject {
    /// Its id, unique across groups.
    pub id: SharedString,
    /// Its directory.
    pub path: SharedString,
    /// Its name, if not its directory's.
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// What tells it apart.
    #[prop(skip_none)]
    pub hint: Option<SharedString>,
    /// Why it cannot be used now.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// What the app knows of it (the picker's row end).
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// Its latest conversations, newest first.
    #[prop(default)]
    pub conversations: Vec<AppConversation>,
    /// How many it has, if more than are given.
    #[prop(skip_none)]
    pub count: Option<f64>,
    /// At its row's end in place of its count; `""` for nothing.
    #[prop(skip_none)]
    pub meta: Option<SharedString>,
    /// Its conversations' most pressing status, where not all are given.
    #[prop(skip_none)]
    pub status: Option<ConversationStatus>,
}

impl AppSidebarProject {
    /// The project it is.
    pub fn project(&self) -> AppProject {
        AppProject {
            id: self.id.clone(),
            path: self.path.clone(),
            name: self.name.clone(),
            hint: self.hint.clone(),
            unavailable: self.unavailable.clone(),
            detail: self.detail.clone(),
        }
    }
}

/// agentui's `AppSidebarGroup`: a place projects live.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppSidebarGroup {
    /// Its unique id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Before its name.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Why it cannot be used now.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// Its projects.
    #[prop(default)]
    pub projects: Vec<AppSidebarProject>,
    /// Its conversations in no project.
    #[prop(default)]
    pub conversations: Vec<AppConversation>,
    /// How many of those it has, if more than are given.
    #[prop(skip_none)]
    pub conversation_count: Option<f64>,
}

/// agentui's `AppTarget`: a conversation, a project's page, or the page of
/// the conversations in no project (a group's with `group`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppTarget {
    /// A conversation's id.
    #[prop(skip_none)]
    pub conversation: Option<SharedString>,
    /// A project's id.
    #[prop(skip_none)]
    pub project: Option<SharedString>,
    /// The conversations in no project.
    #[prop(default)]
    pub no_project: bool,
    /// With `noProject`: the group's.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
}

/// agentui's `Current`: where the reader is.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppCurrent {
    /// A conversation.
    #[prop(skip_none)]
    pub conversation: Option<SharedString>,
    /// A project's page.
    #[prop(skip_none)]
    pub project: Option<SharedString>,
    /// The page of the conversations in no project.
    #[prop(default)]
    pub no_project: bool,
    /// With `noProject`: the group whose page it is.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
}

/// One of `projectsOpen` (agentui's record by id): a project open or not.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppProjectOpen {
    /// The project's id.
    pub project: SharedString,
    /// Open.
    pub open: bool,
}

/// agentui's `statusLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct StatusLabels {
    /// `"Running"`.
    #[prop(default = "Running".into())]
    pub running: SharedString,
    /// `"Needs you"`.
    #[prop(default = "Needs you".into())]
    pub waiting: SharedString,
    /// `"Failed"`.
    #[prop(default = "Failed".into())]
    pub error: SharedString,
    /// `"Unread"`.
    #[prop(default = "Unread".into())]
    pub unread: SharedString,
}

impl Default for StatusLabels {
    fn default() -> Self {
        Self {
            running: "Running".into(),
            waiting: "Needs you".into(),
            error: "Failed".into(),
            unread: "Unread".into(),
        }
    }
}

impl StatusLabels {
    /// A status's word.
    pub fn of(&self, status: ConversationStatus) -> SharedString {
        match status {
            ConversationStatus::Running => self.running.clone(),
            ConversationStatus::Waiting => self.waiting.clone(),
            ConversationStatus::Error => self.error.clone(),
            ConversationStatus::Unread => self.unread.clone(),
        }
    }
}

type Says = Func<dyn Fn(SharedString) -> SharedString>;
/// A target's address (agentui's `href: (target) => string`). Rust gives
/// the function ([`Href::new`]); TSX gives the addresses of the targets it
/// shows, `{ target, href }[]` (nsh calls a JS function only inside a call
/// from JS, so a row cannot ask JS for its address as it is drawn: the
/// TSX face calls the app's function over its rows first). Equal by
/// pointer.
#[derive(Clone)]
pub struct Href(Rc<dyn Fn(AppTarget) -> Option<SharedString>>);

impl Href {
    /// The address of each target, by `href`.
    pub fn new(href: impl Fn(AppTarget) -> Option<SharedString> + 'static) -> Self {
        Self(Rc::new(href))
    }
}

impl PartialEq for Href {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Href {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Href")
    }
}

impl std::ops::Deref for Href {
    type Target = dyn Fn(AppTarget) -> Option<SharedString>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

/// A target's address as TSX gives it (see [`Href`]).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AppAddress {
    /// The row's target.
    pub target: AppTarget,
    /// Its address.
    pub href: SharedString,
}

impl nsh_core::element::JsValue for Href {
    fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
        <Vec<AppAddress> as nsh_core::element::JsValue>::ts_type(types)
    }

    fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        let table = <Vec<AppAddress> as nsh_core::element::JsValue>::from_js(value)?;
        Ok(Self::new(move |target| {
            table
                .iter()
                .find(|a| a.target == target)
                .map(|a| a.href.clone())
        }))
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        Ok(nsh_core::element::JsOwned::new(host, host.undefined()))
    }
}
type Counts = Func<dyn Fn(f64) -> SharedString>;
type SaysCount = Func<dyn Fn(SharedString, f64) -> SharedString>;

/// agentui's `AgentAppSidebarLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppSidebarLabels {
    /// The sidebar's landmark.
    #[prop(default = AgentAppSidebarLabels::default().navigation)]
    pub navigation: SharedString,
    /// `"New conversation"`.
    #[prop(default = AgentAppSidebarLabels::default().new_conversation)]
    pub new_conversation: SharedString,
    /// A project's own new conversation.
    #[prop(default = AgentAppSidebarLabels::default().new_conversation_in)]
    pub new_conversation_in: Says,
    /// `"Search"`.
    #[prop(default = AgentAppSidebarLabels::default().search)]
    pub search: SharedString,
    /// `"Projects"`.
    #[prop(default = AgentAppSidebarLabels::default().projects)]
    pub projects: SharedString,
    /// The grouping tabs' list.
    #[prop(default = AgentAppSidebarLabels::default().group_by)]
    pub group_by: SharedString,
    /// The tab for the projects.
    #[prop(default = AgentAppSidebarLabels::default().group_by_project)]
    pub group_by_project: SharedString,
    /// The tab for the groups.
    #[prop(default = AgentAppSidebarLabels::default().group_by_group)]
    pub group_by_group: SharedString,
    /// A group with nothing in it.
    #[prop(default = AgentAppSidebarLabels::default().group_empty)]
    pub group_empty: SharedString,
    /// A group's own add button.
    #[prop(default = AgentAppSidebarLabels::default().add_project_in)]
    pub add_project_in: Says,
    /// `"Add project"`.
    #[prop(default = AgentAppSidebarLabels::default().add_project)]
    pub add_project: SharedString,
    /// `"Conversations"`.
    #[prop(default = AgentAppSidebarLabels::default().conversations)]
    pub conversations: SharedString,
    /// `"Show all (12)"`.
    #[prop(default = AgentAppSidebarLabels::default().show_all)]
    pub show_all: Counts,
    /// A project with none.
    #[prop(default = AgentAppSidebarLabels::default().no_conversations)]
    pub no_conversations: SharedString,
    /// A project's menu button.
    #[prop(default = AgentAppSidebarLabels::default().project_menu)]
    pub project_menu: Says,
    /// A conversation's menu button.
    #[prop(default = AgentAppSidebarLabels::default().conversation_menu)]
    pub conversation_menu: Says,
    /// A folded conversation's "+2", said in full.
    #[prop(default = AgentAppSidebarLabels::default().child_count)]
    pub child_count: Counts,
    /// The button folding a conversation's own.
    #[prop(default = AgentAppSidebarLabels::default().hide_children)]
    pub hide_children: SaysCount,
    /// The button showing them.
    #[prop(default = AgentAppSidebarLabels::default().show_children)]
    pub show_children: SaysCount,
    /// The statuses' words.
    #[prop(default)]
    pub status: StatusLabels,
    /// Why a project cannot be used.
    #[prop(default = AgentAppSidebarLabels::default().unavailable)]
    pub unavailable: Says,
    /// Its edge.
    #[prop(default = AgentAppSidebarLabels::default().resize)]
    pub resize: SharedString,
}

fn says(f: fn(SharedString) -> String) -> Says {
    Func(Rc::new(move |s: SharedString| SharedString::from(f(s)))
        as Rc<dyn Fn(SharedString) -> SharedString>)
}

fn counts(f: fn(f64) -> String) -> Counts {
    Func(Rc::new(move |n: f64| SharedString::from(f(n))) as Rc<dyn Fn(f64) -> SharedString>)
}

fn says_count(f: fn(SharedString, f64) -> String) -> SaysCount {
    Func(
        Rc::new(move |s: SharedString, n: f64| SharedString::from(f(s, n)))
            as Rc<dyn Fn(SharedString, f64) -> SharedString>,
    )
}

fn under(n: f64) -> String {
    if n == 1.0 {
        "the conversation".into()
    } else {
        format!("{n} conversations")
    }
}

impl Default for AgentAppSidebarLabels {
    fn default() -> Self {
        Self {
            navigation: "Projects and conversations".into(),
            new_conversation: "New conversation".into(),
            new_conversation_in: says(|p| format!("New conversation in {p}")),
            search: "Search".into(),
            projects: "Projects".into(),
            group_by: "Group by".into(),
            group_by_project: "Projects".into(),
            group_by_group: "Locations".into(),
            group_empty: "Nothing here yet".into(),
            add_project_in: says(|g| format!("Add project in {g}")),
            add_project: "Add project".into(),
            conversations: "Conversations".into(),
            show_all: counts(|n| format!("Show all ({n})")),
            no_conversations: "No conversations yet".into(),
            project_menu: says(|p| format!("More for {p}")),
            conversation_menu: says(|c| format!("More for {c}")),
            child_count: counts(|n| {
                if n == 1.0 {
                    "1 conversation".into()
                } else {
                    format!("{n} conversations")
                }
            }),
            hide_children: says_count(|c, n| format!("Hide {} under {c}", under(n))),
            show_children: says_count(|c, n| format!("Show {} under {c}", under(n))),
            status: StatusLabels::default(),
            unavailable: says(|r| format!("Unavailable: {r}")),
            resize: "Sidebar width".into(),
        }
    }
}

/// An AgentAppSidebar's `layout`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarLayout {
    /// The projects flat, to their pages, then the conversations.
    #[default]
    List,
    /// Each project opening to its conversations.
    Tree,
}

/// An AgentAppSidebar's `groupBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarGroupBy {
    /// The projects of all groups, merged.
    #[default]
    Project,
    /// A section each.
    Group,
}

/// Where a new conversation from the top starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppSidebarNewConversationProject {
    /// The project of where the reader is.
    #[default]
    Current,
    /// In no project.
    None,
}

/// The props of [`AgentAppSidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppSidebarProps {
    /// The projects, in the order to show them; the groups' by default.
    /// Shared, not copied (crate::shared): the app gives a new list when
    /// anything in it changes, as agentui's are React props.
    pub projects: Prop<Option<Shared<AppSidebarProject>>>,
    /// The places projects live.
    pub groups: Prop<Option<Shared<AppSidebarGroup>>>,
    /// By project or by group, where the app keeps it.
    pub group_by: Prop<Option<AgentAppSidebarGroupBy>>,
    /// By project or by group at first.
    #[prop(default)]
    pub default_group_by: Prop<AgentAppSidebarGroupBy>,
    /// The "Conversations" group's; the groups' by default.
    pub conversations: Prop<Option<Shared<AppConversation>>>,
    /// How many their page has, if more than are given.
    pub conversation_count: Prop<Option<f64>>,
    /// Where the group's "Show all" goes (default: the conversations in no project).
    #[prop(default = AppTarget { no_project: true, ..Default::default() })]
    pub conversations_target: Prop<AppTarget>,
    /// `list` or `tree`.
    #[prop(default)]
    pub layout: Prop<AgentAppSidebarLayout>,
    /// Where the reader is.
    pub current: Prop<Option<AppCurrent>>,
    /// A target's address, to make its row a link.
    pub href: Prop<Option<Href>>,
    /// The app takes new conversations (agentui's `onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// Where a new conversation from the top starts.
    #[prop(default)]
    pub new_conversation_project: Prop<AgentAppSidebarNewConversationProject>,
    /// The app searches (agentui's `onSearch` given).
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// The app adds projects (agentui's `onAddProject` given).
    #[prop(default)]
    pub addable: Prop<bool>,
    /// A project's menu items, made as it opens.
    pub project_menu: Prop<Option<Renderer<AppSidebarProject>>>,
    /// A conversation's menu items, made as it opens.
    pub conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    /// The conversations a project or the group lists: `f64::INFINITY` for all.
    #[prop(default = 5.0)]
    pub shown: Prop<f64>,
    /// Which projects are open, where the app keeps it.
    pub projects_open: Prop<Option<Vec<AppProjectOpen>>>,
    /// Whether projects are open at first.
    #[prop(default = true)]
    pub default_projects_open: Prop<bool>,
    /// In its top bar.
    pub header: Prop<Option<Slot>>,
    /// Below.
    pub footer: Prop<Option<Slot>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppSidebarLabels>,
    /// The sidebar's variant (default: flat under a titlebar, else inset).
    pub variant: Prop<Option<SidebarVariant>>,
    /// Its side.
    #[prop(default = SheetSide::Left)]
    pub side: Prop<SheetSide>,
    /// How it collapses.
    #[prop(default)]
    pub collapsible: Prop<SidebarCollapsible>,
}

/// The events of an [`AgentAppSidebar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppSidebarEvent {
    /// The reader goes to a target (`onSelect`).
    #[args(target)]
    Select(AppTarget),
    /// A new conversation, in a project or none (`onNewConversation`).
    #[args(project)]
    NewConversation(Option<SharedString>),
    /// Search, by its row or ⌘K (`onSearch`).
    Search,
    /// Add a project, in a group or none (`onAddProject`).
    #[args(group)]
    AddProject(Option<SharedString>),
    /// The grouping changed (`onGroupByChange`).
    #[args(group_by)]
    GroupByChange(AgentAppSidebarGroupBy),
    /// A project opened or closed (`onProjectOpenChange`).
    #[args(project, open)]
    ProjectOpenChange(SharedString, bool),
}

fn phone() -> bool {
    matches!(idiom(), Idiom::Phone)
}

fn touch() -> bool {
    !matches!(idiom(), Idiom::Desktop)
}

/// agentui's `row`: 32pt and 14px; a phone's 44pt and 16px, a touch screen's 40pt.
fn row_size() -> &'static str {
    match idiom() {
        Idiom::Desktop => "h-8 text-sm",
        Idiom::Phone => "h-11 text-base",
        _ => "h-10 text-sm",
    }
}

/// A row's button (agentui's SidebarMenuButton, `sidebarRow` and `row`):
/// the current one on the page's colour, raised.
const ROW: &str = "flex-row w-full items-center gap-2 overflow-hidden rounded-md px-2 text-left text-sidebar-foreground outline-none hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 ring-sidebar-ring";
const CURRENT: &str = "bg-background dark:bg-sidebar-accent";
/// A project's row over its conversations: its name smaller, medium and muted.
const PROJECT_HEAD: &str = "font-medium text-muted-foreground hover:text-sidebar-foreground";
/// A row's facts at its end: small, in the faintest grey.
const ROW_META: &str = "ms-auto shrink-0 ps-1 text-xs text-subtle-foreground";
/// A group's name: a step under its rows.
const GROUP_LABEL: &str = "h-8 text-xs text-subtle-foreground";

fn class(parts: &[&str]) -> Option<SharedString> {
    Some(SharedString::from(
        parts
            .iter()
            .filter(|p| !p.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" "),
    ))
}

/// The vertical offset of a 24pt row action so its centre lines up with the
/// row's first line (agentui's `RowAction`: 4pt on 32pt desktop rows, 8pt on
/// 40pt touch rows and two-line touch rows, 10pt on 44pt phone rows).
fn row_action_top(two: bool) -> f32 {
    if two {
        if touch() { 8.0 } else { 4.0 }
    } else {
        match idiom() {
            Idiom::Desktop => 4.0,
            Idiom::Phone => 10.0,
            _ => 8.0,
        }
    }
}

fn row_action_end(inset: bool, second: bool) -> &'static str {
    match (inset, second) {
        (true, false) => "end-1",
        (true, true) => "end-8",
        (false, false) => "end-3",
        (false, true) => "end-10",
    }
}

/// The button inside a row's action or menu trigger: 24pt (44pt touch hit
/// area), shown on hover or focus (always on a touch screen, or while its menu
/// is open).
fn row_action_button(
    label: impl Fn() -> SharedString + 'static,
    icon: IconName,
    shown: Option<Signal<bool>>,
    extra: impl Fn() -> &'static str + 'static,
) -> nsh_base::ButtonElement {
    let b = nsh_base::button()
        .accessibility_label(label)
        .size_6()
        .items_center()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .app_class(move || {
            class(&[
                "text-sidebar-foreground hover:bg-sidebar-accent focus-visible:ring-2 ring-sidebar-ring aria-expanded:bg-muted",
                extra(),
            ])
        })
        .child(glyph_stroked(move || icon, None, "2").size_4());
    if touch() {
        b.hit_slop(px(10.0))
    } else {
        b.style_with(move |s| {
            if shown.is_some_and(|o| o.get()) {
                s.opacity(1.0)
            } else {
                s.opacity(0.0)
            }
        })
        .group_hover(|s| s.opacity(1.0))
        .group_focus_within(|s| s.opacity(1.0))
    }
}

/// A row's standalone button shown on hover or focus (always on a touch
/// screen), at its row's logical end: 24pt, `second` before another.
fn row_action(
    cx: Cx,
    label: impl Fn() -> SharedString + 'static,
    icon: IconName,
    second: bool,
    two: bool,
) -> nsh_base::ButtonElement {
    let top = row_action_top(two);
    row_action_button(label, icon, None, move || {
        row_action_end(cx.inset.get(), second)
    })
    .absolute()
    .top(px(top))
}

/// What a row's end shows at rest gives way to its buttons as they show.
fn gives_way<E: Element>(e: E, has_actions: bool) -> E {
    if has_actions && !touch() {
        e.group_hover(|s| s.hidden())
            .group_focus_within(|s| s.hidden())
    } else if has_actions {
        e.hidden()
    } else {
        e
    }
}

/// The props a cell reads.
#[derive(Clone, Copy)]
struct Data {
    href: Prop<Option<Href>>,
    projects: Prop<Option<Shared<AppSidebarProject>>>,
    groups: Prop<Option<Shared<AppSidebarGroup>>>,
    conversations: Prop<Option<Shared<AppConversation>>>,
    project_menu: Prop<Option<Renderer<AppSidebarProject>>>,
    conversation_menu: Prop<Option<Renderer<AppConversation>>>,
}

/// The context a cell needs: the sidebar's own handles.
#[derive(Clone, Copy)]
struct Cx {
    props: Data,
    events: Scope<AgentAppSidebarEvent>,
    labels: Memo<AgentAppSidebarLabels>,
    inset: Memo<bool>,
    fold: crate::shell::fold::FoldStore,
    sidebar: Option<crate::ui::sidebar::SidebarContextProps>,
}

impl Cx {
    /// Going to a target: the app's, and a phone's sheet closes.
    fn go(&self, target: AppTarget) {
        self.events.emit(AgentAppSidebarEvent::Select(target));
        if let Some(s) = self.sidebar {
            (s.set_open_mobile.get())(false);
        }
    }

    fn href(&self, target: &AppTarget) -> Option<SharedString> {
        self.props
            .href
            .with(|h| h.as_ref().and_then(|h| h(target.clone())))
    }

    /// Sets a project open or not, as the reader does (agentui's `setOpen`).
    fn set_project(&self, id: SharedString, open: bool) {
        self.fold.set(format!("{id}:project"), open);
        self.events
            .emit(AgentAppSidebarEvent::ProjectOpenChange(id, open));
    }

    fn px(&self) -> &'static str {
        if self.inset.get() { "" } else { "px-2" }
    }
}

/// A row's button or link: pressing it goes to `target`.
fn go_button(
    cx: Cx,
    target: impl Fn() -> AppTarget + Copy + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
    current: impl Fn() -> bool + Copy + 'static,
    class_of: impl Fn() -> Option<SharedString> + Copy + 'static,
    children: impl Fn() -> Vec<AnyElement> + Clone + 'static,
) -> AnyElement {
    // A link where the app gives the target an address (agentui's `href(target)`), else a button.
    let has_href = move || cx.href(&target()).is_some();
    let more = children.clone();
    when(has_href, move || {
        nsh_base::link()
            .href(move || cx.href(&target()))
            .open_with(nsh_base::LinkOpenWith::App)
            .current(current)
            .accessibility_label(move || Some(label()))
            .on_open(move |_: &SharedString| cx.go(target()))
            .style_when(current, |s| s.shadow(crate::theme::shadow::RAISED.layers()))
            .app_class(class_of)
            .children(more())
            .into_element()
    })
    .otherwise(move || {
        // agentui's `aria-current="page"`: nsh-base's button has no current state; selected
        // is how it says "the current tab" (React Native's `accessibilityState.selected`).
        nsh_base::button()
            .accessibility_label(move || Some(label()))
            .selected(current)
            .on_press(move || cx.go(target()))
            .style_when(current, |s| s.shadow(crate::theme::shadow::RAISED.layers()))
            .app_class(class_of)
            .children(children())
            .into_element()
    })
    .into_element()
}

fn folder(open: impl Fn() -> bool + 'static) -> AnyElement {
    glyph_stroked(
        move || {
            if open() {
                IconName::FolderOpen
            } else {
                IconName::Folder01
            }
        },
        Some(IconTone::Muted),
        "2",
    )
    .size_4()
    .into_element()
}

/// The status mark at a row's end.
fn status_mark(
    cx: Cx,
    status: impl Fn() -> Option<ConversationStatus> + Copy + 'static,
) -> AnyElement {
    conversation_status_mark()
        .status(status)
        .label(move || {
            let s = status().unwrap_or(ConversationStatus::Unread);
            cx.labels.with(|l| l.status.of(s))
        })
        .into_element()
}

/// A row's menu: its "…" button at the row's end, and the row's secondary
/// click; its items the app's renderer's, made as it opens.
fn row_menu(
    cx: Cx,
    open: Signal<bool>,
    label: impl Fn() -> SharedString + 'static,
    two: bool,
    items: impl Fn() -> Option<AnyElement> + Copy + 'static,
) -> AnyElement {
    let (side, align) = if phone() {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Bottom,
            crate::ui::dropdown_menu::DropdownMenuAlign::End,
        )
    } else {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Right,
            crate::ui::dropdown_menu::DropdownMenuAlign::Start,
        )
    };
    let top = row_action_top(two);
    // The menu's own place is the button's, at the row's logical end: nsh
    // positions every view, so a button held absolutely in the menu's root
    // would sit under the row, where the menu's root is in the flow.
    view()
        .absolute()
        .size_6()
        .top(px(top))
        .app_class(move || Some(SharedString::from(row_action_end(cx.inset.get(), false))))
        .child(
            crate::ui::dropdown_menu::dropdown_menu()
                .side(side)
                .align(align)
                .open(move || Some(open.get()))
                .on_open_change(move |o: &bool| open.set(*o))
                .trigger(row_action_button(
                    label,
                    IconName::MoreHorizontal,
                    Some(open),
                    || "",
                ))
                .child(dynamic(move || {
                    untracked(items).unwrap_or_else(|| view().into_element())
                })),
        )
        .into_element()
}

/// The row of a heading ("Projects", "Conversations") with the add button.
fn heading_cell(cx: Cx, row: impl Fn() -> Option<Heading> + Copy + 'static) -> AnyElement {
    let projects = move || row().is_some_and(|h| h.section == Section::Projects);
    view()
        .relative()
        .app_class(move || {
            class(&[
                cx.px(),
                if row().is_some_and(|h| h.first) {
                    "pt-2"
                } else {
                    "pt-4"
                },
            ])
        })
        .child(
            text(move || {
                cx.labels.with(|l| {
                    if projects() {
                        l.projects.clone()
                    } else {
                        l.conversations.clone()
                    }
                })
            })
            .role(AccessibilityRole::Header)
            .app_class(Some(SharedString::from(format!(
                "flex items-center px-2 {GROUP_LABEL}"
            )))),
        )
        .child(when(
            move || row().is_some_and(|h| h.add),
            move || {
                group_action(
                    cx,
                    move || cx.labels.with(|l| l.add_project.clone()),
                    move || None,
                )
            },
        ))
        .into_element()
}

/// A group's add button beside its label: 24pt, its plus on the trailing line.
fn group_action(
    cx: Cx,
    label: impl Fn() -> SharedString + 'static,
    group: impl Fn() -> Option<SharedString> + 'static,
) -> AnyElement {
    nsh_base::button()
        .accessibility_label(label)
        .absolute()
        .bottom_1()
        .size_6()
        .items_end()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .style_with(move |s| if cx.inset.get() { s.right(px(4.0)) } else { s.right(px(12.0)) })
        .app_class(Some(SharedString::from(
            "pe-1 text-subtle-foreground hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
        )))
        .on_press(move || {
            cx.events
                .emit(AgentAppSidebarEvent::AddProject(untracked(&group)))
        })
        .child(glyph_stroked(|| IconName::PlusSign, None, "2").size(px(14.0)))
        .into_element()
}

/// A group's heading: folds it; its add button.
fn group_cell(cx: Cx, row: impl Fn() -> Option<GroupHead> + Copy + 'static) -> AnyElement {
    let g = move |f: fn(&GroupHead) -> bool| row().is_some_and(|g| f(&g));
    let id = move || row().map(|g| g.id).unwrap_or_default();
    let label = move || {
        row().map_or_else(SharedString::default, |g| match &g.unavailable {
            Some(u) => format!("{} · {u}", g.label).into(),
            None => g.label.clone(),
        })
    };
    view()
        .relative()
        .app_class(move || class(&[cx.px(), if g(|g| g.first) { "pt-2" } else { "pt-4" }]))
        .child(
            nsh_base::button()
                .accessibility_label(label)
                .expanded(move || Some(g(|g| g.open)))
                .on_press(move || {
                    let open = untracked(move || g(|g| g.open));
                    crate::shell::motion::animate_fold();
                    cx.fold.set(format!("{}:group", untracked(id)), !open);
                })
                .app_class(move || {
                    class(&[
                        "flex-row h-8 min-w-0 items-center gap-2 rounded-md px-2 text-start text-xs text-muted-foreground outline-none focus-visible:ring-2 ring-sidebar-ring",
                        if g(|g| g.room) { "me-7" } else { "" },
                    ])
                })
                .child(when(
                    move || row().is_some_and(|g| g.icon.is_some()),
                    move || {
                        glyph_stroked(
                            move || row().and_then(|g| g.icon).unwrap_or(IconName::Folder01),
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                    },
                ))
                .child(
                    text(move || row().map(|g| g.label).unwrap_or_default())
                        .min_w_0()
                        .app_class(Some(SharedString::from("truncate")))
                        .child(when(
                            move || row().is_some_and(|g| g.unavailable.is_some()),
                            move || {
                                text(move || {
                                    format!(" · {}", row().and_then(|g| g.unavailable).unwrap_or_default())
                                })
                                .app_class(Some(SharedString::from("text-subtle-foreground")))
                            },
                        )),
                )
                .child(
                    view()
                        .ms(Length::Auto)
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap_2()
                        .child(when(
                            move || row().is_some_and(|g| !g.open && g.status.is_some()),
                            move || status_mark(cx, move || row().and_then(|g| g.status)),
                        ))
                        .child(
                            glyph_stroked(|| IconName::ArrowDown01, None, "2")
                                .size_4()
                                .style_with(move |s| if g(|g| g.open) { s } else { s.rotate(deg(-90.0)) }),
                        ),
                ),
        )
        .child(when(
            move || g(|g| g.add),
            move || {
                group_action(
                    cx,
                    move || {
                        let label = untracked(move || row().map(|g| g.label).unwrap_or_default());
                        cx.labels.with(|l| (l.add_project_in)(label))
                    },
                    move || Some(id()),
                )
            },
        ))
        .into_element()
}

/// The name of a project with its hint, and why it cannot be used.
fn project_name(cx: Cx, row: impl Fn() -> Option<ProjectHead> + Copy + 'static) -> [AnyElement; 2] {
    [
        text(move || row().map(|p| p.name).unwrap_or_default())
            .test_id(&format!(
                "sidebar-project-name:{}",
                untracked(move || row().map(|p| p.id).unwrap_or_default())
            ))
            .min_w_0()
            .app_class(Some(SharedString::from("truncate")))
            .child(when(
                move || row().is_some_and(|p| p.hint.is_some()),
                move || {
                    text(move || format!(" {}", row().and_then(|p| p.hint).unwrap_or_default()))
                        .app_class(Some(SharedString::from("text-muted-foreground")))
                },
            ))
            .into_element(),
        when(
            move || row().is_some_and(|p| p.unavailable.is_some()),
            move || {
                view()
                    .test_id(&format!(
                        "sidebar-project-warning:{}",
                        untracked(move || row().map(|p| p.id).unwrap_or_default())
                    ))
                    .flex_row()
                    .flex_shrink_0()
                    .tooltip(crate::ui::tooltip::tooltip().child(text(move || {
                        row().and_then(|p| p.unavailable).unwrap_or_default()
                    })))
                    .label(move || {
                        let r = row().and_then(|p| p.unavailable).unwrap_or_default();
                        cx.labels.with(|l| (l.unavailable)(r))
                    })
                    .role(AccessibilityRole::Image)
                    .child(glyph_stroked(|| IconName::Alert02, Some(IconTone::Muted), "2").size_4())
            },
        )
        .into_element(),
    ]
}

fn project_label(p: &ProjectHead) -> SharedString {
    match &p.hint {
        Some(h) => format!("{} {h}", p.name).into(),
        None => p.name.clone(),
    }
}

/// A project's row: a tree's folds its conversations, a list's goes to its page.
fn project_cell(cx: Cx, row: impl Fn() -> Option<ProjectHead> + Copy + 'static) -> AnyElement {
    let p = move |f: fn(&ProjectHead) -> bool| row().is_some_and(|p| f(&p));
    let id = move || row().map(|p| p.id).unwrap_or_default();
    let status = move || row().and_then(|p| p.status);
    // Its name with its status, as a screen reader hears the row.
    let label = move || {
        row().map_or_else(SharedString::default, |p| {
            let mut s = project_label(&p).to_string();
            if let Some(u) = &p.unavailable {
                s.push(' ');
                s.push_str(&cx.labels.with(|l| (l.unavailable)(u.clone())));
            }
            let shown = if p.tree { !p.open } else { true };
            if let (true, Some(st)) = (shown, p.status) {
                s.push(' ');
                s.push_str(&cx.labels.with(|l| l.status.of(st)));
            }
            s.into()
        })
    };
    let menu_open = signal(false);
    let actions = move || p(|p| p.new_here) || p(|p| p.menu);
    let room = move || {
        let two_btns = p(|p| p.new_here) && p(|p| p.menu);
        if !actions() {
            ""
        } else if touch() || menu_open.get() {
            if two_btns { "pe-[60px]" } else { "pe-9" }
        } else if two_btns {
            "group-hover:pe-[60px] group-focus-within:pe-[60px]"
        } else {
            "group-hover:pe-9 group-focus-within:pe-9"
        }
    };
    let button_class = move || {
        let tree = p(|p| p.tree);
        let stands = matches!(
            status(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        let room = room();
        class(&[
            ROW,
            row_size(),
            if tree { PROJECT_HEAD } else { "" },
            if tree && !touch() {
                "text-(length:--text-2sm) leading-(--leading-2sm)"
            } else {
                ""
            },
            if p(|p| p.page) { CURRENT } else { "" },
            if p(|p| p.page) && tree {
                "text-sidebar-foreground"
            } else {
                ""
            },
            if tree && !p(|p| p.open) && stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
            room,
        ])
    };
    let count = move || {
        gives_way(
            text(move || row().and_then(|p| p.count).unwrap_or_default())
                .test_id(&format!("sidebar-project-count:{}", untracked(id)))
                .accessible(false)
                .app_class(Some(SharedString::from(ROW_META))),
            actions(),
        )
    };
    let content = move || -> Vec<AnyElement> {
        let [name, unavailable] = project_name(cx, row);
        vec![
            folder(move || p(|p| p.tree && p.open)),
            name,
            unavailable,
            when(
                move || {
                    if p(|p| p.tree) {
                        !p(|p| p.open) && status().is_some()
                    } else {
                        true
                    }
                },
                move || status_mark(cx, status),
            )
            .into_element(),
            when(move || row().is_some_and(|p| p.count.is_some()), count).into_element(),
        ]
    };
    let head = when(
        move || p(|p| p.tree),
        move || {
            nsh_base::button()
                .accessibility_label(label)
                .expanded(move || Some(p(|p| p.open)))
                .on_press(move || {
                    let open = untracked(move || p(|p| p.open));
                    crate::shell::motion::animate_fold();
                    cx.set_project(untracked(id), !open);
                })
                .app_class(button_class)
                .children(content())
                .into_element()
        },
    )
    .otherwise(move || {
        go_button(
            cx,
            move || AppTarget {
                project: Some(untracked(id)),
                ..Default::default()
            },
            label,
            move || p(|p| p.page),
            button_class,
            content,
        )
    });
    // agentui's RowMenu: the row's context menu (a secondary click, Shift+F10,
    // the menu key) opens its menu where its button does; not a held finger
    // (the button is there).
    view()
        .test_id(&format!("sidebar-row:{}", untracked(id)))
        .group()
        .relative()
        .on_context_menu(move |e: &nsh_core::ContextMenuEvent| {
            if p(|p| p.menu) && e.pointer_type != Some(nsh_core::PointerType::Touch) {
                menu_open.set(true);
            }
        })
        .app_class(move || {
            class(&[
                cx.px(),
                if p(|p| p.tree) && !p(|p| p.first) {
                    "mt-4"
                } else {
                    ""
                },
            ])
        })
        .child(head)
        .child(when(
            move || p(|p| p.new_here),
            move || {
                row_action(
                    cx,
                    move || {
                        let name =
                            untracked(move || row().map(|p| project_label(&p)).unwrap_or_default());
                        cx.labels.with(|l| (l.new_conversation_in)(name))
                    },
                    IconName::PencilEdit02,
                    untracked(move || p(|p| p.menu)),
                    false,
                )
                .on_press(move || {
                    cx.events
                        .emit(AgentAppSidebarEvent::NewConversation(Some(untracked(id))));
                    if let Some(s) = cx.sidebar {
                        (s.set_open_mobile.get())(false);
                    }
                })
            },
        ))
        .child(when(
            move || p(|p| p.menu),
            move || {
                row_menu(
                    cx,
                    menu_open,
                    move || {
                        let name =
                            untracked(move || row().map(|p| project_label(&p)).unwrap_or_default());
                        cx.labels.with(|l| (l.project_menu)(name))
                    },
                    false,
                    move || {
                        let renderer = cx.props.project_menu.get()?;
                        let id = id();
                        let project = find_project(&cx.props, &id)?;
                        Some(
                            renderer
                                .render(format!("project:{id}"), project)
                                .into_element(),
                        )
                    },
                )
            },
        ))
        .into_element()
}

fn find_project(props: &Data, id: &str) -> Option<AppSidebarProject> {
    let own = props.projects.with_untracked(|p| {
        p.as_ref()
            .and_then(|p| p.iter().find(|p| p.id == id).cloned())
    });
    own.or_else(|| {
        props.groups.with_untracked(|g| {
            g.as_ref()?
                .iter()
                .flat_map(|g| g.projects.iter())
                .find(|p| p.id == id)
                .cloned()
        })
    })
}

fn find_conversation(props: &Data, id: &str) -> Option<AppConversation> {
    fn find(list: &[AppConversation], id: &str) -> Option<AppConversation> {
        list.iter().find_map(|c| {
            if c.id == id {
                Some(c.clone())
            } else {
                find(&c.children, id)
            }
        })
    }
    let in_projects = |ps: &[AppSidebarProject]| ps.iter().find_map(|p| find(&p.conversations, id));
    props
        .projects
        .with_untracked(|p| p.as_deref().and_then(in_projects))
        .or_else(|| {
            props
                .conversations
                .with_untracked(|c| c.as_deref().and_then(|c| find(c, id)))
        })
        .or_else(|| {
            props.groups.with_untracked(|g| {
                g.as_ref()?
                    .iter()
                    .find_map(|g| in_projects(&g.projects).or_else(|| find(&g.conversations, id)))
            })
        })
}

/// A conversation's row: its icon, title (and second line), status, mark
/// and time; its fold over its icon where it has its own; its menu.
fn line_cell(cx: Cx, row: impl Fn() -> Option<Line> + Copy + 'static) -> AnyElement {
    let l = move |f: fn(&Line) -> bool| row().is_some_and(|l| f(&l));
    let id = move || row().map(|l| l.id).unwrap_or_default();
    let depth = move || row().map_or(0, |l| l.depth);
    let hidden = move || {
        row().map_or(0, |l| {
            if l.parent && !l.open {
                l.descendants
            } else {
                0
            }
        })
    };
    let status = move || row().and_then(|l| l.status);
    let two = move || l(|l| l.detail.is_some());
    let label = move || {
        row().map_or_else(SharedString::default, |l| {
            let mut s = l.title.to_string();
            let h = if l.parent && !l.open {
                l.descendants
            } else {
                0
            };
            if h > 0 {
                s.push_str(", ");
                s.push_str(&cx.labels.with(|x| (x.child_count)(f64::from(h))));
            }
            if let Some(st) = l.status {
                s.push(' ');
                s.push_str(&cx.labels.with(|x| x.status.of(st)));
            }
            s.into()
        })
    };
    // Where it is in the row: past the project's icon, a level in, or two lines.
    let menu_open = signal(false);
    let button_class = move || {
        let d = depth();
        let stands = matches!(
            status(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        let room = if !l(|l| l.menu) {
            ""
        } else if touch() || menu_open.get() {
            "pe-9"
        } else {
            "group-hover:pe-9 group-focus-within:pe-9"
        };
        class(&[
            ROW,
            if two() {
                match idiom() {
                    Idiom::Desktop => "h-auto items-start py-1",
                    _ => "h-auto items-start py-2",
                }
            } else {
                row_size()
            },
            if two() && phone() {
                "text-base"
            } else if two() {
                "text-sm"
            } else {
                ""
            },
            if l(|l| l.nested && l.icon.is_none()) && d == 0 {
                "ps-8"
            } else {
                ""
            },
            if d > 0 { "ps-2" } else { "" },
            if l(|l| l.active) { CURRENT } else { "" },
            if stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
            room,
        ])
    };
    let line_box = move || {
        if two() {
            "flex h-6 items-center"
        } else {
            "flex items-center"
        }
    };
    let content = move || -> Vec<AnyElement> {
        vec![
            when(
                move || l(|l| l.icon.is_some()),
                move || {
                    let icon = glyph_stroked(
                        move || row().and_then(|l| l.icon).unwrap_or(IconName::Folder01),
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size_4()
                    .test_id(&format!("sidebar-icon:{}", untracked(id)));
                    let icon = if untracked(move || l(|l| l.parent)) && !touch() {
                        icon.group_hover(|s| s.opacity(0.0))
                    } else {
                        icon
                    };
                    view()
                        .flex_shrink_0()
                        .app_class(move || class(&[line_box()]))
                        .child(icon)
                },
            )
            .into_element(),
            view()
                .flex_1()
                .min_w_0()
                .child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .app_class(move || class(&[if two() { "h-6" } else { "" }]))
                        .child(
                            text(move || row().map(|l| l.title).unwrap_or_default())
                                .test_id(&format!("sidebar-title:{}", untracked(id)))
                                .min_w_0()
                                .app_class(Some(SharedString::from("truncate"))),
                        )
                        .child(when(
                            move || hidden() > 0,
                            move || {
                                text(move || format!("+{}", hidden()))
                                    .accessible(false)
                                    .flex_shrink_0()
                                    .app_class(Some(SharedString::from(
                                        "text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                                    )))
                            },
                        )),
                )
                .child(when(two, move || {
                    text(move || row().and_then(|l| l.detail).unwrap_or_default()).app_class(Some(
                        SharedString::from(if touch() {
                            "h-4 truncate text-xs text-subtle-foreground"
                        } else {
                            "h-4 truncate text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground"
                        }),
                    ))
                }))
                .into_element(),
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .app_class(move || class(&[if two() { "h-6" } else { "" }]))
                .child(status_mark(cx, status))
                .child(when(
                    move || l(|l| l.mark.is_some()),
                    move || {
                        glyph_stroked(
                            move || {
                                row()
                                    .and_then(|l| l.mark)
                                    .map_or(IconName::Folder01, |m| m.0)
                            },
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                        .test_id(&format!("sidebar-mark:{}", untracked(id)))
                        .accessible(true)
                        .role(AccessibilityRole::Image)
                        .label(move || row().and_then(|l| l.mark).map(|m| m.1).unwrap_or_default())
                    },
                ))
                .child(when(
                    move || l(|l| l.time.is_some() || l.timed),
                    move || {
                        gives_way(
                            text(move || row().and_then(|l| l.time).unwrap_or_default())
                                .accessible(false)
                                .min_w_9()
                                .app_class(Some(SharedString::from(format!(
                                    "{ROW_META} text-end"
                                )))),
                            untracked(move || l(|l| l.menu)),
                        )
                    },
                ))
                .into_element(),
        ]
    };
    let target = move || AppTarget {
        conversation: Some(untracked(id)),
        ..Default::default()
    };
    // agentui's RowMenu: the row's context menu opens its menu (not a held finger).
    view()
        .test_id(&format!("sidebar-row:{}", untracked(id)))
        .group()
        .relative()
        .on_context_menu(move |e: &nsh_core::ContextMenuEvent| {
            if l(|l| l.menu) && e.pointer_type != Some(nsh_core::PointerType::Touch) {
                menu_open.set(true);
            }
        })
        .app_class(move || class(&[cx.px()]))
        // A level in past the list's own `px-2` (beside a flat sidebar), which a
        // start padding of its own would replace.
        .style_with(move |s| {
            let own = if cx.inset.get() { 0.0 } else { 8.0 };
            s.ps(px(own + f32::from(depth()) * 24.0))
        })
        .child(branch_lines(row, move || if cx.inset.get() { 0.0 } else { 8.0 }))
        .child(go_button(cx, target, label, move || l(|l| l.active), button_class, content))
        .child(when(
            move || l(|l| l.menu),
            move || {
                row_menu(
                    cx,
                    menu_open,
                    move || {
                        let title = untracked(move || row().map(|l| l.title).unwrap_or_default());
                        cx.labels.with(|x| (x.conversation_menu)(title))
                    },
                    untracked(two),
                    move || {
                        let renderer = cx.props.conversation_menu.get()?;
                        let id = id();
                        let c = find_conversation(&cx.props, &id)?;
                        Some(renderer.render(format!("conversation:{id}"), c).into_element())
                    },
                )
            },
        ))
        .child(when(
            move || l(|l| l.parent),
            move || {
                let fold = nsh_base::button()
                    .accessibility_label(move || {
                        let (title, n, open) = row().map_or_else(Default::default, |l| {
                            (l.title, f64::from(l.descendants), l.open)
                        });
                        cx.labels.with(|x| {
                            if open {
                                (x.hide_children)(title, n)
                            } else {
                                (x.show_children)(title, n)
                            }
                        })
                    })
                    .expanded(move || Some(l(|l| l.open)))
                    .on_press(move || {
                        let open = untracked(move || l(|l| l.open));
                        crate::shell::motion::animate_fold();
                        cx.fold.set(format!("{}:children", untracked(id)), !open);
                    })
                    .absolute()
                    .size_6()
                    .items_center()
                    .justify_center()
                    .rounded(px(crate::theme::number::radius_md()))
                    .app_class(Some(SharedString::from(
                        "text-muted-foreground hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
                    )))
                    .style_with(move |s| {
                        let start = if depth() > 0 { 2.0 } else { 4.0 } + f32::from(depth()) * 24.0 + if cx.inset.get() { 0.0 } else { 8.0 };
                        s.left(px(start)).top(px(if touch() { 8.0 } else { 4.0 }))
                    })
                    .child(glyph_stroked(
                        move || if l(|l| l.open) { IconName::ArrowDown01 } else { IconName::ArrowRight01 },
                        None,
                        "2",
                    )
                    .size(px(14.0)));
                // Over its icon: shown where the pointer or the keys are on the row.
                if untracked(move || l(|l| l.icon.is_some())) && !touch() {
                    fold.opacity(0.0)
                        .group_hover(|s| s.opacity(1.0))
                        .focus_visible(|s| s.opacity(1.0))
                } else {
                    fold
                }
            },
        ))
        .into_element()
}

/// A child's elbow (├ or └) and the lines of the levels above going on
/// past it: agentui's tree line, 1.5pt, 16pt in under its parent's icon
/// (8pt before the start of the rows of its level; `own` the list's own
/// start padding, as the rows').
fn branch_lines(
    row: impl Fn() -> Option<Line> + Copy + 'static,
    own: impl Fn() -> f32 + Copy + 'static,
) -> AnyElement {
    let depth = move || row().map_or(0, |l| l.depth);
    let rails = move || row().map_or(0, |l| l.rails);
    let branch = move || row().and_then(|l| l.branch);
    let level = move |n: u8| {
        // The line of level n: 8pt before the start of that level's rows.
        view()
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(1.5))
            .accessible(false)
            .app_class(Some(SharedString::from("bg-sidebar-tree")))
            .style_with(move |s| s.left(px(own() + f32::from(n) * 24.0 - 8.0)))
    };
    view()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .child(when(
            move || depth() > 0,
            move || {
                let mut parts: Vec<AnyElement> = (1..8u8)
                    .map(|n| {
                        when(
                            move || n < depth() && rails() & (1 << n) != 0,
                            move || level(n),
                        )
                        .into_element()
                    })
                    .collect();
                // ├: the line on to the next.
                parts.push(
                    when(
                        move || branch() == Some(Branch::Middle),
                        move || {
                            view()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .w(px(1.5))
                                .app_class(Some(SharedString::from("bg-sidebar-tree")))
                                .style_with(move |s| {
                                    s.left(px(own() + f32::from(depth()) * 24.0 - 8.0))
                                })
                        },
                    )
                    .into_element(),
                );
                // The elbow's stub, from the line to the row's edge; rounded at the last.
                parts.push(
                    view()
                        .test_id(&format!(
                            "sidebar-branch:{}",
                            untracked(move || row().map(|l| l.id).unwrap_or_default())
                        ))
                        .absolute()
                        .top_0()
                        .w_2()
                        .accessible(false)
                        .border_l(px(1.5))
                        .border_b(px(1.5))
                        .app_class(move || {
                            class(&[
                                "border-sidebar-tree",
                                if branch() == Some(Branch::Last) {
                                    "rounded-bl-md"
                                } else {
                                    ""
                                },
                            ])
                        })
                        .style_with(move |s| {
                            s.left(px(own() + f32::from(depth()) * 24.0 - 8.0))
                                .h(px(if touch() { 22.0 } else { 16.0 }))
                        })
                        .into_element(),
                );
                parts
            },
        ))
        .into_element()
}

/// "Show all (N)".
fn show_all_cell(cx: Cx, row: impl Fn() -> Option<ShowAll> + Copy + 'static) -> AnyElement {
    let label = move || {
        let total = row().map_or(0.0, |s| s.total);
        cx.labels.with(|l| (l.show_all)(total))
    };
    let here = move || row().is_some_and(|s| s.here);
    view()
        .app_class(move || class(&[cx.px()]))
        .child(go_button(
            cx,
            move || untracked(row).map(|s| s.target).unwrap_or_default(),
            label,
            here,
            move || {
                class(&[
                    ROW,
                    row_size(),
                    if row().is_some_and(|s| s.nested) {
                        "ps-8"
                    } else {
                        ""
                    },
                    if here() { CURRENT } else { "" },
                ])
            },
            move || {
                vec![
                    text(label)
                        .min_w_0()
                        .app_class(Some(SharedString::from("truncate")))
                        .into_element(),
                ]
            },
        ))
        .into_element()
}

/// An empty list's words.
fn note_cell(cx: Cx, row: impl Fn() -> Option<Note> + Copy + 'static) -> AnyElement {
    view()
        .test_id(&format!(
            "sidebar-empty:{}",
            untracked(move || row().map(|n| n.of).unwrap_or_default())
        ))
        .app_class(move || class(&[cx.px()]))
        .child(
            text(move || {
                let kind = row().map(|n| n.kind);
                cx.labels.with(|l| match kind {
                    Some(NoteKind::GroupEmpty) => l.group_empty.clone(),
                    _ => l.no_conversations.clone(),
                })
            })
            .app_class(move || {
                class(&[
                    "flex items-center text-subtle-foreground",
                    row_size(),
                    if row().is_some_and(|n| n.nested) {
                        "ps-8"
                    } else {
                        "px-2"
                    },
                ])
            }),
        )
        .into_element()
}

/// Which kind of row a cell shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading,
    Group,
    Project,
    Line,
    ShowAll,
    Note,
    None,
}

fn kind(row: Option<&Row>) -> Kind {
    match row {
        Some(Row::Heading(_)) => Kind::Heading,
        Some(Row::Group(_)) => Kind::Group,
        Some(Row::Project(_)) => Kind::Project,
        Some(Row::Line(_)) => Kind::Line,
        Some(Row::ShowAll(_)) => Kind::ShowAll,
        Some(Row::Note(_)) => Kind::Note,
        None => Kind::None,
    }
}

/// A cell of the list: the row at its position, read through a memo of it
/// (an equal row wakes nothing), drawn by its kind.
fn cell(cx: Cx, rows: Memo<Vec<Row>>, at: Position) -> AnyElement {
    let row = computed(move || rows.with(|r| r.get(at.index()).cloned()));
    let k = computed(move || row.with(|r| kind(r.as_ref())));
    macro_rules! of {
        ($v:ident) => {
            move || {
                row.with(|r| {
                    if let Some(Row::$v(x)) = r {
                        Some(x.clone())
                    } else {
                        None
                    }
                })
            }
        };
    }
    dynamic(move || match k.get() {
        Kind::Heading => untracked(|| heading_cell(cx, of!(Heading))),
        Kind::Group => untracked(|| group_cell(cx, of!(Group))),
        Kind::Project => untracked(|| project_cell(cx, of!(Project))),
        Kind::Line => untracked(|| line_cell(cx, of!(Line))),
        Kind::ShowAll => untracked(|| show_all_cell(cx, of!(ShowAll))),
        Kind::Note => untracked(|| note_cell(cx, of!(Note))),
        Kind::None => view().into_element(),
    })
}

/// agentui's `AgentAppSidebar`: its name and a new conversation, a search
/// row with its keys, then its projects and conversations (`list`: flat,
/// to their pages; `tree`: each opening to its latest conversations), by
/// group with more than one of `groups`.
#[component]
pub fn AgentAppSidebar(
    props: AgentAppSidebarProps,
    cx: Scope<AgentAppSidebarEvent>,
) -> impl IntoElement {
    let fold = use_fold_store();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let labels = computed(move || props.labels.get());
    let grouping = signal(untracked(|| props.default_group_by.get()));
    let group_by = computed(move || props.group_by.get().unwrap_or_else(|| grouping.get()));
    let can_group = computed(move || {
        props
            .groups
            .with(|g| g.as_ref().is_some_and(|g| g.len() > 1))
    });
    let grouped =
        computed(move || can_group.get() && group_by.get() == AgentAppSidebarGroupBy::Group);
    let inset = signal(false);
    // Project names: one O(n) pass per change of the projects (agentui's memo).
    let names = computed(move || {
        props.projects.with(|p| {
            props
                .groups
                .with(|g| model::names(p.as_deref(), g.as_deref(), grouped.get()))
        })
    });
    let rows = computed(move || {
        let fold_of = |key: &str, d: bool| fold.open(key, d);
        props.projects.with(|projects| {
            props.groups.with(|groups| {
                props.conversations.with(|conversations| {
                    props.current.with(|current| {
                        props.projects_open.with(|open| {
                            props.conversations_target.with(|target| {
                                let input = model::Input {
                                    projects: projects.as_deref(),
                                    groups: groups.as_deref(),
                                    conversations: conversations.as_deref(),
                                    conversation_count: props.conversation_count.get(),
                                    conversations_target: target,
                                    grouped: grouped.get(),
                                    tree: props.layout.get() == AgentAppSidebarLayout::Tree,
                                    shown: props.shown.get(),
                                    current: current.as_ref(),
                                    projects_open: open.as_deref(),
                                    default_open: props.default_projects_open.get(),
                                    fold: &fold_of,
                                    new_conversation: props.new_conversations.get(),
                                    addable: props.addable.get(),
                                    project_menu: props.project_menu.with(Option::is_some),
                                    conversation_menu: props
                                        .conversation_menu
                                        .with(Option::is_some),
                                };
                                names.with(|n| model::rows(&input, n))
                            })
                        })
                    })
                })
            })
        })
    });
    // Arriving somewhere opens what holds it (agentui's effects on `arrived`).
    let arrived = stored(None::<AppCurrent>);
    effect(move || {
        let current = props.current.get();
        if arrived.with(|a| *a == current) {
            return;
        }
        arrived.replace(current.clone());
        untracked(|| {
            let (projects, parents) = props.projects.with(|p| {
                props.groups.with(|g| {
                    props.conversations.with(|c| {
                        let fold_of = |key: &str, d: bool| fold.open(key, d);
                        let target = AppTarget::default();
                        let input = model::Input {
                            projects: p.as_deref(),
                            groups: g.as_deref(),
                            conversations: c.as_deref(),
                            conversation_count: None,
                            conversations_target: &target,
                            grouped: false,
                            tree: true,
                            shown: 0.0,
                            current: current.as_ref(),
                            projects_open: None,
                            default_open: true,
                            fold: &fold_of,
                            new_conversation: false,
                            addable: false,
                            project_menu: false,
                            conversation_menu: false,
                        };
                        model::arrivals(&input)
                    })
                })
            });
            let controlled = |id: &SharedString| {
                props.projects_open.with(|o| {
                    o.as_ref()
                        .and_then(|o| o.iter().find(|o| &o.project == id).map(|o| o.open))
                })
            };
            for id in projects {
                let open = controlled(&id).unwrap_or_else(|| {
                    fold.open(&format!("{id}:project"), props.default_projects_open.get())
                });
                if !open {
                    fold.set(format!("{id}:project"), true);
                    cx.emit(AgentAppSidebarEvent::ProjectOpenChange(id, true));
                }
            }
            for id in parents {
                fold.set(format!("{id}:children"), true);
            }
        });
    });
    let c = Cx {
        props: Data {
            href: props.href,
            projects: props.projects,
            groups: props.groups,
            conversations: props.conversations,
            project_menu: props.project_menu,
            conversation_menu: props.conversation_menu,
        },
        events: cx,
        labels,
        inset: computed(move || inset.get()),
        fold,
        sidebar,
    };
    let keys = move || rows.with(|r| r.iter().map(Row::key).collect::<Vec<_>>());
    let list = virtual_list(move || rows.with(Vec::len), move |at| cell(c, rows, at))
        .keys(keys)
        .estimated_item_size(px(32.0))
        .flex_1()
        .min_h_0()
        .footer(view().h_2());
    // The project of where the reader is, for a new conversation from the top.
    let current_project = move || {
        if props.new_conversation_project.get() == AgentAppSidebarNewConversationProject::None {
            return None;
        }
        let current = props.current.get()?;
        if let Some(p) = current.project {
            return Some(p);
        }
        let conversation = current.conversation.as_deref();
        let held = |p: &AppSidebarProject| model::holds(&p.conversations, conversation);
        props
            .projects
            .with(|ps| {
                ps.as_ref()
                    .and_then(|ps| ps.iter().find(|p| held(p)).map(|p| p.id.clone()))
            })
            .or_else(|| {
                props.groups.with(|g| {
                    g.as_ref()?
                        .iter()
                        .flat_map(|g| g.projects.iter())
                        .find(|p| held(p))
                        .map(|p| p.id.clone())
                })
            })
    };
    let tabs = move || {
        when(can_group, move || {
            view()
                .py_2()
                .app_class(move || class(&[if inset.get() { "" } else { "px-2" }]))
                .child(
                    crate::ui::tabs::tabs()
                        .value(move || {
                            Some(SharedString::from(match group_by.get() {
                                AgentAppSidebarGroupBy::Project => "project",
                                AgentAppSidebarGroupBy::Group => "group",
                            }))
                        })
                        .on_value_change(move |v: &SharedString| {
                            let next = match v.as_str() {
                                "project" => AgentAppSidebarGroupBy::Project,
                                "group" => AgentAppSidebarGroupBy::Group,
                                _ => return,
                            };
                            if props.group_by.get_untracked().is_none() {
                                grouping.set(next);
                            }
                            cx.emit(AgentAppSidebarEvent::GroupByChange(next));
                        })
                        .child(
                            crate::ui::tabs::tabs_list()
                                .accessibility_label(move || {
                                    Some(labels.with(|l| l.group_by.clone()))
                                })
                                .w_full()
                                .child(crate::ui::tabs::tabs_trigger().value("project").child(
                                    text(move || labels.with(|l| l.group_by_project.clone())),
                                ))
                                .child(crate::ui::tabs::tabs_trigger().value("group").child(text(
                                    move || labels.with(|l| l.group_by_group.clone()),
                                ))),
                        ),
                )
        })
        .into_element()
    };
    shell(Shell {
        header: props.header,
        footer: props.footer,
        variant: props.variant,
        side: props.side,
        collapsible: props.collapsible,
        navigation: computed(move || labels.with(|l| l.navigation.clone())),
        new_label: computed(move || labels.with(|l| l.new_conversation.clone())),
        search_label: computed(move || labels.with(|l| l.search.clone())),
        resize: computed(move || labels.with(|l| l.resize.clone())),
        has_new: computed(move || props.new_conversations.get()),
        has_search: computed(move || props.searchable.get()),
        new: Rc::new(move || {
            cx.emit(AgentAppSidebarEvent::NewConversation(untracked(
                current_project,
            )))
        }),
        search: Rc::new(move || cx.emit(AgentAppSidebarEvent::Search)),
        inset,
        before: Some(Rc::new(tabs)),
        content: list.into_element(),
    })
}

/// What a sidebar's shell shows, the same in each.
struct Shell {
    header: Prop<Option<Slot>>,
    footer: Prop<Option<Slot>>,
    variant: Prop<Option<SidebarVariant>>,
    side: Prop<SheetSide>,
    collapsible: Prop<SidebarCollapsible>,
    navigation: Memo<SharedString>,
    new_label: Memo<SharedString>,
    search_label: Memo<SharedString>,
    resize: Memo<SharedString>,
    has_new: Memo<bool>,
    has_search: Memo<bool>,
    new: Rc<dyn Fn()>,
    search: Rc<dyn Fn()>,
    /// Set to whether it is inset, for its rows' padding.
    inset: Signal<bool>,
    before: Option<Rc<dyn Fn() -> AnyElement>>,
    content: AnyElement,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct NavigationSlotProps {
    closed: Prop<bool>,
    children: Prop<Children>,
}

/// AppKit tests each key view's own disabled state. Detach the whole slot
/// while offcanvas so its descendants leave both Tab and the accessible tree.
#[component]
fn NavigationSlot(props: NavigationSlotProps) -> impl IntoElement {
    when(move || !props.closed.get(), move || props.children)
}

/// agentui's `SidebarShell`: its top bar (the app's `header` and a new
/// conversation), a search row with its keys (⌘K or Ctrl+K), the rows,
/// the app's `footer`, its edge, the rail's menu on a phone; folded, its
/// new conversation and search the rail's.
fn shell(s: Shell) -> AnyElement {
    let Shell {
        header,
        footer,
        variant: variant_prop,
        side,
        collapsible,
        navigation,
        new_label,
        search_label,
        resize,
        has_new,
        has_search,
        new,
        search,
        inset,
        before,
        content,
    } = s;
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let layout = use_agent_app_layout();
    let variant = computed(move || {
        variant_prop.get().unwrap_or(if layout.titlebar.get() {
            SidebarVariant::Sidebar
        } else {
            SidebarVariant::Inset
        })
    });
    // Where the rail has them, the sidebar's name stands alone.
    let in_rail = computed(move || {
        layout.rail_controls.get()
            && !layout.folded.get()
            && !layout.rail_in_sidebar.get()
            && !layout.phone.get()
    });
    // Inset, the main area is a card on it, while it is folded too.
    // Its rows take the inset's places (agentui's `group-data-[variant=inset]:`) only beside the
    // main area: a sheet's content is not under the desktop container that says the variant.
    effect(move || {
        let is_inset = variant.get() == SidebarVariant::Inset;
        let mobile = sidebar.is_some_and(|s| s.is_mobile.get());
        inset.set(is_inset && !mobile);
        layout.sidebar_inset.set(Some(is_inset));
    });
    cleanup(move || layout.sidebar_inset.set(None));
    let mac = matches!(os(), Os::MacOs | Os::Ios);
    let keys: SharedString = if mac { "Meta+K" } else { "Control+K" }.into();
    // ⌘K or Ctrl+K: the app's search, where it searches.
    for key in ["meta+k", "ctrl+k"] {
        let search = search.clone();
        on_key_with(
            key,
            KeyOptions {
                when: When::Always,
                over_focused: nsh_core::keymap::OverFocused::Always,
                ..Default::default()
            },
            move |_| {
                if has_search.get_untracked() {
                    search()
                }
            },
        );
    }
    // Folded, its new conversation and search are the rail's too.
    {
        let (new, search, keys) = (new.clone(), search.clone(), keys.clone());
        effect(move || {
            let (new, search) = (new.clone(), search.clone());
            let actions = SidebarActions {
                new_conversation: has_new.get().then(|| SidebarAction {
                    label: new_label.get(),
                    keys: None,
                    run: Func(Rc::new(move || new()) as Rc<dyn Fn()>),
                }),
                search: has_search.get().then(|| SidebarAction {
                    label: search_label.get(),
                    keys: Some(keys.clone()),
                    run: Func(Rc::new(move || search()) as Rc<dyn Fn()>),
                }),
            };
            untracked(|| layout.sidebar_actions.set(Some(actions)));
        });
        cleanup(move || layout.sidebar_actions.set(None));
    }
    let collapsed_away = computed(move || {
        sidebar.is_some_and(|s| !s.is_mobile.get() && s.state.get() == State::Collapsed)
            && collapsible.get() == SidebarCollapsible::Offcanvas
    });
    let bar_class = move || {
        let phone = layout.phone.get();
        let titled = layout.titlebar.get();
        let inset = inset.get();
        let mobile = sidebar.is_some_and(|s| s.is_mobile.get());
        class(&[
            "flex-row shrink-0 items-center gap-1 border-sidebar-border ps-4 pe-2",
            if phone {
                "h-12"
            } else if titled {
                "mt-1 h-10"
            } else if inset {
                if touch() {
                    "mt-2 h-9 ps-2 pe-0"
                } else {
                    "mt-2 h-8 ps-2 pe-0"
                }
            } else if touch() {
                "h-13"
            } else {
                "h-12"
            },
            if !phone && !titled && !inset && !mobile {
                "border-b"
            } else {
                ""
            },
        ])
    };
    let new_button = {
        let new = new.clone();
        move || {
            let new = new.clone();
            crate::ui::button::button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .accessibility_label(move || Some(new_label.get()))
                .tooltip(crate::ui::tooltip::tooltip().child(text(move || new_label.get())))
                .on_press(move || {
                    new();
                    if let Some(s) = sidebar {
                        (s.set_open_mobile.get())(false);
                    }
                })
                .app_class(Some(SharedString::from(
                    "relative me-0.5 text-muted-foreground",
                )))
                .child(glyph_stroked(|| IconName::PencilEdit02, None, "2").size_4())
        }
    };
    let search_row = {
        let search = search.clone();
        move || {
            let search = search.clone();
            view()
                .pt_2()
                .pb_2()
                .app_class(move || class(&[if inset.get() { "" } else { "px-2" }]))
                .child(
                    nsh_base::button()
                        .accessibility_label(move || search_label.get())
                        .on_press(move || search())
                        .app_class(Some(SharedString::from(format!(
                            "{ROW} {} text-subtle-foreground{}",
                            row_size(),
                            if phone() {
                                " rounded-xl bg-background inset-ring inset-ring-sidebar-border"
                            } else {
                                ""
                            }
                        ))))
                        .child(
                            glyph_stroked(|| IconName::Search01, Some(IconTone::Subtle), "2")
                                .size_4(),
                        )
                        .child(text(move || search_label.get()))
                        .child(when(
                            move || !touch(),
                            move || {
                                text(if mac { "⌘K" } else { "Ctrl K" })
                                    .accessible(false)
                                    .ms(Length::Auto)
                                    .app_class(Some(SharedString::from(
                                        "text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                                    )))
                            },
                        )),
                )
        }
    };
    let sheet_class = move || {
        if layout.folded.get() && !layout.rail_in_sidebar.get() {
            Some(SharedString::from("left-12"))
        } else if layout.phone.get() {
            let safe = safe_area();
            Some(SharedString::from(format!(
                "w-4/5 pt-[{}px] pb-[{}px]",
                safe.top.0, safe.bottom.0
            )))
        } else {
            None
        }
    };
    let body = navigation_slot()
        .closed(collapsed_away)
        .child(
            view()
                .test_id("agent-app-sidebar-navigation")
                .role(AccessibilityRole::Navigation)
                .label(move || navigation.get())
                // Under a titlebar, beside the main area: the card's start on
                // the page's colour (agentui's sidebar-inner `bg-background
                // rounded-ss-xl` there); the frame shows around it.
                .app_class(move || {
                    (layout.titlebar.get() && !sidebar.is_some_and(|s| s.is_mobile.get()))
                        .then(|| SharedString::from("bg-background rounded-ss-xl"))
                })
                // Pinned as a book's first screen: rows clear of the hinge and
                // of the second screen's edge (`--agent-app-pinned-end`; inset
                // sidebar-container already has `p-2` = 8pt).
                .style_with(move |s| match layout.pinned_end.get() {
                    Some(end) => {
                        let extra = if inset.get() {
                            (end - 8.0).max(0.0)
                        } else {
                            end
                        };
                        s.pe(px(extra as f32))
                    }
                    None => s,
                })
                .flex_1()
                .min_h_0()
                .flex_col()
                .child(
                    view()
                        .test_id("agent-app-sidebar-bar")
                        .app_class(bar_class)
                        .child(
                            view()
                                .min_w_0()
                                .flex_1()
                                .app_class(Some(SharedString::from(if touch() {
                                    "truncate text-base font-semibold"
                                } else {
                                    "truncate text-sm font-semibold"
                                })))
                                .child(header.place(|h| h)),
                        )
                        .child(when(move || has_new.get() && !in_rail.get(), new_button)),
                )
                .child(when(move || has_search.get() && !in_rail.get(), search_row))
                .child(match before {
                    Some(b) => b(),
                    None => view().into_element(),
                })
                .child(content)
                .child(when(
                    move || footer.with(Option::is_some),
                    move || {
                        view()
                            .p_2()
                            .app_class(move || class(&[if inset.get() { "px-0" } else { "" }]))
                            .child(footer.place(|f| f))
                    },
                ))
                .child(agent_app_rail_menu()),
        )
        .into_element();
    crate::ui::sidebar::sidebar()
        .variant(move || variant.get())
        .side(side)
        .collapsible(collapsible)
        .sheet_title(move || navigation.get())
        .sheet_description(None)
        .sheet_class_name(sheet_class)
        .child(body)
        .child(sidebar_edge().label(move || resize.get()))
        .into_element()
}

/// The props of [`SidebarEdge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarEdgeProps {
    /// Its name: the sidebar's width.
    #[prop(default = "Sidebar width".into())]
    pub label: Prop<SharedString>,
}

/// agentui's `SidebarEdge`, in an AgentApp: dragged, the sidebar wider or
/// narrower; pressed (or Enter, Space), it closes the sidebar; a
/// splitter whose arrow keys change the width, Home and End to its
/// narrowest and widest. Out of an AgentApp, the ui sidebar's rail.
#[component]
pub fn SidebarEdge(props: SidebarEdgeProps) -> impl IntoElement {
    let width = use_sidebar_width();
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let mobile = move || sidebar.is_some_and(|s| s.is_mobile.get()) || layout.pinned.get();
    let open = move || sidebar.is_some_and(|s| s.open.get());
    let toggle = move || {
        if let Some(s) = sidebar {
            (s.toggle_sidebar.get())();
        }
    };
    let make =
        move || -> AnyElement {
            when(
                move || !mobile() && (width.is_none() || (open() && !layout.folded.get())),
                move || {
                    let Some(w) = width else {
                        return crate::ui::sidebar::sidebar_rail()
                            .label(move || layout.toggle_label.get())
                            .into_element();
                    };
                    // A drag ends with a press, which is not one.
                    let dragged = stored(false);
                    let from = stored(0.0_f64);
                    let moved = stored(false);
                    let commit = move |v: f64| (w.commit.get())(v);
                    let resize = move |v: f64| (w.resize.get())(v);
                    let set_dragging = move |d: bool| (w.set_dragging.get())(d);
                    view()
                        .role(AccessibilityRole::Adjustable)
                        .focusable(true)
                        .label(move || props.label.get())
                        .accessibility_value(move || AccessibilityValue {
                            min: Some(0.0),
                            max: Some(w.max.get() as f32),
                            now: Some(if open() { w.width.get() as f32 } else { 0.0 }),
                            ..Default::default()
                        })
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .z_index(20)
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            let s = s.cursor(Cursor::ColResize);
                            if touch() {
                                s.w_6().right(px(-24.0))
                            } else {
                                s.w_4().right(px(-16.0))
                            }
                        })
                        .claim_touches(TouchClaim::on_start().ask(move |r: &ClaimRequest| {
                            if open() {
                                r.claim();
                            }
                        }))
                        .keep_touches(true)
                        .on_responder_grant(move |_: &ResponderEvent| {
                            from.replace(w.width.get_untracked());
                            moved.replace(false);
                        })
                        .on_responder_move(move |e: &ResponderEvent| {
                            let dx = f64::from(e.gesture.delta.x.0);
                            if !moved.get() && dx.abs() < 4.0 {
                                return;
                            }
                            if !moved.get() {
                                set_dragging(true);
                            }
                            moved.replace(true);
                            resize(from.get() + dx);
                        })
                        .on_responder_release(move |e: &ResponderEvent| {
                            if !moved.get() {
                                return;
                            }
                            set_dragging(false);
                            dragged.replace(true);
                            commit(from.get() + f64::from(e.gesture.delta.x.0));
                        })
                        .on_responder_terminate(move |_: &ResponderEvent| {
                            if moved.get() {
                                set_dragging(false);
                                resize(from.get());
                            }
                        })
                        .on_press(move || {
                            // A finger's tap does not close it: its button does.
                            if dragged.replace(false) || touch() {
                                return;
                            }
                            toggle();
                        })
                        .on_key_down(move |e: &KeyEvent| {
                            if !open() {
                                return;
                            }
                            let step = if e.modifiers.shift { 64.0 } else { 16.0 };
                            let now = w.width.get_untracked();
                            let to = match e.key.as_str() {
                                "ArrowLeft" => now - step,
                                "ArrowRight" => now + step,
                                "Home" => w.min.get_untracked(),
                                "End" => w.max.get_untracked(),
                                _ => return,
                            };
                            commit(to);
                        })
                        .child(when(
                            move || touch() && open(),
                            || {
                                view().h_8().w_1().rounded_full().app_class(Some(
                                    SharedString::from("bg-foreground/20 active:bg-foreground/40"),
                                ))
                            },
                        ))
                        .into_element()
                },
            )
            .into_element()
        };
    // In an AgentApp, AgentApp draws it after the main area (`Layout::edge`).
    if width.is_some() {
        layout
            .edge
            .set(Some(super::agent_app::Place(Rc::new(make))));
        cleanup(move || {
            let _ = layout.edge.try_set(None);
        });
        return view().hidden().into_element();
    }
    make()
}

/// An area's row (agentui's `AppAreaItem`): a place in it.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppAreaItem {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Its icon drawn by the sidebar's `renderIcon` (agentui's `icon` a
    /// node: a brand mark), in place of a named one.
    #[prop(default)]
    pub drawn_icon: bool,
    /// At its end: how many it has.
    #[prop(skip_none)]
    pub count: Option<SharedString>,
    /// The reader is there.
    #[prop(default)]
    pub current: bool,
    /// Its address: the row is a link.
    #[prop(skip_none)]
    pub href: Option<SharedString>,
}

/// A group of an area's rows (agentui's `AppAreaSection`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AppAreaSection {
    /// Its id.
    pub id: SharedString,
    /// Its label.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
    /// Its rows.
    #[prop(default)]
    pub items: Vec<AppAreaItem>,
}

/// agentui's `AgentAppAreaSidebarLabels`: the shell's words.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppAreaSidebarLabels {
    /// The landmark.
    #[prop(default = "Projects and conversations".into())]
    pub navigation: SharedString,
    /// `"New conversation"`.
    #[prop(default = "New conversation".into())]
    pub new_conversation: SharedString,
    /// `"Search"`.
    #[prop(default = "Search".into())]
    pub search: SharedString,
    /// Its edge.
    #[prop(default = "Sidebar width".into())]
    pub resize: SharedString,
}

impl Default for AgentAppAreaSidebarLabels {
    fn default() -> Self {
        Self {
            navigation: "Projects and conversations".into(),
            new_conversation: "New conversation".into(),
            search: "Search".into(),
            resize: "Sidebar width".into(),
        }
    }
}

/// The props of [`AgentAppAreaSidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppAreaSidebarProps {
    /// Its sections of rows.
    #[prop(default)]
    pub sections: Prop<Vec<AppAreaSection>>,
    /// In its top bar.
    pub header: Prop<Option<Slot>>,
    /// Below.
    pub footer: Prop<Option<Slot>>,
    /// The app takes new conversations (`onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// The app searches (`onSearch` given).
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppAreaSidebarLabels>,
    /// The sidebar's variant.
    pub variant: Prop<Option<SidebarVariant>>,
    /// Its side.
    #[prop(default = SheetSide::Left)]
    pub side: Prop<SheetSide>,
    /// How it collapses.
    #[prop(default)]
    pub collapsible: Prop<SidebarCollapsible>,
    /// Draws the icons of the items with `drawn_icon` (agentui's `icon`
    /// node): a TSX app's node placed in a row would not be (nsh), a
    /// renderer's content is.
    pub render_icon: Prop<Option<Renderer<AppAreaItem>>>,
}

/// The events of an [`AgentAppAreaSidebar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppAreaSidebarEvent {
    /// The reader goes to an item (its `onSelect`), by id.
    #[args(item)]
    Select(SharedString),
    /// A new conversation (`onNewConversation`).
    NewConversation,
    /// Search (`onSearch`).
    Search,
}

/// agentui's `AgentAppAreaSidebar`: the shell with the app's sections of
/// rows, each a place to go.
#[component]
pub fn AgentAppAreaSidebar(
    props: AgentAppAreaSidebarProps,
    cx: Scope<AgentAppAreaSidebarEvent>,
) -> impl IntoElement {
    let labels = computed(move || props.labels.get());
    let inset = signal(false);
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let content = scroll().flex_1().min_h_0().child(each(
        move || props.sections.get(),
        |s: &AppAreaSection| s.id.clone(),
        move |section, _| {
            view()
                .test_id("agent-app-area-section")
                .p_2()
                .app_class(move || class(&[if inset.get() { "px-0" } else { "" }]))
                .child(when(
                    move || section.with(|s| s.label.is_some()),
                    move || {
                        text(move || section.with(|s| s.label.clone().unwrap_or_default()))
                            .role(AccessibilityRole::Header)
                            .app_class(Some(SharedString::from(format!(
                                "flex items-center px-2 {GROUP_LABEL}"
                            ))))
                    },
                ))
                .child(view().role(AccessibilityRole::List).child(each(
                    move || section.with(|s| s.items.clone()),
                    |i: &AppAreaItem| i.id.clone(),
                    move |item, _| area_row(cx, sidebar, props.render_icon, item),
                )))
        },
    ));
    shell(Shell {
        header: props.header,
        footer: props.footer,
        variant: props.variant,
        side: props.side,
        collapsible: props.collapsible,
        navigation: computed(move || labels.with(|l| l.navigation.clone())),
        new_label: computed(move || labels.with(|l| l.new_conversation.clone())),
        search_label: computed(move || labels.with(|l| l.search.clone())),
        resize: computed(move || labels.with(|l| l.resize.clone())),
        has_new: computed(move || props.new_conversations.get()),
        has_search: computed(move || props.searchable.get()),
        new: Rc::new(move || cx.emit(AgentAppAreaSidebarEvent::NewConversation)),
        search: Rc::new(move || cx.emit(AgentAppAreaSidebarEvent::Search)),
        inset,
        before: None,
        content: content.into_element(),
    })
}

/// An area's row: a link if it has an address, the current one lit.
fn area_row(
    cx: Scope<AgentAppAreaSidebarEvent>,
    sidebar: Option<crate::ui::sidebar::SidebarContextProps>,
    render_icon: Prop<Option<Renderer<AppAreaItem>>>,
    item: ReadSignal<AppAreaItem>,
) -> AnyElement {
    let current = move || item.with(|i| i.current);
    let go = move || {
        cx.emit(AgentAppAreaSidebarEvent::Select(
            item.with_untracked(|i| i.id.clone()),
        ));
        if let Some(s) = sidebar {
            (s.set_open_mobile.get())(false);
        }
    };
    let class_of = move || class(&[ROW, row_size(), if current() { CURRENT } else { "" }]);
    let content = move || -> Vec<AnyElement> {
        vec![
            when(
                move || item.with(|i| i.icon.is_some()),
                move || {
                    glyph_stroked(
                        move || item.with(|i| i.icon.unwrap_or(IconName::Folder01)),
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size_4()
                },
            )
            .into_element(),
            dynamic(move || {
                let render = render_icon.get()?;
                let it = item.get();
                if !it.drawn_icon {
                    return None;
                }
                let key = SharedString::from(format!("icon:{}", it.id));
                Some(view().flex_shrink_0().child(render.render(key, it)))
            })
            .into_element(),
            text(move || item.with(|i| i.label.clone()))
                .min_w_0()
                .app_class(Some(SharedString::from("truncate")))
                .into_element(),
            when(
                move || item.with(|i| i.count.is_some()),
                move || {
                    text(move || item.with(|i| i.count.clone().unwrap_or_default()))
                        .test_id("agent-app-area-count")
                        .app_class(Some(SharedString::from(ROW_META)))
                },
            )
            .into_element(),
        ]
    };
    view()
        .test_id("agent-app-area-item")
        .child(
            when(
                move || item.with(|i| i.href.is_some()),
                move || {
                    nsh_base::link()
                        .href(move || item.with(|i| i.href.clone()))
                        .open_with(nsh_base::LinkOpenWith::App)
                        .current(current)
                        .accessibility_label(move || Some(item.with(|i| i.label.clone())))
                        .on_open(move |_: &SharedString| go())
                        .style_when(current, |s| s.shadow(crate::theme::shadow::RAISED.layers()))
                        .app_class(class_of)
                        .children(content())
                        .into_element()
                },
            )
            .otherwise(move || {
                nsh_base::button()
                    .accessibility_label(move || Some(item.with(|i| i.label.clone())))
                    .selected(current)
                    .on_press(go)
                    .style_when(current, |s| s.shadow(crate::theme::shadow::RAISED.layers()))
                    .app_class(class_of)
                    .children(content())
                    .into_element()
            }),
        )
        .into_element()
}

/// The props of [`AgentAppSidebarTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppSidebarTitleProps {
    /// Its words.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// A chevron after them, where it opens a menu.
    #[prop(default)]
    pub chevron: Prop<bool>,
    /// What screen readers call it, if not its words.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of an [`AgentAppSidebarTitle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppSidebarTitleEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `AgentAppSidebarTitle`: the sidebar's `header` as a button,
/// its words as heavy as a title's, its hover's grey 8pt out.
#[component]
pub fn AgentAppSidebarTitle(
    props: AgentAppSidebarTitleProps,
    cx: Scope<AgentAppSidebarTitleEvent>,
) -> impl IntoElement {
    nsh_base::button()
        .test_id("agent-app-sidebar-title")
        .accessibility_label(move || props.accessibility_label.get().unwrap_or_else(|| props.title.get()))
        .on_press(move || cx.emit(AgentAppSidebarTitleEvent::Press))
        .app_class(Some(SharedString::from(
            "relative -ms-2 flex-row h-8 max-w-full min-w-0 items-center gap-1 self-start rounded-md px-2 font-semibold outline-none hover:bg-sidebar-accent focus-visible:ring-2 ring-sidebar-ring aria-expanded:bg-sidebar-accent",
        )))
        .child(
            text(move || props.title.get())
                .min_w_0()
                .app_class(Some(SharedString::from("truncate"))),
        )
        .child(when(
            move || props.chevron.get(),
            || glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2").size_4(),
        ))
}

/// Branch connector shape for a standalone [`AgentAppConversationRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum ConversationRowBranch {
    /// `"middle"`.
    Middle,
    /// `"last"`.
    Last,
}

/// Payload for [`AgentAppConversationRowEvent::Navigate`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ConversationRowNavigate {
    /// Link destination.
    pub href: SharedString,
    /// Target conversation.
    pub target: AppTarget,
}

/// The props of [`AgentAppConversationRow`]: a single standalone selectable
/// conversation row with hover/focus-revealed `More` menu and fold state.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppConversationRowProps {
    /// The conversation to render.
    pub conversation: Prop<AppConversation>,
    /// Current selection in the app.
    pub current: Prop<Option<AppCurrent>>,
    /// Optional native link address for the row.
    pub href: Prop<Option<SharedString>>,
    /// Whether `onNavigate` should be preferred over `onSelect`.
    #[prop(default)]
    pub has_navigate: Prop<bool>,
    /// Whether the row has a menu action (shown on hover, focus-within, or touch).
    #[prop(default)]
    pub has_menu: Prop<bool>,
    /// Menu items for the row's `More` dropdown menu.
    pub menu: Prop<Option<Slot>>,
    /// Accessible label for the `More` button (default `"More for <title>"`).
    pub menu_label: Prop<Option<SharedString>>,
    /// Optional tree branch connector.
    pub branch: Prop<Option<ConversationRowBranch>>,
    /// Indented under a project title.
    #[prop(default)]
    pub nested: Prop<bool>,
}

/// The events of [`AgentAppConversationRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppConversationRowEvent {
    /// Row selected (`onSelect`).
    Select(AppTarget),
    /// Native link opened (`onNavigate`).
    Navigate(ConversationRowNavigate),
    /// Fired after selecting or navigating (`onSelected`).
    Selected,
}

fn count_descendants(list: &[AppConversation]) -> usize {
    list.iter()
        .map(|c| 1 + count_descendants(&c.children))
        .sum()
}

fn tree_urgent_status(conv: &AppConversation) -> Option<ConversationStatus> {
    fn collect(c: &AppConversation, out: &mut Vec<ConversationStatus>) {
        if let Some(s) = c.status {
            out.push(s);
        }
        for child in &c.children {
            collect(child, out);
        }
    }
    let mut found = Vec::new();
    collect(conv, &mut found);
    [
        ConversationStatus::Error,
        ConversationStatus::Waiting,
        ConversationStatus::Running,
        ConversationStatus::Unread,
    ]
    .into_iter()
    .find(|urgent| found.contains(urgent))
}

fn status_display_label(status: ConversationStatus) -> &'static str {
    match status {
        ConversationStatus::Running => "Running",
        ConversationStatus::Waiting => "Needs you",
        ConversationStatus::Error => "Failed",
        ConversationStatus::Unread => "Unread",
    }
}

/// One selectable conversation row with optional folding and hover/focus
/// `More` action button (`AgentAppConversationRow`).
#[component]
pub fn AgentAppConversationRow(
    props: AgentAppConversationRowProps,
    cx: Scope<AgentAppConversationRowEvent>,
) -> impl IntoElement {
    let fold = use_fold_store();
    let hovered = signal(false);
    let focused = signal(false);
    let menu_open = signal(false);
    let has_menu = move || props.has_menu.get() || props.menu.with(Option::is_some);
    let show_menu =
        move || has_menu() && (touch() || hovered.get() || focused.get() || menu_open.get());
    let is_open = move || {
        let key = format!("{}:children", props.conversation.with(|c| c.id.clone()));
        fold.open(&key, true)
    };
    let descendants = move || props.conversation.with(|c| count_descendants(&c.children));
    let mark = move || {
        props.conversation.with(|c| {
            if is_open() {
                c.status
            } else {
                tree_urgent_status(c)
            }
        })
    };
    let active = move || {
        let id = props.conversation.with(|c| c.id.clone());
        props
            .current
            .with(|cur| cur.as_ref().and_then(|c| c.conversation.as_ref()) == Some(&id))
    };
    let row_label = move || -> SharedString {
        let title = props.conversation.with(|c| c.title.clone());
        let count = descendants();
        let open = is_open();
        let mut s = title.to_string();
        if !open && count > 0 {
            s.push_str(&format!(", {count} conversations"));
        }
        if let Some(st) = mark() {
            s.push_str(" · ");
            s.push_str(status_display_label(st));
        }
        s.into()
    };
    let two = move || props.conversation.with(|c| c.detail.is_some());
    let button_class = move || {
        let stands = matches!(
            mark(),
            Some(
                ConversationStatus::Running
                    | ConversationStatus::Waiting
                    | ConversationStatus::Error
            )
        );
        let room = if show_menu() { "pe-9" } else { "pe-2" };
        class(&[
            ROW,
            if two() {
                match idiom() {
                    Idiom::Desktop => "h-auto items-start py-1",
                    _ => "h-auto items-start py-2",
                }
            } else {
                row_size()
            },
            if props.nested.get() && props.conversation.with(|c| c.icon.is_none()) {
                "ps-8"
            } else {
                ""
            },
            if active() { CURRENT } else { "" },
            if stands {
                "text-sidebar-foreground"
            } else {
                ""
            },
            room,
        ])
    };
    let trigger_label = move || -> SharedString {
        props.menu_label.get().unwrap_or_else(|| {
            SharedString::from(format!(
                "More for {}",
                props.conversation.with(|c| c.title.clone())
            ))
        })
    };
    let on_activate = move || {
        let id = props.conversation.with_untracked(|c| c.id.clone());
        let target = AppTarget {
            conversation: Some(id),
            ..Default::default()
        };
        if let Some(href) = props.href.get_untracked()
            && props.has_navigate.get_untracked()
        {
            cx.emit(AgentAppConversationRowEvent::Navigate(
                ConversationRowNavigate { href, target },
            ));
        } else {
            cx.emit(AgentAppConversationRowEvent::Select(target));
        }
        cx.emit(AgentAppConversationRowEvent::Selected);
    };
    let id_for_test = untracked(|| props.conversation.with(|c| c.id.clone()));
    let row_button = nsh_base::button()
        .accessibility_label(row_label)
        .on_press(on_activate)
        .style_when(active, |s| s.shadow(crate::theme::shadow::RAISED.layers()))
        .app_class(button_class)
        .child(when(
            move || props.conversation.with(|c| c.icon.is_some()),
            move || {
                glyph_stroked(
                    move || {
                        props
                            .conversation
                            .with(|c| c.icon)
                            .unwrap_or(IconName::Folder01)
                    },
                    Some(IconTone::Muted),
                    "2",
                )
                .size_4()
                .flex_shrink_0()
            },
        ))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(
                    text(move || props.conversation.with(|c| c.title.clone()))
                        .min_w_0()
                        .app_class(Some(SharedString::from("truncate"))),
                )
                .child(when(two, move || {
                    text(move || {
                        props
                            .conversation
                            .with(|c| c.detail.clone().unwrap_or_default())
                    })
                    .app_class(Some(SharedString::from(
                        "h-4 truncate text-(length:--text-2xs) leading-(--leading-2xs) text-subtle-foreground",
                    )))
                })),
        )
        .child(
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .child(when(
                    move || props.conversation.with(|c| c.time.is_some()),
                    move || {
                        text(move || {
                            props
                                .conversation
                                .with(|c| c.time.clone().unwrap_or_default())
                        })
                        .accessible(false)
                        .app_class(Some(SharedString::from(format!("{ROW_META} text-end"))))
                    },
                ))
                .child(
                    view()
                        .test_id(&format!("sidebar-status:{id_for_test}"))
                        .child(when(
                            move || mark().is_some(),
                            move || {
                                conversation_status_mark()
                                    .status(mark)
                                    .label(move || {
                                        SharedString::from(
                                            mark().map(status_display_label).unwrap_or(""),
                                        )
                                    })
                            },
                        )),
                )
                .child(when(
                    move || props.conversation.with(|c| c.mark.is_some()),
                    move || {
                        glyph_stroked(
                            move || {
                                props
                                    .conversation
                                    .with(|c| c.mark.as_ref().map(|m| m.icon))
                                    .unwrap_or(IconName::Folder01)
                            },
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                        .accessible(true)
                        .role(AccessibilityRole::Image)
                        .label(move || {
                            props
                                .conversation
                                .with(|c| c.mark.as_ref().map(|m| m.label.clone()))
                                .unwrap_or_default()
                        })
                    },
                )),
        );

    let (side, align) = if phone() {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Bottom,
            crate::ui::dropdown_menu::DropdownMenuAlign::End,
        )
    } else {
        (
            crate::ui::dropdown_menu::DropdownMenuSide::Right,
            crate::ui::dropdown_menu::DropdownMenuAlign::Start,
        )
    };
    let menu_slot = props.menu;
    let row_ref = element_ref();
    row_ref.on_focus_in(move || focused.set(true));
    row_ref.on_focus_out(move || focused.set(false));
    view()
        .element_ref(&row_ref)
        .test_id(&format!("sidebar-row:{id_for_test}"))
        .relative()
        .flex_row()
        .items_center()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(row_button)
        .child(when(show_menu, move || {
            view()
                .absolute()
                .size_6()
                .right(px(4.0))
                .style_with(move |s| s.top(px(row_action_top(two()))))
                .child(
                    crate::ui::dropdown_menu::dropdown_menu()
                        .side(side)
                        .align(align)
                        .open(move || Some(menu_open.get()))
                        .on_open_change(move |o: &bool| menu_open.set(*o))
                        .trigger(
                            nsh_base::button()
                                .accessibility_label(trigger_label)
                                .expanded(move || Some(menu_open.get()))
                                .size_6()
                                .items_center()
                                .justify_center()
                                .rounded(px(crate::theme::number::radius_md()))
                                .app_class(Some(SharedString::from(
                                    "text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-2 ring-sidebar-ring",
                                )))
                                .child(
                                    glyph_stroked(|| IconName::MoreHorizontal, None, "2").size_4(),
                                ),
                        )
                        .child(view().child(menu_slot.place(|e| e))),
                )
        }))
}
