//! CodeBlock and its parts: agentui's `src/components/ui/code-block.tsx`,
//! written by hand (tools/tsx2rs rules.md, "Hand-written modules"
//! "code-block"). agentui's block is DOM work: its fold measures the lines
//! it renders (`getBoundingClientRect`, a shared ResizeObserver), its line
//! numbers are CSS counters drawn by `::before`, its diff marks `::after`,
//! and find in the page opens it (`beforematch`). Here, with agentui's look:
//!
//! - **The fold** is the code's own layout: the code reports its height
//!   (`on_layout`, on the engine thread before the frame), its visual rows
//!   are that over the 20-point line, and past `lines` rows the block is
//!   long: folded, the content is as tall as `lines` rows and its padding,
//!   its last two rows fading out (a mask), and a bar across its foot shows
//!   it all, saying how many lines it has. Folded, numbered text renders
//!   only the lines it shows (agentui's cut), the rest one hidden text.
//! - **Line numbers** sit in the lines' gutter (agentui's
//!   `before:absolute start-3 w-(--code-block-gutter)`, the gutter as wide
//!   as the last number's digits, at least 24 points). Numbered text that
//!   does not wrap is its numbers as one column beside its lines as one
//!   text, every line one row (0.5 ms for 500 lines, as one text costs);
//!   wrapped, and a caller's lines (a diff's own `number`), a line and its
//!   number per line, the number on the line's first row (10 ms for 500).
//!   tests/rows_code_block.rs measures both.
//! - **Syntax colors** are the caller's (agentui's `useHighlightedCode`
//!   gives a line its spans): a line takes any children.
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlock
// source-sha256: fcd44ca2e69098acb474e4e875c83eaa5765895cdf32a11a05a5eb2605e110da
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockHeader
// source-sha256: 45a9b95f47bb74637d55d40d3a87dbb4ad2fc406987ccf213b15d23f9c2d201a
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockTitle
// source-sha256: b905ef6f0979f57ab975693809b6f18500d58b21902c19b0a37aff55f64f288c
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockActions
// source-sha256: 6b17e8660dcca189736f8f93ef43f7633eb71d14c39570697f2ea533abf6f6a5
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockCopyButton
// source-sha256: 818d17a7f067a44eacde44671816a1a3aa91e9aba0e160a309b499e6b09ca0f0
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockContent
// source-sha256: d020f8e78607142da2573f2e42acb86eae7fa85cc100c2f5ee80cdab4de55d10
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockLine
// source-sha256: dd8f9be8cac72bf72e673e623444c214a958f5cb652c0866373e581816078b6d
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockRest
// source-sha256: 85f9e9cb61282dd52fe5f6a93ccc08d9ea83f285a982710bfa47b3fd4fb5d2d8
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/code-block.tsx#CodeBlockFooter
// source-sha256: 4275d7246a6b902a777d031484045935ca9f0461e09d244dcff5f48c33201c93
// source-rev: 00d0a93

use std::cell::Cell;
use std::rc::Rc;

use crate::conversation::highlight;
use crate::scroll::scroll;
use crate::style::PartTestId;
use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

pub use super::button::{ButtonSize, ButtonVariant};
use super::icon::{IconName, IconTone, glyph_stroked};
use crate::theme::{color, number};

/// The height of a line of code (agentui's `leading-5`).
const LINE: f32 = 20.0;
/// A digit's advance in the code's 12-point monospaced face (CSS's `ch`, rounded up for macOS SF Mono).
const CH: f32 = 7.5;

/// Computes `(pad_left, gutter_width)` for a numbered code block or chunk list so
/// native folded previews, native expanded blocks, and 64-line chunks share the exact
/// same code text x-coordinate.
pub(crate) fn compute_gutter_layout(
    start_line: f64,
    line_count: usize,
    min_code_inset: Option<f64>,
    gutter_min: Option<f64>,
    sm: bool,
) -> (f32, f32) {
    let last = (start_line - 1.0 + line_count.max(1) as f64).max(1.0);
    let digits = format!("{last}").len() as f32;
    if let Some(min_inset) = min_code_inset {
        let total = (min_inset as f32).max((digits + 2.0) * number::text_xs());
        (0.0, total)
    } else {
        let min = gutter_min.unwrap_or(24.0) as f32;
        let pad_left = if sm { 8.0 } else { 12.0 };
        let gutter = (digits * CH).max(min);
        (pad_left, gutter + 12.0)
    }
}

/// A CodeBlockContent's `renderer` strategy (port-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeBlockRenderer {
    /// `"auto"`: native through 500 source lines and bounded 64-line chunks above.
    #[default]
    Auto,
    /// `"native"`: always render as a single native text surface.
    Native,
    /// `"lines"`: render one row per source line with visual-height folding.
    Lines,
    /// `"chunks"`: always use bounded 64-line chunks when expanded.
    Chunks,
}

/// agentui's `CodeBlockLabels`: the fold's words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CodeBlockLabels {
    /// The fold's bar, closed (agentui's `"Show all"`).
    #[prop(default = CodeBlockLabels::default().more)]
    pub more: SharedString,
    /// The fold's bar, open (agentui's `"Show less"`).
    #[prop(default = CodeBlockLabels::default().less)]
    pub less: SharedString,
    /// How many lines it has: `"22 lines"`.
    #[prop(default = CodeBlockLabels::default().lines)]
    pub lines: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// The header's button that folds it again while open.
    #[prop(default = CodeBlockLabels::default().collapse)]
    pub collapse: SharedString,
}

impl Default for CodeBlockLabels {
    fn default() -> Self {
        Self {
            more: "Show all".into(),
            less: "Show less".into(),
            lines: crate::func::Func(std::rc::Rc::new(|lines: f64| {
                SharedString::from(format!(
                    "{lines} {}",
                    if lines == 1.0 { "line" } else { "lines" }
                ))
            }) as std::rc::Rc<dyn Fn(f64) -> SharedString>),
            collapse: "Collapse".into(),
        }
    }
}

/// A CodeBlock's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeBlockVariant {
    /// `"default"`.
    #[default]
    Default,
    /// `"destructive"`: failed output, told by weight, not red.
    Destructive,
}

/// A CodeBlock's `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeBlockSize {
    /// `"default"`.
    #[default]
    Default,
    /// `"sm"`.
    Sm,
}

/// A CodeBlock's `tone`: its code's colors (the caller's spans read it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeBlockTone {
    /// `"color"`: the theme's syntax colors.
    #[default]
    Color,
    /// `"graphite"`: greys, keywords by weight.
    Graphite,
}

/// A CodeBlockLine's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeBlockLineVariant {
    /// `"default"`.
    #[default]
    Default,
    /// `"added"`: a light tint and a `+`.
    Added,
    /// `"removed"`: struck through in the faintest grey, and a `−`.
    Removed,
    /// `"highlighted"`: a step over an added line's tint.
    Highlighted,
}

