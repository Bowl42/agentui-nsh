//! Shared leaf benchmarks: what the leaves that
//! appear in lists cost, headless. 1,000 chips with a detail, mounted and
//! updated (a press flipping the variant each reads), against plain nsh-core
//! views drawing the same. Run on demand: `cargo test --release --test
//! rows_leaves -- --ignored --nocapture --test-threads 1` (`ROWS=<name>`
//! for one). Also MessageDivider (running flipped) and SearchMark.

use std::time::{Duration, Instant};

use agentui::components::{self, ChipVariant};
use agentui::theme::{color, number};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const N: usize = 1000;

/// The rows, under a button that flips the signal they read.
fn page(row: impl Fn(usize, Signal<bool>) -> AnyElement + 'static) -> impl IntoElement {
    let flip = signal(false);
    view()
        .child(
            nsh_base::button()
                .test_id("flip")
                .on_press(move || flip.update(|f| *f = !*f))
                .child(text(move || if flip.get() { "Flipped" } else { "Flip" })),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child((0..N).map(|i| row(i, flip)).collect::<Vec<_>>()),
        )
}

/// A chip as plain views: a 24 pt row on a hairline, its name and a
/// smaller grey detail, its fill flipped.
#[component]
fn PlainChips() -> impl IntoElement {
    page(|i, flip| {
        view()
            .flex_row()
            .items_center()
            .h(px(24.0))
            .max_w(px(256.0))
            .min_w_0()
            .gap_1()
            .px_2()
            .overflow_hidden()
            .rounded(agentui::style::radius_md())
            .border_1()
            .style_with(move |s| {
                let s = s.border_color(color::border());
                if flip.get() {
                    s.bg(color::background())
                } else {
                    s.bg(color::muted())
                }
            })
            .child(text(format!("Row {i}")).text_size(px(number::text_2sm())))
            .child(
                text("2 KB")
                    .text_size(px(number::text_xs()))
                    .text_color(color::muted_foreground()),
            )
            .into_element()
    })
}

#[component]
fn Chips() -> impl IntoElement {
    page(|i, flip| {
        components::chip()
            .variant(move || {
                if flip.get() {
                    ChipVariant::Raised
                } else {
                    ChipVariant::Muted
                }
            })
            .child(format!("Row {i}"))
            .child(components::chip_detail().child("2 KB"))
            .into_element()
    })
}

/// A divider as plain views: two rules around its text, busy (shimmering)
/// while the flip holds.
#[component]
fn PlainDividers() -> impl IntoElement {
    page(|i, flip| {
        let rule = || {
            view()
                .h(px(1.0))
                .min_w_4()
                .flex_1()
                .style_with(|s| s.bg(color::border()))
        };
        view()
            .accessibility_state(move || AccessibilityState {
                busy: flip.get(),
                ..AccessibilityState::default()
            })
            .flex_row()
            .min_h_6()
            .w_full()
            .items_center()
            .gap_2()
            .child(rule())
            .child(agentui::shimmer::shimmer(
                move || flip.get(),
                14.0,
                text(format!("Row {i}"))
                    .text_size(px(number::text_xs()))
                    .text_color(color::foreground()),
            ))
            .child(rule())
            .into_element()
    })
}

#[component]
fn Dividers() -> impl IntoElement {
    page(|i, flip| {
        components::message_divider()
            .running(flip)
            .child(format!("Row {i}"))
            .into_element()
    })
}

/// A mark as a plain view: its tint and weight around the text.
#[component]
fn PlainMarks() -> impl IntoElement {
    page(|i, flip| {
        view()
            .rounded(px(number::radius_xs()))
            .style_with(move |s| {
                let s = s
                    .bg(color::foreground().opacity(0.1))
                    .font_weight(FontWeight::SEMIBOLD);
                if flip.get() { s.opacity(0.5) } else { s }
            })
            .child(text(format!("Row {i}")))
            .into_element()
    })
}

#[component]
fn Marks() -> impl IntoElement {
    page(|i, flip| {
        view()
            .style_with(move |s| if flip.get() { s.opacity(0.5) } else { s })
            .child(components::search_mark().child(format!("Row {i}")))
            .into_element()
    })
}

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

/// Mount (to the first row on screen) and one update (a press to its commit).
fn time<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("Row 0").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:flip").expect("pressed");
    app.wait_for("Flipped").expect("updated");
    (mount, started.elapsed())
}

fn report_of<C: Component<Props = ()>>(name: &str) {
    let _ = time::<C>();
    let runs: Vec<_> = (0..15).map(|_| time::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let update = runs.iter().map(|r| r.1).min().unwrap();
    println!("{N} {name}: mount {mount:?}, update {update:?}");
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_leaves() {
    let only = std::env::var("ROWS").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    for (name, f) in [
        ("plain chip views", report_of::<PlainChips> as fn(&str)),
        ("Chip and ChipDetail", report_of::<Chips>),
        ("plain divider views", report_of::<PlainDividers>),
        ("MessageDivider", report_of::<Dividers>),
        ("plain mark views", report_of::<PlainMarks>),
        ("SearchMark (in a view)", report_of::<Marks>),
    ] {
        if wanted(name) {
            f(name)
        }
    }
}

/// The chips mount and follow the flip.
#[test]
fn chips_mount_and_flip() {
    let mut app = start::<Chips>();
    app.wait_for("Row 0").unwrap();
    app.press("id:flip").unwrap();
    app.wait_for("Flipped").unwrap();
}

/// The dividers and marks mount and follow the flip.
#[test]
fn dividers_and_marks_mount_and_flip() {
    let mut app = start::<Dividers>();
    app.wait_for("Row 0").unwrap();
    app.press("id:flip").unwrap();
    app.wait_for("Flipped").unwrap();
    let mut app = start::<Marks>();
    app.wait_for("Row 0").unwrap();
}
