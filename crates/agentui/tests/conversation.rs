//! The turn's family from Rust, headless: what each
//! shows and does as agentui's does.

use agentui::components::{self, TodoItem, TodoStatus};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

/// On a desktop (agentui's wide layout).
fn start_desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::element::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

fn todo(id: &'static str, title: &'static str, status: TodoStatus) -> TodoItem {
    TodoItem {
        id: id.into(),
        title: title.into(),
        status,
    }
}

#[component]
fn Plan() -> impl IntoElement {
    let items = signal(vec![
        todo("a", "Read the config", TodoStatus::Done),
        todo("b", "Build acme", TodoStatus::Running),
        todo("c", "Run the tests", TodoStatus::Pending),
    ]);
    view()
        .w(px(360.0))
        .p_4()
        .child(
            nsh_base::button()
                .test_id("finish")
                .on_press(move || {
                    items.update(|v| {
                        for i in v.iter_mut() {
                            i.status = TodoStatus::Done;
                        }
                    })
                })
                .child("Finish"),
        )
        .child(components::todo_list().items(items))
}

#[test]
fn a_plan_counts_what_is_done() {
    let mut app = start::<Plan>();
    app.wait_for("text:Plan").unwrap();
    app.wait_for("text:1 of 3").unwrap();
    app.wait_for("label:Done: Read the config").unwrap();
    app.wait_for("label:In progress: Build acme").unwrap();
    app.wait_for("label:To do: Run the tests").unwrap();
    let s = app.screen();
    let done = s.span_style("text:Read the config").unwrap();
    let running = s.span_style("text:Build acme").unwrap();
    assert_eq!(running.font_weight, 500);
    assert_ne!(done.color, running.color);
    app.press("id:finish").unwrap();
    app.wait_for("text:3 of 3").unwrap();
}

#[component]
fn Readout() -> impl IntoElement {
    view().w(px(360.0)).p_4().child(
        components::code_readout()
            .value("ABCD1234")
            .label(Some("Your code".into())),
    )
}

#[test]
fn a_code_reads_out_in_groups() {
    let mut app = start::<Readout>();
    app.wait_for("text:ABCD").unwrap();
    app.wait_for("text:1234").unwrap();
    app.wait_for("label:Your code: A B C D 1 2 3 4").unwrap();
    let s = app.screen();
    let a = s.layout("text:ABCD").unwrap().unwrap().bounds;
    let b = s.layout("text:1234").unwrap().unwrap().bounds;
    // Apart by agentui's `me-3`, on one 40-point line.
    assert_eq!((b.origin.x - (a.origin.x + a.size.width)).0, 12.0);
    assert_eq!(a.size.height.0, 40.0);
}

#[component]
fn Failed() -> impl IntoElement {
    let retried = signal(0);
    view()
        .w(px(360.0))
        .p_4()
        .gap_2()
        .child(
            components::message_error()
                .title("Rate limited")
                .retryable(true)
                .on_retry(move || retried.update(|n| *n += 1)),
        )
        .child(text(move || format!("Retried {}", retried.get())))
        .child(
            components::message_error()
                .title("The connection dropped")
                .status(Some(components::MessageErrorStatus::Exhausted))
                .retry(Some(components::MessageErrorRetry {
                    attempts: Some(5.0),
                    ..Default::default()
                })),
        )
        .child(
            components::message_error().title("Waiting").retry(Some(
                components::MessageErrorRetry {
                    at: Some(
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs_f64()
                            * 1000.0
                            + 8000.0,
                    ),
                    attempt: Some(2.0),
                    attempts: Some(5.0),
                },
            )),
        )
}

#[test]
fn a_failed_turn_says_why_and_retries() {
    let mut app = start::<Failed>();
    app.wait_for("text:Rate limited").unwrap();
    app.press("role:button[Retry now]").unwrap();
    app.wait_for("text:Retried 1").unwrap();
    app.wait_for("text:Gave up after 5 attempts").unwrap();
    app.wait_for("text:/^Retrying in [78]s · attempt 2 of 5$/")
        .unwrap();
    app.wait_for("label:Retrying… · attempt 2 of 5").unwrap();
}

