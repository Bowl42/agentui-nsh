//! DiffBlock and its parts: agentui's `src/components/diff-block.tsx`,
//! written by hand. agentui draws a diff's
//! numbers and signs with CSS (`before:content-[attr(data-number)]`, the
//! code block's `after:` signs, a `--diff-gutter` variable); here each
//! line is a view with its number and sign as texts, at agentui's places.
//! A diff is agentui's unified-diff reader in Rust
//! (`crate::conversation::unified_diff`): nsh-base's `diff` compares two
//! texts, and a unified diff carries only its hunks.
//!
//! A file's lines are a memo of rows keyed by their place (`hunk:line`),
//! shown with `each`: a diff that grows (streamed) adds rows, the others
//! keep their nodes. Folded (the code block's `lines`), only the lines it
//! shows are rows; the rest, @@ lines too, is one plain text.
// tsx2rs-override: src/components/diff-block.tsx#DiffStat
// source-sha256: 05e303a12c48920aa754b05c59cb304d35c7f1ba9a60c1296574489f4f0da641
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffHunkHeader
// source-sha256: 1e7bb775ad7e4ed60c5655bdc9d8d4435fa2976543a0de6d2c41815c72eb5113
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffFileContent
// source-sha256: 88c3aba0a8951d0bc0ae57f5bb6f4e4b2aeff1c5e81c59904b171b983dd7897a
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffBlock
// source-sha256: b396215088f18e68e8addbee55835695d17f20fd318d857d796b196daaf6cef0
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffFileStatus
// source-sha256: 8976750fb2104103ae6f8aa62ebe70b45d81c31f6ddecab663dff079450bb1e9
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffFileRow
// source-sha256: ce0e210c284d229aff9986e1a71e0ca2427b4c218597b850f716f7bb8b1c9a55
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffFileList
// source-sha256: f75bd4d665222247d6242c0ed94d8af813c4cadd6dae78bab5425eb3029a53d9
// source-rev: 00d0a93
// tsx2rs-override: src/components/diff-block.tsx#DiffFilesCard
// source-sha256: b7cecadec5fe79880049965066ad12775052ed857e01786098eb060a485e6a84
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

pub use crate::conversation::unified_diff::{
    DiffFile, DiffHunk, DiffLine, DiffLineType, DiffStatus, parse_unified_diff,
};
use crate::func::Func;
use crate::theme::{color, number};
use crate::ui::code_block::{
    CodeBlockLabels, CodeBlockSize, CodeBlockState, count_code_block_lines, use_code_block_cut,
};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// A line of code's height (the code block's `leading-5`).
const LINE: f32 = 20.0;
/// A digit's advance in the code's 12-point monospaced face (CSS's `ch`).
const CH: f32 = 7.2;

type Changes = Func<dyn Fn(f64, f64) -> SharedString>;
type Count = Func<dyn Fn(f64) -> SharedString>;
type Status = Func<dyn Fn(DiffStatus) -> SharedString>;
type Moved = Func<dyn Fn(SharedString, SharedString) -> SharedString>;

fn changes_default() -> Changes {
    Func(Rc::new(|a: f64, r: f64| SharedString::from(format!("+{a} −{r}"))) as Rc<_>)
}
fn files_changed_default() -> Count {
    Func(Rc::new(|n: f64| {
        SharedString::from(format!(
            "{n} {} changed",
            if n == 1.0 { "file" } else { "files" }
        ))
    }) as Rc<_>)
}
fn status_default() -> Status {
    Func(Rc::new(|s: DiffStatus| SharedString::from(s.js_name())) as Rc<_>)
}
fn moved_default() -> Moved {
    Func(Rc::new(|from: SharedString, to: SharedString| {
        SharedString::from(format!("{from} → {to}"))
    }) as Rc<_>)
}

/// agentui's `DiffLabels`: a diff's words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct DiffLabels {
    /// What a file adds and removes: "+3 −1".
    #[prop(default = changes_default())]
    pub changes: Changes,
    /// How many files changed, over their list: "3 files changed".
    #[prop(default = files_changed_default())]
    pub files_changed: Count,
    /// A file's status, for a screen reader: "modified".
    #[prop(default = status_default())]
    pub status: Status,
    /// A renamed or copied file's name: "old.ts → new.ts".
    #[prop(default = moved_default())]
    pub moved: Moved,
    /// The unified view label over a file.
    #[prop(default = DiffLabels::default().unified)]
    pub unified: SharedString,
    /// In place of the lines of a binary file.
    #[prop(default = DiffLabels::default().binary)]
    pub binary: SharedString,
    /// In place of the lines of a file whose lines did not change.
    #[prop(default = DiffLabels::default().unchanged)]
    pub unchanged: SharedString,
}

impl Default for DiffLabels {
    fn default() -> Self {
        Self {
            changes: changes_default(),
            files_changed: files_changed_default(),
            status: status_default(),
            moved: moved_default(),
            unified: "Unified".into(),
            binary: "Binary file".into(),
            unchanged: "No lines changed".into(),
        }
    }
}

