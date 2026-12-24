//! Pure-Rust agent chat example built on the root `agentui-nsh` package, with no
//! TSX and no JavaScript runtime: shell, conversation, and composer.

use agentui::components::{
    self, AgentAppSidebarLayout, AgentPartStatus, AgentPartType, AgentTurnPart, AgentTurnStatus,
    AppConversation, AppCurrent, AppProject, AppSidebarProject, AppTarget, ComposerPart,
    ComposerSubmission, ComposerValue, ConversationStatus, SidebarAt,
};
use agentui::ui::{self, IconName, TextSize, TextTone, TextWeight};
use nsh_core::prelude::*;

/// Exports [`App`] as the Rust root for `nsh run`, `nsh test`, and `nsh package`.
#[native_module("chat-rs")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, PartialEq)]
struct ThreadMessage {
    id: SharedString,
    from_user: bool,
    body: SharedString,
    tool_summary: Option<SharedString>,
}

fn plain_text(value: &[ComposerPart]) -> String {
    value
        .iter()
        .filter_map(|p| p.text.as_deref())
        .collect::<Vec<_>>()
        .join("")
        .trim()
        .to_owned()
}

fn initial_projects() -> Vec<AppSidebarProject> {
    vec![AppSidebarProject {
        id: "acme".into(),
        path: "~/code/app".into(),
        name: Some("acme".into()),
        conversations: vec![
            AppConversation {
                id: "audit".into(),
                title: "Audit build script".into(),
                status: Some(ConversationStatus::Running),
                icon: Some(IconName::BubbleChat),
                time: Some("now".into()),
                ..Default::default()
            },
            AppConversation {
                id: "release".into(),
                title: "Draft release notes".into(),
                icon: Some(IconName::BubbleChat),
                time: Some("2h".into()),
                ..Default::default()
            },
        ],
        ..Default::default()
    }]
}

fn initial_messages(thread: &str) -> Vec<ThreadMessage> {
    if thread == "release" {
        vec![
            ThreadMessage {
                id: "r1".into(),
                from_user: true,
                body: "Summarize the changes in acme v0.2 for sam.".into(),
                tool_summary: None,
            },
            ThreadMessage {
                id: "r2".into(),
                from_user: false,
                body: "## Acme v0.2\n\n- Switched the shell and conversation to native Rust.\n- Added keyboard navigation to the sidebar and composer.".into(),
                tool_summary: Some("Read CHANGELOG.md".into()),
            },
        ]
    } else {
        vec![
            ThreadMessage {
                id: "a1".into(),
                from_user: true,
                body: "Check why linux-box builds take twice as long as local runs.".into(),
                tool_summary: None,
            },
            ThreadMessage {
                id: "a2".into(),
                from_user: false,
                body: "The CI script cleared the Cargo cache before running `cargo check`.\n\nKeep the shared cache mounted and set `CARGO_INCREMENTAL=0` for clean builds.".into(),
                tool_summary: Some("Read scripts/build.sh".into()),
            },
        ]
    }
}

