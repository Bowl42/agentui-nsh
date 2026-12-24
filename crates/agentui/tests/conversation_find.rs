//! ConversationFind from Rust, headless: its matching (case, full width,
//! UTF-16 offsets), and its bar: opened, typed in, stepped, closed.

use agentui::components::{self, ConversationFindItem, find_conversation_matches, text_matches};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(600.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

fn items() -> Vec<ConversationFindItem> {
    [("one", "acme amber"), ("two", "Acme second, ACME third")]
        .iter()
        .map(|(id, text)| ConversationFindItem {
            id: (*id).into(),
            text: (*text).into(),
        })
        .collect()
}

#[test]
fn matches_fold_case_and_width_at_the_texts_places() {
    assert_eq!(text_matches("😀 ﬃ é e\u{301}", "ffi"), vec![(3, 4)]);
    assert_eq!(text_matches("😀 ﬃ é e\u{301}", "é"), vec![(5, 6), (7, 9)]);
    assert_eq!(text_matches("Acme ACME", "acme"), vec![(0, 4), (5, 9)]);
    assert_eq!(text_matches("ａｃｍｅ", "acme"), vec![(0, 4)]);
    // UTF-16 offsets: the emoji is two units.
    assert_eq!(text_matches("😀 acme", "ACME"), vec![(3, 7)]);
    assert_eq!(text_matches("aaaa", "aa"), vec![(0, 4)]);
    let (found, more) = find_conversation_matches(&items(), "acme");
    assert_eq!(found.len(), 3);
    assert!(!more);
    assert_eq!(found[2].id, "two");
}

#[component]
fn FoldedEvent() -> impl IntoElement {
    let store = agentui::shell::fold::provide_fold_store(Default::default());
    components::conversation_find()
        .items(items())
        .default_open(true)
        .child(
            components::agent_event()
                .title("Report")
                .fold_key(Some("report".into()))
                .find_id(Some("one".into()))
                .details_text(Some("amber".into()))
                .child(view().child(text("amber"))),
        )
        .child(text(move || {
            if store.open("report", false) {
                "Saved"
            } else {
                "Closed"
            }
        }))
}

#[test]
fn find_saves_the_disclosure_choice() {
    let mut app = start::<FoldedEvent>();
    app.wait_for("text:Closed").unwrap();
    app.type_text("id:conversation-find-input", "amber")
        .unwrap();
    app.wait_for("text:Saved").unwrap();
    app.wait_for("text:amber").unwrap();
}

#[component]
fn FoldedDiff() -> impl IntoElement {
    components::conversation_find()
        .items(items())
        .default_open(true)
        .child(
            components::diff_block()
                .find_id(Some("one".into()))
                .diff("--- a/app\n+++ b/app\n@@ -1,0 +1,3 @@\n+first\n+second\n+amber\n")
                .lines(Some(1)),
        )
}

#[test]
fn find_reveals_a_folded_diff() {
    let mut app = start::<FoldedDiff>();
    app.wait_for("text:Show all").unwrap();
    app.type_text("id:conversation-find-input", "amber")
        .unwrap();
    app.wait_for("text:Show less").unwrap();
    app.wait_for("text:amber").unwrap();
}

#[component]
fn RepeatedMatches() -> impl IntoElement {
    components::conversation_find()
        .items(vec![ConversationFindItem {
            id: "one".into(),
            text: "amber\nsecond\namber".into(),
        }])
        .default_open(true)
        .child(
            components::diff_block()
                .find_id(Some("one".into()))
                .lines(Some(1))
                .diff("--- a/app\n+++ b/app\n@@ -1,0 +1,3 @@\n+amber\n+second\n+amber\n"),
        )
        .child(
            components::agent_event()
                .title("Another report")
                .child(text("amber report")),
        )
}

#[test]
fn only_the_selected_hidden_match_reveals_a_fold() {
    let mut app = start::<RepeatedMatches>();
    app.wait_for("text:Show all").unwrap();
    app.type_text("id:conversation-find-input", "amber")
        .unwrap();
    app.wait_for("role:button[Next match]").unwrap();
    app.wait(std::time::Duration::from_millis(150)).unwrap();
    assert!(!app.screen().shows("amber report"));
    assert!(app.screen().shows("Show all"));
    app.press("role:button[Next match]").unwrap();
    app.wait_for("text:Show less").unwrap();
}

#[component]
fn HiddenHeader() -> impl IntoElement {
    let diff = "--- a/app\n+++ b/app\n@@ -1,0 +1,2 @@\n+one\n+two\n@@ -8,0 +9,1 @@ amber\n+three\n";
    components::conversation_find()
        .items(vec![ConversationFindItem {
            id: "one".into(),
            text: diff.into(),
        }])
        .default_open(true)
        .child(
            components::diff_block()
                .find_id(Some("one".into()))
                .lines(Some(1))
                .diff(diff),
        )
}

#[test]
fn a_match_in_a_hidden_hunk_header_opens_the_diff() {
    let mut app = start::<HiddenHeader>();
    app.wait_for("text:Show all").unwrap();
    app.type_text("id:conversation-find-input", "amber")
        .unwrap();
    app.wait_for("text:Show less").unwrap();
}

#[component]
fn Find() -> impl IntoElement {
    let revealed = signal(SharedString::default());
    let outside = element_ref();
    let inside = element_ref();
    view()
        .p_4()
        .gap_2()
        .child(
            nsh_base::button()
                .element_ref(&outside)
                .test_id("outside")
                .on_press(move || outside.focus())
                .child("Outside"),
        )
        .child(
            components::conversation_find()
                .items(items())
                .on_reveal(move |m: &components::ConversationMatch| {
                    revealed.set(SharedString::from(format!("{}:{}", m.id, m.start)))
                })
                .child(
                    nsh_base::button()
                        .element_ref(&inside)
                        .test_id("inside")
                        .on_press(move || inside.focus())
                        .child("Inside conversation"),
                ),
        )
        .child(text(move || revealed.get()))
}

#[test]
fn the_bar_finds_steps_and_closes() {
    let mut app = start::<Find>();
    app.wait_for("role:button[Find in conversation]").unwrap();
    app.press("role:button[Find in conversation]").unwrap();
    app.wait_for("id:conversation-find-input").unwrap();
    app.type_text("id:conversation-find-input", "acme").unwrap();
    app.wait_for("text:1 of 3").unwrap();
    app.wait_for("text:one:0").unwrap();
    app.press("role:button[Previous match]").unwrap();
    app.wait_for("text:3 of 3").unwrap();
    app.wait_for("text:two:13").unwrap();
    app.press("role:button[Close find]").unwrap();
    app.wait_for("role:button[Find in conversation]").unwrap();
}

/// agentui's Cmd+F is scoped to ConversationFind (not window-wide): outside
/// focus ignores it; inside focus opens the bar, Escape closes it back into
/// scope, and Cmd+F opens it again.
#[test]
fn command_f_is_scoped_to_conversation_find() {
    let mut app = start::<Find>();
    app.wait_for("role:button[Find in conversation]").unwrap();
    // Outside ConversationFind: Cmd+F must not open the bar.
    app.press("id:outside").unwrap();
    app.press_key("mod+f").unwrap();
    app.settle();
    assert_eq!(app.screen().count("id:conversation-find-input").unwrap(), 0);

    // Inside ConversationFind's children: Cmd+F opens the bar and focuses its field.
    app.press("id:inside").unwrap();
    app.press_key("mod+f").unwrap();
    app.wait_for("id:conversation-find-input").unwrap();
    app.type_text("id:conversation-find-input", "acme").unwrap();
    app.wait_for("text:1 of 3").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("role:button[Find in conversation]").unwrap();
    app.press_key("mod+f").unwrap();
    app.wait_for("id:conversation-find-input").unwrap();
}