/// What a block tells its parts.
#[derive(Clone, Copy)]
pub struct CodeBlockState {
    /// Its size.
    pub size: Memo<CodeBlockSize>,
    /// Its variant.
    pub variant: Memo<CodeBlockVariant>,
    /// Its tone.
    pub tone: Memo<CodeBlockTone>,
    /// Open (shown whole).
    pub open: Memo<bool>,
    /// Longer than its `lines`: it folds.
    pub long: Memo<bool>,
    /// The lines it folds to, if it folds.
    pub lines: Memo<Option<usize>>,
    /// Its words.
    pub labels: Memo<CodeBlockLabels>,
    /// The visual rows its code takes (reported by its content).
    rows: Signal<usize>,
    /// The source lines its content's text has (0: none told).
    total: Signal<usize>,
    /// The lines that count themselves in it (a caller's lines and rest, a
    /// diff's lines; agentui counts its code's items, @@ lines left out).
    counted: Signal<usize>,
    /// Row-rendered mode (`renderer="lines"` or `renderLine`): folds by visual height.
    row_mode: Memo<bool>,
    /// Latched visual overflow flag in `row_mode` (resets when source changes).
    overflowed: Signal<bool>,
    /// How many headers and footers it has (`has-[>[data-slot=..]]`).
    headers: Signal<u32>,
    footers: Signal<u32>,
    /// Opens it (e.g. when keyboard focus reaches a folded line).
    open_block: Stored<Rc<dyn Fn()>>,
    /// Folds it again (the header's button).
    close: Stored<Rc<dyn Fn()>>,
    /// The block's test id, its parts' ids made from it (`<id>:header`).
    test_id: Stored<Option<SharedString>>,
}

impl CodeBlockState {
    /// Folded: long and not open.
    pub fn folded(&self) -> bool {
        self.long.get() && !self.open.get()
    }
}

/// A part's test id, `<block's id>:<part>` (the TSX library's automation
/// ids, port-only), read once: test ids are fixed.
fn part_id(block: Option<CodeBlockState>, part: &str) -> Option<String> {
    let id = untracked(|| block?.test_id.get())?;
    Some(format!("{id}:{part}"))
}

/// Counts `n` lines in the block around (a caller's line, a diff's) while
/// the caller is there: the fold's count and whether it is long.
pub fn count_code_block_lines(n: impl Fn() -> usize + 'static) {
    let Some(b) = use_context::<CodeBlockState>() else {
        return;
    };
    effect(move || {
        let n = n();
        b.counted.update(|t| *t += n);
        cleanup(move || {
            if let Some(t) = b.counted.try_get() {
                b.counted.try_set(t.saturating_sub(n));
            }
        });
    });
}

/// Taps and clicks: a finger's targets are 44 points (agentui's
/// `pointer-coarse:h-11`, `touch-target`).
fn coarse() -> bool {
    !is_desktop()
}

/// agentui's `useCodeBlockCut`: the lines a block's content renders as
/// lines (folded, the ones it shows); none without a fold: all of them.
pub fn use_code_block_cut() -> impl Fn() -> Option<usize> + Copy {
    let block = use_context::<CodeBlockState>();
    move || {
        let b = block?;
        let lines = b.lines.get()?;
        (!b.open.get()).then_some(lines)
    }
}

/// agentui's `cutLines`: plain text cut after `cut` lines, its head and
/// the rest (none with nothing past the cut).
pub fn cut_lines(text: &str, cut: Option<usize>) -> (&str, Option<&str>) {
    let Some(cut) = cut else { return (text, None) };
    let mut at = None;
    let mut from = 0;
    for _ in 0..cut {
        match text[from..].find('\n') {
            Some(i) => {
                at = Some(from + i);
                from += i + 1;
            }
            None => return (text, None),
        }
    }
    match at {
        Some(i) => (&text[..i], Some(&text[i + 1..])),
        None => (text, None),
    }
}

fn ui_ease(s: StyleRefinement) -> StyleRefinement {
    s.ease_bezier(
        crate::theme::ease::UI[0],
        crate::theme::ease::UI[1],
        crate::theme::ease::UI[2],
        crate::theme::ease::UI[3],
    )
}

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// agentui's `variant` (default `"default"`).
    #[prop(default)]
    pub variant: Prop<CodeBlockVariant>,
    /// agentui's `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<CodeBlockSize>,
    /// agentui's `lines`: longer than these, it folds to them.
    pub lines: Prop<Option<usize>>,
    /// agentui's `tone`.
    pub tone: Prop<Option<CodeBlockTone>>,
    /// agentui's `open` (controlled).
    pub open: Prop<Option<bool>>,
    /// agentui's `defaultOpen` (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// agentui's `labels`: its words, agentui's unless given.
    #[prop(default)]
    pub labels: Prop<CodeBlockLabels>,
    /// Its header, content and footer.
    pub children: Prop<Children>,
    /// Its test id, its parts' made from it (`<id>:header`, `<id>:content`,
    /// `<id>:code`, `<id>:numbers`: the TSX library's, port-only).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// The fold bar's count as text, over `labels.lines` (port-only: a
    /// TSX caller cannot give a function label, its face says the count).
    pub count_label: Prop<Option<SharedString>>,
    /// Zero-based line to reveal: opens a folded block automatically.
    pub reveal_line: Prop<Option<usize>>,
    /// Row-rendered mode (`renderer="lines"` or `renderLine`, port-only).
    #[prop(default)]
    pub row_mode: Prop<bool>,
}

/// The events of a [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockEvent {
    /// It opened or folded (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// Whether visual content is currently folded (`onFoldChange`, port-only).
    #[args(folded)]
    FoldChange(bool),
}

