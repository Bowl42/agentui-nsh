//! Markdown: agentui's `src/components/markdown.tsx`, written by hand on
//! nsh-base's `TextView`. agentui renders
//! react-markdown's tree with its own components; nsh-base parses Markdown
//! (`markdown-rs`) and lays it out with the primitives, part by part, and
//! reads a text that grows at its end (a streamed reply) without parsing
//! again the blocks that can no longer change. agentui's prose is the parts'
//! classes; its fenced code is agentui's CodeBlock (`render_code_block`):
//! numbered, folded past `code_lines`, its language and copy button in its
//! header. Over each table, agentui's table header (`render_table_actions`):
//! its size, its copy (Markdown and HTML) and full screen, a dialog with its
//! heading held at the top.
// tsx2rs-override: src/components/markdown.tsx#Markdown
// source-sha256: 08eafbbd8faeb9fd011a950003445c6c9a2aed52f2751627c00d453a4c7a95a8
// source-rev: 00d0a93
// tsx2rs-override: src/components/markdown.tsx#Table
// source-sha256: fabeb65a3bf61970b0466e6c338ae0e2126df205419e08097988055a3a4c43b3
// source-rev: 00d0a93
// tsx2rs-override: src/components/markdown.tsx#MarkdownCodeBlock
// source-sha256: c88f47cc06f3cc17f2383738c44c9253a2964c5c92e86db834484792809c17e1
// source-rev: 00d0a93

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use nsh_base::text_view::{
    Block, ColumnAlign, ConversionId, CustomNode, Document, Inline, MarkdownPlugin,
    MarkdownPlugins, ParseContext, Parser, Table, TextViewLinkPressEvent, TextViewLinks, mdast,
};
use nsh_base::{MarkdownOptions, TextViewClasses};
use nsh_core::{
    LineHeight, RevealOptions, ScrollAlignment,
    element::{ImageSrc, Renderer},
    prelude::*,
};

use crate::components::long_text::LongTextLabels;
use crate::scroll::scroll;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::code_block::{
    CodeBlockLabels, code_block, code_block_actions, code_block_content, code_block_copy_button,
    code_block_footer, code_block_header, code_block_title,
};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};
use crate::ui::table::{table_body, table_cell, table_head, table_header, table_row};

const PROSE: &str = "text-(length:--text-base) leading-(--leading-display)";
const PROSE_2SM: &str = "text-(length:--text-2sm) leading-(--leading-2sm)";
/// agentui's `MessageReader` desktop reading size (`text-md/6`: 15pt / 24pt).
const PROSE_READER: &str = "text-(length:--text-md) leading-(--leading-md)";
/// agentui's `MessageReader` phone reading size (`text-base/6`: 16pt / 24pt).
const PROSE_READER_PHONE: &str = "text-(length:--text-base) leading-(--leading-base)";
/// Threshold for long unbroken runs (`LongRun`, agentui's `longRun`).
const LONG_RUN: usize = 1024;
/// Characters shown initially for a long run (agentui's `runHead`).
const RUN_HEAD: usize = 512;
/// Characters revealed per press (agentui's `runStep`).
const RUN_STEP: usize = 16384;

/// A Markdown's `proseSize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MarkdownProseSize {
    /// `"base"`: a reply's prose.
    #[default]
    Base,
    /// `"2sm"`: compact prose (a card's, a tool's).
    #[prop(rename = "2sm")]
    Sm2,
    /// `"reader"`: `MessageReader`'s desktop reading size (`text-md/6`, h2 `text-lg/7`).
    Reader,
    /// `"reader-phone"`: `MessageReader`'s phone reading size (`text-base/6`).
    #[prop(rename = "reader-phone")]
    ReaderPhone,
}

/// A Markdown's streaming `caret`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum MarkdownCaret {
    /// `"block"`: a solid block caret (`▋`) at the end of the reply.
    Block,
}

/// A source-offset match passed by `ConversationFind` (`findMatch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, JsObject)]
pub struct MarkdownMatch {
    /// Start offset in UTF-16 code units.
    pub start: usize,
    /// End offset in UTF-16 code units.
    pub end: usize,
}

/// Measured heading coordinates relative to the Markdown root and surface.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct MarkdownHeadingLayout {
    /// X relative to the Markdown root.
    pub x: f32,
    /// Y relative to the Markdown root.
    pub y: f32,
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
    /// X in the surface/window.
    pub page_x: f32,
    /// Y in the surface/window.
    pub page_y: f32,
}

/// A heading discovered in a [`Markdown`] document (`onHeadings`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MarkdownHeading {
    /// Unique slug id within the document.
    pub id: SharedString,
    /// Semantic heading level (1..=6, including `headingOffset`).
    pub level: u32,
    /// Plain heading text.
    pub text: SharedString,
    /// Layout coordinates after measurement.
    #[prop(skip_none)]
    pub layout: Option<MarkdownHeadingLayout>,
}

/// A link passed to `renderLink`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MarkdownLinkNode {
    /// The link URL.
    pub url: SharedString,
    /// Its plain text.
    pub text: SharedString,
}

/// The colors a diagram is drawn in (agentui's `renderDiagram` theme): the
/// appearance and the theme's `foreground`, `background` and `border` now,
/// as `#RRGGBB`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MarkdownDiagramTheme {
    /// `"light"` or `"dark"`.
    pub appearance: SharedString,
    /// The text's color.
    pub foreground: SharedString,
    /// The page's color.
    pub background: SharedString,
    /// The hairlines' color.
    pub border: SharedString,
}

/// A drawn diagram (what agentui's `renderDiagram` resolves to): an SVG and
/// its size in points.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MarkdownDiagramDrawing {
    /// The SVG document (`<svg ...>`).
    pub svg: SharedString,
    /// Its width in points.
    pub width: f64,
    /// Its height in points.
    pub height: f64,
}

/// agentui's diagram words.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MarkdownDiagramLabels {
    /// The drawing's name: "Diagram".
    #[prop(default = MarkdownDiagramLabels::default().diagram)]
    pub diagram: SharedString,
    /// The toggle to its source: "Show code".
    #[prop(default = MarkdownDiagramLabels::default().show_code)]
    pub show_code: SharedString,
    /// Said under the source when it could not be drawn.
    #[prop(default = MarkdownDiagramLabels::default().diagram_failed)]
    pub diagram_failed: SharedString,
}

impl Default for MarkdownDiagramLabels {
    fn default() -> Self {
        Self {
            diagram: "Diagram".into(),
            show_code: "Show code".into(),
            diagram_failed: "The diagram could not be drawn.".into(),
        }
    }
}

/// A diagram's drawing as it stands.
#[derive(Debug, Clone, PartialEq)]
enum DiagramState {
    Waiting,
    Drawn(MarkdownDiagramDrawing),
    Failed,
}

/// The diagrams asked for and not yet answered, by their request's id.
#[derive(Clone, Default)]
struct Diagrams(Rc<RefCell<HashMap<u64, Signal<DiagramState>>>>);

thread_local! {
    static NEXT_DIAGRAM: Cell<u64> = const { Cell::new(1) };
}

impl Diagrams {
    fn answer(&self, id: f64, state: DiagramState) {
        // Taken out before it is set: its readers may ask again.
        let found = self.0.borrow_mut().remove(&(id as u64));
        if let Some(signal) = found {
            signal.set(state);
        }
    }
}

/// Shared between [`Markdown`] and [`super::MessageReader`] so the reader
/// scrolls the active find mark into view (~1/3 down the scroller).
#[derive(Clone)]
pub(crate) struct MarkdownFindAnchor {
    /// Called with the element ref of the currently active `"find-mark"` span.
    pub(crate) scroll_to: Rc<dyn Fn(ElementRef)>,
}

/// Reports a Markdown's headings and their elements, by the Markdown's id.
type ReportHeadings = dyn Fn(u64, Vec<MarkdownHeading>, HashMap<SharedString, ElementRef>);

/// Shared between [`Markdown`] and [`super::MessageOutline`] so an outline
/// with children discovers Rust Markdown headings without JS plumbing.
#[derive(Clone)]
pub struct MarkdownOutlineRegistry {
    /// Called when a Markdown's headings are measured or updated.
    pub(crate) report: Rc<ReportHeadings>,
    /// Called when a Markdown unmounts.
    pub(crate) remove: Rc<dyn Fn(u64)>,
}

fn prose_class_for(size: MarkdownProseSize) -> &'static str {
    match size {
        MarkdownProseSize::Sm2 => PROSE_2SM,
        MarkdownProseSize::Reader => PROSE_READER,
        MarkdownProseSize::ReaderPhone => PROSE_READER_PHONE,
        MarkdownProseSize::Base => PROSE,
    }
}

/// agentui's prose, part by part: headings in the foreground, semibold, a
/// step over the text; lists with faint markers; code in text on a muted
/// chip; links underlined in the text's ink; tables of hairlines.
fn classes(size: MarkdownProseSize) -> TextViewClasses {
    let s = |v: &str| Some(SharedString::from(v.to_string()));
    let prose = prose_class_for(size);
    TextViewClasses {
        paragraph: s(prose),
        math: s("text-foreground"),
        math_block: s("text-foreground"),
        heading: s("font-semibold text-foreground mt-3 -mb-1"),
        rule: s("my-3"),
        list: s("gap-1"),
        list_marker: s("mr-2 text-subtle-foreground"),
        footnotes: s("gap-1 border-t border-border pt-2"),
        footnote: s("gap-2 items-center"),
        footnote_label: s(
            "h-4 min-w-4 bg-muted rounded-(--radius-sm) px-1 text-muted-foreground text-(length:--text-2xs) leading-(--leading-2xs)",
        ),
        footnote_reference: s("align-middle bg-muted rounded-(--radius-xs) px-1 text-foreground"),
        heading1: s(heading_size(1, size)),
        heading2: s(heading_size(2, size)),
        heading3: s(heading_size(3, size)),
        heading4: s(heading_size(4, size)),
        heading5: s(heading_size(5, size)),
        heading6: s(heading_size(6, size)),
        code: s(
            "font-mono bg-muted/60 rounded-(--radius-xs) text-(length:--text-2sm) leading-(--leading-2sm)",
        ),
        link: s("text-foreground underline"),
        blockquote: s("border-border text-muted-foreground"),
        table: s("border-0 tabular-nums"),
        table_grid: s("border-0"),
        table_head: s("bg-transparent"),
        table_cell: s(
            "border-0 border-b border-border pl-0 pr-3 py-2 text-(length:--text-sm) leading-(--leading-sm)",
        ),
        table_header_cell: s(
            "font-medium text-muted-foreground text-(length:--text-xs) leading-(--leading-xs)",
        ),
        ..Default::default()
    }
}

/// Whether a URL renders as a chip (`link_is_chip`).
type LinkIsChip = crate::func::Func<dyn Fn(SharedString) -> bool>;

/// The props of [`Markdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkdownProps {
    /// The Markdown (agentui's string children).
    #[prop(default)]
    pub children: Prop<SharedString>,
    /// Pre-parsed document, when given in place of Markdown source.
    pub document: Prop<Option<Document>>,
    /// Source range selected by ConversationFind; reveals & highlights a matching code block.
    pub find_match: Prop<Option<MarkdownMatch>>,
    /// Opt-in heading discovery and measurement (`onHeadings` / ref handle).
    #[prop(default)]
    pub observe_headings: Prop<bool>,
    /// It is still coming (a reply streaming in): what is unfinished at its
    /// end (a table's row, an emphasis not yet closed) is read as finished.
    #[prop(default)]
    pub streaming: Prop<bool>,
    /// Whether streaming animation is active. The caret shows only when
    /// it is `Some(true)`; a diagram waits for the reply's end unless it is
    /// `Some(false)` (agentui's `isAnimating !== false`), so omitted, a
    /// closed fence mid-reply is not drawn yet.
    pub is_animating: Prop<Option<bool>>,
    /// Optional streaming caret (`"block"`).
    pub caret: Prop<Option<MarkdownCaret>>,
    /// Formulas (`$..$`, `$$..$$`) are read.
    #[prop(default)]
    pub math: Prop<bool>,
    /// The prose's size.
    #[prop(default)]
    pub prose_size: Prop<MarkdownProseSize>,
    /// A fenced block's lines shown before the rest is asked for (12).
    #[prop(default = 12)]
    pub code_lines: Prop<usize>,
    /// Fenced blocks' long lines wrap.
    #[prop(default)]
    pub code_wrap: Prop<bool>,
    /// The code blocks' fold words.
    #[prop(default)]
    pub labels: Prop<CodeBlockLabels>,
    /// The levels the headings sit below the page's (a plan in a card: 3):
    /// screen readers hear a `#` heading at level 1 + this, at most 6; it
    /// looks as its own level.
    #[prop(default)]
    pub heading_offset: Prop<f64>,
    /// A fenced block has a button in its header that opens it whole
    /// ([`MarkdownEvent::OpenCode`]; agentui's `onOpenCode`).
    #[prop(default)]
    pub openable: Prop<bool>,
    /// The wrap toggle's name: "Wrap lines".
    #[prop(default = "Wrap lines".into())]
    pub wrap_label: Prop<SharedString>,
    /// The open button's name: "Open".
    #[prop(default = "Open".into())]
    pub open_label: Prop<SharedString>,
    /// agentui's table words (its `labels.table*` and `close`).
    #[prop(default)]
    pub table_labels: Prop<MarkdownTableLabels>,
    /// What a press on a native link does (default `"open"`).
    #[prop(default = TextViewLinks::Open)]
    pub links: Prop<TextViewLinks>,
    /// Extra allowed URL schemes besides http, https, mailto, tel.
    #[prop(default)]
    pub link_protocols: Prop<Vec<SharedString>>,
    /// Custom inline renderer for links (e.g. chips or app links).
    pub render_link: Prop<Option<Renderer<MarkdownLinkNode>>>,
    /// Optional decorative icon before native links.
    pub link_icon: Prop<Option<Renderer<SharedString>>>,
    /// Selects which URLs render through `render_link` with chip punctuation kept together.
    pub link_is_chip: Prop<Option<LinkIsChip>>,
    /// Pre-evaluated URLs treated as chips (TSX face helper when JS supplies `linkIsChip`).
    pub chip_urls: Prop<Option<Vec<SharedString>>>,
    /// `mermaid` fences are drawn (agentui's `renderDiagram` given): each
    /// finished one asks `DrawDiagram`, answered by `diagram_drawn` or
    /// `diagram_failed` on its ref.
    #[prop(default)]
    pub draws_diagrams: Prop<bool>,
    /// agentui's diagram words.
    #[prop(default)]
    pub diagram_labels: Prop<MarkdownDiagramLabels>,
    /// Footnote source label (default `"Source"`).
    #[prop(default = "Source".into())]
    pub source_label: Prop<SharedString>,
    /// Overflowing display formula region label (default `"Formula"`).
    #[prop(default = "Formula".into())]
    pub formula_label: Prop<SharedString>,
    /// Long unbroken run labels (`longRunMore`, `longRunCopy`).
    #[prop(default)]
    pub long_run_labels: Prop<LongTextLabels>,
    /// Case-insensitive search query highlighted across prose, headings, and code
    /// (`color::mark()`, with `find_active` in `color::mark_current()`).
    pub find_query: Prop<Option<SharedString>>,
    /// Zero-based match index within this Markdown highlighted as the current match.
    pub find_active: Prop<Option<usize>>,
    /// Optional test id, also propagated to headings, code blocks and link adornments.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's words of a Markdown's tables.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MarkdownTableLabels {
    /// The full screen dialog's title: "Table".
    #[prop(default = MarkdownTableLabels::default().table)]
    pub table: SharedString,
    /// Its size: "3 rows · 2 columns".
    #[prop(default = MarkdownTableLabels::default().size)]
    pub size: crate::func::Func<dyn Fn(f64, f64) -> SharedString>,
    /// Its copy button: "Copy table".
    #[prop(default = MarkdownTableLabels::default().copy)]
    pub copy: SharedString,
    /// Copied: "Copied".
    #[prop(default = MarkdownTableLabels::default().copied)]
    pub copied: SharedString,
    /// The copy refused: "Could not copy".
    #[prop(default = MarkdownTableLabels::default().copy_failed)]
    pub copy_failed: SharedString,
    /// Its full screen button: "Full screen".
    #[prop(default = MarkdownTableLabels::default().full_screen)]
    pub full_screen: SharedString,
    /// The dialog's close button: "Close".
    #[prop(default = MarkdownTableLabels::default().close)]
    pub close: SharedString,
}

