//! Viewer and media benchmarks: what the
//! viewers' parts cost, headless. 1,000 viewer tools (a ghost icon button
//! named by its held tooltip) mounted and updated (a press disabling them),
//! against nsh-base buttons drawing the same; 100 QR codes re-encoded; and a
//! 10,000-line file in a viewer (nsh-base's editor, which agentui's code
//! viewer maps to): opened, and scrolled to its end. Run on demand: `cargo
//! test --release --test rows_viewers -- --ignored --nocapture
//! --test-threads 1` (`ROWS=<name>` for one).

use std::time::{Duration, Instant};

use agentui::{components, ui};
use nsh_base::EditorApi;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const N: usize = 1000;
const CODES: usize = 100;
const LINES: usize = 10_000;
/// The file's last line, on screen once it is scrolled to the end.
const LAST: &str = "text:pub fn line_9999(x: u32) -> u32 { x + 9999 }";

/// The rows, under a button that flips the signal they read.
fn page(n: usize, row: impl Fn(usize, Signal<bool>) -> AnyElement + 'static) -> impl IntoElement {
    let flip = signal(false);
    view()
        .child(
            nsh_base::button()
                .test_id("flip")
                .on_press(move || flip.update(|f| *f = !*f))
                .child(text(move || if flip.get() { "Flipped" } else { "Flip" })),
        )
        .child(text("Row 0"))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_1()
                .child((0..n).map(|i| row(i, flip)).collect::<Vec<_>>()),
        )
}

/// A tool as nsh-base's button: 28pt, round, grey, a hint with its name.
#[component]
fn PlainTools() -> impl IntoElement {
    page(N, |i, flip| {
        nsh_base::button()
            .disabled(flip)
            .accessibility_label(format!("Tool {i}"))
            .size(px(28.0))
            .rounded_full()
            .items_center()
            .justify_center()
            .text_color(agentui::theme::color::muted_foreground())
            .tooltip(ui::tooltip().child(format!("Tool {i}")))
            .child(ui::icon().name(ui::IconName::TextWrap))
            .into_element()
    })
}

#[component]
fn Tools() -> impl IntoElement {
    page(N, |i, flip| {
        components::viewer_tool_group()
            .child(
                components::viewer_tool()
                    .label(format!("Tool {i}"))
                    .disabled(flip)
                    .child(ui::icon().name(ui::IconName::TextWrap)),
            )
            .into_element()
    })
}

