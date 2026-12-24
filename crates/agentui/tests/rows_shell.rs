//! App shell benchmarks: what a sidebar's sessions cost,
//! headless. 20 projects of 50 sessions, each a keyed row of its title and
//! its status mark (the generated ConversationStatusMark), against plain
//! views drawing the same: the mount, one session's status changing (a
//! signal of its own: only its row reads it), and a session added to one
//! project (a keyed list: the other rows are kept). Run on demand:
//! `cargo test --release --test rows_shell -- --ignored --nocapture
//! --test-threads 1` (`ROWS=<name>` for one). The registered
//! AgentAppSidebar is measured on the same data as the app gives it: a new
//! projects Vec for each change, against its like-for-like floor, a plain
//! nsh `virtual_list` keyed by id of the same rows (only the visible ones
//! made), on the same data and window.

use std::time::{Duration, Instant};

use agentui::components::{
    self, AgentAppSidebarLayout, AppConversation, AppCurrent, AppSidebarProject,
    ConversationStatusMarkStatus as Status,
};
use agentui::shared::Shared;
use agentui::theme::color;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PROJECTS: usize = 20;
const SESSIONS: usize = 50;

#[derive(Clone, PartialEq)]
struct Session {
    id: usize,
    title: SharedString,
    status: Signal<Option<Status>>,
}

fn status_of(i: usize) -> Option<Status> {
    match i % 5 {
        0 => Some(Status::Running),
        1 => Some(Status::Waiting),
        2 => Some(Status::Error),
        3 => Some(Status::Unread),
        _ => None,
    }
}

/// The projects' sessions, a button changing one session's status and one
/// adding a session, each row drawn by `row`.
fn page(row: fn(&Session) -> AnyElement) -> impl IntoElement {
    let projects: Vec<Signal<Vec<Session>>> = (0..PROJECTS)
        .map(|p| {
            signal(
                (0..SESSIONS)
                    .map(|s| Session {
                        id: p * 1000 + s,
                        title: format!("Session {p}-{s}").into(),
                        status: signal(status_of(s)),
                    })
                    .collect(),
            )
        })
        .collect();
    let first = projects[0];
    let next = signal(SESSIONS);
    view()
        .child(
            nsh_base::button()
                .test_id("change")
                .on_press(move || {
                    // One session's status: only its row reads the signal.
                    first.with_untracked(|l| l[7].status.set(Some(Status::Waiting)));
                })
                .child("Change"),
        )
        .child(
            nsh_base::button()
                .test_id("add")
                .on_press(move || {
                    let n = next.get_untracked();
                    next.set(n + 1);
                    first.update(|l| {
                        l.insert(
                            0,
                            Session {
                                id: 999_000 + n,
                                title: format!("Added {n}").into(),
                                status: signal(Some(Status::Running)),
                            },
                        )
                    });
                })
                .child("Add"),
        )
        .child(
            view().gap_1().child(
                projects
                    .into_iter()
                    .map(move |sessions| {
                        view()
                            .child(each(
                                move || sessions.get(),
                                |s: &Session| s.id,
                                move |s, _| s.with_untracked(row),
                            ))
                            .into_element()
                    })
                    .collect::<Vec<_>>(),
            ),
        )
}

/// A row as plain views: the title, and a grey 8pt dot (a ring, a diamond)
/// following the status, named by it.
fn plain_row(s: &Session) -> AnyElement {
    let status = s.status;
    view()
        .flex_row()
        .items_center()
        .h(px(32.0))
        .px_2()
        .child(text(s.title.clone()).flex_1())
        .child(
            view()
                .size_4()
                .items_center()
                .justify_center()
                .optional_label(move || status.get().map(|s| SharedString::from(format!("{s:?}"))))
                .child(view().style_with(move |st| {
                    match status.get() {
                        None => st,
                        Some(Status::Waiting) => st
                            .size_2p5()
                            .rounded_full()
                            .border(px(2.0))
                            .border_color(color::foreground()),
                        Some(Status::Error) => {
                            st.size_2().rotate(deg(45.0)).bg(color::foreground())
                        }
                        Some(_) => st.size_2().rounded_full().bg(color::muted_foreground()),
                    }
                })),
        )
        .into_element()
}

