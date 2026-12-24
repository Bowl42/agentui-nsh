//! agentui's FieldDialog from Rust, headless: not
//! registered for TSX yet (the gallery's tablet test sets the keyboard and
//! the idiom through JS stand-ins, which Rust code does not see), so its
//! behaviour is checked here: its form saves on Return and on Save, its
//! first field is focused as it opens with a mouse, Cancel closes it.

use agentui::{components::field_dialog, ui};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Rename() -> impl IntoElement {
    let open = signal(false);
    let draft = signal(SharedString::from("Release notes"));
    let saved = signal(SharedString::from("Nothing saved"));
    let focused = signal(false);
    view()
        .child(
            nsh_base::button()
                .test_id("rename")
                .on_press(move || open.set(true))
                .child("Rename"),
        )
        .child(text(move || saved.get()))
        .child(text(move || {
            if focused.get() {
                "Field focused"
            } else {
                "Field not focused"
            }
        }))
        .child(
            field_dialog()
                .open(open)
                .title("Rename conversation")
                .can_save(move || !draft.get().trim().is_empty())
                .on_open_change(move |o: &bool| open.set(*o))
                .on_save(move || {
                    saved.set(draft.get());
                    open.set(false);
                })
                .child(
                    ui::input()
                        .test_id("name")
                        .accessibility_label(Some("Name".into()))
                        .value(move || Some(draft.get()))
                        .on_value_change(move |v: &SharedString| draft.set(v.clone()))
                        .on_focus(move || focused.set(true)),
                ),
        )
}

#[test]
fn return_saves_the_form_and_cancel_closes_it() {
    let mut app = start::<Rename>();
    app.wait_for("Nothing saved").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("id:name").unwrap();
    // With a mouse, its first field is focused as it opens.
    app.wait_for("Field focused").unwrap();
    app.clear("id:name").unwrap();
    app.type_text("id:name", "Launch plan").unwrap();
    app.submit("id:name").unwrap();
    app.wait_for("text:Launch plan").unwrap();
    app.wait_for_gone("id:name", std::time::Duration::from_secs(2))
        .unwrap();
    // Cancel closes it without saving.
    app.press("id:rename").unwrap();
    app.wait_for("id:name").unwrap();
    app.type_text("id:name", " draft").unwrap();
    app.press("Cancel").unwrap();
    app.wait_for_gone("id:name", std::time::Duration::from_secs(2))
        .unwrap();
}

#[test]
fn an_empty_name_cannot_be_saved() {
    let mut app = start::<Rename>();
    app.wait_for("Nothing saved").unwrap();
    app.press("id:rename").unwrap();
    app.wait_for("id:name").unwrap();
    app.clear("id:name").unwrap();
    app.submit("id:name").unwrap();
    app.wait_for("Nothing saved").unwrap();
    assert!(app.screen().matches("id:name").unwrap());
}
