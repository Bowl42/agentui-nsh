//! A 500-line code block: what mounting it and
//! scrolling past it cost, headless: numbered (its numbers one column beside
//! its lines as one text), numbered and wrapped (a line view and its number
//! per line, as a wrapped line's number stays on its first row), unnumbered
//! (one text), against plain views of a column and a text. Scrolling is
//! paced by display frames (10 points a frame), the same for each. Run on demand: `cargo test --release
//! --test rows_code_block -- --ignored --nocapture --test-threads 1`.

use std::time::{Duration, Instant};

use agentui::theme::{color, number};
use agentui::ui;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const LINES: usize = 500;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

fn source() -> SharedString {
    (1..=LINES)
        .map(|i| format!("    let value_{i} = compute({i}, \"acme\");"))
        .collect::<Vec<_>>()
        .join("\n")
        .into()
}

fn page(block: AnyElement) -> impl IntoElement {
    scroll()
        .test_id("page")
        .w(px(640.0))
        .h(px(480.0))
        .child(view().p_4().child(text("Top")).child(block))
}

#[component]
fn Numbered() -> impl IntoElement {
    page(
        ui::code_block()
            .child(
                ui::code_block_content()
                    .line_numbers(true)
                    .text(Some(source())),
            )
            .into_element(),
    )
}

#[component]
fn NumberedWrapped() -> impl IntoElement {
    page(
        ui::code_block()
            .child(
                ui::code_block_content()
                    .line_numbers(true)
                    .wrap(true)
                    .text(Some(source())),
            )
            .into_element(),
    )
}

#[component]
fn Unnumbered() -> impl IntoElement {
    page(
        ui::code_block()
            .child(ui::code_block_content().text(Some(source())))
            .into_element(),
    )
}

/// One column of the numbers beside one text: the floor a gutter of its own could reach.
#[component]
fn Column() -> impl IntoElement {
    let numbers: SharedString = (1..=LINES)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join("\n")
        .into();
    page(
        view()
            .flex_row()
            .gap_6()
            .px_3()
            .py_3()
            .rounded(px(number::radius_xl()))
            .border_1()
            .style_with(|s| s.border_color(color::border()))
            .child(
                text(numbers)
                    .w(px(24.0))
                    .text_right()
                    .text_size(px(12.0))
                    .style_with(|s| s.text_color(color::muted_foreground().opacity(0.7))),
            )
            .child(
                scroll()
                    .horizontal()
                    .child(text(source()).text_size(px(12.0))),
            )
            .into_element(),
    )
}

fn time<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("Top").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.scroll("id:page", px(2000.0)).expect("scrolled");
    (mount, started.elapsed())
}

fn report_of<C: Component<Props = ()>>(name: &str) {
    let _ = time::<C>();
    let runs: Vec<_> = (0..9).map(|_| time::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let scroll = runs.iter().map(|r| r.1).min().unwrap();
    println!("{LINES} lines, {name}: mount {mount:?}, scroll 2,000 pt {scroll:?}");
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_a_code_block() {
    report_of::<Column>("a column of numbers beside one text (floor)");
    report_of::<Unnumbered>("CodeBlock, unnumbered (one text)");
    report_of::<Numbered>("CodeBlock, numbered (its numbers one column)");
    report_of::<NumberedWrapped>(
        "CodeBlock, numbered and wrapped (a line and its number per line)",
    );
}

/// The numbered block mounts and scrolls.
#[test]
fn a_numbered_block_mounts_and_scrolls() {
    let mut app = start::<Numbered>();
    app.wait_for("text:/\\n500$/").unwrap();
    app.scroll("id:page", px(2000.0)).unwrap();
}