/// A row with the generated mark, its label from the status.
fn mark_row(s: &Session) -> AnyElement {
    let status = s.status;
    view()
        .flex_row()
        .items_center()
        .h(px(32.0))
        .px_2()
        .child(text(s.title.clone()).flex_1())
        .child(
            components::conversation_status_mark()
                .status(status)
                .label(move || SharedString::from(format!("{:?}", status.get()))),
        )
        .into_element()
}

#[component]
fn PlainSidebar() -> impl IntoElement {
    page(plain_row)
}

#[component]
fn MarkSidebar() -> impl IntoElement {
    page(mark_row)
}

/// The 20 projects of 50 sessions as the app gives them: a new projects Vec
/// on each change (agentui's shape: no signal per session), and buttons
/// changing one status, adding a session, renaming a project and switching
/// the current session, around `list`.
fn vec_page(
    list: impl FnOnce(
        Signal<Option<Shared<AppSidebarProject>>>,
        Signal<Option<AppCurrent>>,
    ) -> AnyElement,
) -> impl IntoElement {
    let projects = signal(Some(
        (0..PROJECTS)
            .map(|p| AppSidebarProject {
                id: format!("p{p}").into(),
                path: format!("~/code/app{p}").into(),
                conversations: (0..SESSIONS)
                    .map(|s| AppConversation {
                        id: format!("s{p}-{s}").into(),
                        title: format!("Session {p}-{s}").into(),
                        status: status_of(s),
                        time: Some("2h".into()),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .into(),
    ));
    let current = signal(None::<AppCurrent>);
    let next = signal(SESSIONS);
    let idle = signal(0usize);
    // The app's new list for a change: a copy of the one it gave, changed.
    let edit = move |f: &dyn Fn(&mut Vec<AppSidebarProject>)| {
        let mut v: Vec<AppSidebarProject> =
            projects.with_untracked(|p| p.as_deref().map(<[_]>::to_vec).unwrap_or_default());
        f(&mut v);
        projects.set(Some(v.into()));
    };
    let button = |id: &str, press: Box<dyn Fn()>| {
        nsh_base::button()
            .test_id(id)
            .on_press(press)
            .child(SharedString::from(id.to_string()))
    };
    view()
        .size_full()
        .child(button(
            "change",
            Box::new(move || {
                // Error, and back (one session's status each press).
                edit(&|v| {
                    let c = &mut v[0].conversations[1];
                    c.status = if c.status == Some(Status::Error) {
                        status_of(1)
                    } else {
                        Some(Status::Error)
                    };
                });
            }),
        ))
        .child(button(
            "add",
            Box::new(move || {
                let n = next.get_untracked();
                next.set(n + 1);
                edit(&|v| {
                    v[0].conversations.insert(
                        0,
                        AppConversation {
                            id: format!("added{n}").into(),
                            title: format!("Added {n}").into(),
                            status: Some(Status::Running),
                            ..Default::default()
                        },
                    )
                });
            }),
        ))
        .child(button(
            "rename",
            Box::new(move || {
                edit(&|v| v[0].name = Some("Renamed".into()));
            }),
        ))
        .child(button(
            "select",
            Box::new(move || {
                current.set(Some(AppCurrent {
                    conversation: Some("s0-2".into()),
                    ..Default::default()
                }))
            }),
        ))
        .child(button(
            "idle",
            Box::new(move || {
                // A press that changes nothing shown: the frame's own cost.
                idle.set(idle.get_untracked() + 1);
            }),
        ))
        .child(list(projects, current))
}

/// The registered AgentAppSidebar of them, a tree, every project open.
fn sidebar_of(shown: f64) -> impl IntoElement {
    vec_page(move |projects, current| {
        agentui::ui::sidebar_provider()
            .flex_1()
            .child(
                components::agent_app_sidebar()
                    .layout(AgentAppSidebarLayout::Tree)
                    .shown(shown)
                    .projects(projects)
                    .current(move || current.get()),
            )
            .into_element()
    })
}

/// A row of the floor's flat list: a project's name, or a session's title,
/// status and whether it is the current one.
#[derive(Clone, PartialEq)]
enum FloorRow {
    Project {
        id: SharedString,
        name: SharedString,
    },
    Session {
        id: SharedString,
        title: SharedString,
        status: Option<Status>,
        current: bool,
    },
}

impl FloorRow {
    fn key(&self) -> SharedString {
        match self {
            FloorRow::Project { id, .. } | FloorRow::Session { id, .. } => id.clone(),
        }
    }
}

/// A cell of the floor: the row at its place (a memo, so a change of the
/// list touches only the cells whose row changed), its name or title and a
/// status dot, 32pt high as the sidebar's rows.
fn floor_cell(rows: Memo<Vec<FloorRow>>, at: Position) -> AnyElement {
    let row = computed(move || rows.with(|r| r.get(at.index()).cloned()));
    let status = computed(move || {
        row.with(|r| match r {
            Some(FloorRow::Session { status, .. }) => *status,
            _ => None,
        })
    });
    let current =
        computed(move || row.with(|r| matches!(r, Some(FloorRow::Session { current: true, .. }))));
    view()
        .flex_row()
        .items_center()
        .h(px(32.0))
        .px_2()
        .style_with(move |s| {
            if current.get() {
                s.bg(color::muted())
            } else {
                s
            }
        })
        .child(
            text(move || {
                row.with(|r| match r {
                    Some(FloorRow::Project { name, .. }) => name.clone(),
                    Some(FloorRow::Session { title, .. }) => title.clone(),
                    None => SharedString::default(),
                })
            })
            .flex_1(),
        )
        .child(
            view()
                .size_4()
                .items_center()
                .justify_center()
                .role(AccessibilityRole::Image)
                .optional_label(move || status.get().map(|s| SharedString::from(format!("{s:?}"))))
                .child(view().style_with(move |st| {
                    match status.get() {
                        None => st,
                        Some(Status::Waiting) => st
                            .size_2p5()
                            .rounded_full()
                            .border(px(2.0))
                            .border_color(color::foreground()),
                        Some(Status::Error) => {
                            st.size_2().rotate(deg(45.0)).bg(color::foreground())
                        }
                        Some(_) => st.size_2().rounded_full().bg(color::muted_foreground()),
                    }
                })),
        )
        .into_element()
}

/// The like-for-like floor of the registered sidebar: a plain nsh
/// `virtual_list` keyed by id, its rows one O(n) memo of the app's Vec (a
/// project's name, then its sessions), only the visible cells made.
fn floor_page() -> impl IntoElement {
    vec_page(|projects, current| {
        let rows = computed(move || {
            let current = current.get().and_then(|c| c.conversation);
            projects.with(|ps| {
                let ps = ps.as_deref().unwrap_or_default();
                let mut rows = Vec::with_capacity(ps.len() * (SESSIONS + 1));
                for p in ps {
                    rows.push(FloorRow::Project {
                        id: p.id.clone(),
                        name: p.name.clone().unwrap_or_else(|| p.path.clone()),
                    });
                    for c in &p.conversations {
                        rows.push(FloorRow::Session {
                            id: c.id.clone(),
                            title: c.title.clone(),
                            status: c.status,
                            current: current.as_ref() == Some(&c.id),
                        });
                    }
                }
                rows
            })
        });
        let keys = move || rows.with(|r| r.iter().map(FloorRow::key).collect::<Vec<_>>());
        view()
            .flex_1()
            .min_h_0()
            .child(
                virtual_list(move || rows.with(Vec::len), move |at| floor_cell(rows, at))
                    .keys(keys)
                    .estimated_item_size(px(32.0))
                    .flex_1()
                    .min_h_0(),
            )
            .into_element()
    })
}

#[component]
fn VirtualFloor() -> impl IntoElement {
    floor_page()
}

#[component]
fn RealSidebar() -> impl IntoElement {
    sidebar_of(50.0)
}

#[component]
fn RealSidebarFive() -> impl IntoElement {
    sidebar_of(5.0)
}

fn desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(1280.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

/// Mount, one status, one added, a project renamed, the current session
/// switched, and a press that changes nothing shown.
fn time_real<C: Component<Props = ()>>() -> [Duration; 6] {
    let started = Instant::now();
    let mut app = desktop::<C>();
    app.wait_for("Session 0-0").expect("mounted");
    let mount = started.elapsed();
    let mut step = |id: &str, until: Option<&str>| {
        let started = Instant::now();
        app.press(&format!("id:{id}")).expect("pressed");
        match until {
            Some(t) => app.wait_for(t).expect("shown"),
            None => {
                app.settle();
            }
        }
        started.elapsed()
    };
    let change = step("change", None);
    let add = step("add", Some("Added 50"));
    let rename = step("rename", Some("Renamed"));
    let select = step("select", None);
    let idle = step("idle", None);
    [mount, change, add, rename, select, idle]
}

fn report_real<C: Component<Props = ()>>(name: &str) {
    let _ = time_real::<C>();
    let runs: Vec<_> = (0..15).map(|_| time_real::<C>()).collect();
    let best = |i: usize| runs.iter().map(|r| r[i]).min().unwrap();
    println!(
        "{PROJECTS}x{SESSIONS} {name}: mount {:?}, one status {:?}, one added {:?}, renamed {:?}, current {:?}, idle press {:?}",
        best(0),
        best(1),
        best(2),
        best(3),
        best(4),
        best(5)
    );
}

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

fn time<C: Component<Props = ()>>() -> (Duration, Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("Session 0-0").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:change").expect("pressed");
    app.settle();
    let change = started.elapsed();
    let started = Instant::now();
    app.press("id:add").expect("pressed");
    app.wait_for("Added 50").expect("added");
    (mount, change, started.elapsed())
}

fn report_of<C: Component<Props = ()>>(name: &str) {
    let _ = time::<C>();
    let runs: Vec<_> = (0..15).map(|_| time::<C>()).collect();
    let best =
        |f: fn(&(Duration, Duration, Duration)) -> Duration| runs.iter().map(f).min().unwrap();
    println!(
        "{PROJECTS}x{SESSIONS} {name}: mount {:?}, one status {:?}, one added {:?}",
        best(|r| r.0),
        best(|r| r.1),
        best(|r| r.2)
    );
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_the_shell() {
    let only = std::env::var("ROWS").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    for (name, f) in [
        ("plain session rows", report_of::<PlainSidebar> as fn(&str)),
        ("ConversationStatusMark rows", report_of::<MarkSidebar>),
        ("virtual_list floor", report_real::<VirtualFloor>),
        ("AgentAppSidebar, 50 shown", report_real::<RealSidebar>),
        ("AgentAppSidebar, 5 shown", report_real::<RealSidebarFive>),
    ] {
        if wanted(name) {
            f(name)
        }
    }
}

/// The marks mount, one changes, one is added: a check the bench runs.
#[test]
fn session_rows_mount_change_and_add() {
    let mut app = start::<MarkSidebar>();
    app.wait_for("Session 0-0").unwrap();
    let waiting = app.screen().count("label:Some(Waiting)").unwrap();
    let running = app.screen().count("label:Some(Running)").unwrap();
    assert!(waiting > 0);
    app.press("id:change").unwrap();
    app.settle();
    assert_eq!(
        app.screen().count("label:Some(Waiting)").unwrap(),
        waiting + 1
    );
    app.press("id:add").unwrap();
    app.wait_for("Added 50").unwrap();
    // The new row comes first with its mark (a row at the end may leave the screen).
    assert!(app.screen().count("label:Some(Running)").unwrap() >= running);
}

/// The registered sidebar mounts, takes a status, a session, a name and
/// the current session from new Vecs: a check the bench runs.
#[test]
fn the_registered_sidebar_follows_new_vecs() {
    let mut app = desktop::<RealSidebar>();
    app.wait_for("Session 0-0").unwrap();
    let failed = app.screen().count("label:Failed").unwrap();
    app.press("id:change").unwrap();
    app.settle();
    assert_eq!(app.screen().count("label:Failed").unwrap(), failed + 1);
    app.press("id:add").unwrap();
    app.wait_for("Added 50").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("Renamed").unwrap();
    app.press("id:select").unwrap();
    app.settle();
}

/// The floor mounts and takes the same changes: a check the bench runs.
#[test]
fn the_virtual_floor_follows_new_vecs() {
    let mut app = desktop::<VirtualFloor>();
    app.wait_for("Session 0-0").unwrap();
    let errors = app.screen().count("label:Error").unwrap();
    app.press("id:change").unwrap();
    app.settle();
    assert_eq!(app.screen().count("label:Error").unwrap(), errors + 1);
    app.press("id:add").unwrap();
    app.wait_for("Added 50").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("Renamed").unwrap();
    app.press("id:select").unwrap();
    app.settle();
}

/// Where an update of the registered sidebar goes, outside the engine: the
/// app's Vec cloned into the prop, the names memo and the rows memo.
#[test]
#[ignore = "a measurement, not a check"]
fn sidebar_update_parts() {
    use agentui::shell::sidebar_rows as model;
    let projects: Vec<AppSidebarProject> = (0..PROJECTS)
        .map(|p| AppSidebarProject {
            id: format!("p{p}").into(),
            path: format!("~/code/app{p}").into(),
            conversations: (0..SESSIONS)
                .map(|s| AppConversation {
                    id: format!("s{p}-{s}").into(),
                    title: format!("Session {p}-{s}").into(),
                    status: status_of(s),
                    time: Some("2h".into()),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
        .collect();
    let best = |f: &dyn Fn()| {
        (0..200)
            .map(|_| {
                let t = Instant::now();
                f();
                t.elapsed()
            })
            .min()
            .unwrap()
    };
    let clone = best(&|| {
        std::hint::black_box(projects.clone());
    });
    let names = best(&|| {
        std::hint::black_box(model::names(Some(&projects), None, false));
    });
    let n = model::names(Some(&projects), None, false);
    let target = agentui::components::AppTarget::default();
    let fold = |_: &str, d: bool| d;
    let input = model::Input {
        projects: Some(&projects),
        groups: None,
        conversations: None,
        conversation_count: None,
        conversations_target: &target,
        grouped: false,
        tree: true,
        shown: 50.0,
        current: None,
        projects_open: None,
        default_open: true,
        fold: &fold,
        new_conversation: false,
        addable: false,
        project_menu: false,
        conversation_menu: false,
    };
    let rows = best(&|| {
        std::hint::black_box(model::rows(&input, &n));
    });
    let r = model::rows(&input, &n);
    let keys = best(&|| {
        std::hint::black_box(r.iter().map(|x| x.key()).collect::<Vec<_>>());
    });
    let eq = best(&|| {
        std::hint::black_box(r.clone() == r);
    });
    println!(
        "clone {clone:?}, names {names:?}, rows {rows:?}, keys {keys:?}, rows clone+eq {eq:?}"
    );
}

/// The registered sidebar taking one status change after another, for a
/// profiler (`ROWS_LOOP=<n>`): no check.
#[test]
#[ignore = "a measurement, not a check"]
fn sidebar_status_loop() {
    let n: usize = std::env::var("ROWS_LOOP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut app = desktop::<RealSidebar>();
    app.wait_for("Session 0-0").unwrap();
    let id = if std::env::var("ROWS_FLOOR").is_ok() {
        "idle"
    } else {
        "change"
    };
    let started = Instant::now();
    for _ in 0..n {
        app.press(&format!("id:{id}")).unwrap();
        app.settle();
    }
    println!("{n} presses of {id}: {:?}", started.elapsed());
}
