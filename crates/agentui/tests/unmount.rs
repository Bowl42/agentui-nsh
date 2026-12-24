//! Unmounting views can run cleanups and bindings
//! after shared state is disposed. They must not read it ("a signal
//! read or written after its owner was disposed").

use agentui::components::{self, AgentPartType, AgentTurnPart, AgentTurnStatus, ComposerValue};
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use std::sync::{
    Once,
    atomic::{AtomicUsize, Ordering},
};

/// Panics about disposed state, on any thread: nsh catches a panic in a
/// cleanup and only logs it, so the test counts them.
static DISPOSED: AtomicUsize = AtomicUsize::new(0);

fn count_disposed_reads() {
    static HOOK: Once = Once::new();
    HOOK.call_once(install_hook);
}

fn install_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let said = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        if said.contains("after its owner was disposed") {
            DISPOSED.fetch_add(1, Ordering::SeqCst);
        }
        previous(info);
    }));
}

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(640.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Shown() -> impl IntoElement {
    let shown = signal(true);
    view()
        .child(
            nsh_base::button()
                .on_press(move || shown.set(false))
                .child(text("Hide")),
        )
        .child(when(
            move || shown.get(),
            move || {
                view()
                    .child(
                        components::agent_turn()
                            .id("turn")
                            .status(AgentTurnStatus::Done)
                            .parts(|| {
                                vec![AgentTurnPart {
                                    id: "answer".into(),
                                    kind_of: AgentPartType::Content,
                                    text: Some("Done for acme.".into()),
                                    ..Default::default()
                                }]
                            }),
                    )
                    .child(
                        components::composer()
                            .value(|| Some(ComposerValue::new()))
                            .child(components::composer_editor().placeholder(Some("Ask".into())))
                            .child(
                                components::composer_toolbar().child(components::composer_submit()),
                            ),
                    )
            },
        ))
        .child(text(move || if shown.get() { "Shown" } else { "Gone" }))
}

#[test]
fn a_turn_and_a_composer_unmount_without_reading_disposed_state() {
    count_disposed_reads();
    let mut app = start::<Shown>();
    app.wait_for("text:Done for acme.").unwrap();
    app.press("text:Hide").unwrap();
    app.wait_for("text:Gone").unwrap();
    assert_eq!(app.screen().count("text:Done for acme.").unwrap(), 0);
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

#[component]
fn Rows() -> impl IntoElement {
    let shown = signal(true);
    view()
        .child(
            nsh_base::button()
                .on_press(move || shown.set(false))
                .child(text("Hide")),
        )
        .child(when(
            move || shown.get(),
            move || {
                agentui::ui::item::item_group()
                    .columns(Some(2.0))
                    .child(each(
                        || vec!["alpha", "beta", "gamma"],
                        |name: &&str| *name,
                        |name, _| {
                            let name = name.get_untracked();
                            agentui::ui::item::item()
                                .child(agentui::ui::item::item_content().child(text(name)))
                                .child(agentui::ui::item::item_meta().child(text("2 files")))
                                .child(agentui::ui::item::item_meta().child(text("$0.12")))
                        },
                    ))
            },
        ))
        .child(text(move || if shown.get() { "Shown" } else { "Gone" }))
}

/// A group with columns: its columns outlive its rows, whose cleanups
/// leave them.
#[test]
fn an_item_group_with_columns_unmounts_without_reading_disposed_state() {
    count_disposed_reads();
    let mut app = start::<Rows>();
    app.wait_for("text:gamma").unwrap();
    app.wait_for("text:$0.12").unwrap();
    app.press("text:Hide").unwrap();
    app.wait_for("text:Gone").unwrap();
    assert_eq!(app.screen().count("text:alpha").unwrap(), 0);
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

#[component]
fn PdfPages() -> impl IntoElement {
    view()
        .w(px(600.0))
        .h(px(700.0))
        .child(components::pdf_viewer().name("guide.pdf").pages(Some(vec![
            components::PdfPage {
                width: 595.0,
                height: 842.0,
                content: Some("Sample page".into()),
                ..Default::default()
            },
            components::PdfPage {
                width: 595.0,
                height: 842.0,
                text: Some("Another page".into()),
                ..Default::default()
            },
        ])))
}

#[test]
fn pdf_zoom_and_find_close_without_reading_disposed_state() {
    count_disposed_reads();
    let mut app = start::<PdfPages>();
    app.wait_for("id:pdf-page:0").unwrap();
    let width = |app: &Headless| {
        app.screen()
            .layout("id:pdf-page:0")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
    };
    let fitted = width(&app);
    assert!(fitted < px(595.0));
    // The fitted percentage is the button's accessible name.
    app.press(r"role:button[/^Zoom \d+%$/]").unwrap();
    app.press("role:menuitemradio[100%]").unwrap();
    assert_eq!(width(&app), px(595.0));
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0, "selecting 100%");
    app.press("role:button[Zoom 100%]").unwrap();
    app.press("role:menuitemradio[Fit]").unwrap();
    assert_eq!(width(&app), fitted);
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0, "selecting Fit");

    app.press("role:button[Find]").unwrap();
    app.type_text("id:pdf-find", "page").unwrap();
    app.wait_for("text:1 of 2").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:2 of 2").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:pdf-find", std::time::Duration::from_secs(2))
        .unwrap();
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0, "closing Find");
    app.press_key("ctrl+f").unwrap();
    app.wait_for("id:pdf-find").unwrap();
    assert_eq!(app.screen().count("role:button[Next match]").unwrap(), 0);
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0, "reopening Find");
}
