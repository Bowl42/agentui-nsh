//! Bounded 64-line chunk renderer for large code blocks (port-only `CodeChunks`,
//! matching frozen `src/ui/code-chunks.tsx`). Materializes only chunks near the
//! parent scroll viewport and keeps gutter widths synchronized with `CodeBlockContent`.

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::{LineHeight, RevealOptions, ScrollAlignment, prelude::*};

use super::code_block::{CodeBlockSize, compute_gutter_layout};
use crate::conversation::highlight;
use crate::scroll::{scroll, virtual_list};
use crate::theme::{color, number};

/// Lines per virtualized chunk.
pub(crate) const CHUNK_LINES: usize = 64;
/// Height of one code row (`leading-5` / `leading-sm`).
const LINE: f32 = 20.0;

/// The nearest scrolling list, shadowed by a bounded code block's own scroll view.
#[derive(Clone, Copy)]
pub(crate) struct ParentList(pub Option<ElementRef>);

#[derive(Clone, PartialEq)]
struct Chunk {
    start: usize,
    count: usize,
    text: SharedString,
}

/// The props of [`CodeChunks`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeChunksProps {
    /// Source text to render in 64-line chunks.
    pub value: Prop<SharedString>,
    /// Syntax highlighting language (`None` or empty = plain text).
    pub language: Prop<Option<SharedString>>,
    /// Wrap long lines instead of scrolling horizontally.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// Show source line numbers in the gutter.
    #[prop(default)]
    pub line_numbers: Prop<bool>,
    /// Minimum inset from the card inner border to the code text, in points.
    pub min_code_inset: Prop<Option<f64>>,
    /// Minimum gutter width when `min_code_inset` is not given (e.g. Markdown's 16pt).
    pub gutter_min: Prop<Option<f64>>,
    /// Starting 1-based line number (default 1).
    #[prop(default = 1.0)]
    pub start_line: Prop<f64>,
    /// Normalized search terms highlighted in code (`bg-foreground/20`).
    #[prop(default)]
    pub search_terms: Prop<Vec<SharedString>>,
    /// Size variant (`default` or `sm`).
    #[prop(default)]
    pub size: Prop<CodeBlockSize>,
    /// Zero-based source line to scroll into view.
    pub reveal_line: Prop<Option<usize>>,
    /// Space kept above a revealed line (e.g. sticky header height).
    pub reveal_inset: Prop<Option<f64>>,
    /// Top/bottom padding inside the chunked surface (disabled when outer wrapper already pads).
    #[prop(default = true)]
    pub vertical_padding: Prop<bool>,
    /// Test identifier; parts use `<id>:chunk-<start>`, `<id>:gutter-<start>`, `<id>:code-<start>`, `<id>:row-<n>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// Virtualized 64-line chunk renderer for long code blocks.