/// agentui's `CodeBlock`: code in a card with a hairline border, 12-point
/// code on 20-point lines; long, folded to `lines` lines with a bar that
/// shows it all.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let uncontrolled = signal(untracked(|| props.default_open.get()));
    let open = computed(move || props.open.get().unwrap_or_else(|| uncontrolled.get()));
    let rows = signal(0usize);
    let total = signal(0usize);
    let counted = signal(0usize);
    let row_mode = computed(move || props.row_mode.get());
    let overflowed = signal(false);
    let lines = computed(move || props.lines.get());
    let long = computed(move || match lines.get() {
        Some(l) => {
            let count = total.get().max(counted.get());
            if row_mode.get() {
                count > l || overflowed.get() || rows.get() > l
            } else {
                rows.get() > l || count > l
            }
        }
        None => false,
    });
    let root = element_ref();
    let set_open = move |next: bool| {
        if untracked(|| props.open.get()).is_none() {
            uncontrolled.set(next);
        }
        cx.emit(CodeBlockEvent::OpenChange(next));
    };
    let open_block = move || set_open(true);
    // Folding keeps its start in view (folded from far down a long block).
    let close = move || {
        set_open(false);
        root.reveal(RevealOptions::default());
    };
    effect(move || {
        if props.reveal_line.get().is_some() {
            set_open(true);
        }
    });
    let last_folded = Rc::new(Cell::new(None::<bool>));
    effect({
        let last_folded = last_folded.clone();
        move || {
            let folded = !open.get() && long.get();
            if last_folded.get() != Some(folded) {
                last_folded.set(Some(folded));
                cx.emit(CodeBlockEvent::FoldChange(folded));
            }
        }
    });
    let state = CodeBlockState {
        size: computed(move || props.size.get()),
        variant: computed(move || props.variant.get()),
        tone: computed(move || props.tone.get().unwrap_or_default()),
        open,
        long,
        lines,
        labels: computed(move || props.labels.get()),
        rows,
        total,
        counted,
        row_mode,
        overflowed,
        headers: signal(0),
        footers: signal(0),
        open_block: stored(Rc::new(open_block) as Rc<dyn Fn()>),
        close: stored(Rc::new(close) as Rc<dyn Fn()>),
        test_id: stored(untracked(|| props.test_id.get())),
    };
    provide_context(state);
    let sm = move || props.size.get() == CodeBlockSize::Sm;
    view()
        .element_ref(&root)
        .part_test_id(props.test_id)
        .relative()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .rounded(px(number::radius_xl()))
        .border_1()
        .style_with(move |s| {
            let s = s
                .border_color(color::border())
                .text_size(px(number::text_xs()))
                .text_color(color::foreground());
            if props.variant.get() == CodeBlockVariant::Destructive {
                s.font_weight(FontWeight::MEDIUM)
            } else {
                s
            }
        })
        .child(props.children)
        .child(when(
            move || long.get(),
            move || {
                let count_text = move || {
                    if let Some(said) = props.count_label.get() {
                        return said;
                    }
                    let n = total.get().max(counted.get());
                    let n = if n > 0 { n } else { rows.get() };
                    (props.labels.get().lines)(n as f64)
                };
                nsh_base::button()
                    .expanded(move || Some(open.get()))
                    .accessibility_label(move || {
                        let l = props.labels.get();
                        let action = if open.get() { l.less } else { l.more };
                        Some(SharedString::from(format!("{action} {}", count_text())))
                    })
                    .on_press(move || {
                        if untracked(|| open.get()) {
                            close();
                        } else {
                            set_open(true);
                        }
                    })
                    .flex_row()
                    .w_full()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .items_center()
                    .gap_1()
                    .border_t(px(1.0))
                    .pe_2()
                    .outline_none()
                    .style_with(move |s| {
                        let s = s
                            .rounded_b(px(number::radius_xl()))
                            .border_color(color::border())
                            .text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::muted_foreground());
                        let s = if sm() { s.h_8().ps_2() } else { s.h_9().ps_3() };
                        if coarse() { s.h_11() } else { s }
                    })
                    .hover(|s| {
                        s.style_with(move |s| {
                            s.bg(color::sidebar())
                                .dark(|s| s.bg(color::muted().opacity(0.5)))
                        })
                    })
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .ring_inset()
                            .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
                    })
                    .child(
                        glyph_stroked(move || IconName::ArrowDown01, Some(IconTone::Muted), "2")
                            .size(px(14.0))
                            .style_with(move |s| {
                                let s = ui_ease(
                                    s.transition_transform()
                                        .duration(crate::theme::motion::FADE),
                                );
                                if open.get() { s.rotate(deg(180.0)) } else { s }
                            }),
                    )
                    .child(
                        text(move || {
                            let l = props.labels.get();
                            if open.get() { l.less } else { l.more }
                        })
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(color::foreground())),
                    )
                    .child(
                        text(move || {
                            if let Some(said) = props.count_label.get() {
                                return said;
                            }
                            let n = total.get().max(counted.get());
                            let n = if n > 0 { n } else { rows.get() };
                            (props.labels.get().lines)(n as f64)
                        })
                        .flex_shrink(1.0)
                        .min_w_0()
                        .truncate()
                        .tabular_nums(),
                    )
            },
        ))
}

/// Counts a header or footer in its block while it is there.
fn count_in(n: Option<Signal<u32>>) {
    if let Some(n) = n {
        n.update(|n| *n += 1);
        cleanup(move || {
            if let Some(v) = n.try_get() {
                n.try_set(v.saturating_sub(1));
            }
        });
    }
}

#[derive(Clone, Copy)]
struct HeaderActions(Signal<u32>);

/// The props of [`CodeBlockHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockHeaderProps {
    /// Its title and actions.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockHeader`: a 36-point bar (32 small) over a divider;
/// a long block open, a button in it folds it again.
#[component]
pub fn CodeBlockHeader(props: CodeBlockHeaderProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    count_in(block.map(|b| b.headers));
    let actions = signal(0_u32);
    provide_context(HeaderActions(actions));
    crate::ink::provide_fixed(IconTone::Muted);
    let sm = move || block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm);
    view()
        .when_some(part_id(block, "header"), |e, id| e.test_id(&id))
        .flex_row()
        .min_w_0()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .border_b(px(1.0))
        .style_with(move |s| {
            let s = s
                .border_color(color::border())
                .text_color(color::muted_foreground());
            let s = if sm() {
                s.h_8().ps_2().pe_1()
            } else {
                s.h_9().ps_3().pe_2()
            };
            // Open, it stays at the top of what scrolls while the block passes under it.
            if block.is_some_and(|b| b.long.get() && b.open.get()) {
                s.sticky().top_0().z_index(10).bg(color::background())
            } else {
                s
            }
        })
        .child(props.children)
        .child(when(
            move || block.is_some_and(|b| b.long.get() && b.open.get()),
            move || {
                let b = block.expect("shown only in a block");
                // Actions already consume the free space. A lone Collapse takes it instead.
                super::button::button()
                    .style_with(move |s| {
                        let s = if actions.get() == 0 {
                            s.ms(Length::Auto)
                        } else {
                            s.ms(px(-4.0))
                        };
                        if coarse() { s.size_11() } else { s }
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .accessibility_label(move || Some(b.labels.get().collapse))
                    .on_press(move || (b.close.get())())
                    .child(glyph_stroked(move || IconName::ArrowUp01, None, "2").size(px(16.0)))
            },
        ))
}

/// The props of [`CodeBlockTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockTitleProps {
    /// The file or language.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockTitle`: the file or language in grey mono.
#[component]
pub fn CodeBlockTitle(props: CodeBlockTitleProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    crate::ink::provide_fixed(IconTone::Muted);
    crate::ink::provide_size(14.0);
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .min_w_0()
        .style_with(move |s| {
            let s = s
                .truncate()
                .font_family(super::text::mono_family())
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground());
            if block.is_some_and(|b| b.variant.get() == CodeBlockVariant::Destructive) {
                s.font_weight(FontWeight::MEDIUM)
                    .text_color(color::foreground())
            } else {
                s
            }
        })
        .child(props.children)
}

/// The props of [`CodeBlockActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockActionsProps {
    /// Its buttons and toggles.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockActions`: its buttons at the header's end, 28-point
/// buttons with 16-point icons.
#[component]
pub fn CodeBlockActions(props: CodeBlockActionsProps) -> impl IntoElement {
    count_in(use_context::<HeaderActions>().map(|a| a.0));
    view()
        .ms(Length::Auto)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .child(props.children)
}

/// The props of [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockCopyButtonProps {
    /// What it copies.
    pub value: Prop<SharedString>,
    /// agentui's `variant` (default `"ghost"`).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size` (default `"icon-sm"`).
    #[prop(default = ButtonSize::IconSm)]
    pub size: Prop<ButtonSize>,
    /// Its words (agentui's `"Copy"`, `"Copied"`, `"Could not copy"`).
    #[prop(default)]
    pub labels: Prop<crate::components::CopyButtonLabels>,
}

/// The events of a [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockCopyButtonEvent {
    /// It was pressed (`onClick`), before it copies.
    Press,
}