impl Default for MarkdownTableLabels {
    fn default() -> Self {
        Self {
            table: "Table".into(),
            size: crate::func::Func(std::rc::Rc::new(|rows: f64, columns: f64| {
                SharedString::from(format!(
                    "{rows} {} · {columns} {}",
                    if rows == 1.0 { "row" } else { "rows" },
                    if columns == 1.0 { "column" } else { "columns" }
                ))
            })
                as std::rc::Rc<dyn Fn(f64, f64) -> SharedString>),
            copy: "Copy table".into(),
            copied: "Copied".into(),
            copy_failed: "Could not copy".into(),
            full_screen: "Full screen".into(),
            close: "Close".into(),
        }
    }
}

/// The events of a [`Markdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkdownEvent {
    /// A fenced block is to open whole: its code, its language and its
    /// title (the fence's `title="..."`).
    #[args(code, language, title)]
    OpenCode(SharedString, SharedString, Option<SharedString>),
    /// A native link was pressed.
    #[args(event)]
    LinkPress(TextViewLinkPressEvent),
    /// Measured headings updated (when `observe_headings` is true).
    #[args(headings)]
    Headings(Vec<MarkdownHeading>),
    /// A finished `mermaid` fence is to be drawn (with `draws_diagrams`):
    /// answer `id` by `diagram_drawn` or `diagram_failed` (agentui's
    /// `renderDiagram(code, theme)` resolving or rejecting). A request no
    /// longer shown (its code or the appearance changed) ignores its
    /// answer.
    #[args(id, code, theme)]
    DrawDiagram(f64, SharedString, MarkdownDiagramTheme),
}

/// Imperative handle exposed on [`Markdown`]'s ref.
pub struct MarkdownApi {
    current: Rc<RefCell<Vec<MarkdownHeading>>>,
    anchors: Rc<RefCell<HashMap<SharedString, HeadingAnchor>>>,
    trigger_measure: Rc<dyn Fn()>,
    diagrams: Diagrams,
}

#[methods]
impl MarkdownApi {
    /// Answers `DrawDiagram` `id` with its drawing: shown, if it is an SVG
    /// of a size; else, as a failure, the source and why.
    pub fn diagram_drawn(&self, id: f64, drawing: MarkdownDiagramDrawing) {
        let valid = drawing.svg.trim_start().starts_with("<svg")
            && drawing.width.is_finite()
            && drawing.height.is_finite()
            && drawing.width > 0.0
            && drawing.height > 0.0;
        self.diagrams.answer(
            id,
            if valid {
                DiagramState::Drawn(drawing)
            } else {
                DiagramState::Failed
            },
        );
    }

    /// Answers `DrawDiagram` `id`: it could not be drawn.
    pub fn diagram_failed(&self, id: f64) {
        self.diagrams.answer(id, DiagramState::Failed);
    }

    /// Returns the most recently measured headings.
    pub fn headings(&self) -> Vec<MarkdownHeading> {
        self.current.borrow().clone()
    }

    /// Scrolls the heading with `id` to the start of its scroller and focuses it.
    pub fn scroll_to_heading(&self, id: SharedString) -> bool {
        let anchor = self.anchors.borrow().get(&id).cloned();
        let Some(anchor) = anchor else {
            return false;
        };
        let mut options = RevealOptions::default();
        options.vertical = ScrollAlignment::Start;
        options.animated = false;
        anchor.element.reveal(options);
        anchor.element.focus();
        true
    }

    /// Triggers an asynchronous measurement of all headings (emits `Headings`).
    pub fn measure_headings(&self) {
        (self.trigger_measure)();
    }
}

#[derive(Clone)]
struct HeadingAnchor {
    heading: MarkdownHeading,
    element: ElementRef,
}

/// agentui's `tableRow`: a line that starts with a pipe (in a quote too).
fn is_table_row(line: &str) -> bool {
    let mut rest = line.trim_start_matches([' ', '\t']);
    while let Some(r) = rest.strip_prefix('>') {
        rest = r.trim_start_matches([' ', '\t']);
    }
    rest.starts_with('|')
}

/// agentui's `inCode`: whether the text's end is inside fenced code, where
/// pipes are code.
fn in_code(markdown: &str) -> bool {
    let mut open: Option<(char, usize)> = None;
    for line in markdown.split('\n') {
        let mut rest = line.trim_start_matches([' ', '\t']);
        while let Some(r) = rest.strip_prefix('>') {
            rest = r.trim_start_matches([' ', '\t']);
        }
        let Some(c) = rest.chars().next().filter(|c| *c == '`' || *c == '~') else {
            continue;
        };
        let n = rest.chars().take_while(|x| *x == c).count();
        if n < 3 {
            continue;
        }
        match open {
            None => open = Some((c, n)),
            Some((o, m)) if o == c && n >= m => open = None,
            Some(_) => {}
        }
    }
    open.is_some()
}

/// agentui's `wholeTableRows`: a streamed reply without its table's last
/// row while that row is still coming, nor a heading row whose rule is not
/// here yet; as it is inside fenced code.
fn whole_table_rows(markdown: &str) -> &str {
    let mut text = markdown;
    let end = text.rfind('\n');
    if is_table_row(&text[end.map_or(0, |e| e + 1)..]) {
        text = &text[..end.map_or(0, |e| e + 1)];
    }
    if text.ends_with('\n') {
        // The last whole line, a heading row alone: its rule not here yet.
        let start = text[..text.len() - 1].rfind('\n');
        let line = &text[start.map_or(0, |s| s + 1)..text.len() - 1];
        let before = match start {
            None => "",
            Some(s) => {
                let from = text[..s].rfind('\n').map_or(0, |b| b + 1);
                &text[from..s]
            }
        };
        if is_table_row(line) && !is_table_row(before) {
            text = &text[..start.map_or(0, |s| s + 1)];
        }
    }
    if text.len() == markdown.len() || in_code(text) {
        markdown
    } else {
        text
    }
}

/// While streaming with math enabled, an unclosed trailing `$$` block is shown as
/// monospace source (` ```text `) until its closing `$$` arrives.
fn unfinished_math(source: &str) -> Option<String> {
    let mut fence: Option<(char, usize)> = None;
    let mut math_line: Option<usize> = None;
    let lines: Vec<&str> = source.split('\n').collect();
    for (i, line) in lines.iter().enumerate() {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent <= 3 {
            let rest = &line[indent..];
            if let Some(c) = rest.chars().next().filter(|c| *c == '`' || *c == '~') {
                let run = rest.chars().take_while(|x| *x == c).count();
                if run >= 3 {
                    match fence {
                        None => fence = Some((c, run)),
                        Some((fc, fr)) if fc == c && run >= fr => fence = None,
                        _ => {}
                    }
                    continue;
                }
            }
        }
        if fence.is_none() && line.trim() == "$$" {
            math_line = if math_line.is_none() { Some(i) } else { None };
        }
    }
    let idx = math_line?;
    let mut out = lines;
    out[idx] = "```text";
    Some(out.join("\n"))
}

/// Fast O(n) check for whether `text` contains any unbroken non-whitespace run
/// longer than `LONG_RUN` (1024) characters.
fn has_long_run(text: &str) -> bool {
    if text.len() <= LONG_RUN {
        return false;
    }
    let mut run = 0usize;
    for ch in text.chars() {
        if ch.is_whitespace() {
            run = 0;
        } else {
            run += 1;
            if run > LONG_RUN {
                return true;
            }
        }
    }
    false
}

/// Byte ranges containing more than `LONG_RUN` consecutive non-whitespace characters.
fn long_run_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    if text.len() <= LONG_RUN {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut count = 0usize;
    for (i, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(s) = start.take()
                && count > LONG_RUN
            {
                out.push(s..i);
            }
            count = 0;
        } else {
            if start.is_none() {
                start = Some(i);
            }
            count += 1;
        }
    }
    if let Some(s) = start
        && count > LONG_RUN
    {
        out.push(s..text.len());
    }
    out
}

/// GitHub/agentui heading slug: lowercase runs of letters/digits joined by `-`.
fn heading_slug(plain: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in plain.trim().chars() {
        if ch.is_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else {
            dash = true;
        }
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

/// Parses a URL scheme (`^[a-zA-Z][a-zA-Z0-9+.-]*:`).
fn url_scheme(url: &str) -> Option<String> {
    let colon = url.find(':')?;
    let head = &url[..colon];
    let mut chars = head.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')) {
        Some(head.to_ascii_lowercase())
    } else {
        None
    }
}

/// Extracts hostname from an http/https URL (without `www.`).
fn url_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host_port = authority.rsplit('@').next()?;
    let host = host_port.split(':').next()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    (!host.is_empty()).then(|| host.to_string())
}

/// Finds the first http/https link's host inside a document's blocks.
fn first_host_in_blocks(blocks: &[Block]) -> Option<String> {
    fn in_inlines(inlines: &[Inline]) -> Option<String> {
        for inline in inlines {
            match inline {
                Inline::Link { url, content, .. } => {
                    if let Some(h) = url_host(url) {
                        return Some(h);
                    }
                    if let Some(h) = in_inlines(content) {
                        return Some(h);
                    }
                }
                Inline::Strong { content }
                | Inline::Emphasis { content }
                | Inline::Strikethrough { content }
                | Inline::Underline { content }
                | Inline::Highlight { content, .. }
                | Inline::TextStyle { content, .. }
                | Inline::Superscript { content }
                | Inline::Small { content }
                | Inline::Subscript { content } => {
                    if let Some(h) = in_inlines(content) {
                        return Some(h);
                    }
                }
                Inline::Custom(c) => {
                    if let Some(h) = in_inlines(&c.content) {
                        return Some(h);
                    }
                }
                _ => {}
            }
        }
        None
    }
    for block in blocks {
        match block {
            Block::Paragraph { content } | Block::Heading { content, .. } => {
                if let Some(h) = in_inlines(content) {
                    return Some(h);
                }
            }
            Block::Blockquote { children, .. } => {
                if let Some(h) = first_host_in_blocks(children) {
                    return Some(h);
                }
            }
            Block::List { items, .. } => {
                for item in items {
                    if let Some(h) = first_host_in_blocks(&item.children) {
                        return Some(h);
                    }
                }
            }
            Block::Details {
                summary, children, ..
            } => {
                if let Some(h) = in_inlines(summary).or_else(|| first_host_in_blocks(children)) {
                    return Some(h);
                }
            }
            Block::Custom(c) => {
                if let Some(h) =
                    in_inlines(&c.content).or_else(|| first_host_in_blocks(&c.children))
                {
                    return Some(h);
                }
            }
            _ => {}
        }
    }
    None
}

/// Converts a UTF-16 code unit offset into a byte index in `s`.
fn utf16_to_byte(s: &str, utf16: usize) -> usize {
    let mut units = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        if units >= utf16 {
            return byte_idx;
        }
        units += ch.len_utf16();
    }
    s.len()
}

/// Result of mapping a source find match onto a Markdown document's code block.
#[derive(Debug, Clone, PartialEq)]
struct FoundCode {
    document: Document,
    id: SharedString,
    line: Option<usize>,
    term: SharedString,
}

const FIND_TARGET_ID: &str = "markdown-find-target";