/// QR codes whose value the flip changes: each encodes again.
#[component]
fn Codes() -> impl IntoElement {
    page(CODES, |i, flip| {
        components::qr_code()
            .size(96.0)
            .value(move || -> SharedString {
                if flip.get() {
                    format!("https://example.com/b/{i}").into()
                } else {
                    format!("https://example.com/a/{i}").into()
                }
            })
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
    println!("{name}: mount {mount:?}, update {update:?}");
}

/// A 10,000-line Rust file, made up.
fn file() -> SharedString {
    let mut s = String::with_capacity(LINES * 40);
    for i in 0..LINES {
        s.push_str(&format!("pub fn line_{i}(x: u32) -> u32 {{ x + {i} }}\n"));
    }
    s.into()
}

/// The file in a viewer: its toolbar, and the editor read-only in its content.
fn large_file(framed: bool) -> AnyElement {
    let editor = component_ref::<nsh_base::Editor>();
    let source = file();
    let scrolled = signal(false);
    let code = nsh_base::editor()
        .component_ref(&editor)
        .test_id("code")
        .default_value(source)
        .language("rust")
        .read_only(true)
        .flex_1()
        .min_h_0();
    let jump = nsh_base::button()
        .test_id("end")
        .on_press(move || {
            if let Some(api) = editor.api::<EditorApi>() {
                api.scroll_to_line(LINES as u32 - 1);
            }
            scrolled.set(true);
        })
        .child(text(move || {
            if scrolled.get() {
                "At the end"
            } else {
                "To the end"
            }
        }));
    let body = if framed {
        components::viewer()
            .flex_1()
            .child(
                components::viewer_toolbar()
                    .child(components::viewer_back())
                    .child(text("main.rs"))
                    .child(components::viewer_tools()),
            )
            .child(components::viewer_content().child(code))
            .child(
                components::viewer_status_bar()
                    .child(components::viewer_status_text().child("10,000 lines")),
            )
            .into_element()
    } else {
        view().flex_1().child(code).into_element()
    };
    view()
        .w(px(900.0))
        .h(px(700.0))
        .child(text("Opened"))
        .child(jump)
        .child(body)
        .into_element()
}

#[component]
fn PlainFile() -> impl IntoElement {
    large_file(false)
}

#[component]
fn ViewerFile() -> impl IntoElement {
    large_file(true)
}

/// Open (to its frame on screen) and a scroll to its last line (a press to its commit).
fn time_file<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("Opened").expect("opened");
    app.wait_for("id:code").expect("the editor");
    let open = started.elapsed();
    let started = Instant::now();
    app.press("id:end").expect("pressed");
    app.wait_for(LAST).expect("scrolled");
    (open, started.elapsed())
}

fn report_file<C: Component<Props = ()>>(name: &str) {
    let _ = time_file::<C>();
    let runs: Vec<_> = (0..7).map(|_| time_file::<C>()).collect();
    let open = runs.iter().map(|r| r.0).min().unwrap();
    let scroll = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: open {open:?}, scroll to the end {scroll:?}");
}

/// 10,000 keyed rows; the press scrolls to the last.
const ITEMS: usize = 10_000;

fn items() -> Vec<SharedString> {
    (0..ITEMS)
        .map(|i| SharedString::from(i.to_string()))
        .collect()
}

#[component]
fn PlainList() -> impl IntoElement {
    let keys = signal(items());
    let list = element_ref();
    view()
        .size_full()
        .child(
            view()
                .test_id("end")
                .on_press(move || {
                    list.scroll_to_index((ITEMS - 1) as u32, Percentage(0.0), px(0.0), false)
                })
                .child(text("End")),
        )
        .child(
            virtual_list(
                move || keys.with(Vec::len),
                move |at: Position| {
                    text(move || format!("Item {}", keys.with(|k| k[at.index()].clone())))
                },
            )
            .keys(move || keys.get())
            .element_ref(&list)
            .flex_1(),
        )
}

#[component]
fn AgentList() -> impl IntoElement {
    let list = component_ref::<components::VirtualList>();
    view()
        .size_full()
        .child(
            view()
                .test_id("end")
                .on_press(move || {
                    if let Some(m) = list.api::<components::VirtualListMethods>() {
                        m.scroll_to_index((ITEMS - 1) as u32)
                    }
                })
                .child(text("End")),
        )
        .child(
            components::virtual_list()
                .component_ref(&list)
                .keys(items())
                .render_item(|row: &components::VirtualListRow| text(format!("Item {}", row.key))),
        )
}

/// Mount (to the first row on screen) and a jump to the last row (a press to its commit).
fn time_list<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("text:Item 0").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:end").expect("pressed");
    app.wait_for("text:Item 9999").expect("scrolled");
    (mount, started.elapsed())
}

