//! agentui's Questionnaire from Rust, headless: one
//! question at a time, a chosen single option going on after a moment, the
//! arrows moving among the options without going on, the keys choosing
//! them and typing in Other, Skip, and the answers submitted.

use std::time::Duration;

use agentui::ui::{
    QuestionnaireAnswer, QuestionnaireItemDefinition, QuestionnaireShortcuts, questionnaire,
    questionnaire_actions, questionnaire_choice, questionnaire_choices, questionnaire_error,
    questionnaire_input, questionnaire_item, questionnaire_navigation, questionnaire_progress,
    questionnaire_title,
};
use nsh_core::Checked;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(700.0), px(700.0));
    Headless::start(config).expect("the engine starts")
}

fn said(answers: &[QuestionnaireAnswer]) -> String {
    answers
        .iter()
        .map(|a| {
            let values: Vec<&str> = a.values.iter().map(|v| v.as_ref()).collect();
            format!("{}={}", a.name, values.join("+"))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
fn Plan() -> impl IntoElement {
    let result = signal(String::new());
    let declined = signal(0);
    view()
        .p_4()
        .gap_4()
        .child(
            questionnaire()
                .shortcuts(QuestionnaireShortcuts::Numbers)
                .items(vec![
                    QuestionnaireItemDefinition::new("direction").required(true),
                    QuestionnaireItemDefinition::new("signals").multiple(true),
                    QuestionnaireItemDefinition::new("timing").required(true),
                ])
                .on_submit(move |a: &Vec<QuestionnaireAnswer>| result.set(said(a)))
                .child(questionnaire_progress())
                .child(
                    questionnaire_item()
                        .name("direction")
                        .child(questionnaire_title().child(text("What should acme build?")))
                        .child(
                            questionnaire_choices()
                                .label(Some("Direction".into()))
                                .child(questionnaire_choice().value("cli").label("A CLI"))
                                .child(questionnaire_choice().value("app").label("An app"))
                                .child(
                                    questionnaire_input()
                                        .label(Some("Another direction".into()))
                                        .test_id(Some("other".into())),
                                ),
                        ),
                )
                .child(
                    questionnaire_item()
                        .name("signals")
                        .child(questionnaire_title().child(text("What should updates say?")))
                        .child(
                            questionnaire_choices()
                                .child(questionnaire_choice().value("progress").label("Progress"))
                                .child(questionnaire_choice().value("risks").label("Risks")),
                        ),
                )
                .child(
                    questionnaire_item()
                        .name("timing")
                        .child(questionnaire_title().child(text("When?")))
                        .child(
                            questionnaire_choices()
                                .child(questionnaire_choice().value("now").label("Now"))
                                .child(questionnaire_choice().value("later").label("Later")),
                        ),
                )
                .child(questionnaire_error())
                .child(
                    questionnaire_actions().child(
                        questionnaire_navigation()
                            .declinable(true)
                            .on_decline(move || declined.update(|n| *n += 1)),
                    ),
                ),
        )
        .child(text(move || format!("Result: {}", result.get())))
        .child(text(move || format!("Declined {}", declined.get())))
}

fn checked(app: &Headless, selector: &str) -> bool {
    app.screen().accessibility_state(selector).unwrap().checked == Some(Checked::True)
}

#[test]
fn arrows_choose_without_going_on_and_a_key_goes_on_after_a_moment() {
    let mut app = start::<Plan>();
    app.wait_for("Question 1 of 3").unwrap();
    // The first option takes the focus; Down chooses the next, and stays.
    app.idle(Duration::from_millis(50)).unwrap();
    app.press_key("down").unwrap();
    app.idle(Duration::from_millis(300)).unwrap();
    assert!(checked(&app, "role:radio[An app]"));
    assert!(app.screen().shows("Question 1 of 3"));
    // Its key chooses the first and goes on after 150 ms.
    app.press_key("1").unwrap();
    app.wait_for("Question 2 of 3").unwrap();
    // Its first option takes the focus once it shows.
    app.idle(Duration::from_millis(50)).unwrap();
    // Several answers: the keys toggle, Enter goes on.
    app.press_key("1").unwrap();
    app.press_key("2").unwrap();
    assert!(checked(&app, "role:checkbox[Risks]"));
    app.press_key("enter").unwrap();
    app.wait_for("Question 3 of 3").unwrap();
    app.idle(Duration::from_millis(50)).unwrap();
    // The last question waits for Submit.
    app.press_key("2").unwrap();
    app.idle(Duration::from_millis(300)).unwrap();
    assert!(app.screen().shows("Question 3 of 3"));
    app.press("Submit").unwrap();
    app.wait_for("Result: direction=cli signals=progress+risks timing=later")
        .unwrap();
}

#[test]
fn other_takes_its_key_and_next_waits_for_an_answer() {
    let mut app = start::<Plan>();
    app.wait_for("Question 1 of 3").unwrap();
    // Unanswered, Next shows the error and stays.
    app.press("Next").unwrap();
    app.wait_for("Choose an answer to continue.").unwrap();
    assert_eq!(app.screen().count("role:alert").unwrap_or(0), 1);
    // The key after the choices' types in Other.
    app.idle(Duration::from_millis(50)).unwrap();
    app.press_key("3").unwrap();
    app.type_text("id:other", "A plugin").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Question 2 of 3").unwrap();
    // An optional question: Skip, then Previous keeps the words.
    app.press("Skip").unwrap();
    app.wait_for("Question 3 of 3").unwrap();
    app.press("Previous").unwrap();
    app.press("Previous").unwrap();
    app.wait_for("Question 1 of 3").unwrap();
    assert_eq!(
        app.screen().input_text("id:other").unwrap(),
        Some("A plugin")
    );
    app.press("Decline").unwrap();
    app.wait_for("Declined 1").unwrap();
}