/// agentui's `CodeBlockCopyButton`: a ghost icon button that copies the
/// code, its icon a tick (or a crossed circle) for two seconds, its name
/// what it did.
#[component]
pub fn CodeBlockCopyButton(
    props: CodeBlockCopyButtonProps,
    cx: Scope<CodeBlockCopyButtonEvent>,
) -> impl IntoElement {
    // What was copied (or refused): a value changed since is not said copied.
    let result = signal::<Option<(SharedString, bool)>>(None);
    effect(move || {
        if result.with(|r| r.is_none()) {
            return;
        }
        let t = set_timeout(std::time::Duration::from_millis(2000), move || {
            result.set(None)
        });
        cleanup(move || t.cancel());
    });
    let said = computed(move || {
        result.with(|r| match r {
            Some((v, ok)) if *v == props.value.get() => Some(*ok),
            _ => None,
        })
    });
    let label = move || {
        let l = props.labels.get();
        match said.get() {
            Some(true) => l.copied,
            Some(false) => l.failed,
            None => l.copy,
        }
    };
    effect(move || {
        if said.get().is_some() {
            announce_for_accessibility(untracked(label).to_string());
        }
    });
    super::button::button()
        .variant(props.variant)
        .size(props.size)
        .accessibility_label(move || Some(label()))
        .on_press(move || {
            cx.emit(CodeBlockCopyButtonEvent::Press);
            let value = props.value.get_untracked();
            spawn(async move {
                let wrote = set_clipboard(value.to_string()).await;
                result.set(Some((value, !matches!(wrote, ClipboardWrite::Failed))));
            });
        })
        .child(
            glyph_stroked(
                move || match said.get() {
                    Some(true) => IconName::Tick02,
                    Some(false) => IconName::CancelCircle,
                    None => IconName::Copy01,
                },
                None,
                "2",
            )
            .size(px(16.0))
            .style_with(move |s| {
                if said.get() == Some(false) {
                    s.tint_color(IconTone::Destructive.color())
                } else {
                    s
                }
            }),
        )
}

/// A numbered content's gutter layout `(pad_left, gutter_width)`:
/// `None` when unnumbered.
#[derive(Clone, Copy)]
struct Gutter(Memo<Option<(f32, f32)>>);

/// Imperative handle exposed by [`CodeBlockContent`] (`contentRef`).
#[derive(Clone)]
pub struct CodeBlockContentMethods {
    focus: Rc<dyn Fn()>,
    select_all: Rc<dyn Fn()>,
}

#[methods]
impl CodeBlockContentMethods {
    /// Moves keyboard focus to the code content container.
    pub fn focus(&self) {
        (self.focus)();
    }

    /// Selects all text inside the code content container.
    pub fn select_all(&self) {
        (self.select_all)();
    }
}

/// Events emitted by [`CodeBlockContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockContentEvent {
    /// Keyboard `mod+a` then `mod+c` requested copying the complete source.
    CopyAll,
}

/// The props of [`CodeBlockContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockContentProps {
    /// Its code as text (agentui's string children): one text, or, with
    /// `line_numbers`, a line each.
    pub text: Prop<Option<SharedString>>,
    /// Source text when lines are rendered via custom `children` (`renderLine`),
    /// used to reset overflow latches on source change and copy full source.
    pub source_text: Prop<Option<SharedString>>,
    /// Renderer mode (`auto`, `native`, `lines`, `chunks`; port-only).
    #[prop(default)]
    pub renderer: Prop<CodeBlockRenderer>,
    /// Constrains the code viewport height with vertical scrolling and edge fades (port-only).
    pub max_height: Prop<Option<f64>>,
    /// agentui's `wrap`: long lines wrap instead of scrolling sideways.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// agentui's `lineNumbers`.
    #[prop(default)]
    pub line_numbers: Prop<bool>,
    /// agentui's `startLine` (default 1).
    #[prop(default = 1.0)]
    pub start_line: Prop<f64>,
    /// Minimum numbered code text inset from the card inside border, in points (port-only).
    pub min_code_inset: Prop<Option<f64>>,
    /// agentui's `--code-block-gutter-min`: the numbers' least width
    /// (default 24 points; Markdown's code 16).
    pub gutter_min: Prop<Option<f64>>,
    /// The language `text` is colored in (agentui's `useHighlightedCode`
    /// for it); none, or one agentui does not color: plain.
    pub language: Prop<Option<SharedString>>,
    /// Normalized search terms highlighted in the code (`bg-foreground/20`).
    #[prop(default)]
    pub search_terms: Prop<Vec<SharedString>>,
    /// Zero-based line to scroll to in chunked mode (auto-opens the block).
    pub reveal_line: Prop<Option<usize>>,
    /// Space kept above a revealed line (e.g. sticky header height, 36pt).
    pub reveal_inset: Prop<Option<f64>>,
    /// Its lines (`CodeBlockLine`s), where it is not given `text`.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockContent`: the code, scrolling sideways (or wrapped),
