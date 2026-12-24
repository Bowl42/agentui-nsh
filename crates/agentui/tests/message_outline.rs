//! MessageOutline from Rust, headless: beside a message its headings and
//! the next section; as a pill, its popover; the end button.

use agentui::components::{self, MessageOutlineSide, OutlineHeading};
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

fn headings() -> Vec<OutlineHeading> {
    ["Summary", "Details", "Next steps"]
        .iter()
        .map(|t| OutlineHeading {
            id: t.to_lowercase().into(),
            text: (*t).into(),
            sub: false,
        })
        .collect()
}

#[component]
fn Beside() -> impl IntoElement {
    let chosen = signal(SharedString::from("summary"));
    let ends = signal(0u32);
    view()
        .p_4()
        .child(
            components::message_outline()
                .headings(headings())
                .active(move || {
                    headings()
                        .iter()
                        .position(|h| h.id == chosen.get())
                        .unwrap_or(0) as f64
                })
                .screens(4.0)
                .below(2.0)
                .endable(true)
                .on_select(move |id: &SharedString| chosen.set(id.clone()))
                .on_end(move || ends.update(|n| *n += 1)),
        )
        .child(text(move || {
            SharedString::from(format!("{} {}", chosen.get(), ends.get()))
        }))
}

#[test]
fn beside_it_goes_to_the_next_section_and_the_end() {
    let mut app = start::<Beside>();
    app.wait_for("role:navigation[On this answer]").unwrap();
    app.press("role:button[Next section]").unwrap();
    app.wait_for("text:details 0").unwrap();
    app.press("role:button[Jump to end · 2 screens]").unwrap();
    app.wait_for("text:details 1").unwrap();
}

#[component]
fn Pill() -> impl IntoElement {
    view().p_4().child(
        components::message_outline()
            .headings(headings())
            .screens(4.0)
            .side(MessageOutlineSide::Pill),
    )
}

#[test]
fn a_pill_opens_its_outline() {
    let mut app = start::<Pill>();
    app.wait_for("role:button[On this answer: Summary 1 / 3]")
        .unwrap();
    assert!(!app.screen().matches("role:navigation").unwrap());
    app.press("role:button[On this answer: Summary 1 / 3]")
        .unwrap();
    app.wait_for("role:dialog[On this answer] >> role:navigation[On this answer]")
        .unwrap();
}

#[component]
fn Observed() -> impl IntoElement {
    let prose = "Acme release notes explain the sample changes.\n\n".repeat(18);
    let source = ["Summary", "Performance", "Upgrade", "Next steps"]
        .iter()
        .map(|t| format!("## {t}\n\n{prose}"))
        .collect::<Vec<_>>()
        .join("\n");
    let selected = signal(SharedString::default());
    view()
        .w(px(900.0))
        .h(px(600.0))
        .flex_col()
        .child(text(move || {
            SharedString::from(format!("picked:{}", selected.get()))
        }))
        .child(
            components::message_outline()
                .test_id(Some(SharedString::from("obs")))
                .on_select(move |id: &SharedString| selected.set(id.clone()))
                .child(
                    components::markdown()
                        .test_id(Some(SharedString::from("ans")))
                        .children(source),
                ),
        )
}

#[test]
fn with_children_discovers_markdown_headings_and_jumps() {
    let mut app = start::<Observed>();
    app.wait_for("role:button[Performance]").unwrap();
    assert!(
        app.screen()
            .accessibility_state("role:button[Summary]")
            .unwrap()
            .selected
    );
    app.press("role:button[Performance]").unwrap();
    app.wait_for("text:picked:performance").unwrap();
    app.wait_until(
        "Performance selected",
        std::time::Duration::from_secs(3),
        |s| {
            s.accessibility_state("role:button[Performance]")
                .is_ok_and(|a| a.selected)
        },
    )
    .unwrap();
    let vp = app.screen().layout("id:obs:scroll").unwrap().unwrap();
    let heading = app
        .screen()
        .layout("id:ans:heading:performance")
        .unwrap()
        .unwrap();
    assert!((heading.bounds.origin.y.0 - vp.bounds.origin.y.0).abs() <= 24.0);
}

