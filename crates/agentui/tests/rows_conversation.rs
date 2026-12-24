//! Conversation benchmarks: what agentui's message parts
//! cost, headless. 1,000 Messages and 1,000 Bubbles mounted and updated (a
//! press flipping a signal each reads), and a conversation of 1,000
//! messages in nsh's virtualized List: mounted, one message appended, one
//! message's text streamed, at 1,000 and 10,000 messages, with history
//! prepended and a jump to a message (crate::conversation::scroller); 1,000
//! full turns (a user message, an answer in Markdown, two tool calls, a code
//! block) mounted, streamed into and a tool call expanded; syntax colors of
//! 500 lines. Each against plain nsh-core views drawing the same. Run on
//! demand: `cargo test --release --test rows_conversation --
//! --ignored --nocapture --test-threads 1` (`ROWS=<name>` for one).

use std::time::{Duration, Instant};

use agentui::theme::color;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use agentui::components;
use agentui::conversation::highlight::highlight_code;
use agentui::conversation::scroller::{
    MessageScrollerButtonLabels, MessageScrollerDirection, MessageScrollerHandle, message_scroller,
    message_scroller_button,
};
use agentui::ui::{self, BubbleVariant, MessageAlign};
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
        .child((0..N).map(|i| row(i, flip)).collect::<Vec<_>>())
}

/// A message as plain views: a row, a column, a muted rounded box holding
/// a text, aligned to its end by the flip.
fn plain_message(
    label: impl Fn() -> SharedString + 'static,
    end: impl Fn() -> bool + Copy + 'static,
) -> AnyElement {
    view()
        .flex_row()
        .w_full()
        .min_w_0()
        .gap_2()
        .style_with(move |s| if end() { s.flex_row_reverse() } else { s })
        .child(
            view().w_full().min_w_0().gap_2().child(
                view()
                    .max_w(relative(0.8))
                    .min_w_0()
                    .gap_1()
                    .style_with(move |s| if end() { s.self_end() } else { s.self_start() })
                    .child(
                        view()
                            .px_3()
                            .py_2()
                            .rounded(agentui::style::radius_lg())
                            .style_with(|s| s.bg(color::muted()))
                            .child(text(label)),
                    ),
            ),
        )
        .into_element()
}

fn message(label: impl Into<SharedString>, end: impl Fn() -> bool + Copy + 'static) -> AnyElement {
    let label: SharedString = label.into();
    ui::message()
        .align(move || {
            if end() {
                MessageAlign::End
            } else {
                MessageAlign::Start
            }
        })
        .child(
            ui::message_content().child(
                ui::bubble()
                    .variant(BubbleVariant::Muted)
                    .child(ui::bubble_content().child(label)),
            ),
        )
        .into_element()
}

#[component]
fn PlainMessages() -> impl IntoElement {
    page(|i, flip| {
        let label = SharedString::from(format!("Row {i}"));
        plain_message(move || label.clone(), move || flip.get())
    })
}

#[component]
fn Messages() -> impl IntoElement {
    page(|i, flip| message(format!("Row {i}"), move || flip.get()))
}

#[component]
fn PlainBubbles() -> impl IntoElement {
    page(|i, flip| {
        view()
            .max_w(relative(0.8))
            .min_w_0()
            .gap_1()
            .child(
                view()
                    .px_3()
                    .py_2()
                    .rounded(agentui::style::radius_lg())
                    .style_with(move |s| {
                        if flip.get() {
                            s.bg(color::secondary())
                                .text_color(color::secondary_foreground())
                        } else {
                            s.bg(color::primary())
                                .text_color(color::primary_foreground())
                        }
                    })
                    .child(text(format!("Row {i}"))),
            )
            .into_element()
    })
}

#[component]
fn Bubbles() -> impl IntoElement {
    page(|i, flip| {
        ui::bubble()
            .variant(move || {
                if flip.get() {
                    BubbleVariant::Secondary
                } else {
                    BubbleVariant::Default
                }
            })
            .child(ui::bubble_content().child(format!("Row {i}")))
            .into_element()
    })
}

/// How many messages the conversation pages hold (1,000 or 10,000).
static SIZE: AtomicUsize = AtomicUsize::new(N);

