//! AgentRequest and its review from Rust, headless: what
//! each shows and does as agentui's does.

use std::time::Duration;

use agentui::components::{
    self, AgentRequestAction, AgentRequestDecision, AgentRequestReviewFact, AgentRequestReviewItem,
};
use agentui::ui::button::ButtonVariant;
use nsh_core::{Checked, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// On a desktop (agentui's fine pointer), 800pt wide.
fn start_desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(800.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

fn action(label: &'static str, variant: Option<ButtonVariant>) -> AgentRequestAction {
    AgentRequestAction {
        label: label.into(),
        variant,
        ..AgentRequestAction::default()
    }
}

#[component]
fn Approval() -> impl IntoElement {
    let decision = signal(None::<AgentRequestDecision>);
    view().w(px(640.0)).p_4().gap_4().child(
        components::agent_request()
            .test_id("approve")
            .title("Allow the sample command?")
            .description(Some("It runs acme publish.".into()))
            .actions(vec![
                action("Deny", Some(ButtonVariant::Outline)),
                action("Allow once", None),
            ])
            .decision(decision)
            .on_action(move |index: &f64| {
                let summary = if *index == 1.0 {
                    "Allowed acme publish"
                } else {
                    "Denied acme publish"
                };
                decision.set(Some(AgentRequestDecision {
                    summary: summary.into(),
                    meta: Some("Once · by you".into()),
                }));
            })
            .child(text("acme publish")),
    )
}

#[test]
fn an_action_decides_and_the_card_becomes_a_row() {
    let mut app = start_desktop::<Approval>();
    app.wait_for("role:group[Allow the sample command?]")
        .unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility_description("id:approve")
            .unwrap()
            .as_deref(),
        Some("It runs acme publish.")
    );
    app.press("role:button[Allow once]").unwrap();
    app.wait_for("label:Allowed acme publish Once · by you")
        .unwrap();
    let s = app.screen();
    assert_eq!(
        s.layout("id:approve:decision")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        28.0
    );
    assert!(!s.shows("Allow once"));
    // Opened, the card as it was, without its choices.
    app.press("id:approve:decision").unwrap();
    app.wait_for("text:acme publish").unwrap();
    assert!(app.screen().count("role:button[Deny]").unwrap() == 0);
}

#[component]
fn OneRow() -> impl IntoElement {
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .test_id("compact")
            .title("Working in another app")
            .actions(vec![action("Take over", None)]),
    )
}

#[test]
fn a_title_and_one_choice_are_one_44pt_row() {
    let mut app = start_desktop::<OneRow>();
    app.wait_for("role:button[Take over]").unwrap();
    let s = app.screen();
    let card = s.layout("id:compact").unwrap().unwrap().bounds;
    let button = s.layout("role:button[Take over]").unwrap().unwrap().bounds;
    assert_eq!(card.size.height.0, 44.0);
    assert_eq!(button.size.height.0, 28.0);
    let card_end = card.origin.x.0 + card.size.width.0;
    assert_eq!(card_end - button.origin.x.0 - button.size.width.0, 16.0);
    assert_eq!(s.count("id:compact:collapse").unwrap(), 0);
}

#[component]
fn Folding() -> impl IntoElement {
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .test_id("fold")
            .title("Allow the sample command?")
            .description(Some("Review it first.".into()))
            .actions(vec![action("Allow once", None)])
            .child(text("acme check")),
    )
}

#[test]
fn the_chevron_folds_the_card_to_its_title() {
    let mut app = start_desktop::<Folding>();
    app.wait_for("label:Collapse").unwrap();
    app.press("id:fold:collapse").unwrap();
    app.wait_for("label:Expand").unwrap();
    app.wait_until("folded", Duration::from_secs(2), |s| {
        s.layout("id:fold")
            .ok()
            .flatten()
            .is_some_and(|l| l.bounds.size.height.0 == 48.0)
    })
    .unwrap();
    // Folded, its title opens it.
    app.press("role:button[Allow the sample command?]").unwrap();
    app.wait_for("label:Collapse").unwrap();
    app.wait_for("text:acme check").unwrap();
}

fn items() -> Vec<AgentRequestReviewItem> {
    (1..=4)
        .map(|i| AgentRequestReviewItem {
            id: format!("call-{i}").into(),
            title: format!("Read step {i}").into(),
            meta: vec![AgentRequestReviewFact {
                label: Some("Source".into()),
                value: "linux-box".into(),
            }],
            disabled: Some(i == 3),
        })
        .collect()
}

#[component]
fn Review() -> impl IntoElement {
    let selected = signal(vec![
        SharedString::from("call-1"),
        SharedString::from("call-3"),
    ]);
    view().w(px(640.0)).p_4().child(
        components::agent_request()
            .title("Allow 4 tool calls?")
            .actions(vec![action("Allow", None)])
            .child(
                components::agent_request_review()
                    .test_id("list")
                    .label("Tool calls")
                    .items(items())
                    .selected(move || Some(selected.get()))
                    .on_selected_change(move |next: &Vec<SharedString>| selected.set(next.clone())),
            ),
    )
}

#[test]
fn the_review_chooses_all_but_the_disabled_and_counts() {
    let mut app = start_desktop::<Review>();
    app.wait_for("text:2 of 4 selected").unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility_state("id:list:all").unwrap().checked,
        Some(Checked::Mixed)
    );
    assert_eq!(
        s.accessibility_description("id:list:call-1")
            .unwrap()
            .as_deref(),
        Some("Source: linux-box")
    );
    app.press("id:list:all").unwrap();
    app.wait_for("text:4 of 4 selected").unwrap();
    app.press("id:list:all").unwrap();
    // The disabled item keeps its state.
    app.wait_for("text:1 of 4 selected").unwrap();
    app.press("id:list:call-2").unwrap();
    app.wait_for("text:2 of 4 selected").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("id:list:call-2")
            .unwrap()
            .checked,
        Some(Checked::True)
    );
    // Roving focus moves onto the active row itself (not the list); Down and Space choose it.
    let call2 = app.screen().id("id:list:call-2").unwrap();
    let call4 = app.screen().id("id:list:call-4").unwrap();
    let list = app.screen().id("id:list").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == call2 && format!("{c:?}") == "Focus"),
        "call-2 row should receive focus"
    );
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == call4 && format!("{c:?}") == "Focus"),
        "Down should move focus onto call-4 row"
    );
    assert!(
        !app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == list && format!("{c:?}") == "Focus"),
        "the list container should not receive focus in choosing mode"
    );
    app.press_key("space").unwrap();
    app.wait_for("text:3 of 4 selected").unwrap();
}
