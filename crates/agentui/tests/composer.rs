//! agentui's Composer from Rust, headless: its keys, its
//! input method, its send and stop button, its files and its growth.

use agentui::components::{
    self, ComposerAttachment, ComposerFollowUp, ComposerPart, ComposerStatus, ComposerValue,
};
use nsh_core::element::{ComponentBuilder, Idiom};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(640.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

fn text_of(value: &ComposerValue) -> String {
    components::composer_text(value)
}

#[component]
fn Chat() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let at_add = signal(String::new());
    let status = signal(ComposerStatus::Ready);
    let sent = signal(String::new());
    let mode = signal(String::new());
    let stops = signal(0u32);
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .on_add_files(move |p: &components::ComposerAddFiles| {
                    at_add.set(text_of(&value.get()));
                    value.update(|v| v.insert(0, pasted_attachment(p)));
                })
                .status(status)
                .follow_up(ComposerFollowUp::Queue)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    sent.set(text_of(&s.value));
                    mode.set(format!("{:?} {}", s.follow_up, s.interrupt));
                    value.set(Vec::new());
                })
                .on_stop(move || stops.update(|n| *n += 1))
                .child(components::composer_attachments())
                .child(components::composer_editor().placeholder(Some("Ask anything".into())))
                .child(
                    components::composer_toolbar()
                        .child(
                            components::composer_button()
                                .accessibility_label(Some("Attach files".into()))
                                .on_press(move || {
                                    value.update(|v| {
                                        v.insert(
                                            0,
                                            ComposerPart::attachment(ComposerAttachment {
                                                id: "a1".into(),
                                                name: "notes.txt".into(),
                                                ..Default::default()
                                            }),
                                        )
                                    })
                                })
                                .child(text("+")),
                        )
                        .child(view().flex_1())
                        .child(components::composer_submit()),
                ),
        )
        .child(text(move || format!("Sent: {}", sent.get())))
        .child(text(move || format!("Mode: {}", mode.get())))
        .child(text(move || format!("Stops: {}", stops.get())))
        .child(text(move || format!("Draft: {}", text_of(&value.get()))))
        .child(text(move || format!("At add: {}", at_add.get())))
        .child(text(move || format!("Files: {}", files_of(&value.get()))))
        .child(
            nsh_base::button()
                .test_id("run")
                .child("Run")
                .on_press(move || status.set(ComposerStatus::Running)),
        )
}

#[test]
fn macos_sink_selection_before_change_keeps_typing_in_order() {
    let mut app = start::<Editing>();
    app.wait_for("id:composer:editor").unwrap();
    assert_burst_after_draft(&mut app, "Queued words");
}

#[test]
fn macos_sink_selection_before_change_after_recall() {
    let mut app = start::<Recall>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("up").unwrap();
    app.wait_for("Draft: Bump the version").unwrap();
    assert_burst_after_draft(&mut app, "Bump the version");
}

fn assert_burst_after_draft(app: &mut Headless, draft: &str) {
    use nsh_core::{EventKind, EventPayload, PayloadValue};

    app.wait(std::time::Duration::from_millis(20)).unwrap();
    let sink = app.screen().id("role:textbox").unwrap();
    let initial = app
        .screen()
        .input_field_text("role:textbox")
        .unwrap()
        .unwrap();
    let burst = format!("{initial} a");
    let offset = (burst.encode_utf16().count() + 1) as f64;
    let control = app.engine().control();
    control.dispatch_event(
        sink,
        EventKind::ChangeText,
        EventPayload::Text {
            text: burst.clone(),
            count: 1,
        },
    );
    app.wait(std::time::Duration::from_millis(20)).unwrap();
    assert_eq!(
        app.screen().input_text("role:textbox").unwrap(),
        Some(format!("{draft} a").as_str())
    );
    control.dispatch_event(
        sink,
        EventKind::SelectionChange,
        EventPayload::Map(vec![
            ("start", PayloadValue::Number(offset)),
            ("end", PayloadValue::Number(offset)),
        ]),
    );
    app.wait(std::time::Duration::from_millis(20)).unwrap();
    control.dispatch_event(
        sink,
        EventKind::ChangeText,
        EventPayload::Text {
            text: format!("{burst}nd continue"),
            count: 2,
        },
    );
    app.wait(std::time::Duration::from_millis(20)).unwrap();
    assert_eq!(
        app.screen().input_text("role:textbox").unwrap(),
        Some(format!("{draft} and continue").as_str())
    );
}

#[test]
fn empty_caret_keeps_four_points_before_the_placeholder() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    let placeholder = |app: &Headless| {
        let screen = app.screen();
        let frame = screen.layout("id:composer:editor").unwrap().unwrap().bounds;
        let hint = screen
            .layout("id:composer:placeholder")
            .unwrap()
            .unwrap()
            .bounds;
        assert!((hint.origin.x.0 - frame.origin.x.0 - 4.0).abs() < 1.0);
        assert!(screen.texts().contains(&"Ask anything"));
    };
    placeholder(&app);
    app.type_text("id:composer:editor", "x").unwrap();
    app.wait_for("Draft: x").unwrap();
    assert!(
        !app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("Ask anything"))
    );
    app.press_key("backspace").unwrap();
    app.wait_for("Draft: ").unwrap();
    placeholder(&app);
    app.press_key("enter").unwrap();
    assert!(app.screen().texts().contains(&"Sent: "));
}

#[component]
fn NarrowComposer() -> impl IntoElement {
    view().w(px(240.0)).child(
        components::composer().child(
            components::composer_editor().placeholder(Some(
                "Ask about the next step or describe the example in detail. "
                    .repeat(8)
                    .into(),
            )),
        ),
    )
}

#[test]
fn long_hint_stays_on_one_line_and_yields_to_marked_text_until_cancel() {
    let mut app = start::<NarrowComposer>();
    app.wait_for("id:composer:placeholder").unwrap();
    let hint = app
        .screen()
        .layout("id:composer:placeholder")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(hint.size.height.0 > 0.0 && hint.size.height.0 <= 25.0);
    assert!(hint.size.width.0 <= 240.0);
    for marked in ["n", "ni"] {
        app.compose("id:composer:editor", marked).unwrap();
        app.settle();
        assert_eq!(app.screen().matches("id:composer:placeholder"), Ok(false));
        assert!(app.screen().texts().iter().any(|t| t.contains(marked)));
    }
    app.compose("id:composer:editor", "").unwrap();
    app.wait_for("id:composer:placeholder").unwrap();
    app.type_text("id:composer:editor", "example").unwrap();
    app.settle();
    assert_eq!(app.screen().matches("id:composer:placeholder"), Ok(false));
}

#[test]
fn return_sends_shift_return_breaks_the_line_and_escape_stops() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Hello").unwrap();
    app.press_key("shift+enter").unwrap();
    app.type_text("id:composer:editor", "world").unwrap();
    app.wait_for("Draft: Hello\nworld").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: Hello\nworld").unwrap();
    app.wait_for("Mode: Send false").unwrap();
    // The editor is cleared and keeps the focus.
    app.wait_for("Draft: ").unwrap();
    app.press_key("x").unwrap();
    app.wait_for("Draft: x").unwrap();
    // While a response runs: Escape stops it; Return sends a follow-up,
    // ⌘/Ctrl+Return the other kind.
    app.press("id:run").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("Stops: 1").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: x").unwrap();
    app.wait_for("Mode: Queue false").unwrap();
    app.type_text("id:composer:editor", "y").unwrap();
    app.press_key("meta+enter").unwrap();
    app.wait_for("Sent: y").unwrap();
    app.wait_for("Mode: Steer true").unwrap();
}

#[test]
fn an_input_method_composing_never_sends() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    app.compose("id:composer:editor", "ni").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.screen().texts().contains(&"Sent: "));
    assert!(
        !app.screen()
            .texts()
            .iter()
            .any(|t| t.starts_with("Sent: n"))
    );
    app.compose("id:composer:editor", "").unwrap();
    app.type_text("id:composer:editor", "你好").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: 你好").unwrap();
}

