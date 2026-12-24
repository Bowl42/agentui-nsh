//! Headless Rust tests for the pure-Rust chat example (zero TSX, zero JS).

use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start() -> Headless {
    let root = nsh_engine::Root::of::<chat_rs::App>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(1080.0), px(720.0));
    Headless::start(config).expect("chat-rs starts")
}

#[test]
fn pure_rust_chat_switches_threads_and_sends_a_message() {
    let mut app = start();
    app.wait_for("text:Audit build script").unwrap();
    app.wait_for("text:Check why linux-box builds take twice as long as local runs.")
        .unwrap();

    // Switch conversation from the sidebar.
    app.press("text:Draft release notes").unwrap();
    app.wait_for("text:Summarize the changes in acme v0.2 for sam.")
        .unwrap();

    // Type and submit through the Rust Composer.
    app.type_text("id:chat-composer:editor", "Verify packaging")
        .unwrap();
    app.press("id:chat-composer:submit").unwrap();
    app.wait_for("text:Verify packaging").unwrap();
    app.wait_for("text:/No issues found in the local check\\./")
        .unwrap();
}