fn report_list<C: Component<Props = ()>>(name: &str) {
    let _ = time_list::<C>();
    let runs: Vec<_> = (0..15).map(|_| time_list::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let jump = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: mount {mount:?}, jump to the last {jump:?}");
}

#[component]
fn PlainGrid() -> impl IntoElement {
    let keys = signal(items());
    let list = element_ref();
    view()
        .size_full()
        .child(
            view()
                .test_id("end")
                .on_press(move || {
                    list.scroll_to_index((ITEMS - 1) as u32, Percentage(0.0), px(0.0), false)
                })
                .child(text("End")),
        )
        .child(
            virtual_list(
                move || keys.with(Vec::len),
                move |at: Position| {
                    text(move || format!("Item {}", keys.with(|k| k[at.index()].clone())))
                        .h(px(64.0))
                },
            )
            .keys(move || keys.get())
            .columns(4u32)
            .column_gap(px(8.0))
            .element_ref(&list)
            .flex_1(),
        )
}

#[component]
fn AgentGrid() -> impl IntoElement {
    let grid = component_ref::<components::VirtualGrid>();
    view()
        .size_full()
        .child(
            view()
                .test_id("end")
                .on_press(move || {
                    if let Some(m) = grid.api::<components::VirtualGridMethods>() {
                        m.scroll_to_index((ITEMS - 1) as u32, components::VirtualGridAlign::Auto)
                    }
                })
                .child(text("End")),
        )
        .child(
            components::virtual_grid()
                .component_ref(&grid)
                .keys(items())
                .min_item_width(140.0)
                .render_item(|c: &components::VirtualGridCell| {
                    text(format!("Item {}", c.key)).h(px(64.0))
                }),
        )
}

/// 10,000 lines of terminal output, made up, every tenth in color.
fn output(from: usize, n: usize) -> String {
    (from..from + n)
        .map(|i| {
            if i % 10 == 0 {
                format!("\u{1b}[32mok\u{1b}[0m step {i}\n")
            } else {
                format!("step {i} of the build\n")
            }
        })
        .collect()
}

#[component]
fn PlainLog() -> impl IntoElement {
    let lines = signal(
        output(0, ITEMS)
            .lines()
            .map(|l| SharedString::from(l.to_string()))
            .collect::<Vec<_>>(),
    );
    view()
        .size_full()
        .child(
            view()
                .test_id("more")
                .on_press(move || {
                    lines.update(|l| {
                        l.extend(
                            output(ITEMS, 100)
                                .lines()
                                .map(|l| SharedString::from(l.to_string())),
                        )
                    })
                })
                .child(text("More")),
        )
        .child(
            virtual_list(
                move || lines.with(Vec::len),
                move |at: Position| text(move || lines.with(|l| l[at.index()].clone())),
            )
            .follow_end(px(24.0))
            .initial_scroll_at_end()
            .flex_1(),
        )
}

#[component]
fn Terminal() -> impl IntoElement {
    let out = signal(SharedString::from(output(0, ITEMS)));
    let sessions = move || {
        vec![components::TerminalSession {
            id: "build".into(),
            title: "build".into(),
            output: out.get(),
            running: Some(true),
            status: None,
        }]
    };
    view()
        .size_full()
        .child(
            view()
                .test_id("more")
                .on_press(move || out.update(|o| *o = format!("{o}{}", output(ITEMS, 100)).into()))
                .child(text("More")),
        )
        .child(components::terminal_viewer().sessions(sessions).flex_1())
}

/// Mount (to the last line on screen) and 100 lines appended (a press to the new last line).
fn time_log<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for(&format!("text:step {} of the build", ITEMS - 1))
        .expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:more").expect("pressed");
    app.wait_for(&format!("text:step {} of the build", ITEMS + 99))
        .expect("appended");
    (mount, started.elapsed())
}

