//! UserMessage and its parts from Rust, headless: user bubble text, inline mention /
//! command / link chips, footer actions, and delegated `from` message disclosure.

use agentui::components::{self, UserMessageFrom};
use agentui::ui::IconName;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(640.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Messages() -> impl IntoElement {
    let events = signal(SharedString::from("none"));
    let from_open = signal(false);
    view()
        .p_4()
        .gap_4()
        .child(
            components::user_message()
                .child(
                    components::user_message_header()
                        .child(components::user_message_command().child("/review")),
                )
                .child(
                    components::user_message_text()
                        .test_id("body")
                        .child("Check ")
                        .child(
                            components::message_mention()
                                .detail(Some("~/code/app/src/lib.rs".into()))
                                .pressable(true)
                                .on_press(move || events.set("mention".into()))
                                .child(components::message_mention_label().child("lib.rs")),
                        )
                        .child(" with ")
                        .child(components::message_command().child("/lint"))
                        .child(" and ")
                        .child(
                            components::message_link()
                                .href(Some("https://example.com/spec".into()))
                                .on_press(move || events.set("link".into()))
                                .child("spec"),
                        ),
                )
                .child(
                    components::user_message_footer().child(
                        components::user_message_action()
                            .label("Edit")
                            .on_press(move || events.set("edit".into()))
                            .child("Edit"),
                    ),
                ),
        )
        .child(
            components::user_message()
                .from(Some(UserMessageFrom {
                    label: "Subagent".into(),
                    summary: "Finished scanning ~/code/app\nSecond line".into(),
                    icon: Some(IconName::Sparkles),
                }))
                .open(move || Some(from_open.get()))
                .on_open_change(move |v: &bool| from_open.set(*v))
                .child(
                    components::user_message_text()
                        .text(Some("Detailed subagent handoff notes.".into())),
                ),
        )
        .child(text(move || {
            SharedString::from(format!("Event: {} Open: {}", events.get(), from_open.get()))
        }))
}

#[test]
fn user_message_renders_inline_parts_fires_actions_and_discloses_from_row() {
    let mut app = start::<Messages>();
    app.wait_for("text:/review").unwrap();
    app.wait_for("text:lib.rs").unwrap();
    app.wait_for("text:/lint").unwrap();
    app.wait_for("text:spec").unwrap();
    app.wait_for("Event: none Open: false").unwrap();

    // Pressable mention and footer action emit their events.
    app.press("text:lib.rs").unwrap();
    app.wait_for("Event: mention Open: false").unwrap();

    app.press("role:button[Edit]").unwrap();
    app.wait_for("Event: edit Open: false").unwrap();

    // Delegated `from` message shows its first summary line and discloses its body on press.
    app.wait_for("text:Subagent").unwrap();
    app.wait_for("text:Finished scanning ~/code/app").unwrap();
    app.press("text:Subagent").unwrap();
    app.wait_for("Event: edit Open: true").unwrap();
    app.wait_for("text:Detailed subagent handoff notes.")
        .unwrap();
}
