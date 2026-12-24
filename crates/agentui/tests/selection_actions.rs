//! SelectionActions, SelectionAction, and SelectionQuote from Rust, headless:
//! selectable region mount, disabled guard, and ref methods (select_all, clear_selection,
//! reveal).

use agentui::components::{self, SelectionActionsSelection};
use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = Size::new(px(480.0), px(360.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn RichRegion() -> impl IntoElement {
    let quoted = signal(SharedString::default());
    let region = component_ref::<components::SelectionActions>();
    view()
        .p_4()
        .gap_4()
        .child(
            ui::button()
                .test_id("select-rich")
                .on_press(move || {
                    region
                        .api::<components::SelectionActionsMethods>()
                        .unwrap()
                        .select_all();
                })
                .child("Select all"),
        )
        .child(
            components::selection_actions()
                .component_ref(&region)
                .content(components::markdown().children("Read **notes**"))
                .child(
                    components::selection_quote()
                        .on_quote(move |s: &SelectionActionsSelection| quoted.set(s.text.clone())),
                ),
        )
        .child(text(move || format!("Quoted: {}", quoted.get())))
}

#[test]
fn quoting_a_markdown_passage_preserves_emphasis() {
    let mut app = start::<RichRegion>();
    app.wait_for("id:select-rich").unwrap();
    app.press("id:select-rich").unwrap();
    app.wait_for("role:button[Quote]").unwrap();
    app.press("role:button[Quote]").unwrap();
    app.wait_for("Quoted: Read **notes**").unwrap();
}

#[component]
fn SelectableRegion() -> impl IntoElement {
    let quoted = signal(SharedString::from("none"));
    let region = component_ref::<components::SelectionActions>();
    view()
        .p_4()
        .gap_3()
        .child(
            components::selection_actions()
                .component_ref(&region)
                .max_length(Some(120.0))
                .content(
                    text("Acme release notes describe the new build pipeline.")
                        .test_id("passage")
                        .selectable(true),
                )
                .child(
                    components::selection_quote()
                        .on_quote(move |s: &SelectionActionsSelection| quoted.set(s.text.clone())),
                )
                .child(
                    components::selection_action()
                        .on_action(move |s: &SelectionActionsSelection| quoted.set(s.text.clone()))
                        .child("Explain"),
                ),
        )
        .child(
            components::selection_actions()
                .disabled(true)
                .content(text("Unselectable paragraph").selectable(true))
                .child(components::selection_quote()),
        )
        .child(
            ui::button()
                .test_id("select-all")
                .on_press(move || {
                    if let Some(m) = region.api::<components::SelectionActionsMethods>() {
                        m.select_all();
                    }
                })
                .child("Select all"),
        )
        .child(
            ui::button()
                .test_id("clear")
                .on_press(move || {
                    if let Some(m) = region.api::<components::SelectionActionsMethods>() {
                        m.clear_selection();
                    }
                })
                .child("Clear"),
        )
        .child(text(move || {
            SharedString::from(format!("Quoted: {}", quoted.get()))
        }))
}

#[test]
fn selection_actions_renders_content_hides_bar_when_idle_and_invokes_ref_methods() {
    let mut app = start::<SelectableRegion>();
    app.wait_for("text:Acme release notes describe the new build pipeline.")
        .unwrap();
    app.wait_for("text:Unselectable paragraph").unwrap();
    app.wait_for("Quoted: none").unwrap();

    // Without an active selection, the floating action bar stays absent.
    assert_eq!(
        app.screen()
            .count("role:toolbar[Selection actions]")
            .unwrap(),
        0
    );
    assert_eq!(app.screen().count("role:button[Quote]").unwrap(), 0);

    // Ref methods execute cleanly without panicking.
    app.press("id:select-all").unwrap();
    app.press("id:clear").unwrap();
    app.wait_for("Quoted: none").unwrap();
}