fn report_log<C: Component<Props = ()>>(name: &str) {
    let _ = time_log::<C>();
    let runs: Vec<_> = (0..15).map(|_| time_log::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let append = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: mount {mount:?}, 100 lines appended {append:?}");
}

/// A terminal shows its last lines and follows what is appended.
#[test]
fn a_terminal_follows_its_output() {
    let _ = time_log::<Terminal>();
}

/// Galleries in a conversation: 200 of four thumbnails each (800 images);
/// the flip gives each a fifth.
const GALLERIES: usize = 200;
const PIXEL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+a7z8AAAAASUVORK5CYII=";

/// The floor: per gallery a wrapping row of nsh-base buttons, each a square
/// 176-point image named by its alt, rounded and clipped.
#[component]
fn PlainGalleries() -> impl IntoElement {
    page(GALLERIES, |g, flip| {
        view()
            .w(px(752.0))
            .flex_row()
            .flex_wrap()
            .gap_4()
            .child(each(
                move || (0..if flip.get() { 5usize } else { 4 }).collect::<Vec<_>>(),
                move |n: &usize| *n,
                move |n: ReadSignal<usize>, _| {
                    nsh_base::button()
                        .accessibility_label(format!("Sample {g}.{}", n.get_untracked()))
                        .size(px(176.0))
                        .rounded_lg()
                        .overflow_hidden()
                        .child(image(nsh_core::element::ImageSrc::from(PIXEL)).size_full())
                },
            ))
            .into_element()
    })
}

/// agentui's MediaGallery: the same thumbnails (its `max` 6), the flip its
/// items given again with a fifth.
#[component]
fn AgentGalleries() -> impl IntoElement {
    page(GALLERIES, |g, flip| {
        let image = move |i: usize| components::MediaItem {
            src: Some(PIXEL.into()),
            alt: format!("Sample {g}.{i}").into(),
            ..Default::default()
        };
        components::media_gallery()
            .w(px(752.0))
            .items(move || {
                (0..if flip.get() { 5 } else { 4 })
                    .map(image)
                    .collect::<Vec<_>>()
            })
            .into_element()
    })
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_viewers() {
    let only = std::env::var("ROWS").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    for (name, f) in [
        (
            "1,000 plain tool buttons",
            report_of::<PlainTools> as fn(&str),
        ),
        ("1,000 ViewerTool in groups", report_of::<Tools>),
        ("100 QrCode (re-encoded)", report_of::<Codes>),
        ("10,000-line file, editor alone", report_file::<PlainFile>),
        ("10,000-line file, in a Viewer", report_file::<ViewerFile>),
        ("10,000 rows, nsh's list alone", report_list::<PlainList>),
        ("10,000 rows, VirtualList", report_list::<AgentList>),
        (
            "10,000 tiles, nsh's list in columns alone",
            report_list::<PlainGrid>,
        ),
        ("10,000 tiles, VirtualGrid", report_list::<AgentGrid>),
        ("10,000 log lines, nsh's list alone", report_log::<PlainLog>),
        ("10,000 log lines, TerminalViewer", report_log::<Terminal>),
        (
            "200 galleries of 4 thumbnails, nsh-base buttons alone",
            report_of::<PlainGalleries>,
        ),
        (
            "200 galleries of 4 thumbnails, MediaGallery",
            report_of::<AgentGalleries>,
        ),
    ] {
        if wanted(name) {
            f(name)
        }
    }
}

/// Galleries mount and take a fifth image each.
#[test]
fn galleries_mount_and_grow() {
    let mut app = start::<AgentGalleries>();
    app.wait_for("Row 0").unwrap();
    app.press("id:flip").unwrap();
    app.wait_for("Flipped").unwrap();
    assert_eq!(app.screen().count("role:button[Sample 0.4]").unwrap(), 1);
}

/// A VirtualList shows its first rows and jumps to its last.
#[test]
fn a_virtual_list_mounts_and_jumps_to_its_last_row() {
    let _ = time_list::<AgentList>();
}

/// A VirtualGrid shows its first tiles and jumps to its last.
#[test]
fn a_virtual_grid_mounts_and_jumps_to_its_last_tile() {
    let _ = time_list::<AgentGrid>();
}

/// The tools and codes mount and follow the flip; the file opens and scrolls.
#[test]
fn viewers_rows_mount_and_flip() {
    let mut app = start::<Tools>();
    app.wait_for("Row 0").unwrap();
    app.press("id:flip").unwrap();
    app.wait_for("Flipped").unwrap();
    assert!(!app.screen().enabled("role:button[Tool 0]").unwrap());
    let mut app = start::<Codes>();
    app.wait_for("Row 0").unwrap();
    // The codes on screen (the headless window shows some of the hundred).
    assert!(app.screen().count("role:image[QR code]").unwrap() > 0);
    let mut app = start::<ViewerFile>();
    app.wait_for("id:code").unwrap();
    assert_eq!(app.screen().count(LAST).unwrap(), 0);
    app.press("id:end").unwrap();
    app.wait_for(LAST).unwrap();
}

/// 10,000 rows of four columns, made up, the first column falling.
fn table_rows() -> Vec<Vec<SharedString>> {
    (0..ITEMS)
        .map(|i| {
            let n = ITEMS - 1 - i;
            vec![
                format!("r{n:05}").into(),
                ["eu", "us", "apac"][n % 3].into(),
                format!("{}", n % 97).into(),
                format!("{}", (n * 37) % 1000).into(),
            ]
        })
        .collect()
}

/// nsh-base's DataTable alone: the same rows and cell selection; the
/// update sorts them (the data given again, rising).
#[component]
fn PlainTable() -> impl IntoElement {
    let rising = signal(false);
    let data = computed(move || {
        let mut rows = table_rows();
        if rising.get() {
            rows.reverse();
        }
        let mut d = nsh_base::DataTableRows::new(rows.len());
        for c in 0..4 {
            d = d.texts(&c.to_string(), rows.iter().map(|r| r[c].to_string()));
        }
        d
    });
    view()
        .size_full()
        .child(
            view()
                .test_id("end")
                .on_press(move || rising.set(true))
                .child(text("End")),
        )
        .child(
            nsh_base::data_table()
                .flex_1()
                .columns(
                    (0..4)
                        .map(|c| {
                            let mut col = nsh_base::DataTableColumn::default();
                            col.key = c.to_string().into();
                            col
                        })
                        .collect::<Vec<_>>(),
                )
                .data(move || data.get())
                .cell_selectable(true),
        )
}

/// agentui's TableViewer: the update is its sort button (by the first
/// column, rising).
#[component]
fn AgentTable() -> impl IntoElement {
    let columns: Vec<components::TableViewerColumn> = ["name", "region", "price", "seats"]
        .into_iter()
        .map(|n| components::TableViewerColumn {
            name: n.into(),
            r#type: None,
        })
        .collect();
    view().size_full().child(
        components::table_viewer()
            .flex_1()
            .name("rows.csv")
            .columns(columns)
            .rows(table_rows()),
    )
}

/// Mount (the first row on screen) and sorted rising (the least first).
fn time_table<C: Component<Props = ()>>(sort: &str) -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("text:r09999").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press(sort).expect("pressed");
    app.wait_for("text:r00000").expect("sorted");
    (mount, started.elapsed())
}

fn report_table<C: Component<Props = ()>>(name: &str, sort: &str) {
    let _ = time_table::<C>(sort);
    let runs: Vec<_> = (0..15).map(|_| time_table::<C>(sort)).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let sorted = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: mount {mount:?}, sorted {sorted:?}");
}

/// A table viewer shows its first rows and sorts them.
#[test]
fn a_table_viewer_mounts_and_sorts() {
    let _ = time_table::<AgentTable>(SORT);
}

const SORT: &str = "role:button[Sort by name, ascending]";

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_tables() {
    report_table::<PlainTable>("10,000 rows, nsh-base's DataTable alone", "id:end");
    report_table::<AgentTable>("10,000 rows, TableViewer", SORT);
}

/// agentui's CodeViewer, embedded, of the 10,000-line file: open, and to
/// its last line by its find's `:10000` (agentui's "Go to Line").
#[component]
fn AgentCodeFile() -> impl IntoElement {
    view().size_full().child(text("Opened")).child(
        components::code_viewer()
            .flex_1()
            .variant(components::CodeViewerVariant::Embedded)
            .name(Some("main.rs".into()))
            .code(file()),
    )
}

fn time_code() -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<AgentCodeFile>();
    app.wait_for("Opened").expect("opened");
    app.wait_for("id:code-editor").expect("the editor");
    let open = started.elapsed();
    app.wait_for("role:button[Find]").expect("its tools");
    app.press("role:button[Find]").expect("find");
    app.wait_for("id:code-find").expect("the find");
    let started = Instant::now();
    app.type_text("id:code-find", ":10000").expect("typed");
    app.wait_for(LAST).expect("scrolled");
    (open, started.elapsed())
}

