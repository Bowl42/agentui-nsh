//! agentui's VoiceMode from Rust, headless: captions the
//! app adds as they are said.

use agentui::components::{self, VoiceModeVariant};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Talk() -> impl IntoElement {
    let lines = signal(vec![SharedString::from("Hello sam")]);
    let n = signal(1u32);
    view()
        .child(
            components::voice_mode()
                .variant(VoiceModeVariant::Bar)
                .child(components::voice_mode_captions().child(each(
                    move || lines.get(),
                    |l| l.clone(),
                    |l, _| components::voice_mode_caption().child(text(l)),
                ))),
        )
        .child(
            nsh_base::button()
                .test_id("say")
                .child("Say")
                .on_press(move || {
                    n.update(|n| *n += 1);
                    lines.update(|l| l.push(format!("Line {}", n.get_untracked()).into()));
                }),
        )
}

#[test]
fn a_bar_shows_the_latest_caption_as_the_app_adds_them() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<Talk>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("Hello sam").unwrap();
    app.press("id:say").unwrap();
    app.wait_for("Line 2").unwrap();
    app.wait_for_gone("Hello sam", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("id:say").unwrap();
    app.wait_for("Line 3").unwrap();
    app.wait_for_gone("Line 2", std::time::Duration::from_secs(1))
        .unwrap();
}
