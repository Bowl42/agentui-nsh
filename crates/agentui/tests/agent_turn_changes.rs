//! AgentTurnChanges from Rust, headless: several files as a card of rows,
//! opened from the footer's trigger; one file as its diff.

use agentui::components;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const SEVERAL: &str = "--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1 +1 @@\n-old\n+new\n--- /dev/null\n+++ b/src/sample.ts\n@@ -0,0 +1 @@\n+sample\n";
const ONE: &str = "--- a/config.ts\n+++ b/config.ts\n@@ -1 +1,2 @@\n-before\n+after\n+more\n";

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(600.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Changes() -> impl IntoElement {
    let opened = signal(SharedString::default());
    view()
        .p_4()
        .gap_4()
        .child(
            components::agent_turn_changes_provider()
                .diff(SEVERAL)
                .child(
                    components::agent_turn_changes()
                        .test_id("card")
                        .openable(true)
                        .on_open(move |name: &SharedString| opened.set(name.clone())),
                )
                .child(components::agent_turn_changes_trigger().test_id("trigger")),
        )
        .child(components::agent_turn_changes().diff(Some(SharedString::from(ONE))))
        .child(text(move || {
            SharedString::from(format!("Opened: {}", opened.get()))
        }))
}

#[test]
fn custom_status_and_move_labels_reach_rows_and_diff_headers() {
    let mut app = start::<LocalizedChanges>();
    app.wait_for("role:button[Created src/sample.ts +1 −0]")
        .unwrap();
    app.wait_for("role:group[From old to new]").unwrap();
}

#[component]
fn LocalizedChanges() -> impl IntoElement {
    view()
        .child(components::agent_turn_changes().openable(true).diff(Some(SEVERAL.into()))
            .status_labels(vec![components::ChangeStatusLabel { status: components::DiffStatus::Added, label: "Created".into() }]))
        .child(components::agent_turn_changes()
            .diff(Some("diff --git a/old b/new\nsimilarity index 100%\nrename from old\nrename to new\n".into()))
            .moved_labels(vec![components::ChangeMoveLabel { from: "old".into(), to: "new".into(), label: "From old to new".into() }]))
}

#[test]
fn the_trigger_opens_the_card_whose_rows_open_files() {
    let mut app = start::<Changes>();
    app.wait_for("text:config.ts").unwrap();
    assert!(
        !app.screen()
            .matches("role:region[2 files changed]")
            .unwrap()
    );
    app.press("id:trigger").unwrap();
    app.wait_for("role:region[2 files changed]").unwrap();
    app.press("role:button[added src/sample.ts +1 −0]").unwrap();
    app.wait_for("text:Opened: src/sample.ts").unwrap();
    // One file is its diff, a group named by its file.
    assert!(app.screen().matches("role:group[config.ts]").unwrap());
}