/// numbered or not; folded, as tall as the lines its block shows.
#[component(methods = CodeBlockContentMethods)]
pub fn CodeBlockContent(
    props: CodeBlockContentProps,
    cx: Scope<CodeBlockContentEvent>,
) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    let cut = use_code_block_cut();
    let sm = move || block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm);
    let row_mode = move || {
        props.renderer.get() == CodeBlockRenderer::Lines || block.is_some_and(|b| b.row_mode.get())
    };
    let effective_source = move || props.text.get().or_else(|| props.source_text.get());
    // Reset visual-overflow latch whenever the source changes (FoldSteady).
    if let Some(b) = block {
        let last_src = Rc::new(std::cell::RefCell::new(None::<Option<SharedString>>));
        effect(move || {
            let cur = effective_source();
            let mut prev = last_src.borrow_mut();
            if prev.as_ref() != Some(&cur) {
                *prev = Some(cur);
                b.overflowed.set(false);
                b.rows.set(0);
            }
        });
    }
    // The text's lines (a trailing newline is not a line), those it renders, the rest's count.
    let all = computed(move || {
        props.text.get().map(|t| {
            let t = t.strip_suffix('\n').unwrap_or(&t).to_string();
            t.split('\n')
                .map(|l| SharedString::from(l.to_string()))
                .collect::<Vec<_>>()
        })
    });
    let shown = computed(move || {
        all.with(|a| match (a, cut()) {
            (Some(a), Some(c)) if !row_mode() && a.len() > c => {
                a[..c].iter().cloned().enumerate().collect::<Vec<_>>()
            }
            (Some(a), _) => a.iter().cloned().enumerate().collect(),
            (None, _) => Vec::new(),
        })
    });
    let count = move || all.with(|a| a.as_ref().map_or(0, Vec::len));
    if let Some(b) = block {
        effect(move || b.total.set(count()));
    }
    let numbered = move || props.line_numbers.get();
    let gutter = computed(move || {
        let line_count = count().max(block.map_or(0, |b| b.counted.get()));
        numbered().then(|| {
            compute_gutter_layout(
                props.start_line.get(),
                line_count,
                props.min_code_inset.get(),
                props.gutter_min.get(),
                sm(),
            )
        })
    });
    provide_context(Gutter(gutter));
    let numbers_id = part_id(block, "numbers");
    let code_id = part_id(block, "code");
    let block_tid = untracked(|| block.and_then(|b| b.test_id.get().map(|s| s.to_string())));
    let has_max_height = move || props.max_height.get().is_some();
    let bounded = untracked(has_max_height);
    if bounded {
        // The inner scroll owns its chunks, even when the block is in a list row.
        provide_context(super::code_chunks::ParentList(None));
    }
    let pad_top = move || {
        if row_mode() || has_max_height() {
            return if sm() { 4.0 } else { 8.0 };
        }
        let header = block.is_some_and(|b| b.headers.get() > 0);
        match (sm(), header) {
            (true, true) => 4.0,
            (true, false) | (false, true) => 8.0,
            (false, false) => 12.0,
        }
    };
    let pad_bottom = move || {
        if row_mode() || has_max_height() {
            return if sm() { 4.0 } else { 8.0 };
        }
        let footer = block.is_some_and(|b| b.footers.get() > 0);
        if sm() || footer { 8.0 } else { 12.0 }
    };
    let inner_vpad = move || row_mode() || has_max_height();

    // Focus/select-all/copy-all handling for `contentRef` and keyboard selection.
    let content_el = element_ref();
    let content_focused = signal(false);
    let all_selected = signal(false);
    content_el.on_focus_in(move || content_focused.set(true));
    content_el.on_focus_out(move || {
        content_focused.set(false);
        all_selected.set(false);
    });
    let bridge = Rc::new(use_context::<crate::components::copy_button::CopyBridge>());
    cx.methods(CodeBlockContentMethods {
        focus: Rc::new(move || content_el.focus()),
        select_all: Rc::new(move || content_el.select_all()),
    });
    effect(move || {
        if !content_focused.get() {
            return;
        }
        on_key_with(
            "mod+a",
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                repeat: false,
                over_focused: nsh_core::keymap::OverFocused::Always,
                ..Default::default()
            },
            move |_| {
                content_el.select_all();
                all_selected.set(true);
            },
        );
    });
    {
        let bridge = bridge.clone();
        effect(move || {
            if !content_focused.get() || !all_selected.get() {
                return;
            }
            let bridge = bridge.clone();
            on_key_with(
                "mod+c",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    repeat: false,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| {
                    cx.emit(CodeBlockContentEvent::CopyAll);
                    if let Some(src) = untracked(effective_source) {
                        if let Some(br) = (*bridge).clone() {
                            spawn(async move {
                                let _ = (br.0)(src, None, None).await;
                            });
                        } else {
                            spawn(async move {
                                let _ = set_clipboard(src.to_string()).await;
                            });
                        }
                    }
                },
            );
        });
    }

    // Numbered text's numbers as one column (each line one row, beside its lines as one text).
    let numbers = move |id: Option<String>| {
        text(move || {
            let start = props.start_line.get();
            let n = shown.with(Vec::len);
            let mut out = String::with_capacity(n * 4);
            for i in 0..n {
                if i > 0 {
                    out.push('\n');
                }
                out.push_str(&format!("{}", start + i as f64));
            }
            SharedString::from(out)
        })
        .when_some(id, |e, id| e.test_id(&id))
        .flex_shrink_0()
        .text_right()
        .whitespace_nowrap()
        .selectable(false)
        .accessible(false)
        .pr_3()
        .style_with(move |s| {
            let gw = gutter.get().map_or(36.0, |(_, w)| w);
            let s = s
                .w(px(gw))
                .text_color(color::muted_foreground().opacity(0.7));
            if has_max_height() {
                s.pt(px(pad_top())).pb(px(pad_bottom()))
            } else {
                s
            }
        })
    };
    // Text in a language agentui colors: its lines' spans (agentui's `useHighlightedCode`), the
    // same shapes as plain text's below.
    let colored = move || {
        props.text.with(|t| t.is_some())
            && props
                .language
                .with(|l| l.as_ref().is_some_and(|l| !l.is_empty()))
    };
    let terms = props.search_terms;
    let has_terms = move || terms.with(|ts| ts.iter().any(|t| !t.is_empty()));
    let (hl_numbers_id, hl_code_id, hl_block_tid) =
        (numbers_id.clone(), code_id.clone(), block_tid.clone());
    let highlighted = move || {
        let hl = highlight::use_highlighted_code(
            move || {
                let all = props.text.get().unwrap_or_default();
                let all = all.strip_suffix('\n').unwrap_or(&all);
                let limit = if row_mode() { None } else { cut() };
                SharedString::from(cut_lines(all, limit).0.to_string())
            },
            move || props.language.get().unwrap_or_default(),
        );
        let shown_lines = move || {
            hl.with(|l| {
                let n = if row_mode() {
                    l.len()
                } else {
                    cut().map_or(l.len(), |c| c.min(l.len()))
                };
                l[..n].to_vec()
            })
        };
        let (numbers_id, code_id, block_tid) = (
            hl_numbers_id.clone(),
            hl_code_id.clone(),
            hl_block_tid.clone(),
        );
        when(
            move || numbered() && !props.wrap.get() && !row_mode(),
            move || {
                view().flex_row().child(numbers(numbers_id.clone())).child(
                    text("")
                        .when_some(code_id.clone(), |e, id| e.test_id(&id))
                        .whitespace_nowrap()
                        .style_with(move |s| {
                            if has_max_height() {
                                s.pt(px(pad_top())).pb(px(pad_bottom()))
                            } else {
                                s
                            }
                        })
                        .child(highlight::code_lines_spans_marked(shown_lines, move || {
                            terms.get()
                        })),
                )
            },
        )
        .otherwise(move || {
            let block_tid = block_tid.clone();
            when(
                move || numbered() || row_mode(),
                move || {
                    let block_tid = block_tid.clone();
                    each(
                        move || shown_lines().into_iter().enumerate().collect::<Vec<_>>(),
                        |it: &(usize, highlight::CodeLine)| it.0,
                        move |line, _| {
                            let idx = line.with_untracked(|l| l.0);
                            let line_tid = block_tid.as_ref().map(|b| {
                                if untracked(row_mode) {
                                    format!("{b}:line-{idx}")
                                } else {
                                    format!("{b}:number-{idx}")
                                }
                            });
                            self::code_block_line()
                                .when_some(line_tid, |e, id| e.test_id(&id))
                                .number(move || {
                                    numbered().then(|| props.start_line.get() + idx as f64)
                                })
                                .child(highlight::code_line_spans_marked(
                                    move || line.with(|l| l.1.clone()),
                                    move || terms.get(),
                                ))
                        },
                    )
                },
            )
            .otherwise(move || {
                text("").child(highlight::code_lines_spans_marked(shown_lines, move || {
                    terms.get()
                }))
            })
        })
    };

    // Open long foldable blocks (> 500 lines), explicit `chunks` mode, or blocks revealing a
    // search match materialize 64-line chunks near the parent scroll viewport.
    let chunked = computed(move || {
        let renderer = props.renderer.get();
        let folded = block.is_some_and(|b| b.folded());
        let is_open = block.is_none_or(|b| b.open.get() || !b.long.get());
        props.text.with(|t| t.is_some())
            && !row_mode()
            && !folded
            && is_open
            && match renderer {
                CodeBlockRenderer::Chunks => true,
                CodeBlockRenderer::Native | CodeBlockRenderer::Lines => false,
                CodeBlockRenderer::Auto => {
                    let bounded = block.is_some_and(|b| b.lines.get().is_some())
                        || props.max_height.get().is_some();
                    (bounded && count() > 500) || props.reveal_line.get().is_some()
                }
            }
    });

    let chunks_id = part_id(block, "chunks");
    let chunked_body = {
        let chunks_id = chunks_id.clone();
        move || {
            super::code_chunks::code_chunks()
                .value(move || props.text.get().unwrap_or_default())
                .language(props.language)
                .wrap(props.wrap)
                .line_numbers(props.line_numbers)
                .min_code_inset(props.min_code_inset)
                .gutter_min(props.gutter_min)
                .start_line(props.start_line)
                .search_terms(props.search_terms)
                .size(move || block.map_or(CodeBlockSize::Default, |b| b.size.get()))
                .reveal_line(props.reveal_line)
                .reveal_inset(move || {
                    Some(props.reveal_inset.get().unwrap_or_else(|| {
                        if props.max_height.get().is_some()
                            || !block.is_some_and(|b| b.headers.get() > 0)
                        {
                            0.0
                        } else if coarse() {
                            44.0
                        } else if sm() {
                            32.0
                        } else {
                            36.0
                        }
                    }))
                })
                .vertical_padding(has_max_height)
                .test_id(chunks_id.clone().map(SharedString::from))
        }
    };

    let body = when(move || chunked.get(), chunked_body).otherwise({
        let (numbers_id, code_id, block_tid) =
            (numbers_id.clone(), code_id.clone(), block_tid.clone());
        move || {
            let code_whole = code_id.clone();
            let code = view()
                .when_some(
                    code_whole.filter(|_| {
                        untracked(|| !(numbered() && !props.wrap.get() && !row_mode()))
                    }),
                    |e, id| e.test_id(&id),
                )
                .min_h(px(LINE))
                .on_layout(move |b: &Bounds<Points>| {
                    if let Some(block) = block {
                        let vpad = if inner_vpad() {
                            pad_top() + pad_bottom()
                        } else {
                            0.0
                        };
                        let code_h = (b.size.height.0 - vpad).max(0.0);
                        block.rows.set(((code_h / LINE).round() as usize).max(1));
                        if row_mode()
                            && let Some(l) = block.lines.get_untracked()
                        {
                            let fold_h = l as f32 * LINE + if sm() { 4.0 } else { 8.0 };
                            let extra = if sm() { 4.0 } else { 8.0 };
                            if b.size.height.0 > fold_h + extra + 1.0 {
                                block.overflowed.set(true);
                            }
                        }
                    }
                })
                .style_with(move |s| {
                    let s = s
                        .font_family(super::text::mono_family())
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(LINE)));
                    let pr = if sm() { 8.0 } else { 12.0 };
                    let pl = if numbered() {
                        gutter.get().map_or(pr, |(pl, _)| pl)
                    } else {
                        pr
                    };
                    let s = s.pl(px(pl)).pr(px(pr));
                    let s = if inner_vpad() && !(numbered() && !props.wrap.get() && !row_mode()) {
                        s.pt(px(pad_top())).pb(px(pad_bottom()))
                    } else {
                        s
                    };
                    if props.wrap.get() {
                        s.w_full().min_w_0()
                    } else {
                        s.min_w(relative(1.0))
                    }
                })
                .child(when(colored, highlighted.clone()).otherwise({
                    let (numbers_id, code_id, block_tid) =
                        (numbers_id.clone(), code_id.clone(), block_tid.clone());
                    move || {
                        let (numbers_id, code_id, block_tid) =
                            (numbers_id.clone(), code_id.clone(), block_tid.clone());
                        when(
                            move || {
                                props.text.with(|t| t.is_some())
                                    && numbered()
                                    && !props.wrap.get()
                                    && !row_mode()
                            },
                            move || {
                                view().flex_row().child(numbers(numbers_id.clone())).child(
                                    when(has_terms, {
                                        let code_id = code_id.clone();
                                        move || {
                                            text("")
                                                .when_some(code_id.clone(), |e, id| e.test_id(&id))
                                                .whitespace_nowrap()
                                                .style_with(move |s| {
                                                    if has_max_height() {
                                                        s.pt(px(pad_top())).pb(px(pad_bottom()))
                                                    } else {
                                                        s
                                                    }
                                                })
                                                .child(highlight::code_lines_spans_marked(
                                                    move || {
                                                        shown.with(|ls| {
                                                            ls.iter()
                                                                .map(|(_, s)| {
                                                                    highlight::CodeLine::plain(s)
                                                                })
                                                                .collect::<Vec<_>>()
                                                        })
                                                    },
                                                    move || terms.get(),
                                                ))
                                        }
                                    })
                                    .otherwise({
                                        let code_id = code_id.clone();
                                        move || {
                                            text(move || {
                                                let n = shown.with(Vec::len);
                                                let all = props.text.get().unwrap_or_default();
                                                let (head, _) = cut_lines(
                                                    all.strip_suffix('\n').unwrap_or(&all),
                                                    Some(n),
                                                );
                                                SharedString::from(head.to_string())
                                            })
                                            .when_some(code_id.clone(), |e, id| e.test_id(&id))
                                            .whitespace_nowrap()
                                            .style_with(move |s| {
                                                if has_max_height() {
                                                    s.pt(px(pad_top())).pb(px(pad_bottom()))
                                                } else {
                                                    s
                                                }
                                            })
                                        }
                                    }),
                                )
                            },
                        )
                        .otherwise(move || {
                            let block_tid = block_tid.clone();
                            when(
                                move || {
                                    props.text.with(|t| t.is_some()) && (numbered() || row_mode())
                                },
                                move || {
                                    let block_tid = block_tid.clone();
                                    each(
                                        move || shown.get(),
                                        |it: &(usize, SharedString)| it.0,
                                        move |line, _| {
                                            let idx = line.with_untracked(|l| l.0);
                                            let line_tid = block_tid.as_ref().map(|b| {
                                                if untracked(row_mode) {
                                                    format!("{b}:line-{idx}")
                                                } else {
                                                    format!("{b}:number-{idx}")
                                                }
                                            });
                                            self::code_block_line()
                                                .when_some(line_tid, |e, id| e.test_id(&id))
                                                .number(move || {
                                                    numbered().then(|| {
                                                        props.start_line.get() + idx as f64
                                                    })
                                                })
                                                .text(move || Some(line.with(|l| l.1.clone())))
                                        },
                                    )
                                },
                            )
                            .otherwise(move || {
                                when(
                                    move || props.text.with(|t| t.is_some()),
                                    move || {
                                        when(has_terms, move || {
                                            text("").child(highlight::code_lines_spans_marked(
                                                move || {
                                                    shown.with(|ls| {
                                                        ls.iter()
                                                            .map(|(_, s)| {
                                                                highlight::CodeLine::plain(s)
                                                            })
                                                            .collect::<Vec<_>>()
                                                    })
                                                },
                                                move || terms.get(),
                                            ))
                                        })
                                        .otherwise(
                                            move || {
                                                text(move || {
                                                    let n = shown.with(Vec::len);
                                                    let all = props.text.get().unwrap_or_default();
                                                    let (head, _) = cut_lines(
                                                        all.strip_suffix('\n').unwrap_or(&all),
                                                        Some(n),
                                                    );
                                                    SharedString::from(head.to_string())
                                                })
                                            },
                                        )
                                    },
                                )
                            })
                        })
                    }
                }))
                // The caller's lines (none where it gives text).
                .child(props.children);
            if untracked(|| props.wrap.get()) {
                view().min_w_0().child(code).into_element()
            } else {
                let horiz_tid = part_id(block, "horizontal");
                let h_fade_start_id = horiz_tid.as_ref().map(|s| format!("{s}:fade-start"));
                let h_fade_end_id = horiz_tid.as_ref().map(|s| format!("{s}:fade-end"));
                let h_offset = signal(0.0_f32);
                let h_viewport = signal(0.0_f32);
                let h_content = signal(0.0_f32);
                view()
                    .relative()
                    .min_h_0()
                    .min_w_0()
                    .flex_shrink(1.0)
                    .child(
                        scroll()
                            .horizontal()
                            .min_h_0()
                            .flex_shrink(1.0)
                            .when_some(horiz_tid, |s, id| s.test_id(&id))
                            .on_layout(move |b: &Bounds<Points>| {
                                h_viewport.set(b.size.width.0);
                            })
                            .on_scroll(move |e: &ScrollEvent| {
                                h_offset.set(e.offset.x.0);
                                h_viewport.set(e.size.width.0);
                                h_content.set(e.content_size.width.0);
                            })
                            .child(
                                view()
                                    .flex_shrink_0()
                                    .style_with(move |s| {
                                        let w = h_viewport.get();
                                        if w <= 0.0 {
                                            return s;
                                        }
                                        if props.wrap.get() {
                                            s.w(px(w)).min_w_0()
                                        } else {
                                            s.min_w(px(w))
                                        }
                                    })
                                    .on_layout(move |b: &Bounds<Points>| {
                                        h_content.set(b.size.width.0);
                                    })
                                    .child(code),
                            ),
                    )
                    .child(
                        view()
                            .when_some(h_fade_start_id, |v, id| v.test_id(&id))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w_3()
                            .pointer_events(PointerEvents::None)
                            .style_with(move |s| {
                                let show = !props.wrap.get() && h_offset.get() > 1.0;
                                s.bg(color::background())
                                    .opacity(if show { 1.0 } else { 0.0 })
                                    .mask_linear(
                                        deg(90.0),
                                        vec![(black(), px(0.0)), (transparent_black(), px(12.0))],
                                    )
                            }),
                    )
                    .child(
                        view()
                            .when_some(h_fade_end_id, |v, id| v.test_id(&id))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w_3()
                            .pointer_events(PointerEvents::None)
                            .style_with(move |s| {
                                let show = !props.wrap.get()
                                    && h_offset.get() + h_viewport.get() < h_content.get() - 1.0;
                                s.bg(color::background())
                                    .opacity(if show { 1.0 } else { 0.0 })
                                    .mask_linear(
                                        deg(270.0),
                                        vec![(black(), px(0.0)), (transparent_black(), px(12.0))],
                                    )
                            }),
                    )
                    .into_element()
            }
        }
    });

    // Vertical bounded viewport (`maxHeight`) with top/bottom fades and scroll-offset
    // preservation across native <-> chunks transitions.
    let scroll_ref = element_ref();
    let scroll_y = Rc::new(Cell::new(0.0_f32));
    let was_chunked = Rc::new(Cell::new(untracked(|| chunked.get())));
    {
        let scroll_y = scroll_y.clone();
        let was_chunked = was_chunked.clone();
        effect(move || {
            let next = chunked.get();
            if next != was_chunked.get() && props.reveal_line.get_untracked().is_none() {
                let y = scroll_y.get();
                let t = set_timeout(std::time::Duration::from_millis(0), move || {
                    scroll_ref.scroll_to(point(px(0.0), px(y)), false);
                });
                cleanup(move || t.cancel());
            }
            was_chunked.set(next);
        });
    }
    let fade_offset = signal(0.0_f32);
    let fade_viewport = signal(0.0_f32);
    let fade_content = signal(0.0_f32);
    let scroll_tid = part_id(block, "scroll");
    let fade_start_id = scroll_tid.as_ref().map(|s| format!("{s}:fade-start"));
    let fade_end_id = scroll_tid.as_ref().map(|s| format!("{s}:fade-end"));

    let wrapped_body = {
        let scroll_y = scroll_y.clone();
        if bounded {
            view()
                .relative()
                .min_h_0()
                .flex_shrink(1.0)
                .child(
                    scroll()
                        .element_ref(&scroll_ref)
                        .when_some(scroll_tid, |s, id| s.test_id(&id))
                        .min_h_0()
                        .flex_shrink(1.0)
                        .style_with(move |s| match props.max_height.get() {
                            Some(h) => s.max_h(px(h as f32)),
                            None => s,
                        })
                        .on_layout(move |b: &Bounds<Points>| {
                            fade_viewport.set(b.size.height.0);
                        })
                        .on_scroll(move |e: &ScrollEvent| {
                            scroll_y.set(e.offset.y.0);
                            fade_offset.set(e.offset.y.0);
                            fade_viewport.set(e.size.height.0);
                            fade_content.set(e.content_size.height.0);
                        })
                        .child(
                            view()
                                .flex_shrink_0()
                                .on_layout(move |b: &Bounds<Points>| {
                                    fade_content.set(b.size.height.0);
                                })
                                .child(body),
                        ),
                )
                .child(
                    view()
                        .when_some(fade_start_id, |v, id| v.test_id(&id))
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h_3()
                        .pointer_events(PointerEvents::None)
                        .style_with(move |s| {
                            s.bg(color::background())
                                .opacity(if fade_offset.get() > 1.0 { 1.0 } else { 0.0 })
                                .mask_linear(
                                    deg(180.0),
                                    vec![(black(), px(0.0)), (transparent_black(), px(12.0))],
                                )
                        }),
                )
                .child(
                    view()
                        .when_some(fade_end_id, |v, id| v.test_id(&id))
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h_3()
                        .pointer_events(PointerEvents::None)
                        .style_with(move |s| {
                            let show =
                                fade_offset.get() + fade_viewport.get() < fade_content.get() - 1.0;
                            s.bg(color::background())
                                .opacity(if show { 1.0 } else { 0.0 })
                                .mask_linear(
                                    deg(0.0),
                                    vec![(black(), px(0.0)), (transparent_black(), px(12.0))],
                                )
                        }),
                )
                .into_element()
        } else {
            body.into_element()
        }
    };

    view()
        .element_ref(&content_el)
        .when_some(part_id(block, "content"), |e, id| e.test_id(&id))
        .min_h_0()
        .min_w_0()
        .flex_shrink(1.0)
        .selectable(true)
        // agentui's `tabIndex={0}`: the code is a stop of the keyboard's.
        .focusable(true)
        .outline_none()
        .on_mouse_up(move |_: &MouseEvent| all_selected.set(false))
        .on_key_down(move |e: &KeyEvent| {
            let k = e.key.as_str();
            if !matches!(k, "a" | "c" | "Meta" | "Control") {
                all_selected.set(false);
            }
        })
        .style_with(move |s| {
            let s = if inner_vpad() {
                s
            } else {
                s.pt(px(pad_top())).pb(px(pad_bottom()))
            };
            let s = if row_mode() { s.overflow_hidden() } else { s };
            match block.and_then(|b| b.lines.get().map(|l| (b, l))) {
                Some((b, l)) if row_mode() && !b.open.get() && b.long.get() => {
                    let top = if sm() { 4.0 } else { 8.0 };
                    let end = top + l as f32 * LINE;
                    let fade = top.max(end - 2.0 * LINE);
                    s.max_h(px(end)).overflow_hidden().mask_linear(
                        deg(180.0),
                        vec![
                            (black(), px(fade)),
                            (black(), px(fade)),
                            (transparent_black(), px(end)),
                        ],
                    )
                }
                // Folded, as tall as its lines and padding, its last two rows fading.
                Some((b, l))
                    if !row_mode() && !b.open.get() && (b.long.get() || b.rows.get() == 0) =>
                {
                    let top = pad_top();
                    let end = top + l as f32 * LINE;
                    let fade = top.max(end - 2.0 * LINE);
                    let s = s.max_h(px(end + pad_bottom())).overflow_hidden();
                    if b.long.get() {
                        s.mask_linear(
                            deg(180.0),
                            vec![
                                (black(), px(fade)),
                                (black(), px(fade)),
                                (transparent_black(), px(end)),
                            ],
                        )
                    } else {
                        s
                    }
                }
                _ => s,
            }
        })
        .child(wrapped_body)
}

