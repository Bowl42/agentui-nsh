//! Tests for the Rust native helper module (`agentui::helpers`) and
//! `FollowEndController` (`agentui::ui::FollowEndController`).

use agentui::{
    components::{
        conversation_find::ConversationFindItem, conversation_status::ConversationStatusMarkStatus,
        table_preview::TableAlign,
    },
    helpers::{
        EaseTokens, JsBrowserPageRef, JsBrowserStateStub, JsComposerChip, JsComposerFile,
        JsComposerItem, JsDiffInput, MotionTokens, NativeHelpers, StatusLabelTokens,
        TextToneTokens,
    },
    ui::FollowEndController,
};
use nsh_core::{JsonValue, prelude::SharedString};

#[test]
fn text_and_composer_helpers_match_agentui() {
    assert_eq!(NativeHelpers::words_in("Hello world".into()), 2);
    assert_eq!(NativeHelpers::words_in("你好世界 test".into()), 5);

    assert!(NativeHelpers::composer_accepts(
        JsComposerFile {
            name: "photo.png".into(),
            kind: "image/png".into(),
        },
        Some("image/*".into()),
    ));
    assert!(NativeHelpers::composer_accepts(
        JsComposerFile {
            name: "notes.txt".into(),
            kind: "text/plain".into(),
        },
        Some("*/*".into()),
    ));
    assert!(!NativeHelpers::composer_accepts(
        JsComposerFile {
            name: "spec.pdf".into(),
            kind: "application/pdf".into(),
        },
        Some("image/*,.txt".into()),
    ));

    assert_eq!(
        NativeHelpers::composer_file_extensions(Some("image/*,.md".into())),
        vec![
            "png", "jpg", "jpeg", "gif", "webp", "svg", "heic", "avif", "bmp", "md"
        ]
    );
    assert!(
        NativeHelpers::composer_file_extensions(Some("image/*,application/octet-stream".into()))
            .is_empty()
    );

    let mention: JsonValue = r#"{"type":"mention","id":"1","trigger":"@","label":"app.ts"}"#
        .parse()
        .unwrap();
    let link: JsonValue = r#"{"type":"link","url":"https://example.com/guide"}"#
        .parse()
        .unwrap();
    let quote: JsonValue = r#"{"type":"quote","text":"line 1\nline 2"}"#.parse().unwrap();
    let attachment: JsonValue = r#"{"type":"attachment","id":"f1","name":"spec.pdf"}"#
        .parse()
        .unwrap();
    let serialized = NativeHelpers::composer_text(
        vec![
            JsComposerItem::Text("See ".into()),
            JsComposerItem::Chip(JsComposerChip(mention)),
            JsComposerItem::Text(" and ".into()),
            JsComposerItem::Chip(JsComposerChip(attachment)),
            JsComposerItem::Text(" at ".into()),
            JsComposerItem::Chip(JsComposerChip(link)),
            JsComposerItem::Text("\n".into()),
            JsComposerItem::Chip(JsComposerChip(quote)),
            JsComposerItem::Text("Why?".into()),
        ],
        None,
    )
    .unwrap();
    assert_eq!(
        serialized,
        "See @app.ts and spec.pdf at https://example.com/guide\n> line 1\n> line 2\n\nWhy?"
    );
}

#[test]
fn table_csv_search_sections_and_diff_helpers_match_agentui() {
    assert_eq!(
        NativeHelpers::parse_csv(
            "name,value\r\n\"acme, inc\",\"line 1\nline 2\"\r\n\"a\"\"b\",2".into(),
            None
        ),
        vec![
            vec!["name", "value"],
            vec!["acme, inc", "line 1\nline 2"],
            vec!["a\"b", "2"],
        ]
    );

    let cols = vec![SharedString::from("Name"), SharedString::from("Count")];
    let rows = vec![
        vec![SharedString::from("a,b"), SharedString::from("a\"b")],
        vec![SharedString::from("line\nbreak"), SharedString::from("2")],
    ];
    assert_eq!(
        NativeHelpers::table_to_csv(cols.clone(), rows.clone()),
        "Name,Count\r\n\"a,b\",\"a\"\"b\"\r\n\"line\nbreak\",2"
    );
    assert_eq!(
        NativeHelpers::table_to_tsv(
            vec![SharedString::from("Name")],
            vec![vec![SharedString::from("a\tb")]],
        ),
        "Name\n\"a\tb\""
    );
    assert_eq!(
        NativeHelpers::table_to_markdown(
            cols,
            vec![
                vec![SharedString::from("a|b")],
                vec![SharedString::from("line\nbreak"), SharedString::from("2")],
            ],
            Some(vec![Some(TableAlign::Left), Some(TableAlign::Right)]),
        ),
        "| Name | Count |\n| :--- | ---: |\n| a\\|b |  |\n| line<br>break | 2 |"
    );
    assert_eq!(
        NativeHelpers::table_to_html(
            vec![SharedString::from("<Name>")],
            vec![vec![SharedString::from("a&b")]],
        ),
        "<table><thead><tr><th>&lt;Name&gt;</th></tr></thead><tbody><tr><td>a&amp;b</td></tr></tbody></table>"
    );

    let matches =
        NativeHelpers::text_matches("Cafe\u{0301} café".into(), vec![SharedString::from("CAFÉ")]);
    assert_eq!(matches.len(), 2);
    assert_eq!((matches[0].start, matches[0].end), (0, 5));
    assert_eq!((matches[1].start, matches[1].end), (6, 10));

    let found = NativeHelpers::find_conversation_matches(
        vec![ConversationFindItem {
            id: "wide".into(),
            text: "ＡＣＭＥ".into(),
        }],
        "acme".into(),
        Some(10),
    );
    assert!(!found.more);
    assert_eq!(found.matches.len(), 1);
    assert_eq!(found.matches[0].end, 4.0);

    let sections =
        NativeHelpers::message_sections("# Summary\n\n```text\n# Code\n```\n\n### Details".into());
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].title.as_ref(), "Summary");
    assert!(!sections[0].sub);
    assert_eq!(sections[1].title.as_ref(), "Details");
    assert!(sections[1].sub);

    let diff =
        "diff --git a/app.ts b/app.ts\n--- a/app.ts\n+++ b/app.ts\n@@ -1,1 +1,2 @@\n a\n+b\n";
    let parsed = NativeHelpers::parse_unified_diff(diff.into());
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].0.name.as_ref(), "app.ts");
    assert_eq!(parsed[0].0.added, 1);
    let passthrough = NativeHelpers::diff_files(JsDiffInput::Files(parsed.clone()));
    assert_eq!(passthrough, parsed);
    assert_eq!(
        NativeHelpers::diff_files(JsDiffInput::Text(diff.into())),
        parsed
    );
}