/// agentui's `DiffBlockLabels` (`DiffLabels & CodeBlockLabels`): a diff's
/// words and its fold's.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct DiffBlockLabels {
    /// What a file adds and removes: "+3 −1".
    #[prop(default = changes_default())]
    pub changes: Changes,
    /// How many files changed: "3 files changed".
    #[prop(default = files_changed_default())]
    pub files_changed: Count,
    /// A file's status, for a screen reader.
    #[prop(default = status_default())]
    pub status: Status,
    /// A renamed or copied file's name.
    #[prop(default = moved_default())]
    pub moved: Moved,
    /// The unified view label over a file.
    #[prop(default = DiffLabels::default().unified)]
    pub unified: SharedString,
    /// In place of the lines of a binary file.
    #[prop(default = DiffLabels::default().binary)]
    pub binary: SharedString,
    /// In place of the lines of a file whose lines did not change.
    #[prop(default = DiffLabels::default().unchanged)]
    pub unchanged: SharedString,
    /// The fold's bar, closed.
    #[prop(default = CodeBlockLabels::default().more)]
    pub more: SharedString,
    /// The fold's bar, open.
    #[prop(default = CodeBlockLabels::default().less)]
    pub less: SharedString,
    /// How many lines a file has.
    #[prop(default = CodeBlockLabels::default().lines)]
    pub lines: Count,
    /// The header's button that folds a file again.
    #[prop(default = CodeBlockLabels::default().collapse)]
    pub collapse: SharedString,
}

impl Default for DiffBlockLabels {
    fn default() -> Self {
        let d = DiffLabels::default();
        let c = CodeBlockLabels::default();
        Self {
            changes: d.changes,
            files_changed: d.files_changed,
            status: d.status,
            moved: d.moved,
            unified: d.unified,
            binary: d.binary,
            unchanged: d.unchanged,
            more: c.more,
            less: c.less,
            lines: c.lines,
            collapse: c.collapse,
        }
    }
}

impl DiffBlockLabels {
    /// Its diff's words.
    pub fn diff(&self) -> DiffLabels {
        DiffLabels {
            changes: self.changes.clone(),
            files_changed: self.files_changed.clone(),
            status: self.status.clone(),
            moved: self.moved.clone(),
            unified: self.unified.clone(),
            binary: self.binary.clone(),
            unchanged: self.unchanged.clone(),
        }
    }

    /// Its fold's words.
    pub fn fold(&self) -> CodeBlockLabels {
        CodeBlockLabels {
            more: self.more.clone(),
            less: self.less.clone(),
            lines: self.lines.clone(),
            collapse: self.collapse.clone(),
        }
    }
}

/// agentui's `diffFileName`: a file's name, its old one before it where it
/// was renamed or copied.
pub fn diff_file_name(file: &DiffFile, labels: &DiffLabels) -> SharedString {
    match (&file.status, &file.old_path, &file.new_path) {
        (DiffStatus::Renamed | DiffStatus::Copied, Some(from), Some(to)) => {
            (labels.moved)(from.clone(), to.clone())
        }
        _ => file.name.clone(),
    }
}

/// agentui's `diffTotals`: how many lines the files add and remove.
pub fn diff_totals(files: &[DiffFileSummary]) -> (u32, u32) {
    files.iter().fold((0, 0), |(a, r), f| {
        (a + f.added.unwrap_or(0), r + f.removed.unwrap_or(0))
    })
}

fn sm_of(block: Option<CodeBlockState>) -> bool {
    block.is_some_and(|b| b.size.get() == CodeBlockSize::Sm)
}

fn coarse() -> bool {
    !is_desktop()
}

/// The props of [`DiffStat`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffStatProps {
    /// Lines added.
    #[prop(default)]
    pub added: Prop<u32>,
    /// Lines removed.
    #[prop(default)]
    pub removed: Prop<u32>,
    /// Its words (`changes`).
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
}

/// agentui's `DiffStat`: what a file adds and removes, after its name:
/// "+3 −1", small, in the faintest grey.
#[component]
pub fn DiffStat(props: DiffStatProps) -> impl IntoElement {
    stat_text(
        move || (props.added.get(), props.removed.get()),
        move || props.labels.get().changes,
    )
}

fn stat_text(
    counts: impl Fn() -> (u32, u32) + 'static,
    changes: impl Fn() -> Changes + 'static,
) -> Text {
    text(move || {
        let (a, r) = counts();
        (changes())(a as f64, r as f64)
    })
    .flex_shrink_0()
    .tabular_nums()
    .font_weight(FontWeight::NORMAL)
    .style_with(|s| {
        s.text_size(px(number::text_2xs()))
            .line_height(LineHeight::Points(px(number::leading_2xs())))
            .text_color(color::subtle_foreground())
    })
}

