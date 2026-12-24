//! Markdown from Rust, headless: agentui's prose on
//! nsh-base's TextView, fenced code as agentui's CodeBlock, a reply
//! streamed in token by token.

use std::time::{Duration, Instant};

use agentui::components;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    // The fixed-width fixtures reach 900pt. A 390pt viewport clips the
    // trailing actions of the wider code and diagram headers.
    let mut config = EngineConfig::new(root);
    config.viewport.width = px(900.0);
    Headless::start(config).expect("the engine starts")
}

fn source() -> String {
    let mut s = String::from(
        "## Plan\n\nThe build of **acme** runs in two steps:\n\n- fetch\n- compile\n\n```ts\n",
    );
    for i in 1..=20 {
        s.push_str(&format!("const step{i} = {i};\n"));
    }
    s.push_str("```\n\nUse `make` to run it.\n");
    s
}

#[component]
fn Reply() -> impl IntoElement {
    let said = signal(SharedString::from("The answer"));
    let k = signal(0usize);
    view()
        .test_id("reply")
        .w(px(560.0))
        .p_4()
        .child(
            nsh_base::button()
                .test_id("token")
                .on_press(move || {
                    let n = k.get_untracked();
                    k.set(n + 1);
                    said.update(|s| *s = format!("{s} word{n}").into());
                })
                .child("Token"),
        )
        .child(components::markdown().children(source()))
        .child(components::markdown().streaming(true).children(said))
}

#[test]
fn prose_lists_and_code_show_as_agentui_does() {
    let mut app = start::<Reply>();
    app.wait_for("text:Plan").unwrap();
    app.wait_for("text:fetch").unwrap();
    // Fenced code is a code block: its language in its header, numbered,
    // folded to 12 lines with the bar's count.
    app.wait_for("text:ts").unwrap();
    app.wait_for("label:Copy").unwrap();
    let bounds = |q: &str| app.screen().layout(q).unwrap().unwrap().bounds;
    let reply = bounds("id:reply");
    let copy = bounds("label:Copy");
    let inset = reply.origin.x.0 + reply.size.width.0 - copy.origin.x.0 - copy.size.width.0;
    // The reply has 16pt padding and the header adds its own end inset.
    assert!((16.0..=28.0).contains(&inset), "Copy inset {inset}");
    app.wait_for("text:20 lines").unwrap();
    app.press("text:Show all").unwrap();
    app.wait_for("text:/const step20 = 20;/").unwrap();
}

#[component]
fn Headed() -> impl IntoElement {
    view()
        .w(px(560.0))
        .child(components::markdown().children("## Plan\n\nSteps.\n\n### Fetch `acme`"))
        .child(
            components::markdown()
                .heading_offset(3.0)
                .children("# Card plan\n\n## Card step"),
        )
}

#[test]
fn headings_are_headers_with_their_levels() {
    let mut app = start::<Headed>();
    app.wait_for("text:Steps.").unwrap();
    let level = |app: &mut Headless, q: &str| {
        app.screen()
            .accessibility(Some(q))
            .unwrap()
            .unwrap_or_else(|| panic!("no {q}"))
            .level
    };
    assert_eq!(level(&mut app, "role:header[Plan]"), Some(2));
    assert_eq!(level(&mut app, "role:header[Fetch acme]"), Some(3));
    // Offset as agentui's `headingOffset`: announced lower, at most 6.
    assert_eq!(level(&mut app, "role:header[Card plan]"), Some(4));
    assert_eq!(level(&mut app, "role:header[Card step]"), Some(5));
}

#[test]
fn a_streamed_reply_grows_token_by_token() {
    let mut app = start::<Reply>();
    app.wait_for("text:The answer").unwrap();
    let started = Instant::now();
    for n in 0..100 {
        app.press("id:token").unwrap();
        app.wait_for(&format!("text:/word{n}$/")).unwrap();
    }
    // Debug build, headless: a bound, not a benchmark.
    assert!(started.elapsed() < Duration::from_secs(30));
}