#[component]
fn ManyInScroller() -> impl IntoElement {
    use agentui::ui::message_scroller::{MessageScrollerEdge, MessageScrollerRow};
    let prose = "Acme release notes explain the sample changes.\n\n".repeat(18);
    let long = ["Summary", "Performance", "Upgrade", "Next steps"]
        .iter()
        .map(|t| format!("## {t}\n\n{prose}"))
        .collect::<Vec<_>>()
        .join("\n");
    let selected = signal(SharedString::default());
    let keys: Vec<SharedString> = (0..6).map(|i| format!("a-{i}").into()).collect();
    view()
        .w(px(900.0))
        .h(px(600.0))
        .flex_col()
        .child(text(move || {
            SharedString::from(format!("picked:{}", selected.get()))
        }))
        .child(
            agentui::ui::message_scroller()
                .test_id(Some("many".into()))
                .initial_edge(MessageScrollerEdge::Start)
                .keys(keys)
                .render_item(move |row: &MessageScrollerRow| {
                    let first = row.key == "a-0";
                    let source = if first {
                        long.clone()
                    } else {
                        format!("## Answer {}\n\nA line.", row.key)
                    };
                    components::message_outline()
                        .test_id(Some(SharedString::from(format!("outline-{}", row.key))))
                        .on_select(move |id: &SharedString| selected.set(id.clone()))
                        .child(components::markdown().children(source))
                        .into_element()
                }),
        )
}

/// agentui's Many: outlines of many answers share the scroller around
/// them (no scroll of their own); a long one with headings shows its
/// outline and jumps within the shared scroll, short ones show none.
#[test]
fn many_outlines_share_the_scroller_around_them() {
    let mut app = start::<ManyInScroller>();
    app.wait_for("role:button[Performance]").unwrap();
    assert_eq!(app.screen().matches("id:outline-a-0:scroll"), Ok(false));
    assert_eq!(app.screen().matches("role:button[Answer a-1]"), Ok(false));
    app.press("role:button[Performance]").unwrap();
    app.wait_for("text:picked:performance").unwrap();
    app.wait_until(
        "Performance selected",
        std::time::Duration::from_secs(3),
        |s| {
            s.accessibility_state("role:button[Performance]")
                .is_ok_and(|a| a.selected)
        },
    )
    .unwrap();
    // Held at the view's top as the message passes under it, the outline
    // is still there and answers presses after the jump.
    let scroller = app.screen().layout("id:many").unwrap().unwrap();
    let nav = app
        .screen()
        .layout("id:outline-a-0:navigation")
        .unwrap()
        .unwrap();
    assert!(nav.bounds.origin.y.0 >= scroller.bounds.origin.y.0 - 1.0);
    assert!(
        nav.bounds.origin.y.0 + 40.0 <= scroller.bounds.origin.y.0 + scroller.bounds.size.height.0
    );
    app.press("role:button[Upgrade]").unwrap();
    app.wait_for("text:picked:upgrade").unwrap();
}

#[component]
fn PillInScroller() -> impl IntoElement {
    use agentui::ui::message_scroller::{MessageScrollerEdge, MessageScrollerRow};
    let prose = "Acme release notes explain the sample changes.\n\n".repeat(18);
    let long: SharedString = ["Summary", "Performance", "Upgrade", "Next steps"]
        .iter()
        .map(|t| format!("## {t}\n\n{prose}"))
        .collect::<Vec<_>>()
        .join("\n")
        .into();
    let selected = signal(SharedString::default());
    view()
        .w(px(900.0))
        .h(px(600.0))
        .flex_col()
        .child(text(move || {
            SharedString::from(format!("picked:{}", selected.get()))
        }))
        .child(
            agentui::ui::message_scroller()
                .test_id(Some("pill-scroller".into()))
                .initial_edge(MessageScrollerEdge::Start)
                .keys(vec![SharedString::from("a-0")])
                .render_item(move |_: &MessageScrollerRow| {
                    components::message_outline()
                        .side(MessageOutlineSide::Pill)
                        .on_select(move |id: &SharedString| selected.set(id.clone()))
                        .child(
                            components::markdown()
                                .test_id(Some(SharedString::from("pill-ans")))
                                .children(long.clone()),
                        )
                        .into_element()
                }),
        )
}

