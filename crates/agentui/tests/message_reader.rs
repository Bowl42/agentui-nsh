//! MessageReader from Rust, headless: its sections (headings outside
//! fenced code), and the reader: its outline beside the text, its search,
//! and close.

use agentui::components::{self, message_sections};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(1100.0), px(800.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

const SOURCE: &str = "Intro about acme.\n\n## Summary\n\nacme has a plan.\n\n```text\n## not a heading\n```\n\n### Details\n\nMore.";

#[test]
fn sections_follow_headings_outside_code() {
    let sections = message_sections(SOURCE);
    let titles: Vec<_> = sections
        .iter()
        .map(|s| (s.level, s.title.to_string()))
        .collect();
    assert_eq!(
        titles,
        vec![
            (0, String::new()),
            (2, "Summary".into()),
            (3, "Details".into())
        ]
    );
    assert!(sections[1].source.contains("## not a heading"));
}

#[component]
fn Reader() -> impl IntoElement {
    let open = signal(true);
    view().child(
        components::message_reader()
            .open(open)
            .title("Answer")
            .children(SOURCE)
            .on_open_change(move |o: &bool| open.set(*o)),
    )
}

#[test]
fn the_reader_shows_its_outline_finds_and_closes() {
    let mut app = start::<Reader>();
    app.wait_for("role:dialog[Answer]").unwrap();
    app.wait_for("role:navigation[On this answer]").unwrap();
    // agentui's desktop reading size: text-md/6 (15/24) body and text-lg/7 (18/28) h2.
    let s = app.screen();
    let body = s.span_style("text:Intro about acme.").unwrap();
    assert_eq!(body.font_size, px(15.0));
    assert_eq!(body.line_height, px(24.0));
    let h2 = s
        .span_style("role:header[Summary] >> text:Summary")
        .unwrap();
    assert_eq!(h2.font_size, px(18.0));
    assert_eq!(h2.line_height, px(28.0));

    app.type_text("id:conversation-find-input", "acme").unwrap();
    app.wait_for("text:1 of 2").unwrap();
    // Active match uses mark-current (stronger shade than ordinary mark).
    let s = app.screen();
    assert_eq!(
        s.span_style("text:acme >> nth=0").unwrap().font_size,
        px(15.0)
    );
    let current = s
        .view_style("id:markdown-find-mark-current")
        .unwrap()
        .unwrap()
        .background_color;
    let other = s
        .view_style("id:markdown-find-mark")
        .unwrap()
        .unwrap()
        .background_color;
    assert!(current.is_some(), "active match should be marked");
    assert!(other.is_some(), "inactive match should be marked");
    assert_ne!(
        current, other,
        "active match should be darker than other matches"
    );
    let first_y = s
        .layout("id:markdown-find-mark-current")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y;

    app.press("role:button[Next match]").unwrap();
    app.wait_for("text:2 of 2").unwrap();
    let s = app.screen();
    let second_y = s
        .layout("id:markdown-find-mark-current")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y;
    assert!(
        second_y > first_y,
        "current mark should move to the second match"
    );

    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Answer]", std::time::Duration::from_secs(5))
        .unwrap();
}

#[component]
fn ReaderLabelsAndFocus() -> impl IntoElement {
    let open = signal(true);
    let find_pos = signal((0.0f64, 0.0f64));
    view().child(
        components::message_reader()
            .open(open)
            .title("Answer")
            .children(SOURCE)
            .matches_label(move || {
                let (cur, tot) = find_pos.get();
                (tot > 0.0).then(|| SharedString::from(format!("Match {cur}/{tot}")))
            })
            .on_find_change(move |e: &components::MessageReaderEvent| {
                if let components::MessageReaderEvent::FindChange(c, t) = *e {
                    find_pos.set((c, t));
                }
            })
            .on_open_change(move |o: &bool| open.set(*o)),
    )
}

#[test]
fn reader_bridges_matches_label_and_focuses_jumped_heading() {
    let mut app = start::<ReaderLabelsAndFocus>();
    app.wait_for("role:dialog[Answer]").unwrap();
    app.type_text("id:conversation-find-input", "acme").unwrap();
    app.wait_for("text:Match 1/2").unwrap();
    app.press("role:button[Next match]").unwrap();
    app.wait_for("text:Match 2/2").unwrap();

    // Jumping via the outline focuses the target heading.
    let details_id = app.screen().id("role:header[Details]").unwrap();
    app.press("role:navigation[On this answer] >> role:button[Details]")
        .unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == details_id && format!("{c:?}") == "Focus"),
        "target heading should be focused after outline jump"
    );
}