/// The props of [`CodeBlockLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockLineProps {
    /// agentui's `variant` (default `"default"`).
    #[prop(default)]
    pub variant: Prop<CodeBlockLineVariant>,
    /// agentui's `number`: its own number in a numbered block (a diff's
    /// line in its file).
    pub number: Prop<Option<f64>>,
    /// Its text (agentui's string children); else its children (spans).
    pub text: Prop<Option<SharedString>>,
    /// Its spans, where it is not given `text`.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockLine`: a line as wide as the block (its tint across
/// it), its number in the gutter, a diff's `+`/`−` at its start.
#[component]
pub fn CodeBlockLine(props: CodeBlockLineProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    let gutter = use_context::<Gutter>();
    count_code_block_lines(|| 1);
    let sm = move || block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm);
    let number = move || props.number.get();
    let mark = move || match props.variant.get() {
        CodeBlockLineVariant::Added => Some(("+", false)),
        CodeBlockLineVariant::Removed => Some(("−", true)),
        _ => None,
    };
    let line_el = element_ref();
    line_el.on_focus_in(move || {
        if let Some(b) = block
            && b.row_mode.get_untracked()
            && !b.open.get_untracked()
            && b.long.get_untracked()
        {
            (b.open_block.get())();
        }
    });
    view()
        .element_ref(&line_el)
        .relative()
        .min_h(px(LINE))
        .style_with(move |s| {
            let x = if sm() { 8.0 } else { 12.0 };
            let s = match gutter.and_then(|g| g.0.get()) {
                Some((0.0, gw)) => s.mr(px(-x)).pr(px(x)).ps(px(gw)),
                Some((pl, gw)) => s.mx(px(-pl)).px(px(pl)).ps(px(pl + gw)),
                None => s.mx(px(-x)).px(px(x)),
            };
            match props.variant.get() {
                CodeBlockLineVariant::Default => s,
                CodeBlockLineVariant::Added => s.bg(color::foreground().opacity(0.05)),
                CodeBlockLineVariant::Removed => s
                    .text_color(color::subtle_foreground())
                    .line_through()
                    .text_decoration_color(color::subtle_foreground()),
                CodeBlockLineVariant::Highlighted => s.bg(color::foreground().opacity(0.1)),
            }
        })
        .when_some(gutter, |e, g| {
            let g = g.0;
            e.child(
                text(move || {
                    number()
                        .map(|n| SharedString::from(format!("{n}")))
                        .unwrap_or_default()
                })
                .absolute()
                .top_0()
                .text_right()
                .whitespace_nowrap()
                .selectable(false)
                .accessible(false)
                .pr_3()
                .style_with(move |s| {
                    let (pl, gw) = g.get().unwrap_or((0.0, 0.0));
                    let s = s
                        .left(px(pl))
                        .no_underline()
                        .w(px(gw))
                        .text_color(color::muted_foreground().opacity(0.7));
                    if g.get().is_some() { s } else { s.hidden() }
                }),
            )
        })
        // A diff's mark (agentui's `after:absolute after:start-1 after:top-0`).
        .child(
            text(move || SharedString::from(mark().map_or("", |m| m.0)))
                .absolute()
                .top_0()
                .left(px(4.0))
                .selectable(false)
                .style_with(move |s| {
                    let s = s.no_underline().text_color(if mark().is_some_and(|m| m.1) {
                        color::subtle_foreground()
                    } else {
                        color::foreground()
                    });
                    if mark().is_some() { s } else { s.hidden() }
                }),
        )
        .child(
            view()
                .min_w_0()
                // An empty line holds its height (agentui's newline).
                .child(when(
                    move || props.text.with(|t| t.is_some()),
                    move || text(move || props.text.get().unwrap_or_default()),
                ))
                .child(props.children),
        )
}