#[component]
fn Events() -> impl IntoElement {
    use components::{AgentEventKind, AgentEventStatus};
    view()
        .w(px(360.0))
        .p_4()
        .gap_2()
        .child(
            components::agent_event()
                .kind(Some(AgentEventKind::Monitor))
                .title("deploy finished")
                .time(Some("14:32".into())),
        )
        .child(
            components::agent_event()
                .kind(Some(AgentEventKind::Task))
                .title("tests ran")
                .status(AgentEventStatus::Failed)
                .meta(Some("12 tool uses".into()))
                .child(text("Two tests failed in acme.")),
        )
}

#[test]
fn an_event_is_a_pill_that_opens_to_its_details() {
    let mut app = start_desktop::<Events>();
    app.wait_for("text:Monitor").unwrap();
    app.wait_for("text:14:32").unwrap();
    app.wait_for("text:Background task").unwrap();
    app.wait_for("text:Failed").unwrap();
    let pill = app
        .screen()
        .layout("text:deploy finished")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(pill.size.height.0 <= 28.0);
    assert!(!app.screen().shows("Two tests failed in acme."));
    app.press("role:button").unwrap();
    app.wait_for("text:Two tests failed in acme.").unwrap();
    app.wait_for("text:12 tool uses").unwrap();
}

#[component]
fn Earlier() -> impl IntoElement {
    use agentui::conversation::scroller::{MessageScrollerHandle, message_scroller};
    let rows = signal((0..60i64).collect::<Vec<_>>());
    let loaded = signal(0);
    let handle = MessageScrollerHandle::new();
    view()
        .w(px(360.0))
        .h(px(400.0))
        .child(
            nsh_base::button()
                .test_id("start")
                .on_press(move || handle.scroll_to_start(false))
                .child("Start"),
        )
        .child(text(move || format!("Loaded {}", loaded.get())))
        .child(
            view()
                .flex_1()
                .min_h_0()
                .child(message_scroller(
                    handle,
                    move || rows.with(Vec::len),
                    move || rows.get(),
                    move |at: Position| {
                        text(move || {
                            format!(
                                "Row {}",
                                rows.with(|r| r.get(at.index()).copied().unwrap_or(0))
                            )
                        })
                        .h(px(40.0))
                    },
                ))
                .child(
                    agentui::components::message_scroller_load_earlier()
                        .at_start(move || handle.is_at_start())
                        .on_press(move || {
                            loaded.update(|n| *n += 1);
                            rows.update(|r| {
                                let first = r[0];
                                r.splice(0..0, first - 10..first);
                            });
                        }),
                ),
        )
}

#[test]
fn earlier_messages_load_from_the_start() {
    let mut app = start::<Earlier>();
    app.wait_for("text:Row 59").unwrap();
    // At the end, the button is away: not a target.
    app.wait_until("away", std::time::Duration::from_secs(5), |s| {
        !s.enabled("role:button[Load earlier messages]")
            .unwrap_or(true)
    })
    .unwrap();
    app.press("id:start").unwrap();
    app.wait_for("text:Row 0").unwrap();
    app.wait_until("enabled", std::time::Duration::from_secs(5), |s| {
        s.enabled("role:button[Load earlier messages]")
            .unwrap_or(false)
    })
    .unwrap();
    app.press("role:button[Load earlier messages]").unwrap();
    app.wait_for("text:Loaded 1").unwrap();
    app.wait_for("text:Row -10").unwrap();
}

fn call(
    id: &'static str,
    kind: &'static str,
    status: components::AgentPartStatus,
) -> components::AgentTurnPart {
    components::AgentTurnPart {
        id: id.into(),
        kind: Some(kind.into()),
        status: Some(status),
        ..Default::default()
    }
}