/// Minimal pure-Rust agent chat screen: sidebar shell, scrolling conversation,
/// and interactive composer.
#[component]
pub fn App() -> impl IntoElement {
    let current = signal(AppCurrent {
        conversation: Some("audit".into()),
        ..Default::default()
    });
    let audit_messages = signal(initial_messages("audit"));
    let release_messages = signal(initial_messages("release"));
    let draft = signal(ComposerValue::new());
    let next_id = signal(10_u32);

    let active_messages = computed(move || {
        if current.get().conversation.as_deref() == Some("release") {
            release_messages.get()
        } else {
            audit_messages.get()
        }
    });

    let active_title = computed(move || {
        if current.get().conversation.as_deref() == Some("release") {
            SharedString::from("Draft release notes")
        } else {
            SharedString::from("Audit build script")
        }
    });

    let send = move |submission: &ComposerSubmission| {
        let prompt = plain_text(&submission.value);
        if prompt.is_empty() {
            return;
        }
        let n = next_id.get_untracked();
        next_id.set(n + 2);
        let user_msg = ThreadMessage {
            id: SharedString::from(format!("u-{n}")),
            from_user: true,
            body: SharedString::from(prompt.clone()),
            tool_summary: None,
        };
        let reply_msg = ThreadMessage {
            id: SharedString::from(format!("a-{}", n + 1)),
            from_user: false,
            body: SharedString::from(format!(
                "Noted on `~/code/app`: **{prompt}**.\n\nNo issues found in the local check."
            )),
            tool_summary: Some("Checked ~/code/app".into()),
        };
        let target = if current.get_untracked().conversation.as_deref() == Some("release") {
            release_messages
        } else {
            audit_messages
        };
        target.update(|list| {
            list.push(user_msg);
            list.push(reply_msg);
        });
        draft.set(Vec::new());
    };

    nsh_core::element::desktop::window()
        .id("main")
        .title("Acme Chat")
        .default_size(Size::new(px(1080.0), px(720.0)))
        .content(move || {
            view().size_full().child(
                components::agent_app()
                    .sidebar(move |_: &SidebarAt| {
                        components::agent_app_sidebar()
                            .layout(AgentAppSidebarLayout::Tree)
                            .header(
                                ui::text()
                                    .size(TextSize::Sm)
                                    .weight(TextWeight::Medium)
                                    .child("acme"),
                            )
                            .projects(Some(initial_projects().into()))
                            .current(move || Some(current.get()))
                            .on_select(move |picked: &AppTarget| {
                                if picked.conversation.is_some() {
                                    current.set(AppCurrent {
                                        conversation: picked.conversation.clone(),
                                        project: picked.project.clone(),
                                        ..Default::default()
                                    });
                                }
                            })
                            .footer(
                                ui::text()
                                    .size(TextSize::Xs)
                                    .tone(TextTone::Muted)
                                    .child("sam · example.com"),
                            )
                    })
                    .child(
                        components::agent_app_header()
                            .project(Some(AppProject {
                                id: "acme".into(),
                                path: "~/code/app".into(),
                                name: Some("acme".into()),
                                ..Default::default()
                            }))
                            .title(move || Some(active_title.get())),
                    )
                    .child(
                        view().flex_1().min_h_0().child(
                            ui::message_scroller()
                                .test_id(Some("conversation".into()))
                                .keys(move || {
                                    active_messages
                                        .get()
                                        .into_iter()
                                        .map(|m| m.id)
                                        .collect::<Vec<_>>()
                                })
                                .render_item(move |row: &ui::MessageScrollerRow| {
                                    let key = row.key.clone();
                                    let msg = active_messages
                                        .get_untracked()
                                        .into_iter()
                                        .find(|m| m.id == key);
                                    let inner: AnyElement = match msg {
                                        Some(m) if m.from_user => components::user_message()
                                            .child(
                                                components::user_message_text().text(Some(m.body)),
                                            )
                                            .into_element(),
                                        Some(m) => {
                                            let mut parts = Vec::new();
                                            if let Some(summary) = m.tool_summary {
                                                parts.push(AgentTurnPart {
                                                    id: SharedString::from(format!(
                                                        "{}-tool",
                                                        m.id
                                                    )),
                                                    kind_of: AgentPartType::Tool,
                                                    status: Some(AgentPartStatus::Done),
                                                    kind: Some("read".into()),
                                                    path: Some(summary),
                                                    ..Default::default()
                                                });
                                            }
                                            parts.push(AgentTurnPart {
                                                id: SharedString::from(format!("{}-answer", m.id)),
                                                kind_of: AgentPartType::Content,
                                                text: Some(m.body),
                                                ..Default::default()
                                            });
                                            components::agent_turn()
                                                .id(m.id)
                                                .status(AgentTurnStatus::Done)
                                                .duration(Some("2s".into()))
                                                .parts(parts)
                                                .into_element()
                                        }
                                        None => view().into_element(),
                                    };
                                    view()
                                        .w_full()
                                        .max_w(px(720.0))
                                        .mx(Length::Auto)
                                        .px_6()
                                        .py_3()
                                        .child(inner)
                                }),
                        ),
                    )
                    .child(
                        components::agent_app_dock().child(
                            components::composer()
                                .test_id("chat-composer")
                                .value(move || Some(draft.get()))
                                .on_value_change(move |e: &components::ComposerEvent| {
                                    if let components::ComposerEvent::ValueChange(v, _) = e {
                                        draft.set(v.clone());
                                    }
                                })
                                .on_submit(send)
                                .child(components::composer_attachments())
                                .child(
                                    components::composer_editor()
                                        .placeholder(Some("Ask about ~/code/app".into())),
                                )
                                .child(
                                    components::composer_toolbar()
                                        .child(view().flex_1())
                                        .child(components::composer_submit()),
                                ),
                        ),
                    ),
            )
        })
}