/// The props of [`DiffHunkHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffHunkHeaderProps {
    /// Its text: the `@@ -1,4 +1,5 @@` line, or a word in place of lines.
    pub text: Prop<SharedString>,
    /// First in its content: no margin over it (agentui's `first:mt-0`).
    #[prop(default = true)]
    pub first: Prop<bool>,
}

/// agentui's `DiffHunkHeader`: a hunk's `@@` line, a band across the code
/// between rules, small and in the faintest grey.
#[component]
pub fn DiffHunkHeader(props: DiffHunkHeaderProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    hunk_header(block, move || props.text.get(), move || props.first.get())
}

fn hunk_header(
    block: Option<CodeBlockState>,
    label: impl Fn() -> SharedString + 'static,
    first: impl Fn() -> bool + 'static,
) -> View {
    view()
        .border_t(px(1.0))
        .border_b(px(1.0))
        .py_1()
        .style_with(move |s| {
            let x = if sm_of(block) { 8.0 } else { 12.0 };
            let s = s
                .mx(px(-x))
                .px(px(x))
                .mb_2()
                .mt(px(if first() { 0.0 } else { 8.0 }))
                .border_color(color::border())
                .bg(color::sidebar())
                .text_size(px(number::text_2xs()))
                .line_height(LineHeight::Points(px(24.0)))
                .text_color(color::subtle_foreground());
            s.dark(|s| {
                s.bg(color::muted().opacity(0.5))
                    .text_color(color::muted_foreground())
            })
        })
        .child(text(label))
}

/// A DiffFileContent's `numbers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DiffNumbers {
    /// `"one"`: a line's number in the new file (a removed one's in the old).
    #[default]
    One,
    /// `"both"`: old, then new.
    Both,
}

/// A DiffFileContent's `gutter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DiffGutter {
    /// `"fit"`: as wide as the numbers' digits.
    #[default]
    Fit,
    /// `"wide"`: at least 36 points, a viewer's.
    Wide,
}

/// A row of a file's content: a hunk's header or a line.
#[derive(Debug, Clone, PartialEq)]
enum Row {
    Hunk(SharedString, bool),
    Line(DiffLine, SharedString),
}

/// A file's rows as its content shows them: those it renders, keyed by
/// their place, and the rest past the fold (its text and its lines).
#[derive(Debug, Clone, PartialEq, Default)]
struct Built {
    rows: Vec<(SharedString, Row)>,
    rest: Option<(SharedString, usize)>,
    /// The numbers' column width.
    gutter: f32,
    /// The digits of the largest number.
    digits: usize,
}

fn build(file: &DiffFile, numbers: DiffNumbers, gutter: DiffGutter, cut: Option<usize>) -> Built {
    let largest = file.hunks.iter().fold(0u32, |most, h| {
        most.max(h.old_start + h.old_lines)
            .max(h.new_start + h.new_lines)
    });
    let digits = largest.to_string().len();
    let width = match numbers {
        DiffNumbers::Both => (digits * 2 + 1) as f32 * CH,
        DiffNumbers::One => {
            let min = if gutter == DiffGutter::Wide {
                36.0
            } else {
                16.0
            };
            (digits as f32 * CH).max(min)
        }
    };
    let both = |l: &DiffLine| {
        let pad = |n: Option<u32>| {
            let t = n.map(|n| n.to_string()).unwrap_or_default();
            format!("{t:>digits$}")
        };
        SharedString::from(format!("{} {}", pad(l.old_line), pad(l.new_line)))
    };
    let mut rows = Vec::new();
    let mut rest: Vec<&str> = Vec::new();
    let mut shown = 0usize;
    let mut rest_lines = 0usize;
    let many = file.hunks.len() > 1;
    for (index, hunk) in file.hunks.iter().enumerate() {
        if many {
            if !rest.is_empty() {
                rest.push(&hunk.header);
            } else {
                rows.push((
                    SharedString::from(format!("{index}")),
                    Row::Hunk(hunk.header.clone(), rows.is_empty()),
                ));
            }
        }
        for (at, line) in hunk.lines.iter().enumerate() {
            if cut.is_some_and(|c| shown >= c) {
                rest.push(&line.text);
                rest_lines += 1;
                continue;
            }
            shown += 1;
            let number = match numbers {
                DiffNumbers::Both => both(line),
                DiffNumbers::One => {
                    let n = if line.kind == DiffLineType::Removed {
                        line.old_line
                    } else {
                        line.new_line
                    };
                    n.map(|n| SharedString::from(n.to_string()))
                        .unwrap_or_default()
                }
            };
            rows.push((
                SharedString::from(format!("{index}:{at}")),
                Row::Line(line.clone(), number),
            ));
        }
    }
    Built {
        rows,
        rest: (!rest.is_empty()).then(|| (SharedString::from(rest.join("\n")), rest_lines)),
        gutter: width,
        digits,
    }
}