#[component]
fn Turn() -> impl IntoElement {
    use components::{AgentPartStatus, AgentPartType, AgentTurnPart, AgentTurnStatus};
    let status = signal(AgentTurnStatus::Running);
    let answer = signal(String::from("Done"));
    let parts = move || {
        let mut read = call("read", "read", AgentPartStatus::Done);
        read.path = Some("src/app.ts".into());
        let mut edit = call("edit", "edit", AgentPartStatus::Done);
        edit.path = Some("src/app.ts".into());
        let mut check = call("check", "command", AgentPartStatus::Error);
        check.command = Some("acme check".into());
        check.exit_code = Some(1.0);
        check.output = Some("1\n2\n3\n4\n5\n6".into());
        vec![
            read,
            edit,
            check,
            AgentTurnPart {
                id: "answer".into(),
                kind_of: AgentPartType::Content,
                text: Some(answer.get().into()),
                ..Default::default()
            },
        ]
    };
    view()
        .w(px(600.0))
        .p_4()
        .gap_2()
        .child(
            components::agent_turn()
                .id("turn")
                .status(move || status.get())
                .duration(Some("12s".into()))
                .parts(parts),
        )
        .child(
            nsh_base::button()
                .on_press(move || status.set(AgentTurnStatus::Done))
                .child(text("Finish")),
        )
        .child(
            nsh_base::button()
                .on_press(move || answer.update(|a| a.push_str(" now")))
                .child(text("Stream")),
        )
}

#[test]
fn a_turn_folds_its_work_once_answered_and_keeps_its_failure() {
    let mut app = start_desktop::<Turn>();
    app.wait_for("text:Working").unwrap();
    // The run's line counts what its calls did, its failure after it.
    app.wait_for("text:Explored 1 file, edited 1, ran a command · 1 failed")
        .unwrap();
    app.press("text:Finish").unwrap();
    app.wait_for("text:Worked for 12s").unwrap();
    // Folded: the failed call stays in sight, its exit at its end.
    app.wait_for("text:Ran acme check").unwrap();
    // Its exit at its line's end (inside the button, whose name the screen lists).
    let shown = |app: &Headless, t: &str| {
        app.screen()
            .layout_nodes()
            .iter()
            .any(|n| n.text.as_ref().is_some_and(|x| x.text.text == t))
    };
    assert!(shown(&app, "Exit 1"));
    app.press("id:check").unwrap();
    app.wait_for("text:Show 2 earlier lines").unwrap();
    app.press("text:Stream").unwrap();
    app.wait_for("text:Done now").unwrap();
}

#[component]
fn NestedAttempts() -> impl IntoElement {
    use components::{AgentPartType, AgentTurnPart, AgentTurnStatus};
    let part = |id: &'static str,
                kind_of: AgentPartType,
                attempt: Option<&'static str>,
                text: Option<&'static str>| {
        AgentTurnPart {
            id: id.into(),
            kind_of,
            attempt: attempt.map(Into::into),
            text: text.map(Into::into),
            ..Default::default()
        }
    };
    let parts = vec![
        part("first", AgentPartType::Superseded, None, None),
        part(
            "first-answer",
            AgentPartType::Content,
            Some("first"),
            Some("First try"),
        ),
        part("second", AgentPartType::Superseded, Some("first"), None),
        part(
            "second-answer",
            AgentPartType::Content,
            Some("second"),
            Some("Second try"),
        ),
        part("answer", AgentPartType::Content, None, Some("Final answer")),
    ];
    view().w(px(600.0)).p_4().child(
        components::agent_turn()
            .id("turn")
            .status(AgentTurnStatus::Done)
            .parts(parts),
    )
}

/// An attempt within an attempt opens inside it, with its own parts.
#[test]
fn an_attempt_within_an_attempt_opens_inside_it() {
    let mut app = start_desktop::<NestedAttempts>();
    app.wait_for("text:Final answer").unwrap();
    app.press("text:Worked").unwrap();
    app.press("text:Superseded attempt").unwrap();
    app.wait_for("id:first:turn >> text:First try").unwrap();
    app.press("id:first:turn >> text:Superseded attempt")
        .unwrap();
    app.wait_for("id:second:turn >> text:Second try").unwrap();
}

