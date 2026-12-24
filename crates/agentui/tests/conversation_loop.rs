//! agentui's conversation loop (its agent-turn stories, the gallery's
//! `conversation-loop` page) from Rust alone, headless: type, send, stream,
//! stop (the composer's Stop), fail, retry, and one request card, in a
//! MessageScroller over a Composer.

use std::time::Duration;

use agentui::components::{
    self, AgentPartStatus, AgentPartType, AgentRequestAction, AgentRequestDecision, AgentTurnPart,
    AgentTurnStatus, ComposerStatus, ComposerSubmission, ComposerValue, MessageErrorStatus,
};
use agentui::ui::button::ButtonVariant;
use agentui::ui::message_scroller::MessageScrollerRow;
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const RESPONSE: &str = "The acme example is ready. The configuration is small, the checks passed, and the next step is your review.";

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(900.0), px(760.0));
    Headless::start(config).expect("the engine starts")
}

#[derive(Clone, PartialEq)]
struct Earlier {
    id: SharedString,
    text: SharedString,
    answer: SharedString,
    status: AgentTurnStatus,
}

fn status_word(status: AgentTurnStatus) -> &'static str {
    match status {
        AgentTurnStatus::Running => "running",
        AgentTurnStatus::Done => "done",
        AgentTurnStatus::Error => "error",
        AgentTurnStatus::Stopped => "stopped",
    }
}

#[component]
fn ConversationLoop() -> impl IntoElement {
    let status = signal(AgentTurnStatus::Running);
    let count = signal(8usize);
    let decided = signal(None::<AgentRequestDecision>);
    let draft = signal(ComposerValue::new());
    let history = signal(Vec::<Earlier>::new());
    let current = signal(SharedString::from(
        "Check the acme example and summarize the result.",
    ));
    let sequence = signal(0u32);
    // The reply streams while it runs (agentui's timer), a tick slower
    // than a headless step settles, so "running" is seen between them.
    effect(move || {
        if status.get() != AgentTurnStatus::Running {
            return;
        }
        set_interval(Duration::from_millis(150), move || {
            let next = (count.get_untracked() + 8).min(RESPONSE.len());
            count.set(next);
            if next >= RESPONSE.len() {
                status.set(AgentTurnStatus::Done);
            }
        });
    });
    let keys = computed(move || {
        let mut keys: Vec<SharedString> =
            history.with(|h| h.iter().map(|e| e.id.clone()).collect());
        keys.extend(["user", "agent", "request"].map(SharedString::from));
        keys
    });
    let send = move |submission: &ComposerSubmission| {
        let n = sequence.get_untracked() + 1;
        sequence.set(n);
        let earlier = Earlier {
            id: format!("previous-{n}").into(),
            text: current.get_untracked(),
            answer: RESPONSE[..count.get_untracked()].into(),
            status: match status.get_untracked() {
                AgentTurnStatus::Error => AgentTurnStatus::Error,
                AgentTurnStatus::Done => AgentTurnStatus::Done,
                _ => AgentTurnStatus::Stopped,
            },
        };
        history.update(|h| h.push(earlier));
        current.set(components::composer_text(&submission.value).into());
        draft.set(Vec::new());
        count.set(0);
        decided.set(None);
        status.set(AgentTurnStatus::Running);
    };
    let row = move |row: &MessageScrollerRow| -> AnyElement {
        let key = row.key.clone();
        let body: AnyElement = match key.as_ref() {
            "user" => components::user_message()
                .child(components::user_message_text().text(move || Some(current.get())))
                .into_element(),
            "agent" => view()
                .gap_3()
                .child(
                    components::agent_turn()
                        .id("loop-turn")
                        .status(move || status.get())
                        .duration(Some("5s".into()))
                        .parts(move || {
                            vec![
                                AgentTurnPart {
                                    id: "loop-check".into(),
                                    kind_of: AgentPartType::Tool,
                                    kind: Some("command".into()),
                                    command: Some("node check.js".into()),
                                    status: Some(AgentPartStatus::Done),
                                    output: Some("PASS".into()),
                                    ..Default::default()
                                },
                                AgentTurnPart {
                                    id: "loop-content".into(),
                                    kind_of: AgentPartType::Content,
                                    text: Some(RESPONSE[..count.get()].into()),
                                    ..Default::default()
                                },
                            ]
                        }),
                )
                .child(when(
                    move || status.get() == AgentTurnStatus::Error,
                    move || {
                        components::message_error()
                            .title("The connection ended")
                            .status(Some(MessageErrorStatus::Failed))
                            .retryable(true)
                            .on_retry(move || status.set(AgentTurnStatus::Running))
                    },
                ))
                .into_element(),
            "request" => components::agent_request()
                .title("Run the example?")
                .actions(vec![
                    AgentRequestAction {
                        label: "Allow once".into(),
                        ..Default::default()
                    },
                    AgentRequestAction {
                        label: "Skip".into(),
                        variant: Some(ButtonVariant::Ghost),
                        ..Default::default()
                    },
                ])
                .decision(decided)
                .on_action(move |_: &f64| {
                    decided.set(Some(AgentRequestDecision {
                        summary: "Allowed once".into(),
                        meta: None,
                    }))
                })
                .into_element(),
            _ => {
                let entry = history.with_untracked(|h| h.iter().find(|e| e.id == key).cloned());
                match entry {
                    Some(e) => view()
                        .gap_3()
                        .child(
                            components::user_message()
                                .child(components::user_message_text().text(Some(e.text))),
                        )
                        .child(
                            components::agent_turn()
                                .id(e.id.clone())
                                .status(e.status)
                                .parts(vec![AgentTurnPart {
                                    id: format!("{}:answer", e.id).into(),
                                    kind_of: AgentPartType::Content,
                                    text: Some(e.answer),
                                    ..Default::default()
                                }]),
                        )
                        .into_element(),
                    None => view().into_element(),
                }
            }
        };
        view().gap_3().p_4().child(body).into_element()
    };
    view()
        .size_full()
        .gap_3()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(
                    nsh_base::button()
                        .on_press(move || status.set(AgentTurnStatus::Error))
                        .child("Fail"),
                )
                .child(
                    nsh_base::button()
                        .on_press(move || {
                            count.set(8);
                            status.set(AgentTurnStatus::Running);
                        })
                        .child("Restart"),
                )
                .child(text(move || {
                    format!("Status: {}", status_word(status.get()))
                })),
        )
        .child(
            view().flex_1().min_h_0().child(
                agentui::ui::message_scroller()
                    .test_id(Some("loop-scroller".into()))
                    .estimated_item_size(180.0)
                    .keys(move || keys.get())
                    .render_item(row),
            ),
        )
        .child(
            components::composer()
                .value(move || Some(draft.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        draft.set(v.clone());
                    }
                })
                .status(move || {
                    if status.get() == AgentTurnStatus::Running {
                        ComposerStatus::Running
                    } else {
                        ComposerStatus::Ready
                    }
                })
                .on_stop(move || status.set(AgentTurnStatus::Stopped))
                .on_submit(send)
                .child(components::composer_attachments())
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(view().flex_1())
                        .child(components::composer_submit()),
                ),
        )
}