/// Maps a source UTF-16 range (`match_range`) to the matching fenced code block
/// in `document`, tagging it with `FIND_TARGET_ID` and computing its 0-based line.
fn reveal_markdown_code(
    mut document: Document,
    source: &str,
    match_range: MarkdownMatch,
) -> FoundCode {
    let m_start = utf16_to_byte(source, match_range.start);
    let m_end = utf16_to_byte(source, match_range.end).max(m_start);
    let term = SharedString::from(source[m_start..m_end].to_string());

    // Scan fenced code blocks in `source` (matching `src/internal/markdown-find.ts`).
    struct Fence {
        code: String,
        start: usize,
        end: usize,
    }
    let mut fences = Vec::new();
    let lines: Vec<(usize, &str)> = {
        let mut out = Vec::new();
        let mut at = 0;
        for piece in source.split_inclusive('\n') {
            out.push((at, piece));
            at += piece.len();
        }
        if source.is_empty() || source.ends_with('\n') {
            out.push((source.len(), ""));
        }
        out
    };
    let mut i = 0;
    while i < lines.len() {
        let (line_idx, raw) = lines[i];
        let trimmed_nl = raw.trim_end_matches(['\n', '\r']);
        let indent = trimmed_nl.len() - trimmed_nl.trim_start_matches(' ').len();
        if indent <= 3 {
            let rest = &trimmed_nl[indent..];
            if let Some(c) = rest.chars().next().filter(|c| *c == '`' || *c == '~') {
                let run = rest.chars().take_while(|x| *x == c).count();
                let info = &rest[run..];
                if run >= 3 && !(c == '`' && info.contains('`')) {
                    let start = line_idx + raw.len();
                    let mut end = source.len();
                    i += 1;
                    while i < lines.len() {
                        let (c_idx, c_raw) = lines[i];
                        let c_body = c_raw.trim_end_matches(['\n', '\r']);
                        let c_indent = c_body.len() - c_body.trim_start_matches(' ').len();
                        if c_indent <= 3 {
                            let c_rest = &c_body[c_indent..];
                            let c_run = c_rest.chars().take_while(|x| *x == c).count();
                            if c_run >= run && c_rest[c_run..].trim().is_empty() {
                                end = c_idx;
                                break;
                            }
                        }
                        i += 1;
                    }
                    let slice = source.get(start..end).unwrap_or("");
                    let normalized = slice.replace("\r\n", "\n");
                    let code = normalized
                        .strip_suffix('\n')
                        .unwrap_or(&normalized)
                        .to_string();
                    fences.push(Fence { code, start, end });
                }
            }
        }
        i += 1;
    }

    let mut cursor = 0usize;
    let mut found_line: Option<usize> = None;
    fn visit(
        blocks: &mut [Block],
        fences: &[Fence],
        cursor: &mut usize,
        found_line: &mut Option<usize>,
        source: &str,
        m_start: usize,
        m_end: usize,
    ) {
        for block in blocks.iter_mut() {
            match block {
                Block::CodeBlock(cb) => {
                    let cb_code = cb.code.strip_suffix('\n').unwrap_or(&cb.code);
                    if let Some(rel) = fences[*cursor..]
                        .iter()
                        .position(|f| f.code == cb_code || f.code == cb.code)
                    {
                        let idx = *cursor + rel;
                        *cursor = idx + 1;
                        let fence = &fences[idx];
                        if m_start >= fence.start && m_end <= fence.end {
                            *found_line = Some(source[fence.start..m_start].matches('\n').count());
                            cb.id = Some(FIND_TARGET_ID.to_string());
                        }
                    }
                }
                Block::List { items, .. } => {
                    for item in items {
                        visit(
                            &mut item.children,
                            fences,
                            cursor,
                            found_line,
                            source,
                            m_start,
                            m_end,
                        );
                    }
                }
                Block::Blockquote { children, .. } | Block::Details { children, .. } => {
                    visit(children, fences, cursor, found_line, source, m_start, m_end);
                }
                _ => {}
            }
        }
    }
    visit(
        &mut document.blocks,
        &fences,
        &mut cursor,
        &mut found_line,
        source,
        m_start,
        m_end,
    );
    FoundCode {
        document,
        id: SharedString::from(FIND_TARGET_ID),
        line: found_line,
        term,
    }
}

/// Link transform configuration for [`prepare_document`].
struct LinkConfig {
    protocols: Vec<String>,
    render: bool,
    icon: bool,
    is_chip: Option<crate::func::Func<dyn Fn(SharedString) -> bool>>,
    chip_urls: Option<Vec<SharedString>>,
}

impl LinkConfig {
    fn has_chip_filter(&self) -> bool {
        self.is_chip.is_some() || self.chip_urls.is_some()
    }

    fn matches_chip(&self, url: &str) -> bool {
        if let Some(f) = &self.is_chip {
            return (f)(SharedString::from(url.to_string()));
        }
        if let Some(urls) = &self.chip_urls {
            return urls.iter().any(|u| u.as_ref() == url);
        }
        false
    }
}