/// One message of a conversation: its id, its text (its own signal: a
/// reply streaming in sets only it) and whose it is.
#[derive(Clone, Copy, PartialEq)]
struct Said {
    id: i64,
    text: Signal<SharedString>,
    mine: bool,
}

fn said(id: i64, text: impl Into<SharedString>) -> Said {
    Said {
        id,
        text: signal(text.into()),
        mine: id % 3 == 0,
    }
}

/// A conversation of `SIZE` messages, with buttons that append one, stream
/// a token into the last, prepend a page of 50 and go to the first. `plain`:
/// plain views in nsh's List (the floor); else agentui's MessageScroller
/// (crate::conversation::scroller) of Messages and Bubbles.
fn button(id: &'static str, press: impl Fn() + 'static) -> impl IntoElement {
    nsh_base::button().test_id(id).on_press(press).child(id)
}

fn conversation_page(plain: bool) -> impl IntoElement {
    let n = SIZE.load(Ordering::Relaxed);
    let list = signal(
        (0..n as i64)
            .map(|i| said(i, format!("Row {i}")))
            .collect::<Vec<_>>(),
    );
    let tokens = signal(0usize);
    let stream = move || {
        let k = tokens.get_untracked();
        tokens.set(k + 1);
        if let Some(m) = list.with(|l| l.last().copied()) {
            m.text.update(|t| *t = format!("{t} t{k}").into());
        }
    };
    on_host_event("token", move |_| stream());
    let prepended = signal(0i64);
    let handle = MessageScrollerHandle::new();
    let floor = element_ref();
    let row = move |at: Position| {
        // The row's message, compared: an append or prepend that leaves it
        // in place wakes nothing under it.
        let msg = computed(move || list.with(|l| l.get(at.index()).copied()));
        let text_of = move || msg.get().map(|m| m.text.get()).unwrap_or_default();
        let mine = move || msg.get().is_some_and(|m| m.mine);
        if plain {
            plain_message(text_of, mine)
        } else {
            ui::message()
                .align(move || {
                    if mine() {
                        MessageAlign::End
                    } else {
                        MessageAlign::Start
                    }
                })
                .child(
                    ui::message_content().child(
                        ui::bubble()
                            .variant(BubbleVariant::Muted)
                            .child(ui::bubble_content().child(text(text_of))),
                    ),
                )
                .into_element()
        }
    };
    let count = move || list.with(Vec::len);
    let keys = move || list.with(|l| l.iter().map(|m| m.id).collect::<Vec<_>>());
    let body = if plain {
        view()
            .flex_1()
            .min_h_0()
            .child(
                virtual_list(count, row)
                    .keys(keys)
                    .element_ref(&floor)
                    .initial_scroll_at_end()
                    .follow_end(px(16.0))
                    .row_gap(px(24.0))
                    .flex_1()
                    .min_h_0(),
            )
            .into_element()
    } else {
        view()
            .flex_1()
            .min_h_0()
            .child(message_scroller(handle, count, keys, row))
            .child(message_scroller_button(
                handle,
                MessageScrollerDirection::End,
                MessageScrollerButtonLabels::default,
                || None,
            ))
            .into_element()
    };
    view()
        .h(px(800.0))
        .child(button("append", move || {
            list.update(|l| {
                let id = l.last().map_or(0, |m| m.id + 1);
                l.push(said(id, "Appended"))
            })
        }))
        .child(button("stream", stream))
        .child(button("prepend", move || {
            let p = prepended.get_untracked();
            list.update(|l| {
                let first = l.first().map_or(0, |m| m.id);
                let page: Vec<Said> = (0..50)
                    .map(|i| said(first - 50 + i, format!("Earlier {}", p + i)))
                    .collect();
                l.splice(0..0, page);
            });
            prepended.set(p + 50);
        }))
        .child(button("first", move || {
            if plain {
                floor.scroll_to_index(0, Percentage(0.0), px(0.0), false)
            } else {
                handle.scroll_to_message(0, false)
            }
        }))
        .child(text(move || format!("Prepended {}", prepended.get())))
        .child(body)
}

