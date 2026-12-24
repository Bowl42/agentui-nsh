//! Conversation components from Rust, headless: MessageError (slots & label
//! overrides), ToolCallData (slots, field labels & raw switching), UserMessage
//! (from_icon, MessageMention detail_slot, MessageLink icon & element children),
//! PlanCard, UsageSummary, and SelectionActions.

use agentui::components::{
    self, MessageErrorRetry, MessageErrorStatus, PlanCardStatus, ToolCallFieldLabels, UsageAmount,
    UsageCompleteness, UsageSummaryRow, UserMessageFrom,
};
use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(900.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn ErrorAndToolData() -> impl IntoElement {
    let retries = signal(0usize);
    let measured_prompt = signal(0.0f64);
    let long_prompt = (1..=14)
        .map(|i| format!("Prompt line {i} for acme."))
        .collect::<Vec<_>>()
        .join("\n");
    let payload = format!(
        r#"{{"prompt":"{}","timeout":120,"empty":""}}"#,
        long_prompt.replace('\n', "\\n")
    );
    view()
        .w(px(640.0))
        .p_4()
        .gap_4()
        .child(
            components::message_error()
                .test_id(Some("err".into()))
                .status(Some(MessageErrorStatus::Exhausted))
                .title_slot(text("Custom error heading"))
                .description_slot(text("Custom error details"))
                .retry(Some(MessageErrorRetry {
                    attempts: Some(3.0),
                    ..Default::default()
                }))
                .exhausted_label(Some("Stopped after 3 tries".into()))
                .retryable(true)
                .on_retry(move || retries.update(|n| *n += 1)),
        )
        .child(text(move || format!("Retries: {}", retries.get())))
        .child(
            components::tool_call_data()
                .test_id(Some("tool".into()))
                .value(payload)
                .title_slot(text("Custom Input Title"))
                .note_slot(text("Custom Note Footer"))
                .field_labels(move || {
                    vec![ToolCallFieldLabels {
                        key: "prompt".into(),
                        lines_label: Some(format!("{} rows total", measured_prompt.get()).into()),
                        words_label: Some("70 tokens".into()),
                    }]
                })
                .on_field_measure(move |e: &components::ToolCallDataEvent| {
                    if let components::ToolCallDataEvent::FieldMeasure(k, n) = e
                        && k == "prompt"
                    {
                        measured_prompt.set(*n);
                    }
                }),
        )
}

#[test]
fn message_error_and_tool_call_data_support_slots_and_label_overrides() {
    let mut app = start::<ErrorAndToolData>();
    app.wait_for("text:Custom error heading").unwrap();
    app.wait_for("text:Custom error details").unwrap();
    app.wait_for("text:Stopped after 3 tries").unwrap();
    assert_eq!(app.screen().count("id:err:words").unwrap(), 1);
    app.press("role:button[Retry now]").unwrap();
    app.wait_for("text:Retries: 1").unwrap();

    app.wait_for("text:Custom Input Title").unwrap();
    app.wait_for("text:Custom Note Footer").unwrap();
    app.wait_for("text:14 rows total").unwrap();
    app.wait_for("text:70 tokens").unwrap();
    app.press("role:button[Raw JSON]").unwrap();
    assert_eq!(app.screen().count("id:tool:fields").unwrap(), 0);
}

#[component]
fn UserPartsPlanUsageSelection() -> impl IntoElement {
    let plan_status = signal(PlanCardStatus::Proposed);
    let link_clicks = signal(0usize);
    let mention_clicks = signal(0usize);
    view()
        .w(px(640.0))
        .p_4()
        .gap_4()
        .child(
            components::user_message()
                .from(Some(UserMessageFrom {
                    label: "Helper".into(),
                    summary: "Check acme".into(),
                    icon: None,
                }))
                .from_icon(text("★"))
                .default_open(true)
                .child(
                    components::user_message_text().block(true).child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                components::message_mention()
                                    .pressable(true)
                                    .detail_slot(text("3 items"))
                                    .on_press(move || mention_clicks.update(|n| *n += 1))
                                    .child(components::message_mention_label().child("config.ts")),
                            )
                            .child(
                                components::message_link()
                                    .href(Some("https://example.com/docs".into()))
                                    .icon(text("↗"))
                                    .on_press(move || link_clicks.update(|n| *n += 1))
                                    .child(text("Example docs")),
                            ),
                    ),
                ),
        )
        .child(text(move || {
            format!("Clicks: {}/{}", mention_clicks.get(), link_clicks.get())
        }))
        .child(
            components::plan_card()
                .title(Some("Release plan".into()))
                .children("- Step 1\n- Step 2")
                .status(plan_status)
                .has_accept(true)
                .has_revise(true)
                .on_accept(move || plan_status.set(PlanCardStatus::Accepted)),
        )
        .child(
            components::usage_summary()
                .totals(vec![UsageAmount {
                    value: Some("$1.20".into()),
                    unit: "USD".into(),
                    completeness: Some(UsageCompleteness::Complete),
                }])
                .child(components::usage_summary_rows().rows(vec![UsageSummaryRow {
                    label: "Input".into(),
                    value: Some("$0.40".into()),
                    unit: "USD".into(),
                    ..Default::default()
                }])),
        )
        .child(
            components::selection_actions()
                .content(text("Selectable acme reply text"))
                .child(components::selection_quote()),
        )
}