/// Rewrites a parsed [`Document`] to add heading custom nodes (with slugs and
/// spacing), citations & source cards, display math wrappers, long-run folding,
/// and link protocol filtering / chip / icon adornments.
fn prepare_document(mut document: Document, link_cfg: Option<&LinkConfig>) -> Document {
    let mut heading_counts: HashMap<String, usize> = HashMap::new();
    let mut next_heading_id = |content: &[Inline]| -> String {
        let plain = Block::paragraph(content.to_vec()).plain_text();
        let slug = heading_slug(&plain);
        let n = heading_counts.entry(slug.clone()).or_insert(0);
        *n += 1;
        if *n == 1 { slug } else { format!("{slug}-{n}") }
    };

    fn transform_inlines(
        nodes: Vec<Inline>,
        in_link: bool,
        link_cfg: Option<&LinkConfig>,
    ) -> Vec<Inline> {
        let mut out = Vec::with_capacity(nodes.len());
        let mut consumed = 0usize;
        let len = nodes.len();
        let mut iter = nodes.into_iter().enumerate().peekable();
        while let Some((idx, mut node)) = iter.next() {
            if consumed > 0 {
                if let Inline::Text { ref mut text } = node
                    && consumed <= text.len()
                    && text.is_char_boundary(consumed)
                {
                    *text = text[consumed..].to_string();
                }
                consumed = 0;
            }
            match node {
                Inline::FootnoteReference { label, index } => {
                    let mut c = CustomNode::new("citation");
                    c.attributes.insert("label".into(), label);
                    c.attributes.insert("index".into(), index.to_string());
                    c.content = vec![Inline::text(index.to_string())];
                    out.push(Inline::Custom(c));
                }
                Inline::Text { text } => {
                    let ranges = long_run_ranges(&text);
                    if ranges.is_empty() {
                        if !text.is_empty() {
                            out.push(Inline::Text { text });
                        }
                    } else {
                        let mut at = 0;
                        for r in ranges {
                            if r.start > at {
                                out.push(Inline::text(&text[at..r.start]));
                            }
                            let run = &text[r.clone()];
                            if in_link {
                                let head: String = run.chars().take(RUN_HEAD).collect();
                                out.push(Inline::text(format!("{head}…")));
                            } else {
                                let mut c = CustomNode::new("long-run");
                                c.attributes.insert("text".into(), run.to_string());
                                c.attributes.insert("code".into(), "false".into());
                                out.push(Inline::Custom(c));
                            }
                            at = r.end;
                        }
                        if at < text.len() {
                            out.push(Inline::text(&text[at..]));
                        }
                    }
                }
                Inline::Code { code } => {
                    let ranges = long_run_ranges(&code);
                    if ranges.is_empty() {
                        out.push(Inline::Code { code });
                    } else {
                        let mut at = 0;
                        for r in ranges {
                            if r.start > at {
                                out.push(Inline::Code {
                                    code: code[at..r.start].to_string(),
                                });
                            }
                            let run = &code[r.clone()];
                            if in_link {
                                let head: String = run.chars().take(RUN_HEAD).collect();
                                out.push(Inline::Code {
                                    code: format!("{head}…"),
                                });
                            } else {
                                let mut c = CustomNode::new("long-run");
                                c.attributes.insert("text".into(), run.to_string());
                                c.attributes.insert("code".into(), "true".into());
                                out.push(Inline::Custom(c));
                            }
                            at = r.end;
                        }
                        if at < code.len() {
                            out.push(Inline::Code {
                                code: code[at..].to_string(),
                            });
                        }
                    }
                }
                Inline::Link {
                    url,
                    title,
                    content,
                } => {
                    let content = transform_inlines(content, true, link_cfg);
                    if let Some(cfg) = link_cfg {
                        if let Some(scheme) = url_scheme(&url) {
                            let banned =
                                matches!(scheme.as_str(), "javascript" | "data" | "vbscript");
                            let allowed =
                                matches!(scheme.as_str(), "http" | "https" | "mailto" | "tel")
                                    || cfg.protocols.iter().any(|p| p == &scheme);
                            if banned || !allowed {
                                out.extend(content);
                                out.push(Inline::text(" [blocked]"));
                                continue;
                            }
                        }
                        let is_chip = cfg.matches_chip(&url);
                        if cfg.render && (!cfg.has_chip_filter() || is_chip) {
                            let punctuation = if is_chip && idx + 1 < len {
                                if let Some((_, Inline::Text { text: next_text })) = iter.peek() {
                                    let p: String = next_text
                                        .chars()
                                        .take_while(|c| {
                                            matches!(c, '.' | ',' | ';' | ':' | '!' | '?')
                                        })
                                        .collect();
                                    consumed = p.len();
                                    p
                                } else {
                                    String::new()
                                }
                            } else {
                                String::new()
                            };
                            let mut c = CustomNode::new("app-link");
                            c.attributes.insert("url".into(), url);
                            c.attributes.insert("punctuation".into(), punctuation);
                            c.content = content;
                            out.push(Inline::Custom(c));
                            continue;
                        }
                        if cfg.icon {
                            let mut icon = CustomNode::new("link-icon");
                            icon.attributes.insert("url".into(), url.clone());
                            out.push(Inline::Custom(icon));
                        }
                    }
                    out.push(Inline::Link {
                        url,
                        title,
                        content,
                    });
                }
                Inline::Strong { content } => out.push(Inline::Strong {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Emphasis { content } => out.push(Inline::Emphasis {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Strikethrough { content } => out.push(Inline::Strikethrough {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Underline { content } => out.push(Inline::Underline {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Highlight { content, color } => out.push(Inline::Highlight {
                    content: transform_inlines(content, in_link, link_cfg),
                    color,
                }),
                Inline::TextStyle { content, color } => out.push(Inline::TextStyle {
                    content: transform_inlines(content, in_link, link_cfg),
                    color,
                }),
                Inline::Superscript { content } => out.push(Inline::Superscript {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Small { content } => out.push(Inline::Small {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                Inline::Subscript { content } => out.push(Inline::Subscript {
                    content: transform_inlines(content, in_link, link_cfg),
                }),
                other => out.push(other),
            }
        }
        out
    }

    fn transform_blocks(
        blocks: Vec<Block>,
        next_heading_id: &mut dyn FnMut(&[Inline]) -> String,
        link_cfg: Option<&LinkConfig>,
    ) -> Vec<Block> {
        let mut out = Vec::with_capacity(blocks.len());
        let mut prev_kind: Option<&'static str> = None;
        for block in blocks {
            let this_kind = match &block {
                Block::Heading { .. } => "heading",
                Block::Rule => "rule",
                Block::Custom(c) if c.name == "heading" => "heading",
                _ => "other",
            };
            match block {
                Block::Math { tex } => {
                    let mut c = CustomNode::new("display-math");
                    c.attributes.insert("tex".into(), tex);
                    out.push(Block::Custom(c));
                }
                Block::Heading { level, content, .. } => {
                    let spacing = match prev_kind {
                        None => "first",
                        Some("heading") => "heading",
                        Some("rule") => "rule",
                        Some(_) => "normal",
                    };
                    let content = transform_inlines(content, false, link_cfg);
                    let id = next_heading_id(&content);
                    let mut c = CustomNode::new("heading");
                    c.attributes.insert("id".into(), id);
                    c.attributes
                        .insert("level".into(), level.clamp(1, 6).to_string());
                    c.attributes.insert("spacing".into(), spacing.into());
                    c.content = content;
                    out.push(Block::Custom(c));
                }
                Block::List {
                    ordered,
                    start,
                    loose,
                    items,
                } => {
                    let items = items
                        .into_iter()
                        .map(|mut item| {
                            item.children =
                                transform_blocks(item.children, next_heading_id, link_cfg);
                            item
                        })
                        .collect();
                    out.push(Block::List {
                        ordered,
                        start,
                        loose,
                        items,
                    });
                }
                Block::Blockquote { children, alert } => {
                    let children = transform_blocks(children, next_heading_id, link_cfg);
                    out.push(Block::Blockquote { children, alert });
                }
                Block::Details {
                    open,
                    summary,
                    children,
                } => {
                    let summary = transform_inlines(summary, false, link_cfg);
                    let children = transform_blocks(children, next_heading_id, link_cfg);
                    out.push(Block::Details {
                        open,
                        summary,
                        children,
                    });
                }
                Block::Paragraph { content } => {
                    let inlines = transform_inlines(content, false, link_cfg);
                    let mut buf: Vec<Inline> = Vec::new();
                    for node in inlines {
                        if let Inline::Custom(ref c) = node
                            && c.name == "long-run"
                        {
                            if !buf.is_empty() {
                                out.push(Block::Paragraph {
                                    content: std::mem::take(&mut buf),
                                });
                            }
                            out.push(Block::Custom(c.clone()));
                        } else {
                            buf.push(node);
                        }
                    }
                    if !buf.is_empty() {
                        out.push(Block::Paragraph { content: buf });
                    }
                }
                Block::Table(mut t) => {
                    for cell in &mut t.head {
                        cell.content =
                            transform_inlines(std::mem::take(&mut cell.content), false, link_cfg);
                    }
                    for row in &mut t.rows {
                        for cell in row {
                            cell.content = transform_inlines(
                                std::mem::take(&mut cell.content),
                                false,
                                link_cfg,
                            );
                        }
                    }
                    out.push(Block::Table(t));
                }
                other => out.push(other),
            }
            prev_kind = Some(this_kind);
        }
        out
    }

    document.blocks = transform_blocks(document.blocks, &mut next_heading_id, link_cfg);
    for note in &mut document.footnotes {
        let already = note
            .children
            .first()
            .is_some_and(|b| matches!(b, Block::Custom(c) if c.name == "source-card"));
        if already {
            continue;
        }
        let mut c = CustomNode::new("source-card");
        c.attributes.insert("label".into(), note.label.clone());
        c.children = std::mem::take(&mut note.children);
        note.children = vec![Block::Custom(c)];
    }
    document
}

/// agentui's `tableCells`: each row's cells as text (the header's first),
/// spaces folded, and each column's alignment.
fn table_cells(table: &Table) -> (Vec<Vec<String>>, Vec<ColumnAlign>) {
    let text = |cell: &nsh_base::text_view::TableCell| {
        let t: String = cell.content.iter().map(|i| i.plain_text()).collect();
        t.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let head = (!table.head.is_empty()).then_some(&table.head);
    let rows = head
        .into_iter()
        .chain(&table.rows)
        .map(|row| row.iter().map(text).collect())
        .collect();
    (rows, table.align.clone())
}

/// agentui's `cellsToMarkdown`: the table as Markdown, its first row the
/// header, pipes in cells escaped.
fn cells_to_markdown(rows: &[Vec<String>], align: &[ColumnAlign]) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let line = |row: &[String]| {
        let cells: Vec<String> = (0..columns)
            .map(|at| row.get(at).map_or("", String::as_str).replace('|', "\\|"))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let rule: Vec<&str> = (0..columns)
        .map(|at| match align.get(at) {
            Some(ColumnAlign::Center) => ":---:",
            Some(ColumnAlign::Right) => "---:",
            Some(ColumnAlign::Left) => ":---",
            _ => "---",
        })
        .collect();
    let empty = Vec::new();
    let (head, body) = rows.split_first().unwrap_or((&empty, &[]));
    let mut out = vec![line(head), format!("| {} |", rule.join(" | "))];
    out.extend(body.iter().map(|r| line(r)));
    out.join("\n")
}

/// agentui's `cellsToHtml`: the table as HTML, its first row the heading
/// (a spreadsheet's paste).
fn cells_to_html(rows: &[Vec<String>]) -> String {
    let escape = |t: &str| {
        t.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let row = |cells: &[String], tag: &str| {
        let cells: String = cells
            .iter()
            .map(|c| format!("<{tag}>{}</{tag}>", escape(c)))
            .collect();
        format!("<tr>{cells}</tr>")
    };
    let empty = Vec::new();
    let (head, body) = rows.split_first().unwrap_or((&empty, &[]));
    let body: String = body.iter().map(|r| row(r, "td")).collect();
    format!(
        "<table><thead>{}</thead><tbody>{body}</tbody></table>",
        row(head, "th")
    )
}

/// agentui's `Table`'s header: over the table, its size (screen readers
/// say a table's size themselves), its copy (Markdown, and HTML for apps
/// that paste formatting) and full screen: a dialog of the table alone,
/// its heading row held at the top as its body scrolls.
fn markdown_table_header(table: &Table, labels: Prop<MarkdownTableLabels>) -> AnyElement {
    let (rows, align) = table_cells(table);
    let col_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let row_count = rows.len().saturating_sub(1);
    let size = computed({
        let (r, c) = (row_count as f64, col_count as f64);
        move || (labels.get().size)(r, c)
    });
    let markdown = SharedString::from(cells_to_markdown(&rows, &align));
    let html = SharedString::from(cells_to_html(&rows));
    let head_cells: Vec<SharedString> = rows
        .first()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(SharedString::from)
        .collect();
    let body_rows: Vec<Vec<SharedString>> = rows
        .iter()
        .skip(1)
        .map(|r| r.iter().cloned().map(SharedString::from).collect())
        .collect();
    let copy = {
        let (markdown, html) = (markdown.clone(), html.clone());
        move |id: &'static str| {
            let (markdown, html) = (markdown.clone(), html.clone());
            super::copy_button::copy_button()
                .test_id(Some(SharedString::from(id)))
                .value(move || markdown.clone())
                .html(move || Some(html.clone()))
                .labels(move || {
                    let l = labels.get();
                    super::copy_button::CopyButtonLabels {
                        copy: l.copy,
                        copied: l.copied,
                        failed: l.copy_failed,
                    }
                })
                .app_class(Some(SharedString::from("text-muted-foreground")))
        }
    };
    let full = signal(false);
    let opener = element_ref();
    let scroller = element_ref();
    let full_table = {
        let align = align.clone();
        move || {
            let head = table_header().child(
                table_row()
                    .test_id("table-full-heading")
                    .style_with(|s| s.bg(color::popover()))
                    .children(head_cells.iter().enumerate().map(|(c, cell)| {
                        let al = align.get(c).copied();
                        let cell = cell.clone();
                        table_head()
                            .style_with(move |s| {
                                let s = s
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(number::leading_xs())))
                                    .text_color(color::muted_foreground());
                                match al {
                                    Some(ColumnAlign::Right) => s.text_right(),
                                    Some(ColumnAlign::Center) => s.text_center(),
                                    _ => s,
                                }
                            })
                            .child(text(cell))
                            .into_element()
                    })),
            );
            let body = table_body().children(body_rows.iter().enumerate().map(|(r_idx, row)| {
                let row_id = format!("table-full-row-{r_idx}");
                table_row()
                    .test_id(&row_id)
                    .children((0..col_count).map(|c| {
                        let al = align.get(c).copied();
                        let val = row.get(c).cloned().unwrap_or_default();
                        table_cell()
                            .style_with(move |s| {
                                let s = s
                                    .text_size(px(number::text_sm()))
                                    .line_height(LineHeight::Points(px(number::leading_sm())))
                                    .tabular_nums();
                                match al {
                                    Some(ColumnAlign::Right) => s.text_right(),
                                    Some(ColumnAlign::Center) => s.text_center(),
                                    _ => s,
                                }
                            })
                            .child(text(val))
                            .into_element()
                    }))
                    .into_element()
            }));
            scroll()
                .test_id("markdown-table-dialog-content")
                .horizontal()
                .mx(px(-8.0))
                .min_h_0()
                .flex_1()
                .child(
                    nsh_base::table()
                        .h_full()
                        .min_w(relative(1.0))
                        .style_with(|s| {
                            s.text_size(px(number::text_sm()))
                                .line_height(LineHeight::Points(px(number::leading_sm())))
                                .tabular_nums()
                        })
                        .child(head)
                        .child(
                            scroll()
                                .test_id("table-full-content")
                                .role(AccessibilityRole::Region)
                                .optional_label(move || Some(size.get()))
                                .element_ref(&scroller)
                                .focusable(true)
                                .min_h_0()
                                .flex_1()
                                .px_2()
                                .outline_none()
                                .child(body),
                        ),
                )
        }
    };
    view()
        .test_id("markdown-table-header")
        .flex_row()
        .items_center()
        .gap_0p5()
        .me(px(-8.0))
        .child(
            text(move || size.get())
                .accessible(false)
                .min_w_0()
                .flex_1()
                .app_class(Some(SharedString::from(
                    "truncate text-(length:--text-xs) leading-(--leading-xs) text-muted-foreground tabular-nums",
                ))),
        )
        .child(copy("markdown-table-copy"))
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .accessibility_label(move || Some(labels.get().full_screen))
                .element_ref(&opener)
                .on_press(move || {
                    opener.focus();
                    full.set(true);
                })
                .tooltip(
                    crate::ui::tooltip::tooltip().child(text(move || labels.get().full_screen)),
                )
                .app_class(Some(SharedString::from("text-muted-foreground")))
                .child(glyph_stroked(|| IconName::ArrowExpand01, None, "2").size(px(16.0))),
        )
        .child(
            crate::ui::dialog::dialog()
                .open(move || Some(full.get()))
                .on_open_change(move |v: &bool| {
                    full.set(*v);
                    if !*v {
                        opener.focus();
                    }
                })
                .on_open(move || scroller.focus())
                .close_label(move || labels.get().close)
                .size(crate::ui::dialog::DialogSize::Full)
                .class(|| Some(SharedString::from("gap-3 sm:max-h-240 sm:max-w-6xl")))
                .child(
                    crate::ui::dialog::dialog_header()
                        .child(
                            crate::ui::dialog::dialog_title()
                                .text(move || Some(labels.get().table)),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_0p5()
                                .child(
                                    crate::ui::dialog::dialog_description()
                                        .min_w_0()
                                        .flex_1()
                                        .text(move || Some(size.get())),
                                )
                                .child(copy("markdown-table-dialog-copy")),
                        ),
                )
                .child(full_table()),
        )
        .into_element()
}

/// A fence's `title="..."` (or `'...'`) in the rest of its info string.
fn fence_title(meta: &str) -> Option<SharedString> {
    let mut rest = meta;
    while let Some(at) = rest.find("title=") {
        let before = &rest[..at];
        let after = &rest[at + 6..];
        if before.is_empty() || before.ends_with(char::is_whitespace) {
            let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'');
            if let Some(q) = quote
                && let Some(end) = after[1..].find(q)
                && end > 0
            {
                return Some(after[1..1 + end].to_string().into());
            }
        }
        rest = after;
    }
    None
}

/// The width the longest line of `code` takes unwrapped, in its 12-point
/// monospaced face (a wide character two advances).
fn longest_line(code: &str) -> f32 {
    code.lines()
        .map(|l| {
            l.chars()
                .map(|c| if c as u32 >= 0x1100 { 2.0 } else { 1.0 })
                .sum::<f32>()
        })
        .fold(0.0, f32::max)
        * 7.2
}

/// What a code block's wrap toggle and open button need.
#[derive(Clone, Copy)]
struct CodeActions {
    openable: Prop<bool>,
    wrap_label: Prop<SharedString>,
    open_label: Prop<SharedString>,
    cx: Scope<MarkdownEvent>,
}

/// The heading sizes of agentui's `heading(Tag, size)`, by level.
/// Counts case-insensitive matches of `query` across the rendered text nodes
/// of `source` (matching [`apply_find_marks`]).
pub(crate) fn count_markdown_find_matches(source: &str, query: &str) -> usize {
    let q = query.trim();
    if q.is_empty() {
        return 0;
    }
    let doc = Parser::new()
        .options(MarkdownOptions {
            math: true,
            html: false,
            alerts: false,
            images: false,
            streaming: false,
            ..Default::default()
        })
        .markdown(source);
    let mut count = 0usize;
    fn in_inlines(nodes: &[Inline], q: &str, count: &mut usize) {
        for node in nodes {
            match node {
                Inline::Text { text } => {
                    *count += crate::components::conversation_find::text_matches(text, q).len();
                }
                Inline::Code { code } => {
                    *count += crate::components::conversation_find::text_matches(code, q).len();
                }
                Inline::Strong { content }
                | Inline::Emphasis { content }
                | Inline::Strikethrough { content }
                | Inline::Underline { content }
                | Inline::Highlight { content, .. }
                | Inline::TextStyle { content, .. }
                | Inline::Superscript { content }
                | Inline::Subscript { content }
                | Inline::Small { content }
                | Inline::Link { content, .. } => in_inlines(content, q, count),
                Inline::Custom(c) => in_inlines(&c.content, q, count),
                _ => {}
            }
        }
    }
    fn in_blocks(blocks: &[Block], q: &str, count: &mut usize) {
        for block in blocks {
            match block {
                Block::Paragraph { content } | Block::Heading { content, .. } => {
                    in_inlines(content, q, count);
                }
                Block::List { items, .. } => {
                    for item in items {
                        in_blocks(&item.children, q, count);
                    }
                }
                Block::Blockquote { children, .. } => in_blocks(children, q, count),
                Block::Details {
                    summary, children, ..
                } => {
                    in_inlines(summary, q, count);
                    in_blocks(children, q, count);
                }
                Block::Table(table) => {
                    for cell in &table.head {
                        in_inlines(&cell.content, q, count);
                    }
                    for row in &table.rows {
                        for cell in row {
                            in_inlines(&cell.content, q, count);
                        }
                    }
                }
                Block::CodeBlock(cb) => {
                    *count += crate::components::conversation_find::text_matches(&cb.code, q).len();
                }
                Block::Custom(c) => {
                    in_inlines(&c.content, q, count);
                    in_blocks(&c.children, q, count);
                }
                _ => {}
            }
        }
    }
    in_blocks(&doc.blocks, q, &mut count);
    for note in &doc.footnotes {
        in_blocks(&note.children, q, &mut count);
    }
    count
}

/// Splits text runs in `document` at every match of `query`, wrapping each match
/// in an inline `"find-mark"` custom node (with `current = "true"` at `active`).
fn apply_find_marks(document: &mut Document, query: &str, active: Option<usize>) {
    let q = query.trim();
    if q.is_empty() {
        return;
    }
    let mut counter = 0usize;
    fn mark_text(text: String, q: &str, active: Option<usize>, counter: &mut usize) -> Vec<Inline> {
        let ranges = crate::components::conversation_find::text_matches(&text, q);
        if ranges.is_empty() {
            return vec![Inline::Text { text }];
        }
        let mut out = Vec::with_capacity(ranges.len() * 2 + 1);
        let mut byte_at = 0usize;
        for (u_start, u_end) in ranges {
            let b_start = utf16_to_byte(&text, u_start);
            let b_end = utf16_to_byte(&text, u_end).max(b_start);
            if b_start > byte_at {
                out.push(Inline::text(&text[byte_at..b_start]));
            }
            let idx = *counter;
            *counter += 1;
            let mut c = CustomNode::new("find-mark");
            c.attributes
                .insert("text".into(), text[b_start..b_end].to_string());
            c.attributes.insert(
                "current".into(),
                if active == Some(idx) { "true" } else { "false" }.into(),
            );
            out.push(Inline::Custom(c));
            byte_at = b_end;
        }
        if byte_at < text.len() {
            out.push(Inline::text(&text[byte_at..]));
        }
        out
    }
    fn mark_inlines(
        nodes: Vec<Inline>,
        q: &str,
        active: Option<usize>,
        counter: &mut usize,
    ) -> Vec<Inline> {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            match node {
                Inline::Text { text } => out.extend(mark_text(text, q, active, counter)),
                Inline::Code { code } => {
                    let n = crate::components::conversation_find::text_matches(&code, q).len();
                    if n == 0 {
                        out.push(Inline::Code { code });
                    } else {
                        out.extend(mark_text(code, q, active, counter));
                    }
                }
                Inline::Strong { content } => out.push(Inline::Strong {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Emphasis { content } => out.push(Inline::Emphasis {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Strikethrough { content } => out.push(Inline::Strikethrough {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Underline { content } => out.push(Inline::Underline {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Highlight { content, color } => out.push(Inline::Highlight {
                    content: mark_inlines(content, q, active, counter),
                    color,
                }),
                Inline::TextStyle { content, color } => out.push(Inline::TextStyle {
                    content: mark_inlines(content, q, active, counter),
                    color,
                }),
                Inline::Superscript { content } => out.push(Inline::Superscript {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Subscript { content } => out.push(Inline::Subscript {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Small { content } => out.push(Inline::Small {
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Link {
                    url,
                    title,
                    content,
                } => out.push(Inline::Link {
                    url,
                    title,
                    content: mark_inlines(content, q, active, counter),
                }),
                Inline::Custom(mut c) => {
                    if c.name != "citation" && c.name != "link-icon" && c.name != "find-mark" {
                        c.content = mark_inlines(c.content, q, active, counter);
                    }
                    out.push(Inline::Custom(c));
                }
                other => out.push(other),
            }
        }
        out
    }
    fn mark_blocks(blocks: &mut [Block], q: &str, active: Option<usize>, counter: &mut usize) {
        for block in blocks.iter_mut() {
            match block {
                Block::Paragraph { content } | Block::Heading { content, .. } => {
                    let prev = std::mem::take(content);
                    *content = mark_inlines(prev, q, active, counter);
                }
                Block::List { items, .. } => {
                    for item in items {
                        mark_blocks(&mut item.children, q, active, counter);
                    }
                }
                Block::Blockquote { children, .. } => {
                    mark_blocks(children, q, active, counter);
                }
                Block::Details {
                    summary, children, ..
                } => {
                    let prev = std::mem::take(summary);
                    *summary = mark_inlines(prev, q, active, counter);
                    mark_blocks(children, q, active, counter);
                }
                Block::Table(table) => {
                    for cell in &mut table.head {
                        let prev = std::mem::take(&mut cell.content);
                        cell.content = mark_inlines(prev, q, active, counter);
                    }
                    for row in &mut table.rows {
                        for cell in row {
                            let prev = std::mem::take(&mut cell.content);
                            cell.content = mark_inlines(prev, q, active, counter);
                        }
                    }
                }
                Block::CodeBlock(cb) => {
                    *counter +=
                        crate::components::conversation_find::text_matches(&cb.code, q).len();
                }
                Block::Custom(c) => {
                    let prev = std::mem::take(&mut c.content);
                    c.content = mark_inlines(prev, q, active, counter);
                    mark_blocks(&mut c.children, q, active, counter);
                }
                _ => {}
            }
        }
    }
    mark_blocks(&mut document.blocks, q, active, &mut counter);
    for note in &mut document.footnotes {
        mark_blocks(&mut note.children, q, active, &mut counter);
    }
}

fn heading_size(level: u8, size: MarkdownProseSize) -> &'static str {
    match level {
        1 => "text-(length:--text-display) leading-(--leading-display)",
        2 => "text-(length:--text-lg) leading-(--leading-lg)",
        3 => prose_class_for(size),
        _ => "text-(length:--text-base) leading-(--leading-base)",
    }
}

/// agentui's heading spacing: 12pt over it (`mt-3`), 16 after another
/// heading (`[h+&]:mt-4`), none first or after a rule (`first:mt-0`,
/// `[hr+&]:mt-0`), 4 less under it (`-mb-1`).
const SPACING: [(&str, &str); 4] = [
    ("first", "-mb-1"),
    ("normal", "mt-3 -mb-1"),
    ("heading", "mt-4 -mb-1"),
    ("rule", "-mb-1"),
];

/// What comes before the block starting at `at` of `src` (agentui's
/// spacing reads its sibling before it): `"first"` (nothing, or the
/// list item's or quote's marker on its line), `"heading"`, `"rule"` or
/// `"normal"`.
fn spacing_before(src: &str, at: usize) -> &'static str {
    let head = &src[..at.min(src.len())];
    let line_start = head.rfind('\n').map_or(0, |i| i + 1);
    // A list item's marker before it on its line: it is the item's first.
    let marker = &head[line_start..];
    if !marker.trim_start_matches([' ', '\t', '>']).is_empty() {
        return "first";
    }
    let quoted = marker.contains('>');
    let content = |l: &str| {
        l.trim_start_matches([' ', '\t', '>'])
            .trim_end()
            .to_string()
    };
    let Some(raw) = head[..line_start]
        .lines()
        .rev()
        .find(|l| !content(l).is_empty())
    else {
        return "first";
    };
    // The first block of a quote.
    if quoted && !raw.trim_start().starts_with('>') {
        return "first";
    }
    let prev = content(raw);
    let run = |c: char| prev.chars().all(|x| x == c || x == ' ') && prev.matches(c).count() >= 3;
    let atx = {
        let hashes = prev.len() - prev.trim_start_matches('#').len();
        (1..=6).contains(&hashes)
            && prev[hashes..]
                .chars()
                .next()
                .is_none_or(|c| c == ' ' || c == '\t')
    };
    if atx || (!prev.is_empty() && prev.chars().all(|c| c == '=')) {
        return "heading";
    }
    if run('*') || run('_') {
        return "rule";
    }
    if run('-') {
        // `---` under a paragraph's line underlines it (a heading); after
        // a blank line it is a rule.
        let before_blank = head[..line_start]
            .lines()
            .rev()
            .map(content)
            .skip_while(|l| l.is_empty())
            .nth(1)
            .is_none_or(|l| l.is_empty());
        return if before_blank { "rule" } else { "heading" };
    }
    "normal"
}

/// Reads Markdown headings as custom nodes `heading` (their id, level and
/// spacing as attributes), which [`Markdown`] shows as agentui's: a
/// header for screen readers with its level, which nsh-base's own
/// heading block does not give.
struct Headings {
    slugs: std::sync::Mutex<(Option<ConversionId>, HashMap<String, usize>)>,
}

impl Headings {
    fn new() -> Self {
        Self {
            slugs: std::sync::Mutex::new((None, HashMap::new())),
        }
    }
}

impl MarkdownPlugin for Headings {
    fn name(&self) -> &str {
        "agentui-headings"
    }

    fn block(&self, node: &mdast::Node, cx: &mut ParseContext<'_>) -> Option<Block> {
        let mdast::Node::Heading(h) = node else {
            return None;
        };
        let at = node.position().map_or(0, |p| p.start.offset);
        let spacing = spacing_before(cx.source(), at);
        let content = cx.inlines(&h.children);
        let plain = Block::paragraph(content.clone()).plain_text();
        let base = heading_slug(&plain);
        let id = {
            let mut guard = self.slugs.lock().unwrap();
            if guard.0 != Some(cx.conversion_id()) {
                guard.0 = Some(cx.conversion_id());
                guard.1.clear();
            }
            let n = guard.1.entry(base.clone()).or_insert(0);
            *n += 1;
            if *n == 1 { base } else { format!("{base}-{n}") }
        };
        let mut custom = CustomNode::new("heading");
        custom.attributes.insert("id".into(), id);
        custom
            .attributes
            .insert("level".into(), h.depth.clamp(1, 6).to_string());
        custom.attributes.insert("spacing".into(), spacing.into());
        custom.content = content;
        Some(Block::Custom(custom))
    }
}

/// agentui's `MarkdownHeading`: the heading's text in its level's size,
/// semibold, a header of level `level + offset` (at most 6) named by its
/// words; registers its anchor when headings are observed.
#[allow(clippy::too_many_arguments)]
fn markdown_heading(
    node: &CustomNode,
    offset: Prop<f64>,
    size: Prop<MarkdownProseSize>,
    test_id: Prop<Option<SharedString>>,
    observed: impl Fn() -> bool + Copy + 'static,
    anchors: Rc<RefCell<HashMap<SharedString, HeadingAnchor>>>,
    report: Rc<dyn Fn()>,
) -> View {
    let level: u8 = node
        .attributes
        .get("level")
        .and_then(|l| l.parse().ok())
        .unwrap_or(1);
    let spacing = node
        .attributes
        .get("spacing")
        .map_or("first", String::as_str);
    let spacing = SPACING
        .iter()
        .find(|(k, _)| *k == spacing)
        .map_or(SPACING[0].1, |(_, v)| *v);
    let doc = Document::new(vec![Block::paragraph(node.content.clone())]);
    let label = SharedString::from(doc.plain_text());
    let id = SharedString::from(
        node.attributes
            .get("id")
            .cloned()
            .unwrap_or_else(|| heading_slug(&label)),
    );
    let heading_tid = untracked(|| test_id.get()).map(|tid| format!("{tid}:heading:{id}"));
    let semantic = move || (f64::from(level) + offset.get().trunc()).clamp(1.0, 6.0) as u32;
    let el_ref = element_ref();
    if untracked(observed) {
        let anchors_reg = anchors.clone();
        let report_reg = report.clone();
        let id_reg = id.clone();
        let label_reg = label.clone();
        effect(move || {
            let lvl = semantic();
            anchors_reg.borrow_mut().insert(
                id_reg.clone(),
                HeadingAnchor {
                    heading: MarkdownHeading {
                        id: id_reg.clone(),
                        level: lvl,
                        text: label_reg.clone(),
                        layout: None,
                    },
                    element: el_ref,
                },
            );
            (report_reg)();
            let anchors_drop = anchors_reg.clone();
            let report_drop = report_reg.clone();
            let id_drop = id_reg.clone();
            cleanup(move || {
                let mut map = anchors_drop.borrow_mut();
                if map.get(&id_drop).is_some_and(|a| a.element == el_ref) {
                    map.remove(&id_drop);
                }
                drop(map);
                (report_drop)();
            });
        });
    }
    let reader_target = use_context::<ReaderHeadingTarget>();
    let has_reader_target = reader_target.is_some();
    if let Some(target) = reader_target {
        if target.0.get().is_none() {
            target.0.set(Some(el_ref));
        }
        cleanup(move || {
            if target.0.get() == Some(el_ref) {
                target.0.set(None);
            }
        });
    }
    let report_layout = report.clone();
    view()
        .element_ref(&el_ref)
        .when_some(heading_tid, |v, tid| v.test_id(&tid))
        .when(untracked(observed), move |v| {
            let r = report_layout.clone();
            v.focusable(true).on_layout(move |_: &Bounds<Points>| (r)())
        })
        .when(has_reader_target && !untracked(observed), |v| {
            v.focusable(true)
        })
        .role(AccessibilityRole::Header)
        .accessibility_level(semantic)
        .label(label)
        .app_class(Some(SharedString::from(spacing)))
        .child(
            nsh_base::text_view()
                .document(Some(doc))
                .selectable(true)
                .classes(move || TextViewClasses {
                    paragraph: Some(SharedString::from(format!(
                        "font-semibold text-foreground {}",
                        heading_size(level, size.get())
                    ))),
                    ..classes(size.get())
                }),
        )
}

/// Provided by `MessageReader` around each titled section so `markdown_heading`
/// registers its heading element for focus on outline jump.
#[derive(Clone)]
pub(crate) struct ReaderHeadingTarget(pub Rc<Cell<Option<ElementRef>>>);

/// Estimates a Markdown table's natural width in points, matching `nsh-base`'s
/// `column_floor` (`nsh-base/src/text_view/view.rs:3151-3183`) so tables wider
/// than the reading column inside a `MessageScroller` can break out symmetrically
/// up to `min(100cqw - 7rem, 72rem)`.
fn table_natural_width(table: &Table) -> f32 {
    let columns = table.columns();
    if columns == 0 {
        return 0.0;
    }
    let text_em = |line: &str| -> f32 {
        line.chars()
            .map(|c| match c as u32 {
                0x20 => 0.3,
                0x1100..=0x115f
                | 0x2e80..=0xa4cf
                | 0xac00..=0xd7a3
                | 0xf900..=0xfaff
                | 0xfe30..=0xfe4f
                | 0xff00..=0xff60
                | 0xffe0..=0xffe6
                | 0x1f300..=0x1faff
                | 0x20000..=0x3fffd => 1.0,
                _ => 0.6,
            })
            .sum()
    };
    let at = |row: &[nsh_base::text_view::TableCell], c: usize| -> Option<usize> {
        let mut col = 0;
        for (i, cell) in row.iter().enumerate() {
            let span = cell.colspan.unwrap_or(1).max(1) as usize;
            if col == c {
                return (span == 1).then_some(i);
            }
            col += span;
            if col > c {
                return None;
            }
        }
        None
    };
    let floors_rem: f32 = (0..columns)
        .map(|c| {
            let content = std::iter::once(&table.head)
                .chain(&table.rows)
                .filter_map(|row| at(row, c).map(|i| &row[i]))
                .map(|cell| {
                    let text = Block::paragraph(cell.content.clone()).plain_text();
                    text.lines().map(text_em).fold(0.0, f32::max)
                })
                .fold(0.0, f32::max);
            (content + 2.0).min((content / 2.0).clamp(10.0, 30.0))
        })
        .sum();
    floors_rem * 16.0
}

/// Wraps top-level `Block::Table` nodes in a `wide-table` custom node so
/// `Markdown` can size and center wide tables past its reading column inside a
/// `MessageScroller` without touching nested tables (e.g. inside quotes/lists).
fn wrap_wide_tables(doc: &mut Document) {
    let mut seq = 0usize;
    let blocks = std::mem::take(&mut doc.blocks);
    doc.blocks = blocks
        .into_iter()
        .map(|block| match block {
            Block::Table(table) => {
                let natural = table_natural_width(&table);
                let mut c = CustomNode::new("wide-table");
                c.attributes
                    .insert("natural".into(), format!("{natural:.1}"));
                c.attributes.insert("index".into(), seq.to_string());
                seq += 1;
                c.children = vec![Block::Table(table)];
                Block::Custom(c)
            }
            other => other,
        })
        .collect();
}

/// Display formula (`$$…$$`), scrolling horizontally only when wider than its lane.
fn markdown_formula(tex: String, label: Prop<SharedString>) -> AnyElement {
    let lane = signal(0.0f32);
    let width = signal(0.0f32);
    let overflow = move || lane.get() > 0.0 && width.get() > lane.get() + 1.0;
    let doc = Document::new(vec![Block::paragraph(vec![Inline::Math { tex }])]);
    scroll()
        .horizontal()
        .focusable(overflow)
        .role(move || {
            if overflow() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::None
            }
        })
        .optional_label(move || overflow().then(|| label.get()))
        .min_w_0()
        .max_w(relative(1.0))
        .on_layout(move |b: &Bounds<Points>| lane.set(b.size.width.0))
        .child(
            view().flex_grow(1.0).items_center().child(
                nsh_base::text_view()
                    .selectable(true)
                    .flex_shrink_0()
                    .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                    .document(Some(doc))
                    .classes(TextViewClasses {
                        math: Some(SharedString::from("text-foreground")),
                        ..Default::default()
                    }),
            ),
        )
        .into_element()
}

/// Long unbroken run (`> 1024` chars) folded to 512 chars with incremental reveal and copy.
fn markdown_long_run(
    full: SharedString,
    is_code: bool,
    labels: Prop<LongTextLabels>,
) -> AnyElement {
    let total = full.chars().count();
    let shown = signal(RUN_HEAD);
    let rest = move || total.saturating_sub(shown.get());
    let text_class = if is_code {
        "font-mono bg-muted rounded-(--radius-xs) text-(length:--text-2sm) leading-(--leading-2sm)"
    } else {
        PROSE
    };
    let preview_full = full.clone();
    let copy_full = full;
    view()
        .gap_1()
        .child(
            text(move || {
                let s = shown.get();
                if s >= total {
                    preview_full.clone()
                } else {
                    let mut out: String = preview_full.chars().take(s).collect();
                    out.push('…');
                    SharedString::from(out)
                }
            })
            .app_class(Some(SharedString::from(text_class))),
        )
        .child(when(
            move || rest() > 0,
            move || {
                let copy_full = copy_full.clone();
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        button()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .on_press(move || shown.update(|s| *s = s.saturating_add(RUN_STEP)))
                            .child(text(move || (labels.get().long_run_more)(rest() as f64))),
                    )
                    .child(
                        super::copy_button::copy_button()
                            .value(move || copy_full.clone())
                            .size(ButtonSize::IconXs)
                            .labels(move || super::copy_button::CopyButtonLabels {
                                copy: labels.get().long_run_copy,
                                ..Default::default()
                            }),
                    )
            },
        ))
        .into_element()
}

/// Footnote source row: globe icon, note body, and destination host.
fn markdown_source(
    note_label: String,
    doc: Document,
    source_label: Prop<SharedString>,
    links: Prop<TextViewLinks>,
    cx: Scope<MarkdownEvent>,
    sources: Rc<RefCell<HashMap<String, ElementRef>>>,
) -> AnyElement {
    let host = first_host_in_blocks(&doc.blocks).map(SharedString::from);
    let el = element_ref();
    sources.borrow_mut().insert(note_label.clone(), el);
    let sources_drop = sources.clone();
    let key_drop = note_label;
    cleanup(move || {
        let mut map = sources_drop.borrow_mut();
        if map.get(&key_drop) == Some(&el) {
            map.remove(&key_drop);
        }
    });
    let source_classes = TextViewClasses {
        paragraph: Some(SharedString::from(
            "text-(length:--text-xs) leading-(--leading-xs) text-muted-foreground",
        )),
        link: Some(SharedString::from(
            "text-muted-foreground hover:text-foreground hover:underline",
        )),
        ..Default::default()
    };
    view()
        .element_ref(&el)
        .flex_1()
        .min_w_0()
        .min_h_7()
        .flex_row()
        .items_center()
        .gap_2()
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(source_label.get()))
        .child(glyph_stroked(|| IconName::Globe02, Some(IconTone::Muted), "2").size(px(14.0)))
        .child(
            nsh_base::text_view()
                .app_class(Some(SharedString::from("flex-1 min-w-0 line-clamp-1")))
                .document(Some(doc))
                .selectable(true)
                .classes(source_classes)
                .links(links)
                .on_link_press(move |e: &TextViewLinkPressEvent| {
                    cx.emit(MarkdownEvent::LinkPress(e.clone()));
                }),
        )
        .when_some(host, |v, h| {
            v.child(
                text(h)
                    .flex_shrink_0()
                    .pl_3()
                    .app_class(Some(SharedString::from(
                        "text-(length:--text-xs) leading-(--leading-xs) text-subtle-foreground",
                    ))),
            )
        })
        .into_element()
}

/// A streamed reply's last fence, still open: where its line starts, its
/// language and where its code starts. Only a fence at the top level (no
/// list or quote around it, indented under 4 spaces) is found; others stay
/// TextView's.
fn open_fence(src: &str) -> Option<(usize, &str, usize)> {
    let mut open: Option<(usize, char, usize, &str, usize)> = None;
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let body = line.trim_end_matches(['\n', '\r']);
        let indent = body.len() - body.trim_start_matches(' ').len();
        if indent > 3 {
            continue;
        }
        let rest = &body[indent..];
        let Some(c) = rest.chars().next().filter(|c| *c == '`' || *c == '~') else {
            continue;
        };
        let run = rest.len() - rest.trim_start_matches(c).len();
        if run < 3 {
            continue;
        }
        let info = rest[run..].trim();
        match open {
            Some((_, oc, orun, ..)) if oc == c && run >= orun && info.is_empty() => open = None,
            Some(_) => {}
            None if c == '`' && info.contains('`') => {}
            None => {
                let language = info.split(|c: char| c.is_whitespace()).next().unwrap_or("");
                open = Some((start, c, run, language, at));
            }
        }
    }
    open.map(|(start, _, _, language, code)| (start, language, code))
}

static NEXT_OUTLINE_SOURCE: AtomicU64 = AtomicU64::new(1);

/// Renders inline custom nodes (`citation`, `link-icon`) directly via
/// [`MarkdownPlugin::render`] so their `vertical_align` (`align-text-top`) is
/// read directly by TextView's inline attachment layout (without `render_custom`'s
/// wrapper `View`).
struct InlineAdornments {
    source_label: Prop<SharedString>,
    sources: Rc<RefCell<HashMap<String, ElementRef>>>,
    test_id: Prop<Option<SharedString>>,
    link_icon: Prop<Option<Renderer<SharedString>>>,
    find_anchor: Option<MarkdownFindAnchor>,
}

impl MarkdownPlugin for InlineAdornments {
    fn name(&self) -> &str {
        "agentui-inline-adornments"
    }

    fn render(&self, node: &CustomNode) -> Option<AnyElement> {
        match node.name.as_str() {
            "find-mark" => {
                let matched = node.attributes.get("text").cloned().unwrap_or_default();
                let current = node.attributes.get("current").is_some_and(|v| v == "true");
                let mark_ref = element_ref();
                if current && let Some(anchor) = &self.find_anchor {
                    let scroll_to = anchor.scroll_to.clone();
                    spawn(async move {
                        (scroll_to)(mark_ref);
                    });
                }
                Some(
                    view()
                        .element_ref(&mark_ref)
                        .test_id(if current {
                            "markdown-find-mark-current"
                        } else {
                            "markdown-find-mark"
                        })
                        .style_with(move |s| {
                            s.bg(if current {
                                color::mark_current()
                            } else {
                                color::mark()
                            })
                            .rounded(px(2.0))
                        })
                        .child(text(matched))
                        .into_element(),
                )
            }
            "citation" => {
                let idx = node.attributes.get("index").cloned().unwrap_or_default();
                let note_label = node.attributes.get("label").cloned().unwrap_or_default();
                let sources = self.sources.clone();
                let source_label = self.source_label;
                let idx_label = idx.clone();
                Some(
                    view()
                        .align_text_top()
                        .child(
                            nsh_base::button()
                                .role(AccessibilityRole::Link)
                                .accessibility_label(move || {
                                    Some(SharedString::from(format!(
                                        "{} {}",
                                        source_label.get(),
                                        idx_label
                                    )))
                                })
                                .on_press(move || {
                                    if let Some(target) = sources.borrow().get(&note_label).copied()
                                    {
                                        let mut opts = RevealOptions::default();
                                        opts.vertical = ScrollAlignment::Nearest;
                                        opts.animated = false;
                                        target.reveal(opts);
                                    }
                                })
                                .app_class(Some(SharedString::from(
                                    "h-4 min-w-4 px-1 rounded-(--radius-sm) bg-muted items-center justify-center mt-0.5",
                                )))
                                .child(text(idx).app_class(Some(SharedString::from(
                                    "text-(length:--text-2xs) leading-(--leading-2xs) font-medium text-muted-foreground",
                                )))),
                        )
                        .into_element(),
                )
            }
            "link-icon" => {
                let url =
                    SharedString::from(node.attributes.get("url").cloned().unwrap_or_default());
                let icon_tid =
                    untracked(|| self.test_id.get()).map(|tid| format!("{tid}:link-icon"));
                let key = format!("link-icon:{url}");
                let rendered =
                    untracked(|| self.link_icon.get()).map(|r| r.render(key, url).into_element());
                Some(
                    view()
                        .align_text_top()
                        .child(
                            view()
                                .when_some(icon_tid, |v, tid| v.test_id(&tid))
                                .accessible(false)
                                .app_class(Some(SharedString::from("size-3.5 mx-0.5 mt-0.5")))
                                .when_some(rendered, |v, el| v.child(el)),
                        )
                        .into_element(),
                )
            }
            _ => None,
        }
    }
}

/// agentui's `Markdown`: a reply's prose, its code in code blocks.
///
/// While it streams, a fence still open at its end is not TextView's (which
/// would make its block again for each token) but a code block of its own
/// after it, whose code grows in place: a token touches the growing line.
#[component(methods = MarkdownApi)]
pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let (lines, labels, wrap) = (props.code_lines, props.labels, props.code_wrap);
    let actions = CodeActions {
        openable: props.openable,
        wrap_label: props.wrap_label,
        open_label: props.open_label,
        cx,
    };
    let outline = use_context::<MarkdownOutlineRegistry>();
    let source_id = NEXT_OUTLINE_SOURCE.fetch_add(1, Ordering::Relaxed);
    let observed = {
        let has_outline = outline.is_some();
        move || has_outline || props.observe_headings.get()
    };
    let root_ref = element_ref();
    let anchors: Rc<RefCell<HashMap<SharedString, HeadingAnchor>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let current_headings: Rc<RefCell<Vec<MarkdownHeading>>> = Rc::new(RefCell::new(Vec::new()));
    let sources: Rc<RefCell<HashMap<String, ElementRef>>> = Rc::new(RefCell::new(HashMap::new()));
    let disposed = Rc::new(Cell::new(false));
    let scheduled = Rc::new(Cell::new(false));

    let report_headings: Rc<dyn Fn()> = {
        let anchors = anchors.clone();
        let current = current_headings.clone();
        let disposed = disposed.clone();
        let scheduled = scheduled.clone();
        let outline = outline.clone();
        Rc::new(move || {
            if !untracked(observed) || disposed.get() || scheduled.get() {
                return;
            }
            scheduled.set(true);
            let anchors = anchors.clone();
            let current = current.clone();
            let disposed = disposed.clone();
            let scheduled = scheduled.clone();
            let outline = outline.clone();
            spawn(async move {
                scheduled.set(false);
                if disposed.get() {
                    return;
                }
                // Queue the root and every heading against the same layout before awaiting.
                let origin = root_ref.measure();
                let entries: Vec<_> = anchors
                    .borrow()
                    .values()
                    .map(|entry| (entry.clone(), entry.element.measure()))
                    .collect();
                let origin = origin.await;
                let mut measured = Vec::with_capacity(entries.len());
                let mut refs_map = HashMap::with_capacity(entries.len());
                for (entry, bounds) in entries {
                    let box_m = bounds.await;
                    let mut h = entry.heading;
                    if let (Some(b), Some(o)) = (box_m, origin) {
                        h.layout = Some(MarkdownHeadingLayout {
                            x: b.page.x.0 - o.page.x.0,
                            y: b.page.y.0 - o.page.y.0,
                            width: b.frame.size.width.0,
                            height: b.frame.size.height.0,
                            page_x: b.page.x.0,
                            page_y: b.page.y.0,
                        });
                    }
                    refs_map.insert(h.id.clone(), entry.element);
                    measured.push(h);
                }
                if disposed.get() {
                    return;
                }
                measured.sort_by(|a, b| {
                    let ay = a.layout.map_or(0.0, |l| l.y);
                    let by = b.layout.map_or(0.0, |l| l.y);
                    ay.total_cmp(&by)
                });
                *current.borrow_mut() = measured.clone();
                cx.emit(MarkdownEvent::Headings(measured.clone()));
                if let Some(reg) = &outline {
                    (reg.report)(source_id, measured, refs_map);
                }
            });
        })
    };

    {
        let disposed = disposed.clone();
        let outline = outline.clone();
        cleanup(move || {
            disposed.set(true);
            if let Some(reg) = &outline {
                (reg.remove)(source_id);
            }
        });
    }

    let diagrams = Diagrams::default();
    cx.methods(MarkdownApi {
        current: current_headings.clone(),
        anchors: anchors.clone(),
        trigger_measure: report_headings.clone(),
        diagrams: diagrams.clone(),
    });

    let find_anchor = use_context::<MarkdownFindAnchor>();
    provide_context(
        use_context::<MarkdownPlugins>()
            .unwrap_or_default()
            .with(Headings::new())
            .with(InlineAdornments {
                source_label: props.source_label,
                sources: sources.clone(),
                test_id: props.test_id,
                link_icon: props.link_icon,
                find_anchor,
            }),
    );

    // The open fence at a streamed reply's end: where it starts, its language, where its code
    // starts.
    let fence = computed(move || {
        if !props.streaming.get() || props.document.with(Option::is_some) {
            return None;
        }
        props.children.with(|src| {
            open_fence(src)
                .map(|(at, language, code)| (at, SharedString::from(language.to_string()), code))
        })
    });

    // While it streams, a table's row still coming is withheld (agentui's
    // `wholeTableRows`), and an unclosed trailing `$$` stays source while math is on.
    let prose = computed(move || {
        let streaming = props.streaming.get();
        let math = props.math.get();
        let whole = |s: &str| -> SharedString {
            let s = if streaming { whole_table_rows(s) } else { s };
            if streaming
                && math
                && let Some(rewritten) = unfinished_math(s)
            {
                return SharedString::from(rewritten);
            }
            SharedString::from(s.to_string())
        };
        match fence.get() {
            Some((at, ..)) => props.children.with(|s| whole(&s[..at])),
            None => props.children.with(|s| whole(s)),
        }
    });

    let options = move || MarkdownOptions {
        math: props.math.get(),
        html: false,
        alerts: false,
        images: false,
        streaming: props.streaming.get(),
        ..Default::default()
    };

    super::selection_actions::register_source(move || {
        props.document.get_untracked().unwrap_or_else(|| {
            Parser::new()
                .options(untracked(options))
                .markdown(&props.children.get_untracked())
        })
    });
    let scroller_width = use_context::<crate::ui::message_scroller::MessageScrollerWidth>();
    let col_width = signal(0.0f32);

    // Keep the fast incremental `markdown` path whenever no document-level
    // transform is needed (ordinary streaming replies pay zero extra parse cost).
    let needs_document = computed(move || {
        props.document.with(Option::is_some)
            || props.find_match.with(Option::is_some)
            || props
                .find_query
                .with(|q| q.as_ref().is_some_and(|s| !s.trim().is_empty()))
            || !props.link_protocols.with(Vec::is_empty)
            || props.render_link.with(Option::is_some)
            || props.link_icon.with(Option::is_some)
            || prose.with(|s| {
                s.contains("[^")
                    || has_long_run(s)
                    || (props.math.get() && s.contains("$$"))
                    || (scroller_width.is_some() && s.contains('|'))
            })
    });

    let prepared = computed(move || -> Option<(Document, Option<FoundCode>)> {
        if !needs_document.get() {
            return None;
        }
        let base_doc = match props.document.get() {
            Some(doc) => doc,
            None => {
                let src = prose.get();
                Parser::new().options(options()).markdown(&src)
            }
        };
        let has_links = !props.link_protocols.with(Vec::is_empty)
            || props.render_link.with(Option::is_some)
            || props.link_icon.with(Option::is_some);
        let link_cfg = has_links.then(|| LinkConfig {
            protocols: props
                .link_protocols
                .get()
                .into_iter()
                .map(|p| p.to_ascii_lowercase())
                .collect(),
            render: props.render_link.with(Option::is_some),
            icon: props.link_icon.with(Option::is_some),
            is_chip: props.link_is_chip.get(),
            chip_urls: props.chip_urls.get(),
        });
        let mut doc = prepare_document(base_doc, link_cfg.as_ref());
        if scroller_width.is_some() {
            wrap_wide_tables(&mut doc);
        }
        if let Some(q) = props.find_query.get()
            && !q.trim().is_empty()
        {
            apply_find_marks(&mut doc, &q, props.find_active.get());
        }
        if let Some(m) = props.find_match.get() {
            let src = props.children.get();
            let found = reveal_markdown_code(doc, &src, m);
            let mapped = found.document.clone();
            Some((mapped, Some(found)))
        } else {
            Some((doc, None))
        }
    });

    let (offset, prose_size) = (props.heading_offset, props.prose_size);
    let custom = {
        let anchors = anchors.clone();
        let report = report_headings.clone();
        let sources = sources.clone();
        move |node: &CustomNode| -> AnyElement {
            match node.name.as_str() {
                "heading" => markdown_heading(
                    node,
                    offset,
                    prose_size,
                    props.test_id,
                    observed,
                    anchors.clone(),
                    report.clone(),
                )
                .into_element(),
                "source-card" => {
                    let note_label = node.attributes.get("label").cloned().unwrap_or_default();
                    let doc = Document::new(node.children.clone());
                    markdown_source(
                        note_label,
                        doc,
                        props.source_label,
                        props.links,
                        cx,
                        sources.clone(),
                    )
                }
                "display-math" => {
                    let tex = node.attributes.get("tex").cloned().unwrap_or_default();
                    markdown_formula(tex, props.formula_label)
                }
                "long-run" => {
                    let run = SharedString::from(
                        node.attributes.get("text").cloned().unwrap_or_default(),
                    );
                    let is_code = node.attributes.get("code").is_some_and(|v| v == "true");
                    markdown_long_run(run, is_code, props.long_run_labels)
                }
                "app-link" => {
                    let url =
                        SharedString::from(node.attributes.get("url").cloned().unwrap_or_default());
                    let punct = SharedString::from(
                        node.attributes
                            .get("punctuation")
                            .cloned()
                            .unwrap_or_default(),
                    );
                    let plain =
                        SharedString::from(Block::paragraph(node.content.clone()).plain_text());
                    let chip_tid =
                        untracked(|| props.test_id.get()).map(|tid| format!("{tid}:chip-link"));
                    let key = format!("link:{url}:{plain}");
                    let rendered = untracked(|| props.render_link.get()).map(|r| {
                        r.render(key, MarkdownLinkNode { url, text: plain })
                            .into_element()
                    });
                    view()
                        .when_some(chip_tid, |v, tid| v.test_id(&tid))
                        .flex_row()
                        .items_baseline()
                        .when_some(rendered, |v, el| v.child(el))
                        .when(!punct.is_empty(), |v| {
                            v.child(text(punct).app_class(Some(SharedString::from(PROSE))))
                        })
                        .into_element()
                }
                "wide-table" => {
                    let natural: f32 = node
                        .attributes
                        .get("natural")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0.0);
                    let idx = node.attributes.get("index").cloned().unwrap_or_default();
                    let table_tid =
                        untracked(|| props.test_id.get()).map(|tid| format!("{tid}:table:{idx}"));
                    let doc = Document::new(node.children.clone());
                    let inner = nsh_base::text_view()
                        .document(Some(doc))
                        .classes(move || classes(props.prose_size.get()))
                        .selectable(true)
                        .links(props.links)
                        .on_link_press(move |e: &TextViewLinkPressEvent| {
                            cx.emit(MarkdownEvent::LinkPress(e.clone()));
                        })
                        .render_table_actions(move |table: &Table| {
                            markdown_table_header(table, props.table_labels)
                        })
                        .app_class(move || {
                            Some(SharedString::from(format!(
                                "text-foreground {}",
                                prose_class_for(props.prose_size.get())
                            )))
                        });
                    view()
                        .when_some(table_tid, |v, tid| v.test_id(&tid))
                        .self_center()
                        .min_w_0()
                        .style_with(move |s| {
                            let cw = col_width.get();
                            let sw = scroller_width.map_or(0.0, |w| w.0.get());
                            if cw > 0.0 && sw > 0.0 && natural > cw {
                                // agentui: min(100cqw - 7rem, 72rem) = min(sw - 112pt, 1152pt).
                                let cap = (sw - 112.0).min(1152.0).max(cw);
                                s.w(px(natural.min(cap)))
                            } else {
                                s.w_full()
                            }
                        })
                        .child(inner)
                        .into_element()
                }
                _ => view().into_element(),
            }
        }
    };

    let code = move |block: &nsh_base::text_view::CodeBlock| -> AnyElement {
        let code_str = SharedString::from(block.code.clone());
        let language = SharedString::from(block.language.clone().unwrap_or_default());
        let title = block.meta.as_deref().and_then(fence_title);
        let block_id = block.id.clone();
        let code_tid = untracked(|| props.test_id.get()).map(|tid| {
            SharedString::from(format!(
                "{tid}:code:{}",
                block_id.as_deref().unwrap_or("block")
            ))
        });
        let reveal_line = {
            let block_id = block_id.clone();
            computed(move || {
                prepared.with(|p| {
                    let found = p.as_ref()?.1.as_ref()?;
                    (block_id.as_deref() == Some(found.id.as_ref())).then_some(found.line)?
                })
            })
        };
        let search_terms = {
            computed(move || {
                let mut out = Vec::new();
                prepared.with(|p| {
                    if let Some(found) = p.as_ref().and_then(|x| x.1.as_ref())
                        && block_id.as_deref() == Some(found.id.as_ref())
                        && !found.term.is_empty()
                    {
                        out.push(found.term.clone());
                    }
                });
                if let Some(q) = props.find_query.get()
                    && !q.trim().is_empty()
                {
                    out.push(SharedString::from(q.trim().to_string()));
                }
                out
            })
        };
        let diagram =
            language.eq_ignore_ascii_case("mermaid") && untracked(|| props.draws_diagrams.get());
        let code_memo = computed(move || code_str.clone());
        let language = computed(move || language.clone());
        let title = computed(move || title.clone());
        let diagram_tid = code_tid.clone();
        let fenced = move || {
            markdown_code_block(
                code_memo,
                language,
                title,
                lines,
                labels,
                wrap,
                actions,
                code_tid.clone(),
                reveal_line,
                search_terms,
            )
            .into_element()
        };
        if diagram {
            // Not drawn while the reply streams (agentui's deferred drawing).
            let pending = move || props.streaming.get() && props.is_animating.get() != Some(false);
            return markdown_diagram(
                code_memo,
                pending,
                diagrams.clone(),
                props.diagram_labels,
                labels,
                diagram_tid,
                cx,
            );
        }
        fenced()
    };

    let size = move || prose_class_for(props.prose_size.get());
    let show_caret = move || {
        props.streaming.get()
            && props.is_animating.get() == Some(true)
            && props.caret.get() == Some(MarkdownCaret::Block)
    };
    let has_caret = untracked(|| props.caret.get().is_some());
    let view_of = nsh_base::text_view()
        .markdown(move || (!needs_document.get()).then(|| prose.get()))
        .document(move || prepared.with(|p| p.as_ref().map(|(d, _)| d.clone())))
        .options(options)
        .classes(move || classes(props.prose_size.get()))
        .selectable(true)
        .links(props.links)
        .on_link_press(move |e: &TextViewLinkPressEvent| {
            cx.emit(MarkdownEvent::LinkPress(e.clone()));
        })
        .when(has_caret, |tv| {
            tv.streaming_caret(when(show_caret, || text("▋").accessible(false)))
        })
        .render_code_block(code)
        .render_custom(custom)
        .render_table_actions(move |table: &Table| markdown_table_header(table, props.table_labels))
        .app_class(move || {
            Some(SharedString::from(format!(
                "gap-3 text-foreground {}",
                size()
            )))
        });
    let open = move || fence.with(Option::is_some);
    let report_root = report_headings;
    let is_observed = untracked(observed);
    view()
        .element_ref(&root_ref)
        .part_test_id(props.test_id)
        .on_layout(move |b: &Bounds<Points>| {
            let w = b.size.width.0;
            if (col_width.get_untracked() - w).abs() > 0.5 {
                col_width.set(w);
            }
            if is_observed {
                (report_root)();
            }
        })
        .flex_col()
        .gap_3()
        .child(view_of)
        .child(when(open, move || {
            let code_val = computed(move || match fence.get() {
                Some((_, _, from)) => props
                    .children
                    .with(|s| SharedString::from(s[from.min(s.len())..].to_string())),
                None => SharedString::default(),
            });
            let language = computed(move || fence.get().map(|f| f.1).unwrap_or_default());
            // An open fence, a diagram's too, is its code until it closes
            // (agentui's deferred drawing).
            markdown_code_block(
                code_val,
                language,
                computed(|| None),
                lines,
                labels,
                wrap,
                actions,
                None,
                computed(|| None),
                computed(Vec::new),
            )
        }))
}

/// agentui's `MarkdownDiagram`: a finished `mermaid` fence drawn by the
/// app (`DrawDiagram`), in a code block titled "mermaid" whose header has a
/// "Show code" toggle (a ghost icon button with `aria-pressed`) once it is
/// drawn and the copy button. It shows the image in its size, centered;
/// until it is drawn, when it cannot be (a muted footer says so) and while
/// the toggle is on, the fence's numbered code. Asked again when its code
/// or the appearance changes; an answer to an older request is dropped.
#[allow(clippy::too_many_arguments)]
fn markdown_diagram(
    code: Memo<SharedString>,
    pending: impl Fn() -> bool + Copy + 'static,
    diagrams: Diagrams,
    labels: Prop<MarkdownDiagramLabels>,
    code_labels: Prop<CodeBlockLabels>,
    test_id: Option<SharedString>,
    cx: Scope<MarkdownEvent>,
) -> AnyElement {
    let state = signal(DiagramState::Waiting);
    effect(move || {
        let code = code.get();
        let dark = dark();
        state.set(DiagramState::Waiting);
        if pending() {
            return;
        }
        let hex = |c: AdaptiveColor| SharedString::from(nsh_core::prelude::color(c).to_hex());
        let theme = untracked(|| MarkdownDiagramTheme {
            appearance: if dark { "dark" } else { "light" }.into(),
            foreground: hex(color::foreground()),
            background: hex(color::background()),
            border: hex(color::border()),
        });
        let id = NEXT_DIAGRAM.with(|n| n.replace(n.get() + 1));
        diagrams.0.borrow_mut().insert(id, state);
        // Asked after the commit that made it, as agentui's effect.
        let asked = diagrams.clone();
        set_timeout(std::time::Duration::ZERO, move || {
            if asked.0.borrow().contains_key(&id) {
                cx.emit(MarkdownEvent::DrawDiagram(id as f64, code, theme));
            }
        });
        let gone = diagrams.clone();
        cleanup(move || {
            gone.0.borrow_mut().remove(&id);
        });
    });
    let drawn = computed(move || match state.get() {
        DiagramState::Drawn(d) => Some(d),
        _ => None,
    });
    let failed = move || state.with(|s| *s == DiagramState::Failed);
    let show_code = signal(false);
    let code_shown = move || show_code.get() || drawn.with(Option::is_none);
    let picture = move || {
        let src = move || {
            drawn.with(|d| match d {
                Some(d) => ImageSrc::from(format!(
                    "data:image/svg+xml;utf8,{}",
                    crate::ui::icon::encode_uri_component(&d.svg)
                ))
                .size(Size::new(px(d.width as f32), px(d.height as f32))),
                None => ImageSrc::from(String::new()),
            })
        };
        view()
            .flex_row()
            .min_w_0()
            .justify_center()
            .p_4()
            .child(
                image(src)
                    .role(AccessibilityRole::Image)
                    .label(move || labels.get().diagram)
                    .accessible(true)
                    .max_w(relative(1.0))
                    .object_fit(ResizeMode::Contain)
                    .aspect_ratio(move || {
                        drawn.with(|d| d.as_ref().map_or(1.0, |d| (d.width / d.height) as f32))
                    })
                    .style_with(move |s| match drawn.get() {
                        Some(d) => s.w(px(d.width as f32)),
                        None => s,
                    }),
            )
            .into_element()
    };
    let numbered = move || {
        code_block_content()
            .line_numbers(true)
            .gutter_min(Some(16.0))
            .language(Some("mermaid".into()))
            .text(move || Some(code.get()))
            .into_element()
    };
    code_block()
        .test_id(test_id)
        .labels(code_labels)
        .child(
            code_block_header()
                .child(
                    // Already agentui's `font-normal text-muted-foreground`.
                    code_block_title().child(text("mermaid")),
                )
                .child(
                    code_block_actions()
                        .child(when(
                            move || drawn.with(Option::is_some),
                            move || {
                                // agentui's ghost icon-sm button with `aria-pressed`.
                                nsh_base::toggle()
                                    .pressed(move || show_code.get())
                                    .on_change(move |v: &bool| show_code.set(*v))
                                    .accessibility_label(move || Some(labels.get().show_code))
                                    .tooltip(
                                        crate::ui::tooltip::tooltip()
                                            .child(text(move || labels.get().show_code)),
                                    )
                                    .size_7()
                                    .items_center()
                                    .justify_center()
                                    .style_with(|s| s.rounded(px(number::radius_md())))
                                    .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                    .focus_visible(|s| {
                                        s.ring(px(3.0)).style_with(|s| {
                                            s.ring_color(color::ring().opacity(0.5))
                                        })
                                    })
                                    .child(
                                        glyph_stroked(|| IconName::SourceCode, None, "2").size_4(),
                                    )
                            },
                        ))
                        .child(code_block_copy_button().value(move || code.get())),
                ),
        )
        .child(when(code_shown, numbered).otherwise(picture))
        .child(when(failed, move || {
            code_block_footer()
                .child(glyph_stroked(|| IconName::Alert02, None, "2").size(px(14.0)))
                .child(
                    text(move || labels.get().diagram_failed)
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs()))),
                )
        }))
        .into_element()
}

/// agentui's `MarkdownCodeBlock`: a fenced block as the conversation's
/// other code, numbered (a 16-point least gutter), folded past `lines`,
/// its title (else its language) in its header, then a wrap toggle while
/// its lines are too long for it (agentui's `useLongLines`), an open
/// button with `openable`, and the copy button; its code colored in it.
#[allow(clippy::too_many_arguments)]
fn markdown_code_block(
    code: Memo<SharedString>,
    language: Memo<SharedString>,
    title: Memo<Option<SharedString>>,
    lines: Prop<usize>,
    labels: Prop<CodeBlockLabels>,
    wrap: Prop<bool>,
    actions: CodeActions,
    test_id: Option<SharedString>,
    reveal_line: Memo<Option<usize>>,
    search_terms: Memo<Vec<SharedString>>,
) -> View {
    // Its own wrap, from the Markdown's, once toggled.
    let wrapping = signal::<Option<bool>>(None);
    let wrapped = move || wrapping.get().unwrap_or_else(|| wrap.get());
    let width = signal(0.0f32);
    let need = computed(move || code.with(|c| longest_line(c)));
    // Too long: unwrapped it scrolls sideways, wrapped a line takes more than one. Its
    // numbers' gutter, their 12 points after and the code's insets are beside it.
    let long = move || {
        let w = width.get();
        let digits = code.with(|c| c.lines().count().max(1)).to_string().len() as f32;
        w > 0.0 && need.get() + (digits * 7.2).max(16.0) + 12.0 + 24.0 > w
    };
    let action = |label: Prop<SharedString>| {
        button()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .accessibility_label(move || Some(label.get()))
            .tooltip(crate::ui::tooltip::tooltip().child(text(move || label.get())))
    };
    view()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(
            code_block()
                .test_id(test_id)
                .lines(move || Some(lines.get()))
                .reveal_line(reveal_line)
                .labels(labels)
                .child(
                    code_block_header()
                        .child(
                            code_block_title()
                                .child(text(move || title.get().unwrap_or_else(|| language.get()))),
                        )
                        .child(
                            code_block_actions()
                                .child(when(long, move || {
                                    // agentui's ghost icon-sm button with `aria-pressed`.
                                    let label = actions.wrap_label;
                                    nsh_base::toggle()
                                        .pressed(wrapped)
                                        .on_change(move |v: &bool| wrapping.set(Some(*v)))
                                        .accessibility_label(move || Some(label.get()))
                                        .tooltip(
                                            crate::ui::tooltip::tooltip()
                                                .child(text(move || label.get())),
                                        )
                                        .size_7()
                                        .items_center()
                                        .justify_center()
                                        .style_with(|s| s.rounded(px(number::radius_md())))
                                        .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                        .focus_visible(|s| {
                                            s.ring(px(3.0)).style_with(|s| {
                                                s.ring_color(color::ring().opacity(0.5))
                                            })
                                        })
                                        .child(
                                            glyph_stroked(|| IconName::TextWrap, None, "2")
                                                .size_4(),
                                        )
                                }))
                                .child(when(
                                    move || actions.openable.get(),
                                    move || {
                                        action(actions.open_label)
                                            .on_press(move || {
                                                actions.cx.emit(MarkdownEvent::OpenCode(
                                                    code.get_untracked(),
                                                    language.get_untracked(),
                                                    title.get_untracked(),
                                                ))
                                            })
                                            .child(
                                                glyph_stroked(
                                                    || IconName::ArrowExpand01,
                                                    None,
                                                    "2",
                                                )
                                                .size_4(),
                                            )
                                    },
                                ))
                                .child(code_block_copy_button().value(move || code.get())),
                        ),
                )
                .child(
                    code_block_content()
                        .line_numbers(true)
                        .gutter_min(Some(16.0))
                        .wrap(wrapped)
                        .language(move || Some(language.get()))
                        .text(move || Some(code.get()))
                        .reveal_line(reveal_line)
                        .search_terms(search_terms),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::{
        MarkdownMatch, fence_title, heading_slug, open_fence, reveal_markdown_code, spacing_before,
        unfinished_math, whole_table_rows,
    };
    use nsh_base::text_view::{Block, Parser};

    #[test]
    fn long_runs_include_ideographs_until_whitespace() {
        let prose = "漢字かな".repeat(super::LONG_RUN);
        let token = "a".repeat(super::LONG_RUN + 1);
        let source = format!("{prose}{token}{prose}");
        let ranges = super::long_run_ranges(&source);
        assert_eq!(ranges.len(), 1);
        assert!(super::has_long_run(&source));
        assert_eq!(&source[ranges[0].clone()], source);
    }

    #[test]
    fn a_streamed_table_waits_for_whole_rows() {
        use whole_table_rows as w;
        // A row still coming goes; the rows before it stay.
        assert_eq!(
            w("| Tier | Pick |\n| --- | --- |\n| Basic | Yes |\n| Dedicated (many"),
            "| Tier | Pick |\n| --- | --- |\n| Basic | Yes |\n"
        );
        // A heading row whose rule is still coming goes with it.
        assert_eq!(
            w("Compare them.\n\n| Tier | Pick |\n| --"),
            "Compare them.\n\n"
        );
        // In fenced code pipes are code.
        assert_eq!(w("```text\n| a | b |\n| c"), "```text\n| a | b |\n| c");
        // Prose is as it is.
        assert_eq!(w("Steps:\n\n- read the fi"), "Steps:\n\n- read the fi");
    }

    #[test]
    fn a_table_copies_as_agentui_s_markdown_and_html() {
        use nsh_base::text_view::ColumnAlign as A;
        let rows = vec![
            vec!["Step".to_string(), "Time".to_string()],
            vec!["fetch".to_string(), "2 s".to_string()],
            vec!["a|b".to_string(), "<1 s".to_string()],
        ];
        assert_eq!(
            super::cells_to_markdown(&rows, &[A::Left, A::Right]),
            "| Step | Time |\n| :--- | ---: |\n| fetch | 2 s |\n| a\\|b | <1 s |"
        );
        assert_eq!(
            super::cells_to_html(&rows),
            "<table><thead><tr><th>Step</th><th>Time</th></tr></thead><tbody><tr><td>fetch</td><td>2 s</td></tr><tr><td>a|b</td><td>&lt;1 s</td></tr></tbody></table>"
        );
    }

    #[test]
    fn a_fence_names_its_title() {
        assert_eq!(
            fence_title(r#"title="scripts/build.ts""#).as_deref(),
            Some("scripts/build.ts")
        );
        assert_eq!(fence_title("x title='a b' y").as_deref(), Some("a b"));
        assert_eq!(fence_title("subtitle=\"no\""), None);
        assert_eq!(fence_title(""), None);
    }

    #[test]
    fn a_heading_reads_what_is_before_it() {
        let at = |src: &str| spacing_before(src, src.rfind("# H").unwrap());
        assert_eq!(at("# H"), "first");
        assert_eq!(at("Text\n\n# H"), "normal");
        assert_eq!(at("# A\n\n# H"), "heading");
        assert_eq!(at("# A\n# H"), "heading");
        assert_eq!(at("A\n===\n\n# H"), "heading");
        assert_eq!(at("A\n---\n\n# H"), "heading");
        assert_eq!(at("A\n\n---\n\n# H"), "rule");
        assert_eq!(at("***\n# H"), "rule");
        assert_eq!(at("- # H"), "first");
        assert_eq!(at("> A\n>\n> # H"), "normal");
        assert_eq!(at("A\n\n> # H"), "first");
    }

    #[test]
    fn a_reply_ending_in_an_open_fence_is_found() {
        assert_eq!(
            open_fence("Text\n\n```ts\nconst a = 1;\n"),
            Some((6, "ts", 12))
        );
        assert_eq!(open_fence("```ts\na\n```\n"), None);
        assert_eq!(open_fence("~~~~ py x\na\n~~~\nb"), Some((0, "py", 10)));
        assert_eq!(open_fence("    ```\ncode"), None);
        assert_eq!(open_fence("Use ``` inline"), None);
        assert_eq!(open_fence("```"), Some((0, "", 3)));
    }

    #[test]
    fn fence_search_maps_duplicate_crlf_and_unfinished_tilde_fences() {
        for source in ["```ts\nsam\n```\n\n```ts\nsam\n```", "~~~ts\r\nacme\r\nsam"] {
            let start = source.rfind("sam").unwrap();
            let doc = Parser::new().markdown(source);
            let mapped = reveal_markdown_code(
                doc,
                source,
                MarkdownMatch {
                    start,
                    end: start + 3,
                },
            );
            let blocks: Vec<_> = mapped
                .document
                .blocks
                .iter()
                .filter_map(|b| match b {
                    Block::CodeBlock(cb) => Some(cb),
                    _ => None,
                })
                .collect();
            assert_eq!(
                blocks.last().unwrap().id.as_deref(),
                Some(mapped.id.as_ref())
            );
            if blocks.len() > 1 {
                assert_ne!(blocks[0].id.as_deref(), Some(mapped.id.as_ref()));
            }
            assert_eq!(
                mapped.line,
                Some(if source.starts_with("~~~") { 1 } else { 0 })
            );
        }
    }

    #[test]
    fn unfinished_display_math_is_held_as_code_until_closed() {
        assert_eq!(
            unfinished_math("Area:\n\n$$\n\\int_0^1 x^2").as_deref(),
            Some("Area:\n\n```text\n\\int_0^1 x^2")
        );
        assert_eq!(unfinished_math("Area:\n\n$$\n\\int_0^1 x^2\n$$"), None);
        assert_eq!(heading_slug("Next steps!"), "next-steps");
    }
}