#[component]
fn EventWithElementSlots() -> impl IntoElement {
    let store = agentui::shell::fold::provide_fold_store(Default::default());
    let pinned = signal(false);
    use components::{AgentPartType, AgentTurnPart, AgentTurnSlot, AgentTurnStatus};
    let parts = vec![
        AgentTurnPart {
            id: "ev-inline".into(),
            kind_of: AgentPartType::Event,
            kind: Some("monitor".into()),
            slots: vec![
                "icon".into(),
                "source".into(),
                "title".into(),
                "time".into(),
                "meta".into(),
            ],
            ..Default::default()
        },
        AgentTurnPart {
            id: "ev-open".into(),
            kind_of: AgentPartType::Event,
            kind: Some("task".into()),
            slots: vec!["title".into(), "meta".into(), "details".into()],
            ..Default::default()
        },
    ];
    view()
        .w(px(600.0))
        .p_4()
        .child(text(move || {
            if pinned.get() {
                "Work pinned"
            } else {
                "Automatic work fold"
            }
        }))
        .child(text(move || {
            if store.open("ev-open:event", false) {
                "Event saved"
            } else {
                "Event closed"
            }
        }))
        .child(
            components::agent_turn()
                .id("ev-turn")
                .on_folds_change(move |folds: &Vec<components::AgentFold>| {
                    pinned.set(
                        folds
                            .iter()
                            .any(|fold| fold.key == "ev-turn:work" && fold.open),
                    );
                })
                .status(AgentTurnStatus::Running)
                .parts(parts)
                .render_slot(
                    |s: &AgentTurnSlot| match (s.part.as_ref(), s.field.as_ref()) {
                        ("ev-inline", "icon") => text("[I]").into_element(),
                        ("ev-inline", "source") => text("CI").into_element(),
                        ("ev-inline", "title") => text("Deploy acme").into_element(),
                        ("ev-inline", "time") => text("14:32").into_element(),
                        ("ev-inline", "meta") => text("3 steps").into_element(),
                        ("ev-open", "title") => text("Nightly check").into_element(),
                        ("ev-open", "meta") => text("12 tool uses").into_element(),
                        ("ev-open", "details") => text("All sample checks green").into_element(),
                        _ => view().into_element(),
                    },
                ),
        )
}

#[test]
fn a_turn_event_with_element_slots_renders_them() {
    let mut app = start_desktop::<EventWithElementSlots>();
    app.wait_for("text:[I]").unwrap();
    app.wait_for("text:CI").unwrap();
    app.wait_for("text:Deploy acme").unwrap();
    app.wait_for("text:14:32").unwrap();
    app.wait_for("text:3 steps").unwrap();
    app.wait_for("text:Nightly check").unwrap();
    app.press("id:ev-open:part >> role:button").unwrap();
    app.wait_for("text:All sample checks green").unwrap();
    app.wait_for("text:Event saved").unwrap();
    app.wait_for("text:Work pinned").unwrap();
    app.wait_for("text:12 tool uses").unwrap();
}