/// The props of [`DiffFileContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffFileContentProps {
    /// The file.
    pub file: Prop<DiffFile>,
    /// Its gutter: one number (the default), or old and new.
    #[prop(default)]
    pub numbers: Prop<DiffNumbers>,
    /// The numbers' column: as wide as their digits, or at least 36 points.
    #[prop(default)]
    pub gutter: Prop<DiffGutter>,
    /// On coarse pointers, signs alone, without numbers or hunk headers.
    #[prop(default)]
    pub touch: Prop<bool>,
    /// Long lines wrap instead of scrolling sideways.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// Its words (`binary`, `unchanged`).
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
}

/// agentui's `DiffFileContent`: a file's lines in a `CodeBlockContent`,
/// each hunk under its header (none over a file's only hunk), added and
/// removed lines in the code block's greys with their signs, each line with
/// its number. In a folded block, only the lines it shows; the rest one
/// plain text until it opens.
#[component]
pub fn DiffFileContent(props: DiffFileContentProps) -> impl IntoElement {
    let block = use_context::<CodeBlockState>();
    let cut = use_code_block_cut();
    let built = computed(move || {
        props
            .file
            .with(|f| build(f, props.numbers.get(), props.gutter.get(), cut()))
    });
    let touch = move || props.touch.get() && coarse();
    let gutter = computed(move || built.with(|b| b.gutter));
    // The lines it renders count in its block (the rest counts its own).
    count_code_block_lines(move || {
        built.with(|b| {
            b.rows
                .iter()
                .filter(|r| matches!(r.1, Row::Line(..)))
                .count()
        })
    });
    let empty = move || props.file.with(|f| f.hunks.is_empty());
    let sm = move || sm_of(block);
    crate::ui::code_block::code_block_content()
        .wrap(props.wrap)
        .style_with(move |s| if touch() { s.py_0() } else { s })
        .child(when(empty, move || {
            hunk_header(
                block,
                move || {
                    let l = props.labels.get();
                    if props.file.with(|f| f.binary) {
                        l.binary
                    } else {
                        l.unchanged
                    }
                },
                || true,
            )
        }))
        .child(each(
            move || built.with(|b| b.rows.clone()),
            |r: &(SharedString, Row)| r.0.clone(),
            move |row, _| {
                let is_hunk = row.with(|r| matches!(r.1, Row::Hunk(..)));
                if is_hunk {
                    hunk_header(
                        block,
                        move || {
                            row.with(|r| match &r.1 {
                                Row::Hunk(t, _) => t.clone(),
                                Row::Line(..) => SharedString::default(),
                            })
                        },
                        move || row.with(|r| matches!(r.1, Row::Hunk(_, true))),
                    )
                    .style_with(move |s| if touch() { s.hidden() } else { s })
                    .into_element()
                } else {
                    diff_line(block, row, gutter, sm, touch).into_element()
                }
            },
        ))
        .child(when(
            move || built.with(|b| b.rest.is_some()),
            move || {
                crate::ui::code_block::code_block_rest()
                    .text(move || {
                        built.with(|b| b.rest.as_ref().map(|r| r.0.clone()).unwrap_or_default())
                    })
                    .lines(move || built.with(|b| b.rest.as_ref().map(|r| r.1)))
                    .inset(move || {
                        Some(if touch() {
                            32.0
                        } else {
                            (gutter.get() + 38.0) as f64
                        })
                    })
            },
        ))
}

/// A diff's line: its number in a gutter as wide as the widest, the
/// faintest grey (an added line's a step stronger), its sign in a column of
/// its own, then its text (agentui's `diffNumbered` over a CodeBlockLine).
fn diff_line(
    block: Option<CodeBlockState>,
    row: ReadSignal<(SharedString, Row)>,
    gutter: Memo<f32>,
    sm: impl Fn() -> bool + Copy + 'static,
    touch: impl Fn() -> bool + Copy + 'static,
) -> View {
    let _ = block;
    let kind = move || {
        row.with(|r| match &r.1 {
            Row::Line(l, _) => l.kind,
            Row::Hunk(..) => DiffLineType::Context,
        })
    };
    view()
        .relative()
        .min_h(px(LINE))
        .style_with(move |s| {
            let x = if sm() { 8.0 } else { 12.0 };
            let s = s
                .mx(px(-x))
                .px(px(x))
                .ps(px(if touch() { 32.0 } else { gutter.get() + 38.0 }));
            match kind() {
                DiffLineType::Context => s,
                DiffLineType::Added => s.bg(color::foreground().opacity(0.05)),
                DiffLineType::Removed => s
                    .text_color(color::subtle_foreground())
                    .line_through()
                    .text_decoration_color(color::subtle_foreground()),
            }
        })
        .child(
            text(move || {
                row.with(|r| match &r.1 {
                    Row::Line(_, n) => n.clone(),
                    Row::Hunk(..) => SharedString::default(),
                })
            })
            .absolute()
            .top_0()
            .left(px(12.0))
            .text_right()
            .whitespace_nowrap()
            .selectable(false)
            .accessible(false)
            .style_with(move |s| {
                let s = s.w(px(gutter.get())).no_underline().text_color(
                    if kind() == DiffLineType::Added {
                        color::muted_foreground()
                    } else {
                        color::subtle_foreground()
                    },
                );
                if touch() { s.hidden() } else { s }
            }),
        )
        .child(
            text(move || match kind() {
                DiffLineType::Added => "+",
                DiffLineType::Removed => "−",
                DiffLineType::Context => "",
            })
            .absolute()
            .top_0()
            .selectable(false)
            .style_with(move |s| {
                let at = if touch() {
                    16.0
                } else if sm() {
                    gutter.get() + 22.0
                } else {
                    gutter.get() + 24.0
                };
                let s = s.left(px(at)).no_underline();
                match kind() {
                    DiffLineType::Added => s.text_color(color::foreground()),
                    DiffLineType::Removed => s.text_color(color::subtle_foreground()),
                    DiffLineType::Context => s.hidden(),
                }
            }),
        )
        .child(view().min_w_0().child(text(move || {
            row.with(|r| match &r.1 {
                Row::Line(l, _) if !l.text.is_empty() => l.text.clone(),
                // An empty line holds its height.
                _ => SharedString::from(" "),
            })
        })))
}