/// A pick in the pill's popup closes the popup and jumps in the scroller
/// around: the jump outlives the popup it was picked in.
#[test]
fn a_pill_pick_jumps_in_the_shared_scroller() {
    let mut app = start::<PillInScroller>();
    let pill = "role:button[/^On this answer: /]";
    app.wait_for(pill).unwrap();
    app.press(pill).unwrap();
    let pick = "role:dialog[On this answer] >> role:button[Upgrade]";
    app.wait_for(pick).unwrap();
    app.press(pick).unwrap();
    app.wait_for("text:picked:upgrade").unwrap();
    app.wait_until(
        "the heading at the top",
        std::time::Duration::from_secs(3),
        |s| {
            let vp = s.layout("id:pill-scroller").ok().flatten();
            let h = s.layout("id:pill-ans:heading:upgrade").ok().flatten();
            matches!((vp, h), (Some(vp), Some(h))
                if (h.bounds.origin.y.0 - vp.bounds.origin.y.0).abs() <= 24.0)
        },
    )
    .unwrap();
}

#[component]
fn GrowsAtEnd() -> impl IntoElement {
    use agentui::ui::message_scroller::MessageScrollerRow;
    let prose = "Acme release notes explain the sample changes.\n\n".repeat(18);
    let long: SharedString = ["Summary", "Performance", "Upgrade", "Next steps"]
        .iter()
        .map(|t| format!("## {t}\n\n{prose}"))
        .collect::<Vec<_>>()
        .join("\n")
        .into();
    let more = signal(0usize);
    view()
        .w(px(900.0))
        .h(px(600.0))
        .flex_col()
        .child(
            nsh_base::button()
                .on_press(move || more.update(|n| *n += 1))
                .child("Grow"),
        )
        .child(
            agentui::ui::message_scroller()
                .test_id(Some("grow-scroller".into()))
                .keys(vec![SharedString::from("a-0")])
                .render_item(move |_: &MessageScrollerRow| {
                    let long = long.clone();
                    components::message_outline()
                        .test_id(Some(SharedString::from("grow")))
                        .child(
                            components::markdown()
                                .test_id(Some(SharedString::from("grow-ans")))
                                .children(move || {
                                    let tail = "More sample output streams in.\n\n"
                                        .repeat(more.get() * 12);
                                    SharedString::from(format!("{long}\n\n{tail}"))
                                }),
                        )
                        .into_element()
                }),
        )
}

/// Opened at the end, a reply still growing: a jump to an earlier heading
/// is the reader's, so the scroller stops following the end and the
/// heading stays where the jump put it as the reply grows.
#[test]
fn a_jump_stops_following_the_end() {
    let mut app = start::<GrowsAtEnd>();
    app.wait_for("role:button[Performance]").unwrap();
    // Measured and at the end first (the first heading above the view): a
    // press before the row is measured scrolls a list that is not yet
    // taller than its view.
    app.wait_until("at the end", std::time::Duration::from_secs(3), |s| {
        let vp = s.layout("id:grow-scroller").ok().flatten();
        let first = s.layout("id:grow-ans:heading:summary").ok().flatten();
        let last = s.layout("id:grow-ans:heading:next-steps").ok().flatten();
        match (vp, last) {
            (Some(vp), Some(last)) => {
                last.bounds.origin.y.0 < vp.bounds.origin.y.0 + vp.bounds.size.height.0
                    && first.is_none_or(|f| f.bounds.origin.y.0 < vp.bounds.origin.y.0)
            }
            _ => false,
        }
    })
    .unwrap();
    // And the outline has measured it there: its reading progress is the
    // end's (its headings' places are from that layout).
    app.wait_for("text:100%").unwrap();
    app.press("role:button[Performance]").unwrap();
    let offset = |app: &Headless| {
        let vp = app.screen().layout("id:grow-scroller").unwrap().unwrap();
        let heading = app
            .screen()
            .layout("id:grow-ans:heading:performance")
            .unwrap()
            .unwrap();
        heading.bounds.origin.y.0 - vp.bounds.origin.y.0
    };
    app.wait_until(
        "the heading at the top",
        std::time::Duration::from_secs(3),
        |s| {
            let vp = s.layout("id:grow-scroller").ok().flatten();
            let h = s.layout("id:grow-ans:heading:performance").ok().flatten();
            matches!((vp, h), (Some(vp), Some(h))
                if (h.bounds.origin.y.0 - vp.bounds.origin.y.0).abs() <= 24.0)
        },
    )
    .unwrap();
    let before = offset(&app);
    for _ in 0..3 {
        app.press("text:Grow").unwrap();
    }
    app.wait_for("text:/More sample output streams in/")
        .unwrap();
    let after = offset(&app);
    assert!(
        (after - before).abs() <= 1.0,
        "the heading moved from {before} to {after}"
    );
}