#[component]
fn TurnSubpartsAndTone() -> impl IntoElement {
    use agentui::func::Func;
    use components::{
        AgentLabelPair, AgentPartStatus, AgentTurnLabelOverrides, AgentTurnSlot, AgentTurnStatus,
        OutputTone,
    };
    use std::rc::Rc;

    let mut step_part = call("solo", "command", AgentPartStatus::Done);
    step_part.command = Some("acme check".into());
    step_part.output = Some("line one\ncustom alert\nline three".into());

    let mut target_part = call("targeted", "read", AgentPartStatus::Done);
    target_part.slots = vec!["title".into()];

    let long_result = (1..=14)
        .map(|i| format!("Finding {i} about the acme build pipeline"))
        .collect::<Vec<_>>()
        .join("\n");

    let link_clicks = signal(0usize);

    let ov = AgentTurnLabelOverrides {
        other_actions: vec![AgentLabelPair {
            key: "1".into(),
            value: "1 custom extra".into(),
        }],
        ..Default::default()
    };

    let tone_fn: components::OutputToneFn =
        Func(Rc::new(|line: &str, _: &components::AgentTurnPart| {
            if line.contains("custom alert") {
                OutputTone::Strong
            } else {
                OutputTone::Faint
            }
        })
            as Rc<dyn Fn(&str, &components::AgentTurnPart) -> OutputTone>);

    view()
        .w(px(640.0))
        .p_4()
        .gap_3()
        .child(
            components::agent_turn_step()
                .part(step_part)
                .output_tone(Some(tone_fn)),
        )
        .child(
            components::agent_turn_target()
                .file(true)
                .href(Some("https://example.com/app.ts".into()))
                .text(Some("app.ts".into()))
                .on_press(move || link_clicks.update(|n| *n += 1)),
        )
        .child(text(move || {
            format!("Target clicks: {}", link_clicks.get())
        }))
        .child(
            components::agent_turn()
                .id("subparts-turn")
                .status(AgentTurnStatus::Done)
                .label_overrides(Some(ov))
                .parts(vec![target_part])
                .render_slot(
                    |s: &AgentTurnSlot| match (s.part.as_ref(), s.field.as_ref()) {
                        ("targeted", "title") => components::agent_turn_target()
                            .file(true)
                            .href(Some("https://example.com/in-button.ts".into()))
                            .text(Some("in-button.ts".into()))
                            .into_element(),
                        _ => view().into_element(),
                    },
                ),
        )
        .child(
            components::agent_turn_result()
                .test_id(Some("sub-res".into()))
                .text(Some(long_result.into())),
        )
}

#[test]
fn agent_turn_step_target_result_and_output_tone_work_from_rust() {
    let mut app = start_desktop::<TurnSubpartsAndTone>();
    app.wait_for("text:Ran acme check").unwrap();
    // Standalone AgentTurnStep opens its details and classifies output lines with custom output_tone.
    app.press("id:solo").unwrap();
    app.wait_for("id:solo:output").unwrap();
    let s = app.screen();
    assert!(
        s.matches("text:line one\ncustom alert\nline three")
            .unwrap()
    );
    assert_eq!(s.span_style("text:custom alert").unwrap().font_weight, 600);
    assert_eq!(s.span_style("text:line one").unwrap().font_weight, 400);

    // Standalone AgentTurnTarget with href acts as a link.
    app.press("role:link[app.ts]").unwrap();
    app.wait_for("text:Target clicks: 1").unwrap();

    // AgentTurnTarget inside a fold button stays plain text (no nested role:link).
    app.wait_for("text:in-button.ts").unwrap();
    assert_eq!(app.screen().count("role:link[in-button.ts]").unwrap(), 0);

    // AgentTurnResult renders subtle "Result" heading and clamps long text.
    app.wait_for("id:sub-res >> text:Result").unwrap();
    app.wait_for("id:sub-res >> role:button[Show all]").unwrap();
    app.press("id:sub-res >> role:button[Show all]").unwrap();
    app.wait_for("id:sub-res >> role:button[Show less]")
        .unwrap();
}