/// The props of [`DiffBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffBlockProps {
    /// The diff's text, read as a unified diff (where `files` is not given).
    #[prop(default)]
    pub diff: Prop<SharedString>,
    /// The files `parse_unified_diff` read, over `diff`.
    pub files: Prop<Option<Vec<DiffFile>>>,
    /// Its size (each file's code block's).
    pub size: Prop<Option<CodeBlockSize>>,
    /// Long lines wrap.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// Its lines' numbers: one column (the default), or old and new.
    #[prop(default)]
    pub numbers: Prop<DiffNumbers>,
    /// A file's lines shown before the rest is asked for; all by default.
    pub lines: Prop<Option<usize>>,
    /// ConversationFind item containing this diff.
    pub find_id: Prop<Option<SharedString>>,
    /// In a file's header, after its counts: e.g. copy, open beside.
    pub actions: Prop<Option<Renderer<DiffFile>>>,
    /// Its words, the fold's too.
    #[prop(default)]
    pub labels: Prop<DiffBlockLabels>,
    /// Pre-formatted `labels.lines(count)` entries indexed by count (for TSX faces).
    #[prop(default)]
    pub lines_labels: Prop<Vec<SharedString>>,
}

/// Walk the same rows as `build`, consuming repeated lines in document order.
/// A hunk header after the first hidden line is part of the folded text too.
fn hidden_match(
    files: &[DiffFile],
    cut: usize,
    found: &super::ConversationMatch,
) -> Option<(usize, usize)> {
    let mut remaining = found.text.as_str();
    let mut offset = 0;
    let mut selected = |row: &str| {
        let Some(at) = remaining.find(row) else {
            return false;
        };
        let start = offset + remaining[..at].encode_utf16().count();
        offset = start + row.encode_utf16().count();
        remaining = &remaining[at + row.len()..];
        start <= found.start as usize && found.end as usize <= offset
    };
    for (index, file) in files.iter().enumerate() {
        let mut line = 0;
        for hunk in &file.hunks {
            if file.hunks.len() > 1 && selected(&hunk.header) {
                return (line > cut).then_some((index, line));
            }
            for row in &hunk.lines {
                if selected(&row.text) {
                    return (line >= cut).then_some((index, line));
                }
                line += 1;
            }
        }
    }
    None
}

