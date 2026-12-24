//! CodeBlock from Rust, headless: its numbers, its
//! fold measured from its code's layout, the bar and the header's button.

use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

fn source(lines: usize) -> String {
    (1..=lines)
        .map(|i| format!("let line_{i} = {i};"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[component]
fn Blocks() -> impl IntoElement {
    view()
        .w(px(360.0))
        .p_4()
        .gap_4()
        .child(
            ui::code_block().child(
                ui::code_block_content()
                    .test_id("short")
                    .wrap(true)
                    .line_numbers(true)
                    .start_line(9.0)
                    .text(Some("fn main() {}\n".into())),
            ),
        )
        .child(
            ui::code_block()
                .lines(Some(10))
                .test_id("fold")
                .child(
                    ui::code_block_header()
                        .child(ui::code_block_title().child("main.rs"))
                        .child(
                            ui::code_block_actions()
                                .child(ui::code_block_copy_button().value("fn main() {}")),
                        ),
                )
                .child(
                    ui::code_block_content()
                        .test_id("long")
                        .line_numbers(true)
                        .text(Some(source(30).into())),
                ),
        )
        .child(
            ui::code_block().child(
                ui::code_block_content()
                    .line_numbers(true)
                    .child(
                        ui::code_block_line()
                            .number(Some(41.0))
                            .variant(ui::CodeBlockLineVariant::Added)
                            .text(Some("added()".into())),
                    )
                    .child(
                        ui::code_block_line()
                            .number(Some(42.0))
                            .variant(ui::CodeBlockLineVariant::Removed)
                            .text(Some("removed()".into())),
                    ),
            ),
        )
}

#[test]
fn numbers_sit_beside_their_lines() {
    let mut app = start::<Blocks>();
    app.wait_for("fn main() {}").unwrap();
    // Wrapped, a number per line; startLine 9: the one line is 9; a trailing newline is not a line.
    app.wait_for("text:9").unwrap();
    // A diff's own numbers and marks.
    for t in ["41", "42", "+", "−", "added()", "removed()"] {
        app.wait_for(&format!("text:{t}")).unwrap();
    }
    let screen = app.screen();
    assert!(
        screen
            .span_style("text:removed()")
            .unwrap()
            .decoration
            .line_through
    );
    for gutter in ["text:42", "text:−"] {
        assert!(!screen.span_style(gutter).unwrap().decoration.line_through);
    }
}

#[component]
fn ShortHeader() -> impl IntoElement {
    view().w(px(360.0)).child(
        ui::code_block()
            .test_id("fold")
            .child(
                ui::code_block_header()
                    .child(ui::code_block_title().child("main.rs"))
                    .child(ui::code_block_actions().child(ui::code_block_copy_button().value("x"))),
            )
            .child(ui::code_block_content().text(Some("x".into()))),
    )
}

fn assert_trailing_actions(app: &Headless, expanded: bool) {
    let screen = app.screen();
    let bounds = |q: &str| screen.layout(q).unwrap().unwrap().bounds;
    let header = bounds("id:fold:header");
    let copy = bounds("label:Copy");
    let last = if expanded {
        let collapse = bounds("label:Collapse");
        let gap = collapse.origin.x.0 - copy.origin.x.0 - copy.size.width.0;
        assert!((0.0..=8.0).contains(&gap), "gap {gap}");
        collapse
    } else {
        copy
    };
    let inset = header.origin.x.0 + header.size.width.0 - last.origin.x.0 - last.size.width.0;
    assert!((0.0..=10.0).contains(&inset), "inset {inset}");
}

#[test]
fn short_header_keeps_copy_at_the_end() {
    let mut app = start::<ShortHeader>();
    app.wait_for("label:Copy").unwrap();
    assert_trailing_actions(&app, false);
}

#[test]
fn a_long_block_folds_to_its_lines_and_opens() {
    let mut app = start::<Blocks>();
    app.wait_for("Show all").unwrap();
    app.wait_for("30 lines").unwrap();
    // Folded: as tall as 10 lines and its padding (8 under a header, 12 over the bar's edge).
    let h = app
        .screen()
        .layout("id:long")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert_eq!(h, 8.0 + 200.0 + 12.0);
    // Only the lines it shows are lines.
    app.wait_for("text:/let line_10 = 10;$/").unwrap();
    assert!(
        !app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("let line_11 = 11;"))
    );
    app.press("text:Show all").unwrap();
    app.wait_for("Show less").unwrap();
    app.wait_for("text:/let line_30 = 30;$/").unwrap();
    assert_trailing_actions(&app, true);
    // Open, the header folds it again.
    app.press("label:Collapse").unwrap();
    app.wait_for("Show all").unwrap();
    app.wait_for_gone(
        "text:/let line_30 = 30;$/",
        std::time::Duration::from_secs(1),
    )
    .unwrap();
}

#[component]
fn Terminal() -> impl IntoElement {
    view().w(px(360.0)).p_4().child(
        ui::code_block().child(
            ui::code_block_content()
                .language(Some("ansi".into()))
                .text(Some("\x1b[32m✓\x1b[0m test 1 passed\nplain line\n".into())),
        ),
    )
}

/// agentui's `ansi` language: a terminal's colors, its escapes not shown.
#[test]
fn terminal_output_shows_its_colors_without_escapes() {
    let mut app = start::<Terminal>();
    app.wait_for("text:✓ test 1 passed\nplain line").unwrap();
    let s = app.screen();
    assert!(s.texts().iter().all(|t| !t.contains('\u{1b}')));
    let mark = s.span_style("text:✓").unwrap();
    let words = s.span_style("text: test 1 passed").unwrap();
    assert_ne!(mark.color, words.color);
}

#[component]
fn ChunksAndProps() -> impl IntoElement {
    let reveal = signal(None::<usize>);
    let folded_state = signal(false);
    let content_ref = component_ref::<ui::CodeBlockContent>();
    let focus_wrap = element_ref();
    let focused = signal(false);
    focus_wrap.on_focus_in(move || focused.set(true));
    let big = source(150);
    view()
        .w(px(500.0))
        .p_4()
        .gap_3()
        .child(
            ui::button()
                .on_press(move || reveal.set(Some(128)))
                .child("Jump late"),
        )
        .child(
            ui::button()
                .on_press(move || {
                    if let Some(api) = content_ref.api::<ui::CodeBlockContentMethods>() {
                        api.focus();
                    }
                })
                .child("Focus code"),
        )
        .child(text(move || {
            format!("folded:{} focused:{}", folded_state.get(), focused.get())
        }))
        .child(
            ui::code_block()
                .test_id("chunked")
                .lines(Some(12))
                .reveal_line(reveal)
                .on_fold_change(move |f: &bool| folded_state.set(*f))
                .child(
                    view().element_ref(&focus_wrap).child(
                        ui::code_block_content()
                            .component_ref(&content_ref)
                            .renderer(ui::CodeBlockRenderer::Chunks)
                            .max_height(Some(200.0))
                            .min_code_inset(Some(40.0))
                            .line_numbers(true)
                            .reveal_line(reveal)
                            .text(Some(SharedString::from(big))),
                    ),
                ),
        )
        .child(
            scroll().h(px(160.0)).child(
                ui::code_chunks()
                    .test_id("standalone")
                    .value(SharedString::from(source(130)))
                    .line_numbers(true)
                    .min_code_inset(Some(40.0)),
            ),
        )
}

#[test]
fn code_chunks_and_extended_code_block_props_work_in_rust() {
    let mut app = start::<ChunksAndProps>();
    app.wait_for("text:folded:true focused:false").unwrap();
    app.wait_for("id:standalone:chunk-0").unwrap();
    app.press("text:Focus code").unwrap();
    app.wait_for("text:folded:true focused:true").unwrap();
    app.press("text:Jump late").unwrap();
    app.wait_for("id:chunked:chunks:chunk-128").unwrap();
    app.wait_for("text:folded:false focused:true").unwrap();
    let scroller = app
        .screen()
        .layout("id:chunked:scroll")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert_eq!(scroller, 200.0);
}

#[component]
fn HorizontalFadesDemo() -> impl IntoElement {
    let wide = (1..=30)
        .map(|i| format!("[{i}] {}", "compiled ".repeat(25)))
        .collect::<Vec<_>>()
        .join("\n");
    view().w(px(500.0)).p_4().child(
        ui::code_block().test_id("edges").lines(Some(12)).child(
            ui::code_block_content()
                .renderer(ui::CodeBlockRenderer::Lines)
                .max_height(Some(180.0))
                .text(Some(SharedString::from(wide))),
        ),
    )
}

#[test]
fn code_block_exposes_horizontal_scroll_and_fades() {
    let mut app = start::<HorizontalFadesDemo>();
    app.wait_for("id:edges:horizontal").unwrap();
    assert_eq!(
        app.screen()
            .view_style("id:edges:horizontal:fade-start")
            .unwrap()
            .unwrap()
            .opacity,
        0.0
    );
    app.scroll("id:edges:horizontal", px(100.0)).unwrap();
    assert_eq!(
        app.screen()
            .view_style("id:edges:horizontal:fade-start")
            .unwrap()
            .unwrap()
            .opacity,
        1.0
    );
}