#[component]
fn ScrollerSlotsAndButton() -> impl IntoElement {
    use agentui::conversation::scroller::{MessageScrollerButtonLabels, MessageScrollerDirection};
    use agentui::ui::message_scroller::{MessageScrollerRow, MessageScrollerState};

    let empty_mode = signal(false);
    let keys = computed(move || {
        if empty_mode.get() {
            Vec::new()
        } else {
            (0..30)
                .map(|i| SharedString::from(format!("m-{i}")))
                .collect()
        }
    });
    let scroller_state = signal(None::<MessageScrollerState>);
    let near_outside = signal(false);

    view()
        .w(px(600.0))
        .h(px(400.0))
        .child(
            agentui::ui::message_scroller_near()
                .id(Some("outside".into()))
                .on_near_change(
                    move |e: &agentui::ui::message_scroller::MessageScrollerNearEvent| {
                        let agentui::ui::message_scroller::MessageScrollerNearEvent::NearChange(
                            near,
                            _,
                        ) = e;
                        near_outside.set(*near);
                    },
                )
                .child(text(move || {
                    if near_outside.get() {
                        "Near outside: yes"
                    } else {
                        "Near outside: no"
                    }
                })),
        )
        .child(
            agentui::ui::message_scroller_button()
                .scroller(Some(4242.0))
                .state(move || scroller_state.get())
                .direction(MessageScrollerDirection::Start)
                .labels(MessageScrollerButtonLabels {
                    scroll_to_start: "Jump top".into(),
                    scroll_to_end: "Jump end".into(),
                }),
        )
        .child(
            nsh_base::button()
                .on_press(move || empty_mode.update(|e| *e = !*e))
                .child(text("Toggle empty")),
        )
        .child(
            agentui::ui::message_scroller()
                .instance(Some(4242.0))
                .keys(move || keys.get())
                .reports_position(true)
                .on_position_change(move |st: &MessageScrollerState| {
                    scroller_state.set(Some(st.clone()))
                })
                .header(text("Scroller header slot"))
                .footer(text("Scroller footer slot"))
                .empty(text("No messages yet"))
                .render_item(|row: &MessageScrollerRow| {
                    view()
                        .h(px(60.0))
                        .child(text(format!("Msg {}", row.key)))
                        .into_element()
                }),
        )
}

#[test]
fn message_scroller_slots_button_and_near_outside_work() {
    let mut app = start_desktop::<ScrollerSlotsAndButton>();
    app.wait_for("text:Near outside: yes").unwrap();
    app.wait_for("text:Scroller footer slot").unwrap();
    app.wait_for("role:button[Jump top]").unwrap();
    app.press("role:button[Jump top]").unwrap();
    app.wait_for("text:Scroller header slot").unwrap();
    app.press("text:Toggle empty").unwrap();
    app.wait_for("text:No messages yet").unwrap();
}

#[component]
fn EarlierInScroller() -> impl IntoElement {
    use agentui::ui::message_scroller::{
        MessageScrollerEdge, MessageScrollerMethods, MessageScrollerRow,
    };
    let me = component_ref::<agentui::ui::MessageScroller>();
    // Around the list alone (the button is beside it, not in it).
    let list_box = element_ref();
    let list_focused = signal(false);
    list_box.on_focus_in(move || list_focused.set(true));
    list_box.on_focus_out(move || list_focused.set(false));
    // A window key, so the focus stays where it is while it hides.
    on_key("cmd+shift+e", move |_| {
        if let Some(m) = me.api::<MessageScrollerMethods>() {
            m.scroll_to_end();
        }
    });
    let keys: Vec<SharedString> = (0..40).map(|i| format!("m-{i}").into()).collect();
    view()
        .w(px(600.0))
        .h(px(400.0))
        .child(text(move || {
            format!("List focused: {}", list_focused.get())
        }))
        .child(
            view()
                .flex_1()
                .min_h_0()
                // Named, made before the scroller it names.
                .child(agentui::components::message_scroller_load_earlier().scroller(Some(5151.0)))
                .child(
                    view().flex_1().min_h_0().element_ref(&list_box).child(
                        agentui::ui::message_scroller()
                            .component_ref(&me)
                            .instance(Some(5151.0))
                            .initial_edge(MessageScrollerEdge::Start)
                            .keys(keys)
                            .render_item(|row: &MessageScrollerRow| {
                                view()
                                    .h(px(60.0))
                                    .child(text(format!("Msg {}", row.key)))
                                    .into_element()
                            }),
                    ),
                ),
        )
}