/// agentui's `DiffBlock`: a diff in code blocks, one for each file: its
/// name and what it adds and removes in the header, its hunks below.
#[component]
pub fn DiffBlock(props: DiffBlockProps) -> impl IntoElement {
    let find = crate::shell::fold::use_fold_match();
    let files = computed(move || match props.files.get() {
        Some(f) => f,
        None => props.diff.with(|d| parse_unified_diff(d)),
    });
    let reveal = computed(move || {
        let cut = props.lines.get()?;
        let found = find(props.find_id.get().as_deref())?;
        files.with(|files| hidden_match(files, cut, &found))
    });
    let keyed = computed(move || {
        files.with(|f| {
            f.iter()
                .enumerate()
                .map(|(i, f)| (SharedString::from(format!("{i}:{}", f.name)), f.clone()))
                .collect::<Vec<_>>()
        })
    });
    let fold_labels = move || {
        let mut l = props.labels.get().fold();
        let said = props.lines_labels.get();
        if !said.is_empty() {
            let own = l.lines;
            l.lines = Func(Rc::new(move |n: f64| {
                said.get(n as usize)
                    .filter(|s| !s.is_empty())
                    .cloned()
                    .unwrap_or_else(|| own(n))
            }) as Rc<dyn Fn(f64) -> SharedString>);
        }
        l
    };
    view().flex_col().min_w_0().gap_2().child(each(
        move || keyed.get(),
        |f: &(SharedString, DiffFile)| f.0.clone(),
        move |item, index| {
            let file = computed(move || item.with(|f| f.1.clone()));
            let name =
                computed(move || file.with(|f| diff_file_name(f, &props.labels.get().diff())));
            // agentui's `role="group" aria-label={name}` on the file's code block.
            view()
                .min_w_0()
                .role(AccessibilityRole::Group)
                .optional_label(move || Some(name.get()))
                .child(
                    crate::ui::code_block::code_block()
                        .size(move || props.size.get().unwrap_or_default())
                        .lines(move || props.lines.get())
                        .reveal_line(move || {
                            let (file, line) = reveal.get()?;
                            (file == index.get()).then_some(line)
                        })
                        .labels(fold_labels)
                        .child(
                            crate::ui::code_block::code_block_header()
                                .child(
                                    crate::ui::code_block::code_block_title()
                                        .child(
                                            glyph_stroked(|| IconName::File01, None, "2")
                                                .size(px(14.0))
                                                .mr_1(),
                                        )
                                        .child(text(move || name.get())),
                                )
                                .child(
                                    stat_text(
                                        move || file.with(|f| (f.added, f.removed)),
                                        move || props.labels.get().changes,
                                    )
                                    .style_with(move |s| {
                                        if file.with(|f| f.hunks.is_empty()) {
                                            s.hidden()
                                        } else {
                                            s
                                        }
                                    }),
                                )
                                .child(when(
                                    move || props.actions.with(|a| a.is_some()),
                                    move || {
                                        crate::ui::code_block::code_block_actions().child(dynamic(
                                            move || {
                                                let key = item.with(|f| f.0.clone());
                                                props
                                                    .actions
                                                    .get()
                                                    .map(|r| r.render(key, file.get()))
                                            },
                                        ))
                                    },
                                )),
                        )
                        .child(
                            diff_file_content()
                                .file(move || file.get())
                                .labels(move || props.labels.get().diff())
                                .wrap(props.wrap)
                                .numbers(props.numbers),
                        ),
                )
        },
    ))
}

/// A file in a list of the files changed: its counts where they are known
/// (none for a file a command changed), and an `id` where two share a name.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DiffFileSummary {
    /// Its path.
    pub name: SharedString,
    /// Its status.
    pub status: DiffStatus,
    /// Lines it adds, where known.
    pub added: Option<u32>,
    /// Lines it removes, where known.
    pub removed: Option<u32>,
    /// Its own key where two share a name.
    pub id: Option<SharedString>,
}

impl DiffFileSummary {
    /// agentui's `diffFileKey`: its `id`, else its name.
    pub fn key(&self) -> SharedString {
        self.id.clone().unwrap_or_else(|| self.name.clone())
    }
}

impl From<&DiffFile> for DiffFileSummary {
    fn from(f: &DiffFile) -> Self {
        Self {
            name: f.name.clone(),
            status: f.status,
            added: Some(f.added),
            removed: Some(f.removed),
            id: None,
        }
    }
}

fn status_letter(s: DiffStatus) -> &'static str {
    match s {
        DiffStatus::Added => "A",
        DiffStatus::Deleted => "D",
        DiffStatus::Modified => "M",
        DiffStatus::Renamed => "R",
        DiffStatus::Copied => "C",
    }
}

/// The props of [`DiffFileStatus`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffFileStatusProps {
    /// The status.
    #[prop(default)]
    pub status: Prop<DiffStatus>,
    /// Its words (`status`).
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
}

/// agentui's `DiffFileStatus`: a file's status as a small boxed letter:
/// M, A, D, R, C; a screen reader hears the word.
#[component]
pub fn DiffFileStatus(props: DiffFileStatusProps) -> impl IntoElement {
    file_status(
        move || props.status.get(),
        move || props.labels.get().status,
        || false,
    )
}

fn file_status(
    status: impl Fn() -> DiffStatus + Copy + 'static,
    words: impl Fn() -> Status + 'static,
    hidden: impl Fn() -> bool + 'static,
) -> View {
    view()
        .role(AccessibilityRole::Image)
        .optional_label(move || Some((words())(status())))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .ring(px(1.0))
        .ring_inset()
        .style_with(move |s| {
            let s = s
                .rounded(px(number::radius_xs()))
                .ring_color(color::border())
                .font_family(crate::ui::text::mono_family())
                .text_size(px(number::text_2xs()))
                .line_height(LineHeight::Points(px(number::text_2xs())))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color::muted_foreground());
            let s = if coarse() { s.size_5() } else { s.size_4() };
            if hidden() { s.hidden() } else { s }
        })
        .child(text(move || status_letter(status())).accessible(false))
}

/// A DiffFileList's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DiffFileListVariant {
    /// `"list"`: a panel's list, rounded rows, the current one filled.
    #[default]
    List,
    /// `"card"`: rows across a card, the current one marked at its start.
    Card,
}