#[component]
fn Colored() -> impl IntoElement {
    let said = signal(SharedString::from(
        "Here:\n\n```rust\n// first\nlet total = 1;\n",
    ));
    let k = signal(0usize);
    view()
        .w(px(560.0))
        .p_4()
        .child(
            nsh_base::button()
                .test_id("token")
                .on_press(move || {
                    let n = k.get_untracked();
                    k.set(n + 1);
                    said.update(|s| {
                        *s = if n % 20 == 19 {
                            format!("{s}\nlet step{n} = {n};")
                        } else {
                            format!("{s} t{n}")
                        }
                        .into()
                    });
                })
                .child("Token"),
        )
        .child(
            components::markdown()
                .children("```ts\n// a note\nconst size = 2;\nlet name = \"acme\";\n```\n"),
        )
        .child(components::markdown().streaming(true).children(said))
}

#[test]
fn fenced_code_is_colored_as_agentuis() {
    let mut app = start::<Colored>();
    app.wait_for("text:/const size/").unwrap();
    // Colors come from a blocking thread: wait for the keyword's span.
    app.wait_until("const colored", Duration::from_secs(10), |s| {
        s.span_style("text:const")
            .is_ok_and(|k| s.span_style("text:size").is_ok_and(|p| p.color != k.color))
    })
    .unwrap();
    let s = app.screen();
    let keyword = s.span_style("text:const").unwrap();
    let plain = s.span_style("text:size").unwrap();
    let comment = s.span_style("text:/a note/").unwrap();
    let string = s.span_style("text:\"acme\"").unwrap();
    assert_ne!(keyword.color, plain.color);
    assert_ne!(string.color, plain.color);
    assert_ne!(string.color, keyword.color);
    assert!(comment.italic);
    assert!(!keyword.italic);
}

#[test]
fn a_streamed_fence_grows_in_place_and_is_colored() {
    let mut app = start::<Colored>();
    app.wait_for("text:rust").unwrap();
    let started = Instant::now();
    for n in 0..100 {
        app.press("id:token").unwrap();
        if n % 20 == 19 {
            app.wait_for(&format!("text:/step{n}/")).unwrap();
        } else {
            app.wait_for(&format!("text:/ t{n}$/")).unwrap();
        }
    }
    assert!(started.elapsed() < Duration::from_secs(30));
    // The open fence's lines are colored as they come.
    app.wait_until("the last line colored", Duration::from_secs(10), |s| {
        s.span_style("text:99;").is_ok()
    })
    .unwrap();
    let s = app.screen();
    let n = s.span_style("text:99;").unwrap();
    let name = s.span_style("text:step99").unwrap();
    assert_ne!(n.color, name.color);
}

#[component]
fn LongFence() -> impl IntoElement {
    let opened = signal(SharedString::default());
    let wide = format!("const sample = \"{}\";", "A long acme line. ".repeat(20));
    view()
        .w(px(560.0))
        .p_4()
        .child(
            components::markdown()
                .openable(true)
                .on_open_code(move |e: &components::MarkdownEvent| {
                    if let components::MarkdownEvent::OpenCode(code, _, title) = e {
                        opened.set(SharedString::from(format!(
                            "Opened {} {}",
                            title.clone().unwrap_or_default(),
                            code.len()
                        )));
                    }
                })
                .children(format!(
                    "```ts title=\"main.ts\"\n{wide}\n```\n\n```sh\necho acme\n```\n"
                )),
        )
        .child(text(move || opened.get()))
}

#[test]
fn a_long_fence_wraps_and_opens() {
    let mut app = start::<LongFence>();
    app.wait_for("role:button[Wrap lines]").unwrap();
    // Only the long fence has the toggle; both have the open button.
    assert_eq!(app.screen().count("role:button[Wrap lines]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Open]").unwrap(), 2);
    app.press("role:button[Wrap lines]").unwrap();
    app.press("role:button[Open] >> nth=0").unwrap();
    app.wait_for("text:Opened main.ts 378").unwrap();
}

#[component]
fn Tabled() -> impl IntoElement {
    view()
        .w(px(360.0))
        .p_4()
        .child(components::markdown().children(
            "Timings:\n\n| Step | Time |\n| :--- | ---: |\n| fetch | 2 s |\n| compile | 9 s |\n",
        ))
}