/// A code viewer opens a long file and goes to its last line.
#[test]
fn a_code_viewer_opens_a_long_file_and_goes_to_its_end() {
    let _ = time_code();
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_code() {
    report_file::<PlainFile>("10,000-line file, editor alone");
    let _ = time_code();
    let runs: Vec<_> = (0..7).map(|_| time_code()).collect();
    let open = runs.iter().map(|r| r.0).min().unwrap();
    let end = runs.iter().map(|r| r.1).min().unwrap();
    println!("10,000-line file, CodeViewer: open {open:?}, to the end {end:?}");
}

/// 10,000 files, made up: their names in order, their sizes not.
fn file_size(i: usize) -> f64 {
    ((i * 7919 + 1) % ITEMS) as f64
}

/// The file sorted first by size: the one of size 0.
fn smallest() -> usize {
    (0..ITEMS).find(|&i| file_size(i) == 0.0).unwrap()
}

#[component]
fn PlainFiles() -> impl IntoElement {
    let order = signal((0..ITEMS).collect::<Vec<_>>());
    view()
        .size_full()
        .child(
            view()
                .test_id("sort")
                .on_press(move || {
                    let mut by = (0..ITEMS).collect::<Vec<_>>();
                    by.sort_by(|&a, &b| file_size(a).total_cmp(&file_size(b)));
                    order.set(by);
                })
                .child(text("Sort")),
        )
        .child(
            virtual_list(
                move || order.with(Vec::len),
                move |at: Position| {
                    let i = move || order.with(|o| o[at.index()]);
                    view()
                        .flex_row()
                        .h(px(32.0))
                        .child(text(move || format!("file-{:05}.txt", i())).flex_1())
                        .child(text(move || format!("{} B", file_size(i()))))
                },
            )
            .keys(move || order.with(|o| o.iter().map(|i| i.to_string()).collect::<Vec<_>>()))
            .flex_1(),
        )
}

#[component]
fn AgentFiles() -> impl IntoElement {
    let files = (0..ITEMS)
        .map(|i| agentui::viewers::ViewerFile {
            size: Some(file_size(i)),
            ..agentui::viewers::ViewerFile::file(format!("{i}"), format!("file-{i:05}.txt"))
        })
        .collect::<Vec<_>>();
    let selected = signal(None::<SharedString>);
    view().size_full().child(
        components::files_viewer()
            .name("acme")
            .files(Some(files.into()))
            .selected(move || selected.get())
            .on_select(move |f: &agentui::viewers::ViewerFile| selected.set(Some(f.id.clone())))
            .flex_1(),
    )
}

/// Mount (its first row on screen) and sorted by size (the smallest first).
fn time_files<C: Component<Props = ()>>(sort: &str) -> (Duration, Duration) {
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for("text:file-00000.txt").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press(sort).expect("pressed");
    app.wait_for(&format!("text:file-{:05}.txt", smallest()))
        .expect("sorted");
    (mount, started.elapsed())
}

fn report_files<C: Component<Props = ()>>(name: &str, sort: &str) {
    let _ = time_files::<C>(sort);
    let runs: Vec<_> = (0..15).map(|_| time_files::<C>(sort)).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let sorted = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: mount {mount:?}, sorted by size {sorted:?}");
}

/// A files viewer shows its first files and sorts them by size.
#[test]
fn a_files_viewer_mounts_and_sorts_by_size() {
    let _ = time_files::<AgentFiles>("role:button[Sort by Size]");
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_files() {
    report_files::<PlainFiles>("10,000 files, nsh's list alone (given sorted)", "id:sort");
    report_files::<AgentFiles>("10,000 files, FilesViewer", "role:button[Sort by Size]");
}