#[test]
fn the_loop_streams_stops_fails_retries_asks_and_sends() {
    let mut app = start::<ConversationLoop>();
    let long = Duration::from_secs(10);
    // Streams to the end.
    app.wait_until("streamed", long, |s| s.shows("Status: done"))
        .unwrap();
    app.wait_for("text:/next step is your review/").unwrap();
    // Stopped while it runs, by the composer's own Stop (beside the
    // follow-up send while the turn runs: `on_stop`).
    app.press("text:Restart").unwrap();
    app.wait_for("text:Status: running").unwrap();
    app.press("id:composer:stop").unwrap();
    app.wait_for("text:Status: stopped").unwrap();
    // Failed: the error offers a retry, which runs it again.
    app.press("text:Fail").unwrap();
    app.wait_for("text:The connection ended").unwrap();
    app.press("role:button[Retry now]").unwrap();
    app.wait_for("text:Status: running").unwrap();
    app.wait_until("streamed again", long, |s| s.shows("Status: done"))
        .unwrap();
    // The request card is answered and becomes its row.
    app.press("role:button[Allow once]").unwrap();
    app.wait_for("text:Allowed once").unwrap();
    // Typing and sending: the turn goes to the history, the new one runs.
    app.type_text("id:composer:editor", "Check the logs")
        .unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Status: running").unwrap();
    app.wait_for("text:Check the logs").unwrap();
    app.wait_for("text:Check the acme example and summarize the result.")
        .unwrap();
    app.wait_until("the reply streams", long, |s| s.shows("Status: done"))
        .unwrap();
}