#[test]
fn a_table_has_agentui_s_header_its_size_copy_and_full_screen() {
    let mut app = start::<Tabled>();
    app.wait_for("id:markdown-table-header").unwrap();
    // Its size over it, unheard (a screen reader says a table's size).
    assert!(app.screen().shows("2 rows · 2 columns"));
    // Copy: the table as Markdown, and as HTML for apps that paste it.
    app.press("id:markdown-table-copy").unwrap();
    assert_eq!(
        app.screen().clipboard(),
        Some("| Step | Time |\n| :--- | ---: |\n| fetch | 2 s |\n| compile | 9 s |")
    );
    // Full screen: a dialog of the table alone, its title and size.
    app.press("role:button[Full screen]").unwrap();
    app.wait_for("role:header[Table]").unwrap();
    app.wait_for("id:markdown-table-dialog-content").unwrap();
    assert_eq!(
        app.screen()
            .count("id:markdown-table-dialog-content >> compile")
            .unwrap(),
        1
    );
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:header[Table]", Duration::from_secs(5))
        .unwrap();
}

#[component]
fn FindFence() -> impl IntoElement {
    let mut src = String::from("Generated:\n\n```ts\n");
    for i in 0..5000 {
        if i == 2999 {
            src.push_str("export const value3000 = 3000 // amberneedle\n");
        } else {
            src.push_str(&format!("export const value{} = {}\n", i + 1, i + 1));
        }
    }
    src.push_str("```");
    let offset = src.find("amberneedle").unwrap();
    let src = SharedString::from(src);
    let found = signal(None::<components::MarkdownMatch>);
    let outer = element_ref();
    view()
        .w(px(900.0))
        .h(px(700.0))
        .flex_col()
        .child(
            nsh_base::button()
                .test_id("find")
                .on_press(move || {
                    outer.scroll_to_index(0, Percentage(0.0), px(0.0), false);
                    found.set(Some(components::MarkdownMatch {
                        start: offset,
                        end: offset + "amberneedle".len(),
                    }));
                })
                .child("Find"),
        )
        .child(
            virtual_list(1, move |_| {
                let src = src.clone();
                components::markdown()
                    .test_id(Some(SharedString::from("markdown")))
                    .find_match(move || found.get())
                    .children(src)
            })
            .element_ref(&outer)
            .test_id("conversation")
            .initial_scroll_at_end()
            .flex_1()
            .estimated_item_size(px(300.0)),
        )
}

#[test]
fn find_match_expands_long_fence_and_scrolls_target_line_into_view() {
    let mut app = start::<FindFence>();
    app.wait_for("text:/5000 lines/").unwrap();
    app.press("id:find").unwrap();
    let target = "id:markdown:code:markdown-find-target:chunks:chunk-2944";
    app.wait_for(target).unwrap();
    app.wait_until("line 3000 visible", Duration::from_secs(3), |s| {
        let Some(chunk) = s.layout(target).ok().flatten() else {
            return false;
        };
        let Some(vp) = s.layout("id:conversation").ok().flatten() else {
            return false;
        };
        let y = chunk.bounds.origin.y.0 + 55.0 * 20.0;
        y >= vp.bounds.origin.y.0 && y + 20.0 <= vp.bounds.origin.y.0 + vp.bounds.size.height.0
    })
    .unwrap_or_else(|e| {
        let s = app.screen();
        let chunk = s.layout(target).ok();
        let vp = s.layout("id:conversation").ok();
        panic!("wait failed: {e}; chunk={chunk:?}; vp={vp:?}");
    });
}