#[component]
pub fn CodeChunks(props: CodeChunksProps) -> impl IntoElement {
    let sm = move || props.size.get() == CodeBlockSize::Sm;
    let numbered = move || props.line_numbers.get();
    let terms = props.search_terms;
    let tid = untracked(|| props.test_id.get().map(|s| s.to_string()));

    let chunks = computed(move || {
        let raw = props.value.get();
        let trimmed = raw.strip_suffix('\n').unwrap_or(&raw);
        let lines: Vec<&str> = trimmed.split('\n').collect();
        lines
            .chunks(CHUNK_LINES)
            .enumerate()
            .map(|(idx, slice)| Chunk {
                start: idx * CHUNK_LINES,
                count: slice.len(),
                text: SharedString::from(slice.join("\n")),
            })
            .collect::<Vec<_>>()
    });

    let line_count = computed(move || chunks.with(|cs| cs.last().map_or(1, |c| c.start + c.count)));

    let gutter_layout = computed(move || {
        compute_gutter_layout(
            props.start_line.get(),
            line_count.get(),
            props.min_code_inset.get(),
            props.gutter_min.get(),
            sm(),
        )
    });

    let list_ref = element_ref();
    let outer = use_context::<ParentList>().and_then(|parent| parent.0);
    let rev = Rc::new(Cell::new(0u64));
    effect({
        let rev = rev.clone();
        move || {
            let _ = props
                .search_terms
                .with(|t| t.len() + t.first().map_or(0, |s| s.len()));
            let _ = chunks.with(Vec::len);
            let token = rev.get().wrapping_add(1);
            rev.set(token);
            if let Some(line) = props.reveal_line.get() {
                let inset = props.reveal_inset.get().unwrap_or(0.0) as f32;
                let idx = line / CHUNK_LINES;
                let offset = inset - (line % CHUNK_LINES) as f32 * LINE;
                let jump = move || {
                    list_ref.scroll_to_index(idx as u32, Percentage(0.0), px(offset), false);
                };
                if let Some(list) = outer {
                    // Watch once after both refs mount. The effect owns the watch,
                    // so changing or clearing the match cancels a pending reveal.
                    let pending = Rc::new(Cell::new(true));
                    let waiting = pending.clone();
                    watch_scroll(
                        move || {
                            if waiting.get() {
                                list_ref.node().and(list.node())
                            } else {
                                None
                            }
                        },
                        move |event| {
                            if pending.replace(false) {
                                // An animated offset releases the pin without moving
                                // the window to a stale report. The immediate chunk
                                // jump overrides it in the same batch (nsh 0.8.1).
                                list.scroll_to_offset(event.offset.y, true);
                                jump();
                            }
                        },
                    );
                } else if list_ref.node().is_some() {
                    jump();
                } else {
                    let rev = rev.clone();
                    spawn(async move {
                        let _ = list_ref.measure().await;
                        if rev.get() == token {
                            jump();
                        }
                    });
                }
            }
        }
    });

    // An initial index would jump before the paired commands above can run.
    let init_idx = if outer.is_none() {
        untracked(|| props.reveal_line.get().map(|l| l / CHUNK_LINES))
    } else {
        None
    };
    let row_tid = tid.clone();

    virtual_list(
        move || chunks.with(Vec::len),
        move |at: Position| {
            let entry = computed(move || chunks.with(|cs| cs.get(at.index()).cloned()));
            let total_chunks = move || chunks.with(Vec::len);
            let is_first = move || at.index() == 0;
            let is_last = move || at.index() + 1 >= total_chunks();
            let start = move || entry.with(|e| e.as_ref().map_or(0, |x| x.start));
            let len = move || entry.with(|e| e.as_ref().map_or(0, |x| x.count));
            let text_val =
                move || entry.with(|e| e.as_ref().map(|x| x.text.clone()).unwrap_or_default());
            let chunk_hl = highlight::use_highlighted_code(text_val, move || {
                props.language.get().unwrap_or_default()
            });
            let chunk_lines = move || {
                if props
                    .language
                    .with(|l| l.as_ref().is_some_and(|s| !s.is_empty()))
                {
                    chunk_hl.get()
                } else {
                    text_val()
                        .split('\n')
                        .map(highlight::CodeLine::plain)
                        .collect::<Vec<_>>()
                }
            };
            let nums = move || {
                let s = props.start_line.get() + start() as f64;
                let n = len();
                let mut out = String::with_capacity(n * 5);
                for i in 0..n {
                    if i > 0 {
                        out.push('\n');
                    }
                    out.push_str(&format!("{}", s + i as f64));
                }
                SharedString::from(out)
            };
            let row_tid = row_tid.clone();
            let build_chunk = move |base: Option<String>, chunk_start: usize| {
                let chunk_id = base.as_ref().map(|b| format!("{b}:chunk-{chunk_start}"));
                let gutter_id = base.as_ref().map(|b| format!("{b}:gutter-{chunk_start}"));
                let code_id = base.as_ref().map(|b| format!("{b}:code-{chunk_start}"));
                let base_for_rows = base.clone();
                let vpad = move |s: nsh_core::element::StyleRefinement| {
                    if !props.vertical_padding.get() {
                        return s;
                    }
                    let pad = if sm() { 4.0 } else { 8.0 };
                    let s = if is_first() { s.pt(px(pad)) } else { s };
                    if is_last() { s.pb(px(pad)) } else { s }
                };
                let wrap_chunk_id = chunk_id.clone();
                when(
                    move || props.wrap.get() && numbered(),
                    move || {
                        let base_for_rows = base_for_rows.clone();
                        view()
                            .when_some(wrap_chunk_id.clone(), |v, id| v.test_id(&id))
                            .min_w_0()
                            .style_with(move |s| {
                                let s = vpad(s)
                                    .font_family(super::text::mono_family())
                                    .text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(LINE)));
                                let (pl, _) = gutter_layout.get();
                                let pr = if sm() { 8.0 } else { 12.0 };
                                s.pl(px(pl)).pr(px(pr))
                            })
                            .child(each(
                                move || chunk_lines().into_iter().enumerate().collect::<Vec<_>>(),
                                |it: &(usize, highlight::CodeLine)| it.0,
                                move |line, _| {
                                    let idx = line.with_untracked(|l| l.0);
                                    let abs_line = chunk_start + idx;
                                    let r_id = base_for_rows
                                        .as_ref()
                                        .map(|b| format!("{b}:row-{abs_line}"));
                                    let row_ref = element_ref();
                                    let revealed = Rc::new(Cell::new(false));
                                    let revealed_effect = revealed.clone();
                                    effect(move || {
                                        if props.reveal_line.get() == Some(abs_line) {
                                            revealed_effect.set(false);
                                            if row_ref.node().is_some() {
                                                revealed_effect.set(true);
                                                row_ref.reveal(
                                                    RevealOptions::default()
                                                        .vertical(ScrollAlignment::Start)
                                                        .animated(false),
                                                );
                                            }
                                        } else {
                                            revealed_effect.set(false);
                                        }
                                    });
                                    let revealed_layout = revealed.clone();
                                    view()
                                        .relative()
                                        .flex_row()
                                        .min_w_0()
                                        .when_some(r_id, |v, id| v.test_id(&id))
                                        .child(
                                            view()
                                                .element_ref(&row_ref)
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .bottom_0()
                                                .pointer_events(PointerEvents::None)
                                                .on_layout(move |_: &Bounds<Points>| {
                                                    if props.reveal_line.get_untracked()
                                                        == Some(abs_line)
                                                        && !revealed_layout.get()
                                                    {
                                                        revealed_layout.set(true);
                                                        row_ref.reveal(
                                                            RevealOptions::default()
                                                                .vertical(ScrollAlignment::Start)
                                                                .animated(false),
                                                        );
                                                    }
                                                })
                                                .style_with(move |s| {
                                                    let inset =
                                                        props.reveal_inset.get().unwrap_or(0.0)
                                                            as f32;
                                                    s.top(px(-inset))
                                                }),
                                        )
                                        .child(
                                            text(move || {
                                                SharedString::from(format!(
                                                    "{}",
                                                    props.start_line.get() + abs_line as f64
                                                ))
                                            })
                                            .flex_shrink_0()
                                            .text_right()
                                            .whitespace_nowrap()
                                            .selectable(false)
                                            .accessible(false)
                                            .pr_3()
                                            .style_with(move |s| {
                                                let (_, gw) = gutter_layout.get();
                                                s.w(px(gw)).text_color(
                                                    color::muted_foreground().opacity(0.7),
                                                )
                                            }),
                                        )
                                        .child(text("").flex_1().min_w_0().child(
                                            highlight::code_line_spans_marked(
                                                move || line.with(|l| l.1.clone()),
                                                move || terms.get(),
                                            ),
                                        ))
                                },
                            ))
                            .into_element()
                    },
                )
                .otherwise({
                    let chunk_id = chunk_id.clone();
                    let gutter_id = gutter_id.clone();
                    let code_id = code_id.clone();
                    move || {
                        let gutter_id = gutter_id.clone();
                        let code_id = code_id.clone();
                        view()
                            .when_some(chunk_id.clone(), |v, id| v.test_id(&id))
                            .relative()
                            .flex_row()
                            .min_w_0()
                            .style_with(move |s| {
                                let s = vpad(s)
                                    .font_family(super::text::mono_family())
                                    .text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(LINE)));
                                let pr = if sm() { 8.0 } else { 12.0 };
                                if numbered() {
                                    let (pl, _) = gutter_layout.get();
                                    s.pl(px(pl)).pr(px(pr))
                                } else {
                                    s.px(px(pr))
                                }
                            })
                            .child(when(
                                move || numbered() && !props.wrap.get(),
                                move || {
                                    text(nums)
                                        .when_some(gutter_id.clone(), |e, id| e.test_id(&id))
                                        .flex_shrink_0()
                                        .text_right()
                                        .whitespace_nowrap()
                                        .selectable(false)
                                        .accessible(false)
                                        .pr_3()
                                        .style_with(move |s| {
                                            let (_, gw) = gutter_layout.get();
                                            s.w(px(gw))
                                                .text_color(color::muted_foreground().opacity(0.7))
                                        })
                                },
                            ))
                            .child(
                                when(move || props.wrap.get(), {
                                    let code_id = code_id.clone();
                                    move || {
                                        text("")
                                            .when_some(code_id.clone(), |e, id| e.test_id(&id))
                                            .flex_1()
                                            .min_w_0()
                                            .child(highlight::code_lines_spans_marked(
                                                chunk_lines,
                                                move || terms.get(),
                                            ))
                                    }
                                })
                                .otherwise(move || {
                                    scroll().horizontal().flex_1().min_w_0().child(
                                        text("")
                                            .when_some(code_id.clone(), |e, id| e.test_id(&id))
                                            .whitespace_nowrap()
                                            .child(highlight::code_lines_spans_marked(
                                                chunk_lines,
                                                move || terms.get(),
                                            )),
                                    )
                                }),
                            )
                            .into_element()
                    }
                })
                .into_element()
            };
            dynamic(move || build_chunk(row_tid.clone(), start())).into_element()
        },
    )
    .keys(move || chunks.with(|cs| cs.iter().map(|c| c.start as i64).collect::<Vec<_>>()))
    .element_ref(&list_ref)
    .viewport(ListViewport::Parent)
    .estimated_item_size(px(CHUNK_LINES as f32 * LINE))
    .when_some(tid, |l, id| l.test_id(&id))
    .when_some(init_idx, |l, idx| l.initial_scroll_index(idx))
}