/// The props of [`DiffFileList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffFileListProps {
    /// The files.
    #[prop(default)]
    pub files: Prop<Vec<DiffFileSummary>>,
    /// The file shown, by its `id`, else its name.
    pub current: Prop<Option<SharedString>>,
    /// Its rows pick a file (agentui's `onSelect` given: a TSX face sets it).
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// `"list"` or `"card"`.
    #[prop(default)]
    pub variant: Prop<DiffFileListVariant>,
    /// Long paths wrap, not cut short.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// Its words (`status`).
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
}

/// The events of a [`DiffFileList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiffFileListEvent {
    /// A file was picked: its `id`, else its name.
    #[args(id)]
    Select(SharedString),
}

/// agentui's `DiffFileList`: the files a diff changes, one row each.
#[component]
pub fn DiffFileList(props: DiffFileListProps, cx: Scope<DiffFileListEvent>) -> impl IntoElement {
    file_list(
        move || props.files.get(),
        move || props.current.get(),
        move || props.pressable.get(),
        move || props.variant.get(),
        move || props.wrap.get(),
        move || props.labels.get(),
        move |id| cx.emit(DiffFileListEvent::Select(id)),
    )
}

#[allow(clippy::too_many_arguments)]
fn file_list(
    files: impl Fn() -> Vec<DiffFileSummary> + 'static,
    current: impl Fn() -> Option<SharedString> + Copy + 'static,
    pressable: impl Fn() -> bool + Copy + 'static,
    variant: impl Fn() -> DiffFileListVariant + Copy + 'static,
    wrap: impl Fn() -> bool + Copy + 'static,
    labels: impl Fn() -> DiffLabels + Copy + 'static,
    select: impl Fn(SharedString) + Copy + 'static,
) -> View {
    view().flex_col().min_w_0().child(each(
        files,
        |f: &DiffFileSummary| f.key(),
        move |file, index| {
            let key = computed(move || file.with(|f| f.key()));
            let is_current = move || current().is_some_and(|c| c == key.get());
            let card = move || variant() == DiffFileListVariant::Card;
            let name = computed(move || file.with(|f| f.name.clone()));
            let slash = move || name.with(|n| n.rfind('/'));
            let content = move |row: View| {
                row.child(file_status(
                    move || file.with(|f| f.status),
                    move || labels().status,
                    move || card() && coarse(),
                ))
                .child(
                    text("")
                        .flex_1()
                        .min_w_0()
                        .style_with(move |s| if wrap() { s } else { s.truncate() })
                        .child(
                            text(move || {
                                name.with(|n| {
                                    SharedString::from(
                                        n[..slash().map_or(0, |i| i + 1)].to_string(),
                                    )
                                })
                            })
                            .style_with(move |s| {
                                s.text_color(if is_current() && !coarse() {
                                    color::muted_foreground()
                                } else {
                                    color::subtle_foreground()
                                })
                            }),
                        )
                        .child(text(move || {
                            name.with(|n| {
                                SharedString::from(n[slash().map_or(0, |i| i + 1)..].to_string())
                            })
                        })),
                )
                .child(
                    text(move || {
                        file.with(|f| match (f.added, f.removed) {
                            (Some(a), Some(r)) => SharedString::from(format!("+{a} −{r}")),
                            _ => SharedString::default(),
                        })
                    })
                    .flex_shrink_0()
                    .tabular_nums()
                    .style_with(move |s| {
                        let s = if coarse() {
                            s.text_size(px(number::text_2sm()))
                                .line_height(LineHeight::Points(px(number::leading_2sm())))
                        } else {
                            s.text_size(px(number::text_2xs()))
                                .line_height(LineHeight::Points(px(number::leading_2xs())))
                        };
                        let s = s.text_color(if is_current() {
                            color::muted_foreground()
                        } else {
                            color::subtle_foreground()
                        });
                        if file.with(|f| f.added.is_some() && f.removed.is_some()) {
                            s
                        } else {
                            s.hidden()
                        }
                    }),
                )
            };
            let row_style = move |s: StyleRefinement| {
                let s = s
                    .flex_row()
                    .w_full()
                    .min_w_0()
                    .gap_2()
                    .text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
                    .text_color(if is_current() || coarse() {
                        color::foreground()
                    } else {
                        color::muted_foreground()
                    });
                let s = if wrap() {
                    s.items_start().py_1()
                } else {
                    s.items_center()
                };
                if card() {
                    let s = if coarse() {
                        s.min_h_12().px_4()
                    } else {
                        s.min_h_9().px_3()
                    };
                    let s = if coarse() && index.get() > 0 {
                        s.border_t(px(1.0)).border_color(color::border())
                    } else {
                        s
                    };
                    if is_current() {
                        s.bg(color::sidebar())
                            .shadow(mark_start())
                            .dark(|s| s.bg(color::muted().opacity(0.5)))
                    } else {
                        s
                    }
                } else {
                    let s = if coarse() { s.min_h_12() } else { s.min_h_8() };
                    let s = s.px_2().rounded(px(number::radius_md()));
                    if is_current() {
                        s.bg(color::muted())
                    } else {
                        s
                    }
                }
            };
            let hover = move |s: StyleRefinement| {
                let s = s.text_color(color::foreground());
                if card() {
                    s.bg(color::sidebar())
                        .dark(|s| s.bg(color::muted().opacity(0.5)))
                } else {
                    s.bg(color::muted())
                }
            };
            view().min_w_0().child(
                when(pressable, move || {
                    // Named as agentui's row reads: its status's words (the letter is
                    // hidden), its path, its counts.
                    let spoken = move || {
                        file.with(|f| {
                            let mut said = format!("{} {}", (labels().status)(f.status), f.name);
                            if let (Some(a), Some(r)) = (f.added, f.removed) {
                                said.push_str(&format!(" +{a} −{r}"));
                            }
                            Some(SharedString::from(said))
                        })
                    };
                    nsh_base::button()
                        .accessibility_label(spoken)
                        .selected(is_current)
                        .on_press(move || select(key.get_untracked()))
                        .outline_none()
                        .style_with(row_style)
                        .hover(move |s| s.style_with(hover))
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                        })
                        .child(content(
                            view().flex_row().flex_1().min_w_0().gap_2().items_center(),
                        ))
                })
                .otherwise(move || {
                    content(view().style_with(row_style).hover(move |s| {
                        s.style_with(move |s| if card() || !card() { hover(s) } else { s })
                    }))
                }),
            )
        },
    ))
}