/// The props of [`CodeBlockRest`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockRestProps {
    /// The lines past the fold, as one text.
    pub text: Prop<SharedString>,
    /// How many lines they are (counted from the text unless given).
    pub lines: Prop<Option<usize>>,
    /// Its text's start inset, over the content's gutter (a diff's own
    /// gutter: agentui's caller class on the rest).
    pub inset: Prop<Option<f64>>,
}

/// agentui's `CodeBlockRest`: the lines past a fold as one plain text,
/// hidden while the block is folded (so a folded block of thousands costs
/// what it shows), shown in line with the lines when open.
#[component]
pub fn CodeBlockRest(props: CodeBlockRestProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    let gutter = use_context::<Gutter>();
    let sm = move || block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm);
    count_code_block_lines(move || {
        props
            .lines
            .get()
            .unwrap_or_else(|| props.text.with(|t| t.split('\n').count()))
    });
    view()
        .style_with(move |s| {
            let x = if sm() { 8.0 } else { 12.0 };
            let s = s.mx(px(-x)).px(px(x));
            let s = match (props.inset.get(), gutter.and_then(|g| g.0.get())) {
                (Some(i), _) => s.ps(px(i as f32)),
                (None, Some((pl, gw))) => s.ps(px(pl + gw)),
                (None, None) => s,
            };
            if block.is_some_and(|b| b.folded()) {
                s.hidden()
            } else {
                s
            }
        })
        .child(text(move || props.text.get()))
}

/// The props of [`CodeBlockFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockFooterProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `CodeBlockFooter`: a row under the code.
#[component]
pub fn CodeBlockFooter(props: CodeBlockFooterProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    count_in(block.map(|b| b.footers));
    crate::ink::provide_fixed(IconTone::Muted);
    let sm = move || block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm);
    view()
        .flex_row()
        .min_w_0()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .style_with(move |s| {
            let s = s.text_color(color::muted_foreground());
            if sm() {
                s.px_2().pb_2()
            } else {
                s.px_3().pb_3()
            }
        })
        .child(props.children)
}

#[cfg(test)]
mod tests {
    use super::cut_lines;

    #[test]
    fn text_cuts_after_its_lines() {
        assert_eq!(cut_lines("a\nb\nc", None), ("a\nb\nc", None));
        assert_eq!(cut_lines("a\nb\nc", Some(2)), ("a\nb", Some("c")));
        assert_eq!(cut_lines("a\nb", Some(2)), ("a\nb", None));
        assert_eq!(cut_lines("a\nb\n", Some(2)), ("a\nb", Some("")));
    }
}
