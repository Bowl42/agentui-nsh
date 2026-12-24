//! agentui's ComposerQueue from Rust, headless: the app
//! owns the queue and the shelf asks for changes by its events; a long
//! queue folds to its first row, a row moves to the top, and the manager
//! removes a selection.

use agentui::components::{QueuedMessage, composer_queue};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(800.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

fn message(id: &'static str, text: &'static str) -> QueuedMessage {
    QueuedMessage {
        id: id.into(),
        text: text.into(),
        ..Default::default()
    }
}

#[component]
fn Queue() -> impl IntoElement {
    let items = signal(vec![
        message("one", "Update the notes"),
        message("two", "Run the tests"),
        message("three", "Tag the release"),
        message("four", "Check the example"),
    ]);
    let order = move || {
        items.with(|i| {
            i.iter()
                .map(|m| m.id.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
    };
    view()
        .p_4()
        .w(px(720.0))
        .child(
            composer_queue()
                .items(move || items.get())
                .reorderable(true)
                .removable(true)
                .clearable(true)
                .on_reorder(move |ids: &Vec<SharedString>| {
                    let ids = ids.clone();
                    items.update(|i| i.sort_by_key(|m| ids.iter().position(|id| *id == m.id)));
                })
                .on_remove(move |ids: &Vec<SharedString>| {
                    let ids = ids.clone();
                    items.update(|i| i.retain(|m| !ids.contains(&m.id)));
                })
                .on_clear(move || items.set(Vec::new())),
        )
        .child(text(move || format!("Order: {}", order())))
}

#[test]
fn a_long_queue_folds_and_a_row_moves_to_the_top() {
    let mut app = start::<Queue>();
    app.wait_for("role:region[4 queued]").unwrap();
    assert!(app.screen().count("id:queue:one").unwrap_or(0) > 0);
    assert_eq!(app.screen().count("id:queue:two").unwrap_or(0), 0);
    app.press("role:button[3 more]").unwrap();
    app.press("id:queue:three >> label:Move to top").unwrap();
    app.wait_for("Order: three,one,two,four").unwrap();
}

#[test]
fn the_manager_disables_handles_without_reordering() {
    #[component]
    fn FixedQueue() -> impl IntoElement {
        composer_queue()
            .collapse_after(1.0)
            .items(vec![message("one", "Notes"), message("two", "Example")])
    }
    let mut app = start::<FixedQueue>();
    app.wait_for("role:region[2 queued]").unwrap();
    app.press("role:button[Manage queue]").unwrap();
    app.wait_for("id:queue:manager:one").unwrap();
    assert!(!app.screen().enabled("id:queue:manager:handle:one").unwrap());
}

#[test]
fn the_manager_removes_a_selection() {
    let mut app = start::<Queue>();
    app.wait_for("role:region[4 queued]").unwrap();
    app.press("role:button[Manage queue]").unwrap();
    app.wait_for("role:dialog[Queue]").unwrap();
    app.press("label:Select message 2").unwrap();
    app.press("label:Select message 4").unwrap();
    app.wait_for("role:toolbar[2 selected]").unwrap();
    app.press("role:toolbar[2 selected] >> text:Remove")
        .unwrap();
    app.wait_for("Order: one,three").unwrap();
}