#[test]
fn the_submit_button_sends_returns_focus_and_shows_its_states() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    // Nothing to send: unavailable.
    assert!(!app.screen().enabled("id:composer:submit").unwrap());
    app.type_text("id:composer:editor", "Click").unwrap();
    app.wait_for("Draft: Click").unwrap();
    assert!(app.screen().enabled("id:composer:submit").unwrap());
    let send = app
        .screen()
        .accessibility(Some("id:composer:submit"))
        .unwrap()
        .unwrap();
    assert_eq!(send.name, "Send");
    app.press("id:composer:submit").unwrap();
    app.wait_for("Sent: Click").unwrap();
    // The editor has the focus again: a key types into it.
    app.press_key("z").unwrap();
    app.wait_for("Draft: z").unwrap();
    // Running, with a follow-up mode: a stop before it, it queues.
    app.press("id:run").unwrap();
    app.wait_for("label:Queue").unwrap();
    app.press("id:composer:stop").unwrap();
    app.wait_for("Stops: 1").unwrap();
}

#[test]
fn files_show_above_the_text_and_are_removed_by_their_button() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    app.press("label:Attach files").unwrap();
    app.wait_for("notes.txt").unwrap();
    // A file alone can be sent.
    assert!(app.screen().enabled("id:composer:submit").unwrap());
    app.press("label:Remove notes.txt").unwrap();
    app.wait_for_gone("notes.txt", std::time::Duration::from_secs(1))
        .unwrap();
}

#[test]
fn the_text_grows_to_eight_lines_then_scrolls() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    let height = |app: &Headless| {
        app.screen()
            .layout("id:composer")
            .unwrap()
            .map_or(0.0, |n| n.bounds.size.height.0)
    };
    let one = height(&app);
    app.type_text("id:composer:editor", "a").unwrap();
    for _ in 0..3 {
        app.press_key("shift+enter").unwrap();
        app.type_text("id:composer:editor", "a").unwrap();
    }
    app.wait_for("Draft: a\na\na\na").unwrap();
    let four = height(&app);
    assert_eq!(four - one, 3.0 * 24.0, "one line {one}, four lines {four}");
    for _ in 0..8 {
        app.press_key("shift+enter").unwrap();
        app.type_text("id:composer:editor", "a").unwrap();
    }
    app.wait_for("Draft: a\na\na\na\na\na\na\na\na\na\na\na")
        .unwrap();
    // Eight lines at most: 8 × 24 + 16 for the text, then it scrolls.
    assert_eq!(height(&app) - one, 7.0 * 24.0);
}

#[component]
fn Editing() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Queued words")]);
    let editing = signal(components::ComposerEditing::Queued);
    let error = signal(Some::<SharedString>("The agent is offline.".into()));
    let log = signal(String::new());
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .editing(editing)
                .cancellable(true)
                .error(error)
                .retryable(true)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    log.update(|l| l.push_str(&format!("sent {};", text_of(&s.value))))
                })
                .on_cancel_edit(move || {
                    log.update(|l| l.push_str("cancelled;"));
                    editing.set(components::ComposerEditing::None);
                })
                .on_retry(move || {
                    log.update(|l| l.push_str("retried;"));
                    error.set(None);
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Log: {}", log.get())))
}

#[test]
fn a_queued_edit_is_put_back_by_update_and_escape_cancels_it() {
    let mut app = start::<Editing>();
    app.wait_for("id:composer:editor").unwrap();
    // Editing a queued message: a labelled Update, the caret at the end.
    app.wait_for("Update").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("label:Update").unwrap();
    // The error's line under it, with Retry.
    app.wait_for("The agent is offline.").unwrap();
    app.press("Retry").unwrap();
    app.wait_for("Log: retried;").unwrap();
    app.wait_for_gone("The agent is offline.", std::time::Duration::from_secs(1))
        .unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Log: retried;sent Queued words!;").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("Log: retried;sent Queued words!;cancelled;")
        .unwrap();
    // No longer editing: Send again.
    app.wait_for("label:Send").unwrap();
}

#[component]
fn Errors() -> impl IntoElement {
    let error = signal(None::<SharedString>);
    let set = move |name: &'static str, to: Option<&'static str>| {
        nsh_base::button()
            .test_id(name)
            .on_press(move || error.set(to.map(SharedString::from)))
            .child(name)
    };
    view()
        .child(
            view().test_id("composer-box").child(
                components::composer()
                    .error(error)
                    .retryable(true)
                    .child(components::composer_editor())
                    .child(components::composer_toolbar().child(components::composer_submit())),
            ),
        )
        .child(set("set-none", None))
        .child(set("set-empty", Some("")))
        .child(set("set-words", Some("The agent is offline.")))
        .child(text(move || format!("Error: {:?}", error.get().as_deref())))
}

#[test]
fn an_error_line_shows_only_with_words() {
    let mut app = start::<Errors>();
    app.wait_for("id:composer:editor").unwrap();
    app.wait_for("Error: None").unwrap();
    let height = |app: &Headless| {
        app.screen()
            .layout("id:composer-box")
            .unwrap()
            .expect("the composer is laid out")
            .bounds
            .size
            .height
            .0
    };
    let gone = |app: &mut Headless| {
        app.wait_for_gone("Retry", std::time::Duration::from_secs(1))
            .unwrap()
    };
    gone(&mut app);
    let bare = height(&app);

    // Empty from none: no line, so no icon or Retry alone either.
    app.press("id:set-empty").unwrap();
    app.wait_for("Error: Some(\"\")").unwrap();
    gone(&mut app);
    assert_eq!(height(&app), bare);

    app.press("id:set-words").unwrap();
    app.wait_for("The agent is offline.").unwrap();
    app.wait_for("Retry").unwrap();
    assert!(height(&app) > bare);

    // Empty from words: the line goes.
    app.press("id:set-empty").unwrap();
    app.wait_for("Error: Some(\"\")").unwrap();
    gone(&mut app);
    assert_eq!(height(&app), bare);

    app.press("id:set-words").unwrap();
    app.wait_for("Retry").unwrap();
    app.press("id:set-none").unwrap();
    app.wait_for("Error: None").unwrap();
    gone(&mut app);
    assert_eq!(height(&app), bare);
}

/// A file whose upload failed with no words for why.
#[component]
fn FailedWithoutWords() -> impl IntoElement {
    let value = vec![ComposerPart::attachment(ComposerAttachment {
        id: "a".into(),
        name: "big.pdf".into(),
        upload: Some(components::ComposerUpload {
            error: Some("".into()),
            ..Default::default()
        }),
        ..Default::default()
    })];
    let retried = signal(String::new());
    view()
        .child(
            components::composer()
                .value(move || Some(value.clone()))
                .retries_attachments(true)
                .on_retry_attachment(move |id: &SharedString| retried.set(id.to_string()))
                .child(components::composer_attachments())
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Retried: {}", retried.get())))
}

#[test]
fn a_failed_file_without_words_still_offers_retry() {
    let mut app = start::<FailedWithoutWords>();
    app.wait_for("big.pdf").unwrap();
    // Failed, not uploading: the reader is not left waiting.
    app.wait_for_gone("Uploading", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("label:Retry big.pdf").unwrap();
    app.wait_for("Retried: a").unwrap();
}

#[component]
fn Narrow() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    view()
        .p_4()
        .w(px(390.0))
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_tools().child(text("Wide tool")))
                        .child(components::composer_submit()),
                ),
        )
        .child(nsh_base::button().test_id("outside").child("Outside"))
}

#[test]
fn a_narrow_composer_is_one_line_at_rest_and_two_rows_in_use() {
    let mut app = start::<Narrow>();
    app.wait_for("id:composer:editor").unwrap();
    let frame = |screen: &nsh_testing::Screen| {
        screen
            .layout("id:composer:frame")
            .unwrap()
            .map_or(0.0, |n| n.bounds.size.height.0)
    };
    let second = std::time::Duration::from_secs(1);
    // Under 448 points: a 44-point pill, its add button, its tools away.
    app.wait_for("label:Add and settings").unwrap();
    app.wait_until("a pill", second, |s| frame(s) == 44.0)
        .unwrap();
    assert!(!app.screen().shows("Wide tool"));
    // In use: the text over add and send.
    app.type_text("id:composer:editor", "").unwrap();
    app.wait_until("two rows", second, |s| frame(s) == 84.0)
        .unwrap();
    // Left with nothing in it: one line again.
    app.press("id:outside").unwrap();
    app.wait_until("a pill again", second, |s| frame(s) == 44.0)
        .unwrap();
}

#[component]
fn Recall() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let sent = signal(String::new());
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .history(vec![
                    vec![ComposerPart::text("Bump the version")],
                    vec![ComposerPart::text("Run the checks")],
                ])
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    sent.set(text_of(&s.value));
                    value.set(Vec::new());
                })
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_history_hint())
                        .child(components::composer_submit()),
                ),
        )
        .child(text(move || format!("Draft: {}", text_of(&value.get()))))
        .child(text(move || format!("Sent: {}", sent.get())))
}

