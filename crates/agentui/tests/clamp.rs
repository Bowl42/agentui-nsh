//! Clamp from Rust, headless: cut to lines, expanded, and its sticky reading
//! bar while open and scrolled past its start.

use std::time::Duration;

use agentui::components::{self, clamp::ClampScroll};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(400.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn ExpandedMessage() -> impl IntoElement {
    scroll().test_id("viewport").h(px(400.0)).child(
        components::user_message_text()
            .test_id(Some("message".into()))
            .default_open(true)
            .text(Some("Sample line\n".repeat(60).into())),
    )
}

#[test]
fn expanded_messages_show_progress_and_collapse() {
    let mut app = start::<ExpandedMessage>();
    app.wait_for("id:message").unwrap();
    app.scroll("id:viewport", px(300.0)).unwrap();
    app.wait_for("id:message:progress").unwrap();
    app.press("role:button[Collapse]").unwrap();
    app.wait_for_gone("id:message:bar", Duration::from_secs(3))
        .unwrap();
}

#[component]
fn LongPlan() -> impl IntoElement {
    scroll().test_id("viewport").h(px(400.0)).child(
        components::plan_card()
            .title(Some("Release outline".into()))
            .lines(Some(3.0))
            .body(view().h(px(1680.0)).child(text("Update")))
            .children(SharedString::from("Update")),
    )
}

#[component]
fn LongSteer() -> impl IntoElement {
    use components::{AgentPartType, AgentTurnPart, AgentTurnStatus};
    scroll().test_id("viewport").h(px(400.0)).child(
        components::agent_turn()
            .id("turn")
            .status(AgentTurnStatus::Done)
            .parts(vec![
                AgentTurnPart {
                    id: "steer".into(),
                    kind_of: AgentPartType::Steer,
                    text: Some("Check the sample\n".repeat(60).into()),
                    ..Default::default()
                },
                AgentTurnPart {
                    id: "answer".into(),
                    kind_of: AgentPartType::Content,
                    text: Some("Checked".into()),
                    ..Default::default()
                },
            ]),
    )
}

fn read_and_collapse(mut app: Headless) {
    app.wait_for("role:button[Show all]").unwrap();
    app.press("role:button[Show all]").unwrap();
    app.wait_for("role:button[Show less]").unwrap();
    app.scroll("id:viewport", px(360.0)).unwrap();
    app.wait_for("role:button[Collapse]").unwrap();
    app.press("role:button[Collapse]").unwrap();
    app.wait_for("role:button[Show all]").unwrap();
}

#[test]
fn long_plans_collapse_from_the_reading_bar() {
    let mut app = start::<LongPlan>();
    app.wait_for("text:60 lines").unwrap();
    app.wait_for("text:1 word").unwrap();
    read_and_collapse(app);
}

#[test]
fn long_steers_collapse_from_the_reading_bar() {
    read_and_collapse(start::<LongSteer>());
}

#[component]
fn ScrolledClamp() -> impl IntoElement {
    let scroller = element_ref();
    let offset = signal(0.0f64);
    provide_context(ClampScroll {
        viewport: scroller,
        offset: computed(move || offset.get()),
    });
    let prose = (1..=60)
        .map(|i| format!("Acme line number {i} with sample words"))
        .collect::<Vec<_>>()
        .join("\n");
    scroll()
        .element_ref(&scroller)
        .test_id("vp")
        .w(px(640.0))
        .h(px(400.0))
        .on_scroll(move |e: &ScrollEvent| offset.set(e.offset.y.0 as f64))
        .child(
            view()
                .p_4()
                .gap_4()
                .child(view().h(px(120.0)).child(text("Above the clamp")))
                .child(
                    components::clamp()
                        .test_id(Some(SharedString::from("cl")))
                        .title(Some(SharedString::from("You")))
                        .text(Some(SharedString::from(prose))),
                )
                .child(view().h(px(300.0)).child(text("Below the clamp"))),
        )
}

#[test]
fn sticky_reading_bar_appears_when_open_and_scrolled_past_start() {
    let mut app = start::<ScrolledClamp>();
    app.wait_for("role:button[Show all]").unwrap();
    // Closed: no reading bar.
    assert_eq!(app.screen().count("id:cl:bar").unwrap(), 0);

    // Open, not yet scrolled past its start: still no reading bar.
    app.press("role:button[Show all]").unwrap();
    app.wait_for("role:button[Show less]").unwrap();
    assert_eq!(app.screen().count("id:cl:bar").unwrap(), 0);

    // Scroll past the clamp's start (120pt header + 16pt padding + 16pt gap = 152pt).
    app.scroll("id:vp", px(300.0)).unwrap();
    app.wait_for("id:cl:bar").unwrap();
    app.wait_for("role:button[Collapse]").unwrap();
    let s = app.screen();
    assert!(s.matches("id:cl:bar >> text:You").unwrap());
    assert!(s.matches("id:cl:progress").unwrap());
    let vp = s.layout("id:vp").unwrap().unwrap();
    let bar = s.layout("id:cl:bar").unwrap().unwrap();
    // Sticky bar sits pinned at the top of the scroll viewport, 40pt tall.
    assert!(
        (bar.bounds.origin.y.0 - vp.bounds.origin.y.0).abs() <= 2.0,
        "bar={:?}, vp={:?}, cl={:?}",
        bar.bounds,
        vp.bounds,
        s.layout("id:cl").unwrap()
    );
    assert!((bar.bounds.size.height.0 - 40.0).abs() <= 1.0);

    // Collapse closes the clamp and hides the reading bar.
    app.press("role:button[Collapse]").unwrap();
    app.wait_for_gone("id:cl:bar", Duration::from_secs(3))
        .unwrap();
    app.wait_for("role:button[Show all]").unwrap();
}

#[component]
fn CutFromTwice() -> impl IntoElement {
    let numbered = |count: usize| {
        (1..=count)
            .map(|i| format!("Line {i}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    view()
        .p_4()
        .gap_4()
        .child(
            components::clamp()
                .test_id(Some(SharedString::from("over")))
                .text(Some(SharedString::from(numbered(11)))),
        )
        .child(
            components::clamp()
                .test_id(Some(SharedString::from("twice")))
                .text(Some(SharedString::from(numbered(12)))),
        )
}

#[test]
fn cut_only_from_twice_its_lines() {
    let mut app = start::<CutFromTwice>();
    app.wait_for("id:twice >> role:button[Show all]").unwrap();
    let s = app.screen();
    // Twelve lines with lines=6: cut to 6 lines (120pt) and footer shown.
    let twice = s.layout("id:twice:content").unwrap().unwrap();
    assert!((twice.bounds.size.height.0 - 120.0).abs() <= 1.0);
    assert_eq!(s.count("id:twice >> role:button[Show all]").unwrap(), 1);
    assert!(s.matches("id:twice >> text:12 lines").unwrap());

    // Eleven lines with lines=6: shown whole (220pt) with no footer.
    let over = s.layout("id:over:content").unwrap().unwrap();
    assert!((over.bounds.size.height.0 - 220.0).abs() <= 1.0);
    assert_eq!(s.count("id:over >> role:button[Show all]").unwrap(), 0);
}

#[component]
fn MessageAndPlan() -> impl IntoElement {
    view()
        .child(
            components::user_message_text()
                .test_id(Some("short-message".into()))
                .lines(2.0)
                .text(Some("One\nTwo\nThree".into())),
        )
        .child(
            components::user_message_text()
                .test_id(Some("long-message".into()))
                .lines(2.0)
                .text(Some("One\nTwo\nThree\nFour".into())),
        )
        .child(
            view().test_id("short-plan").child(
                components::plan_card()
                    .lines(Some(2.0))
                    .body(view().h(px(84.0))),
            ),
        )
        .child(
            view().test_id("long-plan").child(
                components::plan_card()
                    .lines(Some(2.0))
                    .body(view().h(px(112.0))),
            ),
        )
}

#[test]
fn messages_and_plans_fold_only_from_twice_their_limit() {
    let root =
        nsh_testing::windowed_root::<MessageAndPlan>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(960.0));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:long-plan >> role:button[Show all]")
        .unwrap();
    let screen = app.screen();
    for kind in ["message", "plan"] {
        let button = |size: &str| format!("id:{size}-{kind} >> role:button[Show all]");
        assert_eq!(screen.count(&button("short")).unwrap(), 0);
        assert_eq!(screen.count(&button("long")).unwrap(), 1);
    }
    let height = |id: &str| screen.layout(id).unwrap().unwrap().bounds.size.height.0;
    assert_eq!(height("id:short-message:content"), 84.0);
    assert_eq!(height("id:long-message:content"), 56.0);
}

#[component]
fn CustomLabelsAndMeasure() -> impl IntoElement {
    let measured = signal(0.0f64);
    let prose = (1..=12)
        .map(|i| format!("Line {i} sample words"))
        .collect::<Vec<_>>()
        .join("\n");
    view()
        .p_4()
        .gap_2()
        .child(text(move || {
            format!("Measured {}", measured.get() as usize)
        }))
        .child(
            components::clamp()
                .test_id(Some(SharedString::from("custom")))
                .text(Some(SharedString::from(prose)))
                .inverted(true)
                .lines_label(move || {
                    Some(SharedString::from(format!(
                        "{} rows total",
                        measured.get() as usize
                    )))
                })
                .words_label(Some(SharedString::from("48 terms")))
                .on_measure(move |n: &f64| measured.set(*n)),
        )
}

#[test]
fn clamp_emits_measure_and_honors_label_overrides() {
    let mut app = start::<CustomLabelsAndMeasure>();
    app.wait_for("text:Measured 12").unwrap();
    app.wait_for("id:custom >> text:12 rows total").unwrap();
    app.wait_for("id:custom >> text:48 terms").unwrap();
}