#[test]
fn browser_helpers_and_tokens_come_from_rust() {
    let page = NativeHelpers::resolve_web_address("localhost:3000/app".into())
        .0
        .unwrap();
    assert_eq!(page.location.as_ref(), "http://localhost:3000/app");
    assert_eq!(page.content.kind.as_ref(), "web");
    assert!(
        NativeHelpers::resolve_web_address("javascript:alert(1)".into())
            .0
            .is_none()
    );

    let pref = |id: &str, key: &str| JsBrowserPageRef {
        id: SharedString::from(id.to_string()),
        key: SharedString::from(key.to_string()),
    };
    let s0 = JsBrowserStateStub::default();
    let s1 = NativeHelpers::browser_open_page(s0, pref("one", "k1"));
    assert_eq!(s1.tabs.len(), 1);
    let tab1 = s1.active.clone().unwrap();
    let s2 = NativeHelpers::browser_open_page(s1, pref("two", "k2"));
    assert_eq!(s2.tabs.len(), 2);
    let tab2 = s2.active.clone().unwrap();
    let s3 = NativeHelpers::browser_navigate_page(s2, pref("three", "k3"), None);
    assert_eq!(
        s3.tabs[1].pages,
        vec![pref("two", "k2"), pref("three", "k3")]
    );
    assert_eq!(s3.tabs[1].index, 1);
    let s3b = NativeHelpers::browser_update_page(s3, pref("three", "k3-updated"));
    assert_eq!(s3b.tabs[1].pages[1].key.as_ref(), "k3-updated");
    let s4 = NativeHelpers::browser_step_back(s3b, None);
    assert_eq!(s4.tabs[1].index, 0);
    let s5 = NativeHelpers::browser_step_forward(s4, None);
    assert_eq!(s5.tabs[1].index, 1);
    let s6 = NativeHelpers::browser_move_tab(s5, tab2.to_string(), -1);
    assert_eq!(s6.tabs[0].id, tab2);
    let s7 = NativeHelpers::browser_select_tab(s6, tab1.to_string());
    assert_eq!(s7.active.as_deref(), Some(tab1.as_ref()));
    let s8 = NativeHelpers::browser_close_tab(s7, tab1.to_string());
    assert_eq!(s8.tabs.len(), 1);
    assert_eq!(s8.active, Some(tab2));

    assert_eq!(MotionTokens::hover, 100.0);
    assert_eq!(MotionTokens::slide, 400.0);
    assert_eq!(EaseTokens::ui().0, [0.2, 0.0, 0.0, 1.0]);
    assert_eq!(EaseTokens::r#loop().0, [0.4, 0.0, 0.6, 1.0]);
    assert_eq!(StatusLabelTokens::waiting, "Needs you");
    assert_eq!(TextToneTokens::r#default().as_ref(), "text-foreground");
    assert_eq!(
        NativeHelpers::text_size_tokens().sm2.as_ref(),
        "text-(length:--text-2sm) leading-(--leading-2sm)"
    );
    assert_eq!(
        NativeHelpers::pressing_statuses(),
        vec![
            ConversationStatusMarkStatus::Waiting,
            ConversationStatusMarkStatus::Error,
            ConversationStatusMarkStatus::Running,
            ConversationStatusMarkStatus::Unread,
        ]
    );
}

#[test]
fn follow_end_controller_tracks_end_and_reading_anchor() {
    let mut ctrl = FollowEndController::new(None);
    assert!(ctrl.at_end());
    ctrl.on_layout(200.0);
    ctrl.on_content_layout(600.0);
    assert_eq!(ctrl.settle(), Some(400.0));

    ctrl.on_item_layout("m1".into(), 0.0, 250.0);
    ctrl.on_item_layout("m2".into(), 250.0, 350.0);
    // Scroll up via wheel detaches and captures m2 at offset 150 (y=400, top=250).
    assert!(!ctrl.on_wheel(-20.0));
    assert!(!ctrl.at_end());
    // Prepend shifts m2 down by 100pt: settle preserves reading offset (350 + 150 = 500).
    ctrl.on_content_layout(700.0);
    ctrl.on_item_layout("m2".into(), 350.0, 350.0);
    assert_eq!(ctrl.settle(), Some(500.0));

    // Scrolling up then back down to within threshold re-attaches.
    assert!(!ctrl.on_scroll(400.0, 200.0, 700.0));
    assert!(ctrl.on_scroll(490.0, 200.0, 700.0));
    assert!(ctrl.at_end());

    // Closing stops future settles.
    ctrl.close();
    ctrl.on_content_layout(900.0);
    assert_eq!(ctrl.settle(), None);
}