/// `shadow-mark-start`: a 1.5-point bar of the foreground at a row's start.
fn mark_start() -> Vec<nsh_core::BoxShadow> {
    let c = color::foreground();
    vec![nsh_core::BoxShadow {
        offset_x: px(1.5),
        offset_y: px(0.0),
        blur: px(0.0),
        spread: px(0.0),
        color: (if dark() { c.dark } else { c.light }).into(),
        inset: true,
    }]
}

/// The props of [`DiffFilesCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffFilesCardProps {
    /// The files.
    #[prop(default)]
    pub files: Prop<Vec<DiffFileSummary>>,
    /// The file shown.
    pub current: Prop<Option<SharedString>>,
    /// Its rows pick a file (agentui's `onSelect` given).
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// At the header's end: e.g. a button that opens the changes.
    pub action: Prop<Option<Slot>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<DiffLabels>,
}

/// The events of a [`DiffFilesCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiffFilesCardEvent {
    /// A file was picked.
    #[args(name)]
    Select(SharedString),
}

/// agentui's `DiffFilesCard`: a message's card of the files a turn
/// changed, "3 files changed +18 −3" and the app's action over a
/// `DiffFileList` of them.
#[component]
pub fn DiffFilesCard(props: DiffFilesCardProps, cx: Scope<DiffFilesCardEvent>) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Muted);
    let title = move || (props.labels.get().files_changed)(props.files.with(Vec::len) as f64);
    // agentui's `<section aria-labelledby>`: a region named by its heading.
    view()
        .role(AccessibilityRole::Region)
        .optional_label(move || Some(title()))
        .flex_col()
        .min_w_0()
        .overflow_hidden()
        .border_1()
        .style_with(|s| {
            s.border_color(color::border()).rounded(px(if coarse() {
                number::radius_2xl()
            } else {
                number::radius_xl()
            }))
        })
        .child(
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .border_b(px(1.0))
                .pe_2()
                .style_with(|s| {
                    let s = s
                        .border_color(color::border())
                        .text_color(color::muted_foreground());
                    if coarse() {
                        s.h_11()
                            .ps_4()
                            .bg(color::sidebar())
                            .dark(|s| s.bg(color::muted().opacity(0.5)))
                            .text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(number::leading_sm())))
                    } else {
                        s.h_9()
                            .ps_3()
                            .text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                    }
                })
                .child(
                    glyph_stroked(|| IconName::FileDiff, None, "2")
                        .size(px(14.0))
                        .flex_shrink_0(),
                )
                .child(
                    text(title)
                        .role(AccessibilityRole::Header)
                        .min_w_0()
                        .truncate()
                        .style_with(|s| {
                            if coarse() {
                                s.font_weight(FontWeight::MEDIUM)
                                    .text_color(color::foreground())
                            } else {
                                s.font_weight(FontWeight::NORMAL)
                            }
                        }),
                )
                .child(
                    stat_text(
                        move || props.files.with(|f| diff_totals(f)),
                        move || props.labels.get().changes,
                    )
                    .style_with(|s| {
                        if coarse() {
                            s.ms(Length::Auto)
                                .text_size(px(number::text_2sm()))
                                .line_height(LineHeight::Points(px(number::leading_2sm())))
                        } else {
                            s
                        }
                    }),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .style_with(|s| if coarse() { s } else { s.ms(Length::Auto) })
                        .child(props.action.place(|e| e)),
                ),
        )
        .child(file_list(
            move || props.files.get(),
            move || props.current.get(),
            move || props.pressable.get(),
            || DiffFileListVariant::Card,
            || false,
            move || props.labels.get(),
            move |id| cx.emit(DiffFilesCardEvent::Select(id)),
        ))
}