#[test]
fn user_message_slots_plan_card_usage_summary_and_selection_actions_work() {
    let mut app = start::<UserPartsPlanUsageSelection>();
    app.wait_for("text:★").unwrap();
    app.wait_for("text:config.ts").unwrap();
    app.wait_for("text:3 items").unwrap();
    app.wait_for("text:↗").unwrap();
    app.wait_for("text:Example docs").unwrap();
    app.press("text:config.ts").unwrap();
    app.press("text:Example docs").unwrap();
    app.wait_for("text:Clicks: 1/1").unwrap();

    // PlanCard accepts and collapses into its decided row.
    app.wait_for("text:Release plan").unwrap();
    app.press("role:button[Implement]").unwrap();
    app.wait_for("text:Implemented").unwrap();

    // UsageSummary opens its breakdown rows on press.
    app.wait_for("text:$1.20").unwrap();
    app.press("text:$1.20").unwrap();
    app.wait_for("text:$0.40").unwrap();

    // SelectionActions renders its selectable content cleanly.
    app.wait_for("text:Selectable acme reply text").unwrap();
}

#[component]
fn RichTodo() -> impl IntoElement {
    components::todo_list()
        .items(vec![components::TodoItem {
            id: "guide".into(),
            title: "Read guide".into(),
            status: components::TodoStatus::Pending,
        }])
        .render_title(|_: &components::TodoItem| text("Open guide").underline())
}

#[test]
fn todo_renders_the_custom_title() {
    let mut app = start::<RichTodo>();
    app.wait_for("text:Open guide").unwrap();
}

#[component]
fn RichSources() -> impl IntoElement {
    components::agent_turn_sources()
        .sources(vec![
            components::AgentTurnSource {
                href: "https://example.com/guide".into(),
                custom_title: Some(false),
                custom_icon: Some(false),
                ..Default::default()
            },
            components::AgentTurnSource {
                href: "https://example.com/guide".into(),
                ..Default::default()
            },
        ])
        .render_title(|_: &components::AgentTurnSource| text("Guide").underline())
        .render_icon(|_: &components::AgentTurnSource| text("G"))
}

#[test]
fn sources_render_custom_titles_and_icons() {
    let mut app = start::<RichSources>();
    app.wait_for("role:link[example.com]").unwrap();
    app.wait_for("role:link[Guide] >> text:G").unwrap();
}

#[component]
fn TraceIcons() -> impl IntoElement {
    ui::trace_line()
        .status(Some(ui::TraceLineStatus::Pending))
        .child(ui::trace_icon().test_id("before"))
        .child(ui::trace_title().test_id("title").child("Read guide"))
        .child(ui::trace_icon().test_id("after"))
}

#[test]
fn only_the_icon_after_a_trace_title_has_a_reduced_gap() {
    let mut app = start::<TraceIcons>();
    app.wait_for("id:after").unwrap();
    let bounds = |query: &str| app.screen().layout(query).unwrap().unwrap().bounds;
    let title = bounds("id:title");
    assert_eq!(
        app.screen()
            .view_style("id:before")
            .unwrap()
            .unwrap()
            .opacity,
        0.6
    );
    assert_eq!(title.origin.x.0 - bounds("id:before").origin.x.0, 24.0);
    assert_eq!(
        bounds("id:after").origin.x.0 - title.origin.x.0 - title.size.width.0,
        4.0
    );
}

#[component]
fn Parts() -> impl IntoElement {
    view()
        .w(px(300.0))
        .child(
            ui::message().align(ui::MessageAlign::End).child(
                ui::message_content()
                    .child(ui::message_header().test_id("part").size_8())
                    .child(view().test_id("plain").size_8()),
            ),
        )
        .child(
            ui::bubble_reactions()
                .test_id("reactions")
                .child(ui::button().test_id("reaction").child("Like")),
        )
}

#[test]
fn end_alignment_and_interactive_reaction_insets() {
    let mut app = start::<Parts>();
    app.wait_for("id:reaction").unwrap();
    let left = |query: &str| {
        app.screen()
            .layout(query)
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .x
            .0
    };
    assert_eq!(left("id:part"), 268.0);
    assert_eq!(left("id:plain"), 0.0);
    assert_eq!(left("id:reaction"), left("id:reactions"));
}