#[test]
fn up_recalls_sent_messages_and_escape_returns_to_the_draft() {
    let mut app = start::<Recall>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("up").unwrap();
    app.wait_for("Draft: Bump the version").unwrap();
    app.press_key("up").unwrap();
    app.wait_for("Draft: Run the checks").unwrap();
    app.wait_for("2 of 2 sent · ↓ newer · esc back to draft")
        .unwrap();
    app.press_key("down").unwrap();
    app.wait_for("Draft: Bump the version").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("Draft: ").unwrap();
    // An edit keeps what was recalled.
    app.press_key("up").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: Bump the version!").unwrap();
}

#[test]
fn return_in_a_code_fence_keeps_its_indent_and_closes_it_after_two_blank_lines() {
    let mut app = start::<Chat>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "```").unwrap();
    app.press_key("enter").unwrap();
    app.type_text("id:composer:editor", "  a").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Draft: ```\n  a\n  ").unwrap();
    // Two blank lines: the fence closes, nothing is sent.
    app.press_key("backspace").unwrap();
    app.press_key("backspace").unwrap();
    app.press_key("enter").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Draft: ```\n  a\n```\n").unwrap();
    app.type_text("id:composer:editor", "done").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: ```\n  a\n```\ndone").unwrap();
}

#[component]
fn Mentions() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let sent = signal(String::new());
    let file = |id: &'static str, label: &'static str| components::ComposerSuggestion {
        id: id.into(),
        label: label.into(),
        trigger: "@".into(),
        ..Default::default()
    };
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .suggestions(vec![file("f1", "app.ts"), file("f2", "app.test.ts")])
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    let chips = s.value.iter().filter(|p| p.mention.is_some()).count();
                    sent.set(format!("{} ({chips} chip)", text_of(&s.value)));
                    value.set(Vec::new());
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Sent: {}", sent.get())))
}

#[test]
fn a_trigger_lists_suggestions_and_return_puts_a_mention_chip_in_the_text() {
    let mut app = start::<Mentions>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Look at @app").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.wait_for("2 suggestions").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(1))
        .unwrap();
    app.type_text("id:composer:editor", "please").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: Look at @app.test.ts please (1 chip)")
        .unwrap();
    // Escape closes a list; Return then sends the text as it is.
    app.type_text("id:composer:editor", "@zzz").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(1))
        .unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: @zzz (0 chip)").unwrap();
}

/// A composer whose mic the test answers: its recorder starts at once and
/// makes out "check acme", or fails once.
#[component]
fn Dictation() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let cancels = signal(0u32);
    let fail = signal(false);
    let mic = component_ref::<components::ComposerVoice>();
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |_: &components::ComposerSubmission| value.set(Vec::new()))
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_spacer())
                        .child(
                            components::composer_voice()
                                .component_ref(&mic)
                                .on_start(move |take: &u32| {
                                    if let Some(m) = mic.api::<components::ComposerVoiceMethods>() {
                                        m.started(*take);
                                    }
                                })
                                .on_finish(move |take: &u32| {
                                    if let Some(m) = mic.api::<components::ComposerVoiceMethods>() {
                                        if fail.get_untracked() {
                                            fail.set(false);
                                            m.finish_failed(*take);
                                        } else {
                                            m.finished(*take, Some("check acme".into()));
                                        }
                                    }
                                })
                                .on_cancel(move || cancels.update(|n| *n += 1)),
                        )
                        .child(components::composer_submit()),
                ),
        )
        .child(text(move || format!("Draft: {}", text_of(&value.get()))))
        .child(text(move || format!("Cancels: {}", cancels.get())))
        .child(
            nsh_base::button()
                .test_id("fail")
                .child("Fail")
                .on_press(move || fail.set(true)),
        )
}

#[test]
fn idle_composer_names_its_toolbar_and_omits_inactive_alerts_and_actions() {
    let mut app = start::<Dictation>();
    app.wait_for("id:composer:microphone").unwrap();
    let screen = app.screen();
    let toolbar = screen
        .accessibility(Some("id:composer:toolbar"))
        .unwrap()
        .unwrap();
    assert_eq!(toolbar.name, "Composer actions");
    let mut pending = vec![screen.accessibility(None).unwrap().unwrap()];
    while let Some(node) = pending.pop() {
        assert_ne!(node.role, Some(AccessibilityRole::Alert));
        assert!(!matches!(
            node.name.as_str(),
            "Cancel" | "Done" | "Keep as text" | "Retry" | "Stop"
        ));
        pending.extend(node.children);
    }
}

#[test]
fn a_take_goes_in_at_the_caret_spaced_and_escape_drops_it() {
    let mut app = start::<Dictation>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Please").unwrap();
    app.press("label:Voice input").unwrap();
    app.wait_for("Listening…").unwrap();
    // Recording: the time and the wave over the text, Done focused.
    app.wait_for("id:composer:recording").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Draft: Please check acme").unwrap();
    // The caret after the words, in the text.
    app.press_key("x").unwrap();
    app.wait_for("Draft: Please check acmex").unwrap();
    // Escape drops a take, the draft as it was.
    app.press("label:Voice input").unwrap();
    app.wait_for("Listening…").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("Cancels: 1").unwrap();
    app.wait_for("Draft: Please check acmex").unwrap();
}

#[test]
fn words_that_fail_keep_the_take_for_retry() {
    let mut app = start::<Dictation>();
    app.wait_for("id:composer:editor").unwrap();
    app.press("id:fail").unwrap();
    app.press("label:Voice input").unwrap();
    app.wait_for("Listening…").unwrap();
    app.press("label:Done").unwrap();
    app.wait_for("role:alert").unwrap();
    app.press("label:Retry").unwrap();
    app.wait_for("Draft: check acme").unwrap();
}

/// A composer holding files in each state, a link and a quote.
#[component]
fn Files() -> impl IntoElement {
    let file =
        |id: &'static str, name: &'static str, upload: Option<components::ComposerUpload>| {
            ComposerPart::attachment(ComposerAttachment {
                id: id.into(),
                name: name.into(),
                upload,
                ..Default::default()
            })
        };
    let value = signal(vec![
        file(
            "a",
            "notes.txt",
            Some(components::ComposerUpload {
                progress: Some(0.64),
                ..Default::default()
            }),
        ),
        file(
            "b",
            "big.mov",
            Some(components::ComposerUpload {
                error: Some("Too large".into()),
                ..Default::default()
            }),
        ),
        ComposerPart::text("see "),
        ComposerPart {
            link: Some(components::ComposerLink {
                url: "https://example.com/guide".into(),
                title: Some("The guide".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ComposerPart {
            quote: Some(components::ComposerQuote {
                text: "Quoted words".into(),
                source: None,
                ..Default::default()
            }),
            ..Default::default()
        },
    ]);
    let retried = signal(String::new());
    view()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .retries_attachments(true)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_retry_attachment(move |id: &SharedString| retried.set(id.to_string()))
                .child(components::composer_attachments())
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Retried: {}", retried.get())))
        .child(text(move || {
            format!(
                "Files: {}",
                value.with(|v| v.iter().filter(|p| p.attachment.is_some()).count())
            )
        }))
        .child(text(move || format!("Text: {}", text_of(&value.get()))))
}

#[test]
fn files_show_their_upload_and_chips_keep_their_parts() {
    let mut app = start::<Files>();
    app.wait_for("Uploading · 64%").unwrap();
    app.wait_for("id:attachment:a:progress").unwrap();
    app.wait_for("Too large").unwrap();
    app.wait_for("id:editable-chip:https://example.com/guide")
        .unwrap();
    app.wait_for("Text: see https://example.com/guide> Quoted words\n\n")
        .unwrap();
    app.press("label:Retry big.mov").unwrap();
    app.wait_for("Retried: b").unwrap();
    app.press("label:Remove notes.txt").unwrap();
    app.wait_for("Files: 1").unwrap();
}

/// A composer with a long draft: past eight lines it offers Expand.
#[component]
fn Long() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text(
        ["A line 3.14 1.25 don't \u{4e2d}\u{6587}\u{6d4b}\u{8bd5}"; 12].join("\n"),
    )]);
    components::composer()
        .value(move || Some(value.get()))
        .on_value_change(move |e: &components::ComposerEvent| {
            if let components::ComposerEvent::ValueChange(v, _) = e {
                value.set(v.clone());
            }
        })
        .child(components::composer_editor())
        .child(components::composer_toolbar().child(components::composer_submit()))
}

#[test]
fn tab_from_an_overflowing_draft_reaches_expand_before_the_toolbar() {
    let mut app = start::<Long>();
    app.wait_for("label:Expand").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("tab").unwrap();
    app.settle();
    app.press_key("space").unwrap();
    app.wait_for("id:composer:expanded-header").unwrap();
}

#[test]
fn a_long_draft_expands_and_collapses() {
    let mut app = start::<Long>();
    app.wait_for("label:Expand").unwrap();
    app.press("label:Expand").unwrap();
    app.wait_for("id:composer:expanded-header").unwrap();
    let expected = if cfg!(target_vendor = "apple") {
        84
    } else {
        108
    };
    app.wait_for(&format!("Draft · {expected} words")).unwrap();
    app.press("label:Collapse").unwrap();
    app.wait_for("label:Expand").unwrap();
}

#[test]
fn accept_reads_types_wildcards_and_extensions() {
    use components::composer_accepts;
    assert!(composer_accepts(None, "a.txt", "text/plain"));
    assert!(composer_accepts(
        Some("image/*,.PDF"),
        "spec.pdf",
        "application/pdf"
    ));
    assert!(composer_accepts(Some("image/*"), "a.png", "image/png"));
    assert!(!composer_accepts(
        Some("image/*"),
        "notes.txt",
        "text/plain"
    ));
    assert!(composer_accepts(Some("text/plain"), "x", "text/plain"));
}

/// A button before a composer.
#[component]
fn Before() -> impl IntoElement {
    let pressed = signal(0u32);
    view()
        .child(
            nsh_base::button()
                .test_id("before")
                .child("Before")
                .on_press(move || pressed.update(|n| *n += 1)),
        )
        .child(
            components::composer()
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Pressed: {}", pressed.get())))
}

#[test]
fn shift_tab_leaves_the_text_backwards() {
    let mut app = start::<Before>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "draft").unwrap();
    app.press_key("shift+tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Pressed: 1").unwrap();
}

/// A composer whose app resolves pasted addresses: "Resolve" answers with
/// a title, "Reject" with nothing.
#[component]
fn Links() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let at_add = signal(ComposerValue::new());
    let asked = signal(String::new());
    let me = component_ref::<components::Composer>();
    let answer = move |title: Option<&'static str>| {
        if let Some(m) = me.api::<components::ComposerMethods>() {
            m.resolved(
                asked.get_untracked(),
                title.map(|t| components::ComposerLink {
                    url: asked.get_untracked().into(),
                    title: Some(t.into()),
                    ..Default::default()
                }),
            );
        }
    };
    view()
        .flex_1()
        .justify_end()
        .child(
            components::composer()
                .component_ref(&me)
                .value(move || Some(value.get()))
                .resolves_links(true)
                .on_add_files(move |p: &components::ComposerAddFiles| {
                    at_add.set(value.get());
                    value.update(|v| v.insert(0, pasted_attachment(p)));
                })
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_resolve_link(move |url: &SharedString| {
                    asked.set(url.to_string());
                    match url.as_str() {
                        "https://example.com/cached" => answer(Some("Cached")),
                        "https://example.com/plain" => answer(None),
                        _ => {}
                    }
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Asked: {}", asked.get())))
        .child(text(move || format!("At add: {}", text_of(&at_add.get()))))
        .child(text(move || format!("Files: {}", files_of(&value.get()))))
        .child(text(move || {
            let links: Vec<String> = value.with(|v| {
                v.iter()
                    .filter_map(|p| p.link.as_ref())
                    .map(|l| {
                        format!(
                            "{} {} {}",
                            l.url,
                            l.title.as_deref().unwrap_or("-"),
                            if l.resolving { "resolving" } else { "done" }
                        )
                    })
                    .collect()
            });
            format!("Links: {}", links.join(", "))
        }))
        .child(text(move || format!("Draft: {}", text_of(&value.get()))))
        .child(
            nsh_base::button()
                .test_id("resolve")
                .child("Resolve")
                .on_press(move || answer(Some("Build guide"))),
        )
        .child(
            nsh_base::button()
                .test_id("reject")
                .child("Reject")
                .on_press(move || answer(None)),
        )
}

#[test]
fn mixed_url_paste_keeps_a_synchronous_title_or_plain_text_fallback() {
    for path in ["cached", "plain"] {
        let mut app = start::<Links>();
        let editor = "id:composer:editor";
        let url = format!("https://example.com/{path}");
        let mut event = mixed_paste();
        event.text = url.clone();
        app.wait_for(editor).unwrap();
        app.type_text(editor, "ab").unwrap();
        app.press_key("left").unwrap();
        app.paste(editor, &event).unwrap();
        app.wait_for(&format!("Asked: {url}")).unwrap();
        app.type_text(editor, "!").unwrap();
        let links = if path == "cached" {
            format!("Links: {url} Cached done")
        } else {
            "Links: ".to_owned()
        };
        app.wait_for(&links).unwrap();
        app.wait_for(&format!("Draft: a{url}!b")).unwrap();
        app.wait_for("Files: image.png").unwrap();
    }
}

#[test]
fn mixed_url_paste_publishes_the_link_before_adding_files() {
    let mut app = start::<Links>();
    let editor = "id:composer:editor";
    let url = "https://example.com/guide";
    let mut event = mixed_paste();
    event.text = url.into();
    app.wait_for(editor).unwrap();
    app.type_text(editor, "ab").unwrap();
    app.press_key("left").unwrap();
    app.paste(editor, &event).unwrap();
    app.wait_for(&format!("At add: a{url}b")).unwrap();
    app.wait_for(&format!("Asked: {url}")).unwrap();
    app.wait_for(&format!("Links: {url} - resolving")).unwrap();
    app.type_text(editor, "!").unwrap();
    app.press("id:resolve").unwrap();
    app.wait_for(&format!("Links: {url} Build guide done"))
        .unwrap();
    app.wait_for(&format!("Draft: a{url}!b")).unwrap();
    app.wait_for("Files: image.png").unwrap();
}

#[test]
fn a_pasted_address_is_a_link_the_app_resolves_or_its_address_again() {
    let mut app = start::<Links>();
    let url = "https://example.com/guide";
    let paste = |text: &str| {
        let mut e = nsh_core::PasteEvent::default();
        e.text = text.into();
        e
    };
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Read ").unwrap();
    app.paste("id:composer:editor", &paste(url)).unwrap();
    app.wait_for(&format!("Asked: {url}")).unwrap();
    app.wait_for(&format!("Links: {url} - resolving")).unwrap();
    app.wait_for("role:group[Paste as]").unwrap();
    app.wait_for("role:progressbar[Resolving link]").unwrap();
    // Plain text puts the address back; Link makes it a chip again, still
    // resolving.
    app.press("label:Plain text").unwrap();
    app.wait_for(&format!("Draft: Read {url}")).unwrap();
    app.wait_for("Links: ").unwrap();
    app.press("label:Link").unwrap();
    app.wait_for(&format!("Links: {url} - resolving")).unwrap();
    // The app's answer (a press elsewhere puts the bar away).
    app.press("id:resolve").unwrap();
    app.wait_for(&format!("Links: {url} Build guide done"))
        .unwrap();
    app.wait_for_gone("role:group[Paste as]", std::time::Duration::from_secs(5))
        .unwrap();
    // An address the app cannot resolve is its address.
    app.type_text("id:composer:editor", " and ").unwrap();
    app.paste("id:composer:editor", &paste("https://example.com/other"))
        .unwrap();
    app.wait_for("Asked: https://example.com/other").unwrap();
    app.press("id:reject").unwrap();
    app.wait_for(&format!("Links: {url} Build guide done"))
        .unwrap();
    app.wait_for("Draft: Read https://example.com/guide and https://example.com/other")
        .unwrap();
}

#[component]
fn Folding() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let width = signal(600.0f32);
    view()
        .child(
            nsh_base::button()
                .test_id("narrow")
                .child("Narrow")
                .on_press(move || width.set(400.0)),
        )
        .child(
            view().w(move || px(width.get())).child(
                components::composer()
                    .value(move || Some(value.get()))
                    .one_line(Some(false))
                    .fold_tools(true)
                    .tool_items(vec![components::ComposerToolItem {
                        id: "mode".into(),
                        label: "Permissions".into(),
                        value: Some("Ask first".into()),
                        ..Default::default()
                    }])
                    .on_value_change(move |e: &components::ComposerEvent| {
                        if let components::ComposerEvent::ValueChange(v, _) = e {
                            value.set(v.clone());
                        }
                    })
                    .child(components::composer_editor())
                    .child(
                        components::composer_toolbar()
                            .child(
                                components::composer_tools()
                                    .child(text("Permissions: Ask first").test_id("tool")),
                            )
                            .child(components::composer_submit()),
                    ),
            ),
        )
}

#[test]
fn fold_tools_puts_the_tools_behind_options_under_448_points() {
    let mut app = start::<Folding>();
    app.wait_for("id:tool").unwrap();
    assert!(!app.screen().matches("label:Options").unwrap());
    app.press("id:narrow").unwrap();
    app.wait_for("label:Options").unwrap();
    app.wait_for_gone("id:tool", std::time::Duration::from_secs(2))
        .unwrap();
    app.press("label:Options").unwrap();
    app.wait_for("role:button[Permissions: Ask first]").unwrap();
}

#[component]
fn ContextCost() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Check the release")]);
    view().flex_1().justify_end().p_8().child(
        components::composer()
            .value(move || Some(value.get()))
            .one_line(Some(false))
            .on_value_change(move |e: &components::ComposerEvent| {
                if let components::ComposerEvent::ValueChange(v, _) = e {
                    value.set(v.clone());
                }
            })
            .child(components::composer_editor())
            .child(
                components::composer_toolbar()
                    .child(view().flex_1())
                    .child(
                        components::usage_meter_breakdown()
                            .test_id(Some("context".into()))
                            .label("Context")
                            .value(40.0)
                            .value_text(Some("40%".into()))
                            .title(Some("Context window".into())),
                    )
                    .child(components::composer_submit()),
            ),
    )
}

#[test]
fn a_breakdown_in_a_composer_ends_at_send_8_points_above_it() {
    let mut app = start::<ContextCost>();
    app.wait_for("id:context").unwrap();
    app.press("id:context").unwrap();
    app.wait_for("role:dialog[Context window]").unwrap();
    app.wait_until("placed", std::time::Duration::from_secs(2), |s| {
        let (Ok(Some(popup)), Ok(Some(send)), Ok(Some(frame))) = (
            s.layout("role:dialog[Context window]"),
            s.layout("id:composer:submit"),
            s.layout("id:composer:frame"),
        ) else {
            return false;
        };
        let (p, send, frame) = (popup.bounds, send.bounds, frame.bounds);
        (p.origin.x.0 + p.size.width.0 - send.origin.x.0).abs() < 1.0
            && (p.origin.y.0 + p.size.height.0 + 8.0 - frame.origin.y.0).abs() < 1.0
    })
    .unwrap();
}

#[test]
fn the_paste_bar_stands_at_the_address_and_a_press_elsewhere_puts_it_away() {
    let mut app = start::<Links>();
    let paste = |text: &str| {
        let mut e = nsh_core::PasteEvent::default();
        e.text = text.into();
        e
    };
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Read the notes in ")
        .unwrap();
    app.paste("id:composer:editor", &paste("https://example.com/guide"))
        .unwrap();
    app.wait_for("role:group[Paste as]").unwrap();
    // Over the composer's top edge (4 points into it), its start 4 points
    // before the address's, well past the composer's start.
    app.wait_until("at the address", std::time::Duration::from_secs(2), |s| {
        let (Ok(Some(bar)), Ok(Some(frame))) = (
            s.layout("role:group[Paste as]"),
            s.layout("id:composer:frame"),
        ) else {
            return false;
        };
        let (b, f) = (bar.bounds, frame.bounds);
        (b.origin.y.0 + b.size.height.0 - 4.0 - f.origin.y.0).abs() < 1.0
            && b.origin.x.0 > f.origin.x.0 + 60.0
    })
    .unwrap();
    app.press("id:resolve").unwrap();
    app.wait_for_gone("role:group[Paste as]", std::time::Duration::from_secs(2))
        .unwrap();
}

fn files_of(value: &ComposerValue) -> String {
    value
        .iter()
        .filter_map(|p| p.attachment.as_ref().map(|a| a.name.as_str()))
        .collect::<Vec<_>>()
        .join(",")
}

#[component]
fn RevisionControlled() -> impl IntoElement {
    let me = component_ref();
    let state = signal(components::ComposerRevisionedValue::default());
    let pending = stored(std::collections::VecDeque::<(ComposerValue, u32)>::new());
    let latest_seen_rev = stored(0u32);
    let latest_rev = signal(0u32);
    let latest = signal(String::new());
    let latest_files = signal(String::new());
    let latest_link = signal(None::<components::ComposerLink>);
    let sent = signal(String::new());
    let sent_files = signal(String::new());
    let sent_count = signal(0u32);
    let set_state = move |value: ComposerValue, revision: u32| {
        state.set(components::ComposerRevisionedValue { value, revision });
    };
    view()
        .child(
            components::composer()
                .component_ref(&me)
                .revisioned_value(move || Some(state.get()))
                .resolves_links(true)
                .on_resolve_link(move |url: &SharedString| {
                    let methods = me.api::<components::ComposerMethods>().unwrap();
                    methods.resolved(
                        url.to_string(),
                        Some(components::ComposerLink {
                            url: url.clone(),
                            title: Some("Cached".into()),
                            ..Default::default()
                        }),
                    );
                })
                .on_add_files(move |p: &components::ComposerAddFiles| {
                    me.api::<components::ComposerMethods>()
                        .unwrap()
                        .attach(vec![pasted_attachment(p)]);
                })
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, rev) = e {
                        latest_seen_rev.replace(*rev);
                        latest_rev.set(*rev);
                        latest.set(text_of(v));
                        latest_files.set(files_of(v));
                        latest_link.set(v.iter().find_map(|p| p.link.clone()));
                        pending.with(|q| q.push_back((v.clone(), *rev)));
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    sent.set(text_of(&s.value));
                    sent_files.set(files_of(&s.value));
                    sent_count.update(|n| *n += 1);
                })
                .child(components::composer_attachments())
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(
            nsh_base::button()
                .test_id("flush-oldest")
                .child("Flush oldest")
                .on_press(move || {
                    if let Some((v, rev)) = pending.with(|q| q.pop_front()) {
                        set_state(v, rev);
                    }
                }),
        )
        .child(
            nsh_base::button()
                .test_id("flush-second")
                .child("Flush second")
                .on_press(move || {
                    if let Some((v, rev)) = pending.with(|q| q.remove(1)) {
                        set_state(v, rev);
                    }
                }),
        )
        .child(
            nsh_base::button()
                .test_id("flush-latest")
                .child("Flush latest")
                .on_press(move || {
                    if let Some((v, rev)) = pending.with(|q| {
                        let last = q.pop_back();
                        q.clear();
                        last
                    }) {
                        set_state(v, rev);
                    }
                }),
        )
        .child(
            nsh_base::button()
                .test_id("trim-latest")
                .child("Trim latest")
                .on_press(move || {
                    if let Some((v, rev)) = pending.with(|q| {
                        let last = q.pop_back();
                        q.clear();
                        last
                    }) {
                        let trimmed: ComposerValue = v
                            .into_iter()
                            .map(|mut p| {
                                if let Some(t) = &mut p.text {
                                    *t = t.trim_end().to_owned().into();
                                }
                                p
                            })
                            .collect();
                        set_state(trimmed, rev);
                    }
                }),
        )
        .child(
            nsh_base::button()
                .test_id("deliver-stale-a")
                .child("Deliver stale a")
                .on_press(move || {
                    set_state(vec![ComposerPart::text("a")], 1);
                }),
        )
        .child(
            nsh_base::button()
                .test_id("deliver-stale-empty")
                .child("Deliver stale empty")
                .on_press(move || {
                    set_state(Vec::new(), 0);
                }),
        )
        .child(
            nsh_base::button()
                .test_id("unacked-reset")
                .child("Unacked reset")
                .on_press(move || {
                    let rev = state.with_untracked(|s| s.revision);
                    set_state(Vec::new(), rev);
                }),
        )
        .child(
            nsh_base::button()
                .test_id("attach-file")
                .child("Attach file")
                .on_press(move || {
                    if let Some(m) = me.api::<components::ComposerMethods>() {
                        m.attach(vec![ComposerPart::attachment(ComposerAttachment {
                            id: "f1".into(),
                            name: "spec.txt".into(),
                            ..Default::default()
                        })]);
                    }
                }),
        )
        .child(
            nsh_base::button()
                .test_id("deliver-future-intent")
                .child("Deliver future intent")
                .on_press(move || {
                    set_state(vec![ComposerPart::text("Forged parent")], 99);
                }),
        )
        .child(
            nsh_base::button()
                .test_id("reset")
                .child("Reset")
                .on_press(move || {
                    pending.with(std::collections::VecDeque::clear);
                    set_state(Vec::new(), latest_seen_rev.with(|r| *r));
                }),
        )
        .child(
            nsh_base::button()
                .test_id("replace")
                .child("Replace")
                .on_press(move || {
                    pending.with(std::collections::VecDeque::clear);
                    set_state(
                        vec![ComposerPart::text("Replaced externally")],
                        latest_seen_rev.with(|r| *r),
                    );
                }),
        )
        .child(text(move || format!("Latest: {}", latest.get())))
        .child(text(move || format!("LatestFiles: {}", latest_files.get())))
        .child(text(move || {
            let link = latest_link.get().unwrap_or_default();
            let title = link.title.unwrap_or_default();
            format!("Title: {title} {}", link.resolving)
        }))
        .child(text(move || format!("LatestRev: {}", latest_rev.get())))
        .child(text(move || format!("Sent: {}", sent.get())))
        .child(text(move || format!("SentFiles: {}", sent_files.get())))
        .child(text(move || format!("SentCount: {}", sent_count.get())))
        .child(text(move || {
            format!("Value: {}", text_of(&state.with(|s| s.value.clone())))
        }))
        .child(text(move || format!("Rev: {}", state.with(|s| s.revision))))
}

#[test]
fn stale_controlled_value_echo_does_not_clobber_newer_typing() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Keep this draft")
        .unwrap();
    app.wait_for("Latest: Keep this draft").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: Keep this draft").unwrap();

    // Two edits happen before the host echoes the first one back.
    app.type_text("id:composer:editor", " ").unwrap();
    app.wait_for("Latest: Keep this draft ").unwrap();
    app.type_text("id:composer:editor", "and").unwrap();
    app.wait_for("Latest: Keep this draft and").unwrap();

    // Delivering the older revision must not revert the editor or move the caret.
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Value: Keep this draft ").unwrap();
    app.type_text("id:composer:editor", " continue").unwrap();
    app.wait_for("Latest: Keep this draft and continue")
        .unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: Keep this draft and continue").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: Keep this draft and continue").unwrap();

    // A genuine external replacement still updates the editor and places the caret at the end.
    app.type_text("id:composer:editor", "stale").unwrap();
    app.wait_for("Latest: stale").unwrap();
    app.press("id:replace").unwrap();
    app.wait_for("Value: Replaced externally").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: Replaced externally!").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: Replaced externally!").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: Replaced externally!").unwrap();
}

#[test]
fn controlled_trim_reconciles_editor_and_submit_after_stale_echo() {
    // Case (a): type "a", then " " before parent responds; parent trims to "a".
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.type_text("id:composer:editor", " ").unwrap();
    app.wait_for("Latest: a ").unwrap();

    // Stale echo of "a" (rev 1 < 2) leaves the editor at "a ".
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.wait_for("Value: a").unwrap();

    // Parent acknowledges rev 2 with trimmed "a": editor must reconcile to "a",
    // not keep "a " while submit reads "a".
    app.press("id:trim-latest").unwrap();
    app.wait_for("Rev: 2").unwrap();
    app.wait_for("Value: a").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: a!").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: a!").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: a!").unwrap();
}

#[test]
fn controlled_clear_then_type_does_not_swallow_submit_reset() {
    // Case (b): from "old", clear to [] then type "new"; stale [] is dropped,
    // while an acknowledged submit-reset to [] clears "new".
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "old").unwrap();
    app.wait_for("Latest: old").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: old").unwrap();

    app.type_text("id:composer:editor", "").unwrap();
    for _ in 0..3 {
        app.press_key("backspace").unwrap();
    }
    app.wait_for("Latest: ").unwrap();
    app.type_text("id:composer:editor", "new").unwrap();
    app.wait_for("Latest: new").unwrap();

    // Deliver the 3 stale backspace echoes ending in [] (rev 4 < 5): "new" stays.
    for _ in 0..3 {
        app.press("id:flush-oldest").unwrap();
    }
    app.wait_for("Rev: 4").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: new!").unwrap();

    // Without echoing "new!", the parent resets to [] at the current revision
    // (equal-revision parent intent): the editor must clear rather than swallow [].
    app.press("id:reset").unwrap();
    app.wait_for("Rev: 6").unwrap();
    app.wait_for("Value: ").unwrap();
    app.type_text("id:composer:editor", "after").unwrap();
    app.wait_for("Latest: after").unwrap();
}

#[test]
fn out_of_order_revision_delivery_keeps_newest_text() {
    // Case (c): emit "a" (1), "ab" (2), "abc" (3); deliver (2) then (1).
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.type_text("id:composer:editor", "b").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.type_text("id:composer:editor", "c").unwrap();
    app.wait_for("Latest: abc").unwrap();

    app.press("id:flush-second").unwrap();
    app.wait_for("Rev: 2").unwrap();
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();

    // Editor must still hold "abc".
    app.type_text("id:composer:editor", "d").unwrap();
    app.wait_for("Latest: abcd").unwrap();

    // Even after catching up to rev 4, a late out-of-order rev 1 is dropped.
    app.press("id:flush-latest").unwrap();
    app.wait_for("Rev: 4").unwrap();
    app.press("id:deliver-stale-a").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: abcd!").unwrap();
}

#[test]
fn more_than_64_outstanding_edits_still_drop_oldest_echo() {
    // Case (d): 70 outstanding edits; delivering rev 1 must not overwrite typing.
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    for _ in 0..70 {
        app.type_text("id:composer:editor", "x").unwrap();
    }
    let expected = "x".repeat(70);
    app.wait_for(&format!("Latest: {expected}")).unwrap();

    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for(&format!("Latest: {expected}!")).unwrap();
}

#[test]
fn committed_ime_ignores_stale_echo_and_submits_full_text() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.compose("id:composer:editor", "ni").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.screen().texts().contains(&"Sent: "));
    app.compose("id:composer:editor", "").unwrap();
    app.type_text("id:composer:editor", "你好").unwrap();
    app.wait_for("Latest: 你好").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: 你好!").unwrap();

    // Stale echo of committed IME (rev 1 < 2) must not clobber "!".
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.type_text("id:composer:editor", "?").unwrap();
    app.wait_for("Latest: 你好!?").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: 你好!?").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: 你好!?").unwrap();
}

#[test]
fn pasted_text_ignores_stale_echo_and_submits_full_text() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    let mut paste = nsh_core::PasteEvent::default();
    paste.text = "pasted".into();
    app.paste("id:composer:editor", &paste).unwrap();
    app.wait_for("Latest: pasted").unwrap();
    app.type_text("id:composer:editor", " tail").unwrap();
    app.wait_for("Latest: pasted tail").unwrap();

    // Stale echo of the paste (rev 1 < 2) must not drop " tail".
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("Latest: pasted tail!").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: pasted tail!").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: pasted tail!").unwrap();
}

#[test]
fn immediate_submit_and_eligibility_ignore_stale_echo_and_stale_empty() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.type_text("id:composer:editor", "b").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.type_text("id:composer:editor", "c").unwrap();
    app.wait_for("Latest: abc").unwrap();

    // Acknowledge rev 3 ("abc"), then deliver delayed "a" at rev 1.
    app.press("id:flush-latest").unwrap();
    app.wait_for("Rev: 3").unwrap();
    app.wait_for("Value: abc").unwrap();
    app.press("id:deliver-stale-a").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.wait_for("Value: a").unwrap();

    // Immediate Enter (without typing again) must submit the reconciled "abc",
    // not the stale "a".
    assert!(app.screen().enabled("id:composer:submit").unwrap());
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: abc").unwrap();
    app.wait_for("SentCount: 1").unwrap();

    // Now type "xy", acknowledge it, then deliver a stale empty prop at rev 0:
    // submit must stay enabled and immediate Enter must still submit "xy".
    app.type_text("id:composer:editor", "xy").unwrap();
    app.wait_for("Latest: xy").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Value: xy").unwrap();
    app.press("id:deliver-stale-empty").unwrap();
    app.wait_for("Rev: 0").unwrap();
    app.wait_for("Value: ").unwrap();

    assert!(app.screen().enabled("id:composer:submit").unwrap());
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: xy").unwrap();
    app.wait_for("SentCount: 2").unwrap();
}

#[test]
fn real_enter_reset_rejects_delayed_pre_reset_echo() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "draft").unwrap();
    app.wait_for("Latest: draft").unwrap();

    // Unacknowledged reset (rev left at 0 < 1) must not clear the local draft.
    app.press("id:unacked-reset").unwrap();
    assert!(app.screen().enabled("id:composer:submit").unwrap());

    // Real Enter submits the reconciled draft while the rev-1 echo is still
    // pending; Rust clears the draft locally as a new revision (rev 2) without
    // any parent reset in on_submit.
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: draft").unwrap();
    app.wait_for("SentCount: 1").unwrap();
    app.wait_for("LatestRev: 2").unwrap();
    assert!(!app.screen().enabled("id:composer:submit").unwrap());

    // Delivering the delayed pre-reset echo ("draft", rev 1) must not
    // resurrect the submitted draft or re-enable submission.
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.wait_for("Value: draft").unwrap();
    assert!(!app.screen().enabled("id:composer:submit").unwrap());
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("SentCount: 1").unwrap();

    app.type_text("id:composer:editor", "fresh").unwrap();
    app.wait_for("Latest: fresh").unwrap();
}

#[test]
fn attachment_add_with_pending_typing_preserves_text_and_pairs_revision() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Rev: 1").unwrap();
    app.wait_for("Value: a").unwrap();

    // Type "b" (rev 2) and hold the "ab" echo, then attach a row file before
    // rev 2 is acknowledged.
    app.type_text("id:composer:editor", "b").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.press("id:attach-file").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.wait_for("LatestFiles: spec.txt").unwrap();
    app.wait_for("LatestRev: 3").unwrap();

    // Delayed text echo ("ab", rev 2) must not remove the attachment or drop "b".
    app.press("id:flush-oldest").unwrap();
    app.wait_for("Rev: 2").unwrap();
    app.wait_for("spec.txt").unwrap();

    // Immediate Enter submits both the attachment and "ab".
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: ab").unwrap();
    app.wait_for("SentFiles: spec.txt").unwrap();
}

#[test]
fn attachment_remove_with_pending_typing_preserves_text_and_pairs_revision() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.press("id:attach-file").unwrap();
    app.wait_for("LatestFiles: spec.txt").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("spec.txt").unwrap();

    // Type "b" (hold echo [spec.txt, "ab"]), then remove the row attachment
    // before the text echo is acknowledged.
    app.type_text("id:composer:editor", "b").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.press("label:Remove spec.txt").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.wait_for("LatestFiles: ").unwrap();
    app.wait_for("LatestRev: 4").unwrap();

    // Delayed text echo ([spec.txt, "ab"]) must not resurrect the removed file.
    app.press("id:flush-oldest").unwrap();
    app.wait_for_gone("spec.txt", std::time::Duration::from_secs(1))
        .unwrap();

    // Immediate Enter submits "ab" with no attachments.
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: ab").unwrap();
    app.wait_for("SentFiles: ").unwrap();
}

#[test]
fn interleaved_edit_drops_parent_intent_and_forged_revision_is_rejected() {
    let mut app = start::<RevisionControlled>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "a").unwrap();
    app.wait_for("Latest: a").unwrap();
    app.press("id:flush-latest").unwrap();
    app.wait_for("Rev: 1").unwrap();

    // User types "b" locally (rev 2); before rev 2 is acknowledged, a parent
    // intent carrying rev 1 (or a parent-allocated future rev 99) arrives.
    // Under the single-allocator model, only exact equality with edit_count
    // is accepted, so both are dropped and typing is kept.
    app.type_text("id:composer:editor", "b").unwrap();
    app.wait_for("Latest: ab").unwrap();
    app.press("id:deliver-stale-a").unwrap();
    app.press("id:deliver-future-intent").unwrap();

    assert!(app.screen().enabled("id:composer:submit").unwrap());
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: ab").unwrap();
}

#[component]
fn WrappingRevision() -> impl IntoElement {
    let state = signal(components::ComposerRevisionedValue {
        value: vec![ComposerPart::text("a")],
        revision: u32::MAX,
    });
    let latest_rev = signal(u32::MAX);
    let sent = signal(String::new());
    view()
        .child(
            components::composer()
                .revisioned_value(move || Some(state.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(_, rev) = e {
                        latest_rev.set(*rev);
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| sent.set(text_of(&s.value)))
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(
            nsh_base::button()
                .test_id("deliver-max")
                .child("Deliver max")
                .on_press(move || {
                    state.set(components::ComposerRevisionedValue {
                        value: vec![ComposerPart::text("stale")],
                        revision: u32::MAX,
                    });
                }),
        )
        .child(
            nsh_base::button()
                .test_id("deliver-zero")
                .child("Deliver zero")
                .on_press(move || {
                    state.set(components::ComposerRevisionedValue {
                        value: vec![ComposerPart::text("trimmed")],
                        revision: 0,
                    });
                }),
        )
        .child(text(move || format!("LatestRev: {}", latest_rev.get())))
        .child(text(move || format!("Sent: {}", sent.get())))
}

#[test]
fn wrapping_revision_counter_handles_u32_max_wraparound() {
    let mut app = start::<WrappingRevision>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "b").unwrap();
    // u32::MAX wraps to 0 without saturating.
    app.wait_for("LatestRev: 0").unwrap();
    // Stale u32::MAX is dropped (u32::MAX != 0), while wrapped rev 0 is accepted.
    app.press("id:deliver-max").unwrap();
    app.press("id:deliver-zero").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Sent: trimmed").unwrap();
}

#[component]
fn SendInk() -> impl IntoElement {
    use agentui::theme::color;

    view()
        .child(text("Primary ink").text_color(color::primary_foreground))
        .child(text("Primary fill").text_color(color::primary))
        .child(text("Default ink").text_color(color::foreground))
        .child(text("Muted fill").text_color(color::muted))
        .child(chat())
}

#[test]
fn enabling_send_uses_primary_foreground_in_both_schemes() {
    assert_composer_ink(ComposerStatus::Ready);
}

#[test]
fn follow_up_stop_and_submit_match_their_surfaces_in_both_schemes() {
    assert_composer_ink(ComposerStatus::Running);
}

fn assert_composer_ink(status: ComposerStatus) {
    use nsh_core::platform::ColorScheme;
    for scheme in [ColorScheme::Light, ColorScheme::Dark] {
        let root =
            nsh_testing::windowed_root::<SendInk>().tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.color_scheme = scheme;
        config.environment.idiom = Idiom::Desktop;
        config.viewport = Size::new(px(640.0), px(800.0));
        let mut app = Headless::start(config).unwrap();
        let styles: std::sync::Arc<
            std::sync::Mutex<std::collections::HashMap<nsh_core::NodeId, nsh_core::ViewStyle>>,
        > = Default::default();
        let seen = styles.clone();
        app.observe(move |_, batch| {
            let mut seen = seen.lock().unwrap();
            for item in &batch.items {
                if let nsh_core::MountItem::ViewStyle { id, style } = item {
                    seen.insert(*id, (**style).clone());
                }
            }
        });
        app.wait_for("id:composer:editor").unwrap();
        app.type_text("id:composer:editor", "Hello").unwrap();
        if status == ComposerStatus::Running {
            app.press("id:run").unwrap();
            app.wait_for("id:composer:stop").unwrap();
        }
        app.settle();
        let screen = app.screen();
        assert!(screen.enabled("id:composer:submit").unwrap());
        assert_eq!(screen.count("id:composer:submit-glyph").unwrap(), 1);
        let nodes = screen.layout_nodes();
        let styles = styles.lock().unwrap();
        let style = |name: &str| {
            let node = nodes
                .iter()
                .find(|n| n.test_id.as_deref() == Some(name))
                .unwrap();
            &styles[&node.id]
        };
        let check = |button: &str, glyph: &str, ink: &str, fill: &str| {
            let tint = style(glyph).tint_color;
            let background = style(button).background_color;
            assert_eq!(tint, Some(screen.span_style(ink).unwrap().color));
            assert_eq!(background, screen.span_style(fill).unwrap().color);
            assert_ne!(tint, Some(background));
        };
        if status == ComposerStatus::Running {
            assert!(screen.enabled("id:composer:stop").unwrap());
            check(
                "composer:stop",
                "composer:stop-glyph",
                "text:Primary ink",
                "text:Primary fill",
            );
            check(
                "composer:submit",
                "composer:submit-icon",
                "text:Default ink",
                "text:Muted fill",
            );
        } else {
            check(
                "composer:submit",
                "composer:submit-icon",
                "text:Primary ink",
                "text:Primary fill",
            );
        }
    }
}

#[component]
fn FilePaste() -> impl IntoElement {
    let report = signal(false);
    let draft = signal(String::new());
    let submits = signal(0u32);
    let count = signal(0u32);
    let last = signal(String::new());
    let record = move |kind: &str, files: &[components::ComposerFile], uris: &[String]| {
        count.update(|n| *n += 1);
        last.set(format!("{kind} {} {}", files.len(), uris.join(",")));
    };
    view()
        .child(
            components::composer()
                .attachable(true)
                .paste_behavior(move || {
                    if report.get() {
                        components::ComposerPasteBehavior::Report
                    } else {
                        components::ComposerPasteBehavior::Insert
                    }
                })
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(value, _) = e {
                        draft.set(text_of(value));
                    }
                })
                .on_submit(move |_: &components::ComposerSubmission| submits.update(|n| *n += 1))
                .on_add_files(move |p: &components::ComposerAddFiles| {
                    record("Add", &p.files, &p.uris)
                })
                .on_paste(move |p: &components::ComposerPaste| record("Report", &p.files, &p.uris))
                .child(components::composer_editor()),
        )
        .child(
            nsh_base::button()
                .test_id("report")
                .on_press(move || report.set(true))
                .child("Report mode"),
        )
        .child(text(move || format!("{} {}", count.get(), last.get())))
        .child(text(move || {
            format!(
                "Draft [{}] batches {} sent {}",
                draft.get(),
                count.get(),
                submits.get()
            )
        }))
}

#[test]
fn paste_keeps_mixed_text_at_the_caret_and_skips_finder_names() {
    let mut app = start::<FilePaste>();
    let editor = "id:composer:editor";
    app.wait_for(editor).unwrap();
    let mut plain = nsh_core::PasteEvent::default();
    plain.text = "ab".into();
    app.type_text(editor, "").unwrap();
    app.paste(editor, &plain).unwrap();
    app.wait_for("Draft [ab] batches 0 sent 0").unwrap();
    app.press_key("left").unwrap();

    let mut image = nsh_core::PasteEvent::default();
    image
        .files
        .push(nsh_core::PastedFile::new("image.png", "image/png", vec![1]));
    app.paste(editor, &image).unwrap();
    app.wait_for("Draft [ab] batches 1 sent 0").unwrap();

    let image = mixed_paste();
    app.paste(editor, &image).unwrap();
    app.wait_for("Draft [anoteb] batches 2 sent 0").unwrap();
    app.wait_for("2 Add 1 ").unwrap();

    let mut finder = nsh_core::PasteEvent::default();
    finder.text = "sample.txt".into();
    finder.uris.push("file:///sample.txt".into());
    app.paste(editor, &finder).unwrap();
    app.wait_for("Draft [anoteb] batches 3 sent 0").unwrap();
    app.wait_for("3 Add 0 file:///sample.txt").unwrap();

    app.press("id:report").unwrap();
    app.paste(editor, &image).unwrap();
    app.wait_for("Draft [anoteb] batches 4 sent 0").unwrap();
    app.wait_for("4 Report 1 ").unwrap();
}

fn pasted_attachment(p: &components::ComposerAddFiles) -> ComposerPart {
    assert_eq!(p.files.len(), 1);
    ComposerPart::attachment(ComposerAttachment {
        id: "a1".into(),
        name: p.files[0].name.clone(),
        ..Default::default()
    })
}

fn mixed_paste() -> nsh_core::PasteEvent {
    let mut event = nsh_core::PasteEvent::default();
    event.text = "note".into();
    event.html = "<p>formatted</p>".into();
    event
        .files
        .push(nsh_core::PastedFile::new("image.png", "image/png", vec![1]));
    event
}

#[test]
fn controlled_paste_delivers_text_before_the_parent_adds_files() {
    let mut app = start::<Chat>();
    let editor = "id:composer:editor";
    app.wait_for(editor).unwrap();
    app.type_text(editor, "ab").unwrap();
    app.press_key("left").unwrap();
    app.paste(editor, &mixed_paste()).unwrap();
    app.wait_for("At add: anoteb").unwrap();
    app.type_text(editor, "!").unwrap();
    app.wait_for("Draft: anote!b").unwrap();
    app.wait_for("Files: image.png").unwrap();
}

#[test]
fn mixed_url_paste_keeps_a_synchronous_title_after_revisioned_attach() {
    let mut app = start::<RevisionControlled>();
    let editor = "id:composer:editor";
    let url = "https://example.com/cached";
    let mut event = mixed_paste();
    event.text = url.into();
    app.wait_for(editor).unwrap();
    app.type_text(editor, "ab").unwrap();
    app.press_key("left").unwrap();
    app.paste(editor, &event).unwrap();
    app.type_text(editor, "!").unwrap();
    app.wait_for("Title: Cached false").unwrap();
    app.wait_for(&format!("Latest: a{url}!b")).unwrap();
    app.wait_for("LatestFiles: image.png").unwrap();
}

#[test]
fn revisioned_paste_attaches_to_the_new_draft_and_keeps_the_caret() {
    let mut app = start::<RevisionControlled>();
    let editor = "id:composer:editor";
    app.wait_for(editor).unwrap();
    let mut plain = nsh_core::PasteEvent::default();
    plain.text = "ab".into();
    app.type_text(editor, "").unwrap();
    app.paste(editor, &plain).unwrap();
    app.wait_for("LatestRev: 1").unwrap();
    app.press_key("left").unwrap();
    app.paste(editor, &mixed_paste()).unwrap();
    app.wait_for("Latest: anoteb").unwrap();
    app.wait_for("LatestRev: 3").unwrap();
    app.type_text(editor, "!").unwrap();
    app.wait_for("Latest: anote!b").unwrap();
    app.wait_for("LatestRev: 4").unwrap();
    app.wait_for("LatestFiles: image.png").unwrap();
    app.wait_for("SentCount: 0").unwrap();
}

#[test]
fn oversized_paste_replaces_the_selection_only_when_it_has_text() {
    let mut app = start::<FilePaste>();
    let editor = "id:composer:editor";
    app.wait_for(editor).unwrap();
    app.type_text(editor, "axb").unwrap();
    app.press_key("left").unwrap();
    app.press_key("shift+left").unwrap();
    let mut event = nsh_core::PasteEvent::default();
    event
        .too_large
        .push(nsh_core::PastedFile::new("large.png", "image/png", vec![]));
    app.paste(editor, &event).unwrap();
    app.wait_for("Draft [axb] batches 1 sent 0").unwrap();
    event.text = "note".into();
    app.paste(editor, &event).unwrap();
    app.wait_for("Draft [anoteb] batches 2 sent 0").unwrap();
    app.type_text(editor, "!").unwrap();
    app.wait_for("Draft [anote!b] batches 2 sent 0").unwrap();
}

#[test]
fn mixed_paste_during_composition_survives_commit_and_cancel() {
    for committed in ["你", ""] {
        let mut app = start::<FilePaste>();
        let editor = "id:composer:editor";
        app.wait_for(editor).unwrap();
        app.type_text(editor, "ab").unwrap();
        app.press_key("left").unwrap();
        app.compose(editor, "ni").unwrap();
        app.paste(editor, &mixed_paste()).unwrap();
        app.compose(editor, "").unwrap();
        if !committed.is_empty() {
            app.type_text(editor, committed).unwrap();
        }
        app.type_text(editor, "!").unwrap();
        app.wait_for(&format!("Draft [anote{committed}!b] batches 1 sent 0"))
            .unwrap();
    }
}

#[test]
fn finder_and_mixed_file_pastes_each_emit_one_batch_in_both_modes() {
    let mut app = start::<FilePaste>();
    let editor = "id:composer:editor";
    app.wait_for(editor).unwrap();
    for (kind, start) in [("Add", 1), ("Report", 3)] {
        if kind == "Report" {
            app.press("id:report").unwrap();
        }
        let mut event = nsh_core::PasteEvent::default();
        event.uris.push("file:///sample.txt".into());
        app.paste(editor, &event).unwrap();
        app.wait_for(&format!("{start} {kind} 0 file:///sample.txt"))
            .unwrap();
        event
            .files
            .push(nsh_core::PastedFile::new("image.png", "image/png", vec![1]));
        event
            .too_large
            .push(nsh_core::PastedFile::new("large.png", "image/png", vec![]));
        app.paste(editor, &event).unwrap();
        app.wait_for(&format!("{} {kind} 2 file:///sample.txt", start + 1))
            .unwrap();
    }
}