#[component]
fn ManyHeadings() -> impl IntoElement {
    let source = (1..=12)
        .map(|i| format!("## Section {i}\n\n"))
        .collect::<String>();
    let report = signal(SharedString::default());
    view()
        .w(px(560.0))
        .flex_col()
        .child(text(move || report.get()))
        .child(
            components::markdown()
                .children(source)
                .observe_headings(true)
                .on_headings(move |headings: &Vec<components::MarkdownHeading>| {
                    let measured = headings
                        .iter()
                        .filter(|h| h.layout.is_some_and(|bounds| bounds.height > 0.0))
                        .map(|h| h.text.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    report.set(SharedString::from(measured));
                }),
        )
}

// Functional smoke test. Headless exposes the reported layout order but no per-answer commit IDs.
#[test]
fn reports_all_measured_headings_in_layout_order() {
    let mut app = start::<ManyHeadings>();
    let expected = (1..=12)
        .map(|i| format!("Section {i}"))
        .collect::<Vec<_>>()
        .join(", ");
    app.wait_for(&format!("text:{expected}")).unwrap();
}

#[component]
fn RichMarkdown() -> impl IntoElement {
    let seen_headings = signal(SharedString::default());
    let diagram_md = component_ref::<components::Markdown>();
    let asked = signal(SharedString::default());
    let doc = nsh_base::text_view::Parser::new().markdown("## From Doc\n\nParsed ahead.");
    view()
        .w(px(640.0))
        .flex_col()
        .gap_3()
        .child(text(move || seen_headings.get()).test_id("seen-headings"))
        .child(text(move || asked.get()))
        .child(
            components::markdown()
                .test_id(Some(SharedString::from("doc-md")))
                .document(Some(doc))
                .observe_headings(true)
                .on_headings(move |hs: &Vec<components::MarkdownHeading>| {
                    let summary = hs
                        .iter()
                        .map(|h| format!("{}:{}", h.id, h.level))
                        .collect::<Vec<_>>()
                        .join(",");
                    seen_headings.set(SharedString::from(summary));
                }),
        )
        .child(
            components::markdown()
                .streaming(true)
                .is_animating(Some(true))
                .caret(Some(components::MarkdownCaret::Block))
                .children("Streaming now"),
        )
        .child(
            components::markdown()
                .test_id(Some(SharedString::from("links-md")))
                .link_protocols(vec![SharedString::from("acme")])
                .link_is_chip(Some(agentui::func::Func(
                    std::rc::Rc::new(|url: SharedString| url.starts_with("acme://"))
                        as std::rc::Rc<dyn Fn(SharedString) -> bool>,
                )))
                .render_link(|link: &components::MarkdownLinkNode| {
                    text(format!("CHIP:{}", link.text))
                })
                .link_icon(|_url: &SharedString| text("ICON"))
                .component_ref(&diagram_md)
                .draws_diagrams(true)
                .on_draw_diagram(move |e: &components::MarkdownEvent| {
                    if let components::MarkdownEvent::DrawDiagram(id, code, theme) = e {
                        asked.set(SharedString::from(format!(
                            "ASKED:{} {}",
                            code.trim(),
                            theme.appearance
                        )));
                        if let Some(api) = diagram_md.api::<components::MarkdownApi>() {
                            api.diagram_drawn(
                                *id,
                                components::MarkdownDiagramDrawing {
                                    svg: "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120\" height=\"40\"/>".into(),
                                    width: 120.0,
                                    height: 40.0,
                                },
                            );
                        }
                    }
                })
                .children(
                    "[Spec](acme://spec), [Bad](javascript:alert(1)), [Docs](https://example.com)[^1]\n\n```mermaid\ngraph LR\nA-->B\n```\n\n[^1]: Reference note",
                ),
        )
}

#[test]
fn document_headings_caret_links_diagrams_and_citations() {
    let mut app = start::<RichMarkdown>();
    app.wait_for("text:From Doc").unwrap();
    app.wait_for("text:Parsed ahead.").unwrap();
    app.wait_for("text:from-doc:2").unwrap();
    app.wait_for("text:/Streaming now▋/").unwrap();
    app.wait_for("text:CHIP:Spec").unwrap();
    app.wait_for("text:/\\[blocked\\]/").unwrap();
    app.wait_for("text:ICON").unwrap();
    app.wait_for("text:/ASKED:graph LR[\\s\\S]*light/").unwrap();
    app.wait_for("role:image[Diagram]").unwrap();
    app.wait_for("role:button[Show code]").unwrap();
    app.press("role:button[Show code]").unwrap();
    app.wait_for_gone("role:image[Diagram]", std::time::Duration::from_secs(5))
        .unwrap();
    app.wait_for("role:link[Source 1]").unwrap();
    app.wait_for("role:group[Source]").unwrap();
}

const WIDE_TABLES_MD: &str = "\
Intro paragraph.

| Service | Region | Primary Host | Fallback Host | Replica Pool | Latency P50 | Latency P99 | Monthly Budget |
| --- | --- | --- | --- | --- | --- | --- | --- |
| acme-api | us-east-1 | api-01.example.com | api-02.example.com | pool-alpha-primary | 12 ms | 48 ms | $4,200 |

| Key | Value |
| --- | --- |
| env | prod |
";

#[component]
fn WideTableInScroller() -> impl IntoElement {
    view().size_full().child(
        agentui::ui::message_scroller()
            .keys(vec![SharedString::from("m1")])
            .render_item(|_: &agentui::ui::MessageScrollerRow| {
                view().w_full().items_center().child(
                    view().w(px(640.0)).child(
                        components::markdown()
                            .test_id(Some(SharedString::from("md")))
                            .children(WIDE_TABLES_MD),
                    ),
                )
            }),
    )
}

#[test]
fn wide_table_breaks_out_inside_message_scroller_up_to_72rem() {
    let root = Root::of::<WideTableInScroller>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(1400.0), px(800.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("text:acme-api").unwrap();
    app.wait_until("wide table breakout", Duration::from_secs(3), |s| {
        s.layout("id:md:table:0")
            .ok()
            .flatten()
            .is_some_and(|l| l.bounds.size.width.0 > 640.0)
    })
    .unwrap();
    let s = app.screen();
    let col = s.layout("id:md").unwrap().unwrap().bounds;
    let wide = s.layout("id:md:table:0").unwrap().unwrap().bounds;
    let narrow = s.layout("id:md:table:1").unwrap().unwrap().bounds;
    // Wide table breaks out past the 640pt reading column, capped at 72rem (1152pt), centered.
    assert!(
        wide.size.width.0 > col.size.width.0 + 100.0,
        "wide table ({}) should exceed column ({})",
        wide.size.width.0,
        col.size.width.0
    );
    assert!(
        wide.size.width.0 <= 1152.5,
        "wide table ({}) should cap at 72rem (1152pt)",
        wide.size.width.0
    );
    let col_center = col.origin.x.0 + col.size.width.0 / 2.0;
    let wide_center = wide.origin.x.0 + wide.size.width.0 / 2.0;
    assert!(
        (col_center - wide_center).abs() < 2.0,
        "wide table should stay centered over column ({wide_center} vs {col_center})"
    );
    // Narrow table stays at the reading column's width.
    assert!(
        (narrow.size.width.0 - col.size.width.0).abs() < 2.0,
        "narrow table ({}) should stay column width ({})",
        narrow.size.width.0,
        col.size.width.0
    );
}

#[component]
fn DiagramMidReply() -> impl IntoElement {
    let streaming = signal(true);
    let asked = signal(0u32);
    let md = component_ref::<components::Markdown>();
    view()
        .w(px(640.0))
        .flex_col()
        .gap_3()
        .child(
            nsh_base::button()
                .on_press(move || streaming.set(false))
                .child("Finish"),
        )
        .child(text(move || format!("asked:{}", asked.get())))
        .child(
            components::markdown()
                .component_ref(&md)
                .streaming(move || streaming.get())
                .draws_diagrams(true)
                .on_draw_diagram(move |e: &components::MarkdownEvent| {
                    if let components::MarkdownEvent::DrawDiagram(id, _, _) = e {
                        asked.update(|n| *n += 1);
                        if let Some(api) = md.api::<components::MarkdownApi>() {
                            api.diagram_drawn(
                                *id,
                                components::MarkdownDiagramDrawing {
                                    svg: "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120\" height=\"40\"/>".into(),
                                    width: 120.0,
                                    height: 40.0,
                                },
                            );
                        }
                    }
                })
                .children("The flow so far:\n\n```mermaid\ngraph LR\nA-->B\n```\n\nStill writing"),
        )
}

/// agentui's `isAnimating !== false`: a closed fence in a reply still
/// streaming, `is_animating` not given, is not drawn until the reply ends.
#[test]
fn a_diagram_waits_for_the_reply_to_end() {
    let mut app = start::<DiagramMidReply>();
    app.wait_for("text:/Still writing/").unwrap();
    app.wait_for("text:/graph LR/").unwrap();
    assert!(app.screen().shows("asked:0"));
    assert_eq!(app.screen().matches("role:image[Diagram]"), Ok(false));
    app.press("text:Finish").unwrap();
    app.wait_for("text:asked:1").unwrap();
    app.wait_for("role:image[Diagram]").unwrap();
}
