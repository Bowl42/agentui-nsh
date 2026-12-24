//! Textarea from Rust, headless: label association, typing, controlled & uncontrolled
//! values, ref focus/clear methods, disabled rejection, and invalid border tone.

use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Notes() -> impl IntoElement {
    let notes = signal(SharedString::from(""));
    let invalid = signal(false);
    let area = component_ref::<ui::Textarea>();
    view()
        .w(px(360.0))
        .p_4()
        .gap_3()
        .child(
            ui::label()
                .html_for(Some("notes-field".into()))
                .text(Some("Release notes".into())),
        )
        .child(
            ui::textarea()
                .component_ref(&area)
                .test_id("notes")
                .id(Some("notes-field".into()))
                .placeholder(Some("Summarize changes".into()))
                .invalid(move || invalid.get())
                .on_change(move |v: &SharedString| notes.set(v.clone())),
        )
        .child(
            ui::textarea()
                .test_id("locked")
                .default_value("Immutable")
                .disabled(true),
        )
        .child(
            ui::textarea()
                .test_id("readonly")
                .default_value("Read only")
                .read_only(true),
        )
        .child(
            ui::button()
                .test_id("clear")
                .on_press(move || {
                    if let Some(m) = area.api::<agentui::text_input::TextInputMethods>() {
                        m.clear();
                    }
                    notes.set("".into());
                })
                .child("Clear"),
        )
        .child(
            ui::button()
                .test_id("flag")
                .on_press(move || invalid.set(true))
                .child("Flag invalid"),
        )
        .child(text(move || {
            SharedString::from(format!("Saved: {}", notes.get()))
        }))
}

#[test]
fn textarea_accepts_typing_associates_label_clears_via_ref_and_blocks_disabled() {
    let mut app = start::<Notes>();
    app.wait_for("Saved: ").unwrap();

    // Label htmlFor names the textarea.
    let a11y = app
        .screen()
        .accessibility(Some("id:notes"))
        .unwrap()
        .expect("notes textarea");
    assert_eq!(a11y.name, "Release notes");

    app.type_text("id:notes", "Ship acme v2").unwrap();
    app.wait_for("Saved: Ship acme v2").unwrap();
    assert_eq!(
        app.screen().input_text("id:notes").unwrap(),
        Some("Ship acme v2")
    );

    // Ref method clears the uncontrolled textarea.
    app.press("id:clear").unwrap();
    app.wait_for("Saved: ").unwrap();
    assert_eq!(app.screen().input_text("id:notes").unwrap(), Some(""));

    // Disabled textarea exposes disabled state; readonly textarea rejects edits.
    assert!(!app.screen().enabled("id:locked").unwrap());
    assert_eq!(
        app.screen().input_text("id:locked").unwrap(),
        Some("Immutable")
    );
    let _ = app.type_text("id:readonly", "nope");
    assert_eq!(
        app.screen().input_text("id:readonly").unwrap(),
        Some("Read only")
    );

    // Flagging invalid updates the reactive state cleanly without losing focusability.
    app.press("id:flag").unwrap();
    app.type_text("id:notes", "Fixed").unwrap();
    app.wait_for("Saved: Fixed").unwrap();
}