#[component]
fn PlainConversation() -> impl IntoElement {
    conversation_page(true)
}

#[component]
fn Conversation() -> impl IntoElement {
    conversation_page(false)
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

/// 100 tokens, each a host event (the app's backend) settled to its commit.
/// Not presses and screen queries: the test screen's queries cost in
/// proportion to every view on it, which is the harness's time, not the
/// components'.
fn stream_tokens(app: &mut Headless) -> String {
    let n = 100;
    for _ in 0..n {
        app.send_host_event("token", nsh_core::JsonValue::Null)
            .expect("streamed");
    }
    format!("text:/ t{}$/", n - 1)
}

/// What a conversation's steps cost: mount (to its last message on
/// screen), an append, 100 tokens streamed into the last message (each to
/// its commit), a page of 50 prepended, and a jump to the first message.
#[derive(Clone, Copy)]
struct Steps {
    mount: Duration,
    append: Duration,
    stream: Duration,
    prepend: Duration,
    jump: Duration,
}

fn time_conversation<C: Component<Props = ()>>() -> Steps {
    let n = SIZE.load(Ordering::Relaxed);
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for(&format!("text:Row {}", n - 1))
        .expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:append").expect("pressed");
    app.wait_for("text:Appended").expect("appended");
    let append = started.elapsed();
    let started = Instant::now();
    let last = stream_tokens(&mut app);
    let stream = started.elapsed();
    app.wait_for(&last).expect("streamed");
    let y = |app: &Headless| {
        app.screen()
            .layout("text:/^Appended/")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
    };
    let before = y(&app);
    let started = Instant::now();
    app.press("id:prepend").expect("pressed");
    app.wait_for("text:Prepended 50").expect("prepended");
    let prepend = started.elapsed();
    // What was read stays where it was.
    assert_eq!(y(&app), before, "the reading position moved on prepend");
    let started = Instant::now();
    app.press("id:first").expect("pressed");
    app.wait_for("text:Earlier 0").expect("jumped");
    Steps {
        mount,
        append,
        stream,
        prepend,
        jump: started.elapsed(),
    }
}

fn report_of<C: Component<Props = ()>>(name: &str) {
    let _ = time::<C>();
    let runs: Vec<_> = (0..15).map(|_| time::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let update = runs.iter().map(|r| r.1).min().unwrap();
    println!("{N} {name}: mount {mount:?}, update {update:?}");
}

fn report_conversation<C: Component<Props = ()>>(name: &str) {
    for n in [1000, 10_000] {
        SIZE.store(n, Ordering::Relaxed);
        let _ = time_conversation::<C>();
        let runs: Vec<_> = (0..7).map(|_| time_conversation::<C>()).collect();
        let min = |f: fn(&Steps) -> Duration| runs.iter().map(f).min().unwrap();
        println!(
            "{n} {name}: mount {:?}, append {:?}, stream 100 {:?}, prepend 50 {:?}, scroll to index {:?}",
            min(|s| s.mount),
            min(|s| s.append),
            min(|s| s.stream),
            min(|s| s.prepend),
            min(|s| s.jump),
        );
    }
    SIZE.store(N, Ordering::Relaxed);
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_messages() {
    let only = std::env::var("ROWS").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    for (name, f) in [
        (
            "plain message views",
            report_of::<PlainMessages> as fn(&str),
        ),
        ("Message, MessageContent, Bubble", report_of::<Messages>),
        ("plain bubble views", report_of::<PlainBubbles>),
        ("Bubble and BubbleContent", report_of::<Bubbles>),
        (
            "plain conversation (virtualized)",
            report_conversation::<PlainConversation>,
        ),
        (
            "MessageScroller conversation of Messages (virtualized)",
            report_conversation::<Conversation>,
        ),
    ] {
        if wanted(name) {
            f(name)
        }
    }
}

/// The conversation mounts with its end in view, appends, streams, keeps
/// the reading position on prepend and goes to a message.
#[test]
fn a_conversation_appends_streams_prepends_and_jumps() {
    let _ = time_conversation::<Conversation>();
}

/// Scrolled up, the end is not followed: an append leaves what is read
/// where it is and the end button shows; back at the end, it follows again.
#[test]
fn following_the_end_stops_when_the_reader_scrolls_up() {
    let mut app = start::<Conversation>();
    app.wait_for(&format!("text:Row {}", N - 1)).unwrap();
    app.scroll("text:Row 990", px(-2000.0)).unwrap();
    let y = |app: &Headless, q: &str| app.screen().layout(q).unwrap().map(|l| l.bounds.origin.y.0);
    let anchor = app
        .screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("Row 9"))
        .map(str::to_string)
        .expect("a row in view");
    let q = format!("text:{anchor}");
    let before = y(&app, &q);
    app.press("id:append").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(y(&app, &q), before);
    assert!(app.screen().layout("text:Appended").unwrap().is_none());
    app.press("label:Scroll to end").unwrap();
    app.wait_for("text:Appended").unwrap();
    app.press("id:stream").unwrap();
    app.wait_for("text:/ t0$/").unwrap();
    app.press("id:append").unwrap();
    app.wait_for("text:/^Appended$/").unwrap();
}

/// One turn of a conversation: the reader's message, the agent's reply
/// (its own signal: a stream sets only it), its two tool calls and its
/// code.
#[derive(Clone, Copy, PartialEq)]
struct Turn {
    id: i64,
    reply: Signal<SharedString>,
}

const CODE: &str = "export function total(items: number[]): number {\n  // the sum of the items\n  return items.reduce((a, b) => a + b, 0);\n}\n";

/// 1,000 turns, each a user message, an answer in Markdown, two tool
/// calls and a code block, with buttons that stream a token into the last
/// answer. `plain`: plain views (the floor: a text each, a pressable that
/// shows its detail); else agentui's MessageScroller of a Message and
/// Bubble and an AgentTurn: two command calls, its answer in Markdown and
/// a CodeBlock in TypeScript (content the app renders in its slots). The
/// last turn is running (its calls under the run's line); the others are
/// done, their work folded, as agentui's.
fn turns_page(plain: bool) -> impl IntoElement {
    let n = SIZE.load(Ordering::Relaxed);
    let list = signal(
        (0..n as i64)
            .map(|id| Turn {
                id,
                reply: signal(SharedString::from(format!(
                    "Turn {id}: the build of **acme** passed; `make` runs it."
                ))),
            })
            .collect::<Vec<_>>(),
    );
    let tokens = signal(0usize);
    let stream = move || {
        let k = tokens.get_untracked();
        tokens.set(k + 1);
        if let Some(t) = list.with(|l| l.last().copied()) {
            t.reply.update(|r| *r = format!("{r} t{k}").into());
        }
    };
    on_host_event("token", move |_| stream());
    let handle = MessageScrollerHandle::new();
    let row =
        move |at: Position| {
            let turn = computed(move || list.with(|l| l.get(at.index()).copied()));
            let id = move || turn.get().map_or(-1, |t| t.id);
            let reply = move || turn.get().map(|t| t.reply.get()).unwrap_or_default();
            let last = move || id() == list.with(|l| l.last().map_or(-1, |t| t.id));
            let tool = move |k: usize| {
                let tid = move || {
                    if last() && k == 0 {
                        "tool-last".to_string()
                    } else {
                        format!("tool-{}-{k}", id())
                    }
                };
                if plain {
                    let open = signal(false);
                    view()
                        .test_id(&untracked(tid))
                        .child(
                            nsh_base::button()
                                .on_press(move || open.update(|o| *o = !*o))
                                .child(text(format!("Ran step {k}"))),
                        )
                        .child(when(
                            move || open.get(),
                            move || text(format!("Output {k}")),
                        ))
                        .into_element()
                } else {
                    components::agent_event()
                        .test_id(Some(SharedString::from(untracked(tid))))
                        .kind(Some(components::AgentEventKind::Task))
                        .title(format!("Ran step {k}"))
                        .child(text(format!("Output {k}")))
                        .into_element()
                }
            };
            if plain {
                view()
                    .gap_6()
                    .child(text(move || format!("Question {}", id())))
                    .child(text(reply))
                    .child(tool(0))
                    .child(tool(1))
                    .child(text(CODE))
                    .into_element()
            } else {
                // agentui's turn: its two calls, then its answer and its code as
                // content the app renders (a slot each); a token sets the answer's
                // own signal, which only its Markdown reads.
                let parts = move || {
                    let call = |k: usize| components::AgentTurnPart {
                        id: format!("call-{k}").into(),
                        kind: Some("command".into()),
                        status: Some(components::AgentPartStatus::Done),
                        command: Some(format!("make step{k}").into()),
                        output: Some(format!("Output {k}").into()),
                        ..Default::default()
                    };
                    let content = |id: &'static str| components::AgentTurnPart {
                        id: id.into(),
                        kind_of: components::AgentPartType::Content,
                        slots: vec!["content".into()],
                        ..Default::default()
                    };
                    vec![call(0), call(1), content("answer"), content("code")]
                };
                let slot = move |s: &components::AgentTurnSlot| {
                    if s.part == "answer" {
                        components::markdown().children(reply).into_element()
                    } else {
                        ui::code_block()
                            .child(
                                ui::code_block_content()
                                    .line_numbers(true)
                                    .language(Some("ts".into()))
                                    .text(Some(CODE.into())),
                            )
                            .into_element()
                    }
                };
                view()
                    .gap_6()
                    .child(
                        ui::message().align(MessageAlign::End).child(
                            ui::message_content().child(
                                ui::bubble().variant(BubbleVariant::Muted).child(
                                    ui::bubble_content()
                                        .child(text(move || format!("Question {}", id()))),
                                ),
                            ),
                        ),
                    )
                    .child(
                        view()
                            .test_id(&untracked(move || {
                                if last() {
                                    "turn-last".to_string()
                                } else {
                                    format!("turn-{}", id())
                                }
                            }))
                            .child(
                                components::agent_turn()
                                    .id(move || SharedString::from(format!("turn-{}", id())))
                                    .status(move || {
                                        if last() {
                                            components::AgentTurnStatus::Running
                                        } else {
                                            components::AgentTurnStatus::Done
                                        }
                                    })
                                    .duration(Some("12s".into()))
                                    .parts(parts)
                                    .render_slot(slot),
                            ),
                    )
                    .into_element()
            }
        };
    let count = move || list.with(Vec::len);
    let keys = move || list.with(|l| l.iter().map(|t| t.id).collect::<Vec<_>>());
    let body = if plain {
        virtual_list(count, row)
            .keys(keys)
            .initial_scroll_at_end()
            .follow_end(px(16.0))
            .row_gap(px(24.0))
            .flex_1()
            .min_h_0()
            .into_element()
    } else {
        message_scroller(handle, count, keys, row).into_element()
    };
    view()
        .h(px(800.0))
        .w(px(720.0))
        .child(button("stream", stream))
        .child(view().flex_1().min_h_0().child(body))
}

#[component]
fn PlainTurns() -> impl IntoElement {
    turns_page(true)
}

#[component]
fn Turns() -> impl IntoElement {
    turns_page(false)
}

/// Mount (to the last turn's tool call on screen), 100 tokens streamed into
/// the last answer (each to its commit), one tool call expanded.
fn time_turns<C: Component<Props = ()>>(plain: bool) -> (Duration, Duration, Duration) {
    let is_plain = || plain;
    let n = SIZE.load(Ordering::Relaxed);
    let started = Instant::now();
    let mut app = start::<C>();
    app.wait_for(&format!("text:Question {}", n - 1))
        .expect("mounted");
    app.wait_for(if is_plain() {
        "id:tool-last"
    } else {
        "id:turn-last"
    })
    .expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    let last = stream_tokens(&mut app);
    let stream = started.elapsed();
    app.wait_for(&last).expect("streamed");
    if !is_plain() {
        // The answer folded the run: its calls show under its line.
        app.press("id:turn-last >> text:Ran 2 commands")
            .expect("opened the run");
        app.wait_for("id:turn-last >> text:Ran make step0")
            .expect("opened the run");
    }
    let started = Instant::now();
    if is_plain() {
        app.press("id:tool-last >> role:button").expect("pressed");
    } else {
        app.press("id:turn-last >> role:button[Ran make step0]")
            .expect("pressed");
    }
    app.wait_for("text:Output 0").expect("expanded");
    (mount, stream, started.elapsed())
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_turns() {
    for (name, f) in [
        (
            "plain turns (the floor)",
            (|| time_turns::<PlainTurns>(true)) as fn() -> _,
        ),
        ("agentui AgentTurns in a MessageScroller", || {
            time_turns::<Turns>(false)
        }),
    ] {
        SIZE.store(N, Ordering::Relaxed);
        let _ = f();
        let runs: Vec<_> = (0..5).map(|_| f()).collect();
        let min =
            |g: fn(&(Duration, Duration, Duration)) -> Duration| runs.iter().map(g).min().unwrap();
        println!(
            "{N} {name}: mount {:?}, stream 100 tokens {:?}, expand a tool call {:?}",
            min(|r| r.0),
            min(|r| r.1),
            min(|r| r.2)
        );
    }
}

/// A conversation of turns mounts at its end, streams its last answer and
/// opens a tool call.
#[test]
fn turns_mount_stream_and_expand() {
    SIZE.store(N, Ordering::Relaxed);
    let _ = time_turns::<Turns>(false);
}

// Syntax colors (crate::conversation::highlight): 500 lines of TypeScript at once
// (the syntaxes loaded and the grammar compiled first, then warm), a 500-line
// CodeBlock with a language mounted until its last line is colored, and 100
// tokens streamed into its last line, against the same block plain.

const LINES: usize = 500;

/// The block has no language: the floor, plain text.
static PLAIN: AtomicBool = AtomicBool::new(false);

/// 500 lines of made-up TypeScript.
fn ts_source() -> String {
    let mut s = String::new();
    for i in 0..LINES / 5 {
        s.push_str(&format!("// step {i} of the build\n"));
        s.push_str(&format!(
            "export function step{i}(input: string): number {{\n"
        ));
        s.push_str(&format!("  const label = \"acme-{i}\" + input;\n"));
        s.push_str(&format!("  return label.length * {i};\n"));
        s.push_str("}\n");
    }
    s
}

#[component]
fn Block() -> impl IntoElement {
    let code = signal(SharedString::from(ts_source()));
    let k = signal(0usize);
    let token = move || {
        let n = k.get_untracked();
        k.set(n + 1);
        code.update(|s| *s = format!("{s} t{n}").into());
    };
    on_host_event("token", move |_| token());
    view()
        .w(px(720.0))
        .child(
            nsh_base::button()
                .test_id("token")
                .on_press(token)
                .child("Token"),
        )
        .child(
            ui::code_block().child(
                ui::code_block_content()
                    .line_numbers(true)
                    .language((!PLAIN.load(Ordering::Relaxed)).then(|| "ts".into()))
                    .text(move || Some(code.get())),
            ),
        )
}

fn start_block() -> Headless {
    let root = Root::of::<Block>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

/// The last line's `return` is colored (a keyword's span); plain, shown.
fn colored_block(app: &mut Headless) {
    if PLAIN.load(Ordering::Relaxed) {
        app.wait_for(&format!("text:/step{}\\(/", LINES / 5 - 1))
            .unwrap();
        return;
    }
    app.wait_until("the last line colored", Duration::from_secs(30), |s| {
        let last = format!("text:return label.length * {};", LINES / 5 - 1);
        s.span_style(&last).is_ok_and(|r| {
            s.span_style(&format!("text:step{}(", LINES / 5 - 1))
                .is_ok_and(|p| p.color != r.color)
        })
    })
    .unwrap();
}

#[test]
#[ignore = "a measurement, not a check"]
fn highlighting_500_lines() {
    let code = ts_source();
    let started = Instant::now();
    highlight_code("const a = 1;", "ts").unwrap();
    println!(
        "syntaxes loaded, TypeScript compiled: {:?}",
        started.elapsed()
    );
    let runs: Vec<_> = (0..10)
        .map(|_| {
            let started = Instant::now();
            let lines = highlight_code(&code, "ts").unwrap();
            assert_eq!(lines.len(), LINES);
            started.elapsed()
        })
        .collect();
    println!(
        "{LINES} lines of TypeScript at once: {:?}",
        runs.iter().min().unwrap()
    );
    for plain in [true, false] {
        PLAIN.store(plain, Ordering::Relaxed);
        let mounts: Vec<_> = (0..5)
            .map(|_| {
                let started = Instant::now();
                let mut app = start_block();
                colored_block(&mut app);
                let mount = started.elapsed();
                let started = Instant::now();
                let last = stream_tokens(&mut app);
                let stream = started.elapsed();
                app.wait_for(&last).unwrap();
                (mount, stream)
            })
            .collect();
        println!(
            "a {LINES}-line CodeBlock{}: mounted {:?} (first {:?}); 100 tokens streamed into its last line: {:?}",
            if plain {
                " (plain, the floor)"
            } else {
                " in TypeScript, until colored"
            },
            mounts.iter().map(|m| m.0).min().unwrap(),
            mounts[0].0,
            mounts.iter().map(|m| m.1).min().unwrap()
        );
    }
    PLAIN.store(false, Ordering::Relaxed);
}

/// A long block is colored off the engine thread and its last line follows
/// a stream.
#[test]
fn a_long_block_is_colored_and_streams() {
    let mut app = start_block();
    colored_block(&mut app);
    for n in 0..5 {
        app.press("id:token").unwrap();
        app.wait_for(&format!("text:/ t{n}$/")).unwrap();
    }
}

fn md_seed() -> SharedString {
    SharedString::from(
        "## Build summary\n\n\
         The pipeline verified **acme** packages across three targets:\n\n\
         - fetch dependencies\n\
         - compile workspace\n\
         - run unit tests\n\n\
         ```ts\n\
         export function run(step: string): number {\n\
           return step.length;\n\
         }\n\
         ```\n\n\
         Streaming output:",
    )
}

#[component]
fn PlainMarkdownStream() -> impl IntoElement {
    let said = signal(md_seed());
    let k = signal(0usize);
    let token = move || {
        let n = k.get_untracked();
        k.set(n + 1);
        said.update(|s| *s = format!("{s} t{n}").into());
    };
    on_host_event("token", move |_| token());
    view().w(px(720.0)).child(
        nsh_base::text_view()
            .markdown(move || Some(said.get()))
            .options(|| nsh_base::text_view::MarkdownOptions {
                math: true,
                html: false,
                alerts: false,
                images: false,
                streaming: true,
                ..Default::default()
            })
            .selectable(true),
    )
}

#[component]
fn AgentMarkdownStream() -> impl IntoElement {
    let said = signal(md_seed());
    let k = signal(0usize);
    let token = move || {
        let n = k.get_untracked();
        k.set(n + 1);
        said.update(|s| *s = format!("{s} t{n}").into());
    };
    on_host_event("token", move |_| token());
    view()
        .w(px(720.0))
        .child(components::markdown().streaming(true).children(said))
}

#[test]
#[ignore = "a measurement, not a check"]
fn markdown_streaming() {
    for (label, is_plain) in [
        ("nsh TextView alone (floor)", true),
        ("agentui Markdown (streaming)", false),
    ] {
        let mut runs = Vec::new();
        for _ in 0..5 {
            let started = Instant::now();
            let root = if is_plain {
                Root::of::<PlainMarkdownStream>()
            } else {
                Root::of::<AgentMarkdownStream>()
            }
            .tokens(agentui::theme::snapshot_tokens());
            let mut app = Headless::start(EngineConfig::new(root)).expect("the engine starts");
            app.wait_for("text:/Streaming output:/").unwrap();
            let mount = started.elapsed();
            let started = Instant::now();
            let last = stream_tokens(&mut app);
            app.wait_for(&last).unwrap();
            let stream = started.elapsed();
            runs.push((mount, stream));
        }
        println!(
            "{label}: mounted {:?} (first {:?}); 100 tokens streamed: {:?} ({:?}/tok)",
            runs.iter().map(|r| r.0).min().unwrap(),
            runs[0].0,
            runs.iter().map(|r| r.1).min().unwrap(),
            runs.iter().map(|r| r.1).min().unwrap() / 100,
        );
    }
}
