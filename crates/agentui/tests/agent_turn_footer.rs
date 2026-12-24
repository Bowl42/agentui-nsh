//! AgentTurnFooter from Rust, headless: its actions, Retry beside its menu's
//! button, its facts joined by a dot and its details on demand; narrow,
//! the optional actions and all but the last fact are left out.

use agentui::components;
use agentui::ui::icon::IconName;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(600.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

fn footer(width: f32, retries: Signal<u32>) -> impl IntoElement {
    view().w(px(width)).child(
        components::agent_turn_footer()
            .test_id("footer")
            .actions(
                view()
                    .flex_row()
                    .child(
                        components::agent_turn_action()
                            .test_id("copy")
                            .label("Copy")
                            .icon(IconName::Copy01),
                    )
                    .child(
                        components::agent_turn_action()
                            .label("Branch from here")
                            .icon(IconName::GitBranch)
                            .optional(true),
                    )
                    .child(
                        components::agent_turn_retry()
                            .on_press(move || retries.update(|n| *n += 1))
                            .child(
                                agentui::ui::dropdown_menu::dropdown_menu_item()
                                    .child("Another model"),
                            ),
                    ),
            )
            .info(
                components::agent_turn_info()
                    .test_id("facts")
                    .child("Example model")
                    .child("48s")
                    .child("12:04")
                    .details(
                        components::agent_turn_details().label("Tokens").child(
                            components::agent_turn_detail()
                                .label("Input")
                                .note("12.0k cached")
                                .child("18.2k"),
                        ),
                    ),
            ),
    )
}

#[component]
fn Wide() -> impl IntoElement {
    let retries = signal(0u32);
    view()
        .p_4()
        .gap_2()
        .child(footer(600.0, retries))
        .child(text(move || {
            SharedString::from(format!("Retries {}", retries.get()))
        }))
}

#[component]
fn Narrow() -> impl IntoElement {
    view().p_4().child(footer(320.0, signal(0)))
}

#[test]
fn phone_details_have_a_grabber_and_no_close_button() {
    let root = nsh_testing::windowed_root::<Narrow>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(390.0), px(844.0));
    config.environment.idiom = nsh_core::element::Idiom::Phone;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:facts").unwrap();
    app.press("id:facts").unwrap();
    app.wait_for("label:Resize sheet").unwrap();
    app.wait_for("text:12.0k cached").unwrap();
    assert_eq!(app.screen().count("role:button[Close]").unwrap(), 0);
}

#[test]
fn pressing_a_footer_action_dismisses_its_hint() {
    let mut app = start::<Wide>();
    app.wait_for("id:copy").unwrap();
    app.hover("id:copy").unwrap();
    app.wait_for("id:copy:hint").unwrap();
    app.press("id:copy").unwrap();
    app.wait_for_gone("id:copy:hint", std::time::Duration::from_secs(2))
        .unwrap();
}

#[component]
fn NarrowCopy() -> impl IntoElement {
    view().p_4().w(px(320.0)).child(
        components::agent_turn_footer().actions(
            components::copy_button()
                .test_id("sample-copy")
                .value("Sample"),
        ),
    )
}

#[test]
fn the_copy_button_uses_the_compact_footer_inset_and_size() {
    let mut app = start::<NarrowCopy>();
    app.wait_for("id:sample-copy").unwrap();
    app.wait_until("compact copy", std::time::Duration::from_secs(2), |s| {
        s.layout("id:sample-copy")
            .ok()
            .flatten()
            .is_some_and(|l| l.bounds.size.width.0 == 40.0 && l.bounds.origin.x.0 == 4.0)
    })
    .unwrap();
}

#[test]
fn a_wide_footer_shows_its_actions_facts_and_details() {
    let mut app = start::<Wide>();
    app.wait_for("text:Example model").unwrap();
    let screen = app.screen();
    assert!(screen.matches("role:button[Branch from here]").unwrap());
    assert!(screen.matches("role:button[More ways to retry]").unwrap());
    assert_eq!(
        screen
            .layout("id:copy")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        32.0
    );
    app.press("role:button[Retry]").unwrap();
    app.wait_for("text:Retries 1").unwrap();
    app.press("id:facts").unwrap();
    app.wait_for("text:12.0k cached").unwrap();
    assert!(app.screen().matches("role:group[Tokens]").unwrap());
}

#[test]
fn a_narrow_footer_keeps_its_last_fact_and_needed_actions() {
    let mut app = start::<Narrow>();
    app.wait_for("text:12:04").unwrap();
    app.wait_until("compact", std::time::Duration::from_secs(5), |s| {
        s.layout("id:copy")
            .ok()
            .flatten()
            .is_some_and(|l| l.bounds.size.height.0 == 40.0)
    })
    .unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:button[Branch from here]").unwrap(), 0);
    assert_eq!(screen.count("role:button[More ways to retry]").unwrap(), 0);
    assert!(!screen.shows("Example model"));
}