#[test]
fn load_earlier_reads_its_scroller_and_hands_the_focus_to_the_viewport() {
    let mut app = start_desktop::<EarlierInScroller>();
    app.wait_for("text:Msg m-0").unwrap();
    // At the scroller's start without `at_start`: it shows.
    app.wait_until("shown", std::time::Duration::from_secs(5), |s| {
        s.enabled("role:button[Load earlier messages]")
            .unwrap_or(false)
    })
    .unwrap();
    // The first Tab: the button, not the list.
    app.press_key("Tab").unwrap();
    app.wait_for("text:List focused: false").unwrap();
    // Hidden by a window key, the focus not moved first.
    app.press_key("cmd+shift+e").unwrap();
    app.wait_until("away", std::time::Duration::from_secs(5), |s| {
        !s.enabled("role:button[Load earlier messages]")
            .unwrap_or(true)
    })
    .unwrap();
    // It handed the focus to the list itself.
    app.wait_for("text:List focused: true").unwrap();
}

#[component]
fn EarlierSwitching() -> impl IntoElement {
    use agentui::ui::message_scroller::{MessageScrollerEdge, MessageScrollerRow};
    let named = signal(7001.0f64);
    let second = signal(false);
    let rows = |prefix: &'static str| {
        move |row: &MessageScrollerRow| {
            view()
                .h(px(60.0))
                .child(text(format!("{prefix} {}", row.key)))
                .into_element()
        }
    };
    let keys: Vec<SharedString> = (0..30).map(|i| format!("m-{i}").into()).collect();
    let keys_b = keys.clone();
    view()
        .w(px(600.0))
        .h(px(600.0))
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    nsh_base::button()
                        .on_press(move || {
                            named.set(if named.get() == 7001.0 {
                                7002.0
                            } else {
                                7001.0
                            })
                        })
                        .child(text("Switch")),
                )
                .child(
                    nsh_base::button()
                        .on_press(move || second.update(|b| *b = !*b))
                        .child(text("Mount second")),
                ),
        )
        .child(
            view().h(px(40.0)).child(
                agentui::components::message_scroller_load_earlier()
                    .scroller(move || Some(named.get())),
            ),
        )
        // The first conversation, opened at its end.
        .child(
            view().h(px(200.0)).child(
                agentui::ui::message_scroller()
                    .instance(Some(7001.0))
                    .keys(keys)
                    .render_item(rows("First")),
            ),
        )
        // The second, opened at its start, made and dropped by the press.
        .child(when(
            move || second.get(),
            move || {
                view().h(px(200.0)).child(
                    agentui::ui::message_scroller()
                        .instance(Some(7002.0))
                        .initial_edge(MessageScrollerEdge::Start)
                        .keys(keys_b.clone())
                        .render_item(rows("Second")),
                )
            },
        ))
}

/// The scroller it names follows the prop (another conversation) and is
/// looked up again as one is made, dropped and made again under that name.
#[test]
fn load_earlier_follows_the_scroller_it_names() {
    let mut app = start_desktop::<EarlierSwitching>();
    let wait_shown = |app: &mut nsh_testing::Headless, shown: bool, what: &str| {
        app.wait_until(what, std::time::Duration::from_secs(5), |s| {
            s.enabled("role:button[Load earlier messages]") == Ok(shown)
        })
        .unwrap();
    };
    app.wait_for("text:First m-29").unwrap();
    wait_shown(&mut app, false, "the first, at its end: hidden");
    // Another conversation, not made yet: hidden still.
    app.press("text:Switch").unwrap();
    wait_shown(&mut app, false, "the second, not made: hidden");
    // Made after the button, at its start: shown.
    app.press("text:Mount second").unwrap();
    app.wait_for("text:Second m-0").unwrap();
    wait_shown(&mut app, true, "the second, at its start: shown");
    // Dropped: hidden; made again under the same name: shown.
    app.press("text:Mount second").unwrap();
    app.wait_for_gone("text:Second m-0", std::time::Duration::from_secs(5))
        .unwrap();
    wait_shown(&mut app, false, "the second, dropped: hidden");
    app.press("text:Mount second").unwrap();
    app.wait_for("text:Second m-0").unwrap();
    wait_shown(&mut app, true, "the second, made again: shown");
    // Back to the first: hidden.
    app.press("text:Switch").unwrap();
    wait_shown(&mut app, false, "back to the first: hidden");
}
