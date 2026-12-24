//! CodeViewer: agentui's `src/components/code-viewer.tsx`, written by hand
//! on nsh-base's
//! `Editor`, read-only: agentui renders every line of a `<pre>` (memoized
//! per line), colours them with Shiki, folds by indentation and draws its
//! find's matches as CSS highlights near the view. The editor lays out only
//! the rows in view, colours, numbers, wraps and folds natively; the folds
//! are agentui's own indentation ranges (`fold_ranges`), the matches and
//! the one gone to agentui's (`text_matches`, `:120`), drawn by the
//! editor's search highlight and its selection, the line gone to by a
//! decoration.
// tsx2rs-override: src/components/code-viewer.tsx#CodeViewer
// source-sha256: 892bf9c9429d28102b6ffe14e34f87d002ac1f64c06e92e0be14f3a39bd1f1e3
// source-rev: 00d0a93

use nsh_base::{
    EditorApi, EditorBounds, EditorClasses, EditorDecoration, EditorFoldRange, EditorPosition,
    EditorRange, EditorSearch, EditorSelection,
};
use nsh_core::{keymap::When, prelude::*};

use super::{
    conversation_find::text_matches,
    copy_button::{CopyButtonLabels, copy_button},
    viewer::{
        ViewerLabels, ViewerPathSegment, viewer_find, viewer_frame, viewer_status_button,
        viewer_status_separator, viewer_status_text, viewer_tool,
    },
};
use crate::{
    conversation::highlight::{CodeLine, CodeToken, use_highlighted_code},
    func::Func,
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        code_block::{code_block, code_block_actions, code_block_header, code_block_title},
        icon::{IconName, glyph_stroked},
        toggle::{ToggleSize, toggle},
        tooltip::tooltip,
    },
};

/// Past this many lines nothing folds (agentui's `foldLimit`).
pub const FOLD_LIMIT: usize = 20_000;

fn indent_of(line: &str) -> Option<usize> {
    let mut width = 0;
    for c in line.chars() {
        match c {
            ' ' => width += 1,
            '\t' => width += 4,
            _ => return Some(width),
        }
    }
    None
}

/// agentui's `foldRanges`: where code folds by its indentation (VS Code's
/// default), each a line (from 1) and the last it hides.
pub fn fold_ranges(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    if lines.len() > FOLD_LIMIT {
        return ranges;
    }
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut filled = 0;
    let close = |indent: isize,
                 open: &mut Vec<(usize, usize)>,
                 ranges: &mut Vec<(usize, usize)>,
                 filled: usize| {
        while let Some(&(i, line)) = open.last() {
            if (i as isize) < indent {
                break;
            }
            open.pop();
            if filled > line {
                ranges.push((line, filled));
            }
        }
    };
    for (index, line) in lines.iter().enumerate() {
        let Some(indent) = indent_of(line) else {
            continue;
        };
        close(indent as isize, &mut open, &mut ranges, filled);
        open.push((indent, index + 1));
        filled = index + 1;
    }
    close(-1, &mut open, &mut ranges, filled);
    ranges.sort_unstable();
    ranges
}

/// A JSON value, its object keys in order and its numbers and strings as
/// written.
enum Json<'a> {
    Atom(&'a str),
    List(Vec<Json<'a>>),
    Object(Vec<(&'a str, Json<'a>)>),
}

fn parse_json(s: &str) -> Option<Json<'_>> {
    fn ws(s: &str, at: &mut usize) {
        while s
            .as_bytes()
            .get(*at)
            .is_some_and(|b| b" \t\r\n".contains(b))
        {
            *at += 1;
        }
    }
    fn string<'a>(s: &'a str, at: &mut usize) -> Option<&'a str> {
        let b = s.as_bytes();
        if b.get(*at) != Some(&b'"') {
            return None;
        }
        let start = *at;
        *at += 1;
        while let Some(&c) = b.get(*at) {
            match c {
                b'\\' => *at += 2,
                b'"' => {
                    *at += 1;
                    return Some(&s[start..*at]);
                }
                c if c < 0x20 => return None,
                _ => *at += 1,
            }
        }
        None
    }
    fn value<'a>(s: &'a str, at: &mut usize) -> Option<Json<'a>> {
        ws(s, at);
        let b = s.as_bytes();
        match *b.get(*at)? {
            b'{' => {
                *at += 1;
                let mut fields = Vec::new();
                ws(s, at);
                if b.get(*at) == Some(&b'}') {
                    *at += 1;
                    return Some(Json::Object(fields));
                }
                loop {
                    ws(s, at);
                    let key = string(s, at)?;
                    ws(s, at);
                    (b.get(*at) == Some(&b':')).then_some(())?;
                    *at += 1;
                    fields.push((key, value(s, at)?));
                    ws(s, at);
                    match b.get(*at)? {
                        b',' => *at += 1,
                        b'}' => {
                            *at += 1;
                            return Some(Json::Object(fields));
                        }
                        _ => return None,
                    }
                }
            }
            b'[' => {
                *at += 1;
                let mut items = Vec::new();
                ws(s, at);
                if b.get(*at) == Some(&b']') {
                    *at += 1;
                    return Some(Json::List(items));
                }
                loop {
                    items.push(value(s, at)?);
                    ws(s, at);
                    match b.get(*at)? {
                        b',' => *at += 1,
                        b']' => {
                            *at += 1;
                            return Some(Json::List(items));
                        }
                        _ => return None,
                    }
                }
            }
            b'"' => string(s, at).map(Json::Atom),
            _ => {
                let start = *at;
                while b
                    .get(*at)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c))
                {
                    *at += 1;
                }
                let atom = &s[start..*at];
                let number = atom.parse::<f64>().is_ok()
                    && !atom.starts_with('+')
                    && !atom.ends_with('.')
                    && !atom.contains("inf")
                    && !atom.contains("nan");
                (matches!(atom, "true" | "false" | "null") || number).then_some(Json::Atom(atom))
            }
        }
    }
    let mut at = 0;
    let v = value(s, &mut at)?;
    ws(s, &mut at);
    (at == s.len()).then_some(v)
}

fn write_json(v: &Json, depth: usize, out: &mut String) {
    let pad = |d: usize, out: &mut String| out.push_str(&"  ".repeat(d));
    match v {
        Json::Atom(a) => out.push_str(a),
        Json::List(items) if items.is_empty() => out.push_str("[]"),
        Json::Object(fields) if fields.is_empty() => out.push_str("{}"),
        Json::List(items) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                pad(depth + 1, out);
                write_json(item, depth + 1, out);
                out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
            }
            pad(depth, out);
            out.push(']');
        }
        Json::Object(fields) => {
            out.push_str("{\n");
            for (i, (k, item)) in fields.iter().enumerate() {
                pad(depth + 1, out);
                out.push_str(k);
                out.push_str(": ");
                write_json(item, depth + 1, out);
                out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
            }
            pad(depth, out);
            out.push('}');
        }
    }
}

/// agentui's `formatJson`: JSON indented by two when it parses and is not
/// so already; else none.
pub fn format_json(code: &str) -> Option<String> {
    let v = parse_json(code)?;
    let mut out = String::new();
    write_json(&v, 0, &mut out);
    (out != code.trim_end()).then_some(out)
}

/// agentui's `lineOf`: `:120` goes to line 120, within the lines.
pub fn line_of(query: &str, count: usize) -> Option<usize> {
    let rest = query.trim().strip_prefix(':')?.trim_start();
    (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then(|| {
        rest.parse::<usize>()
            .unwrap_or(usize::MAX)
            .clamp(1, count.max(1))
    })
}

fn is_json(lang: &str) -> bool {
    matches!(
        lang.to_ascii_lowercase().as_str(),
        "json" | "jsonc" | "json5" | "geojson"
    )
}

/// agentui's `LineVariant`: a line's look, the app's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeLineVariant {
    /// Added by an edit.
    #[default]
    Added,
    /// Removed by one.
    Removed,
    /// Pointed at.
    Highlighted,
}

/// A line's look (agentui's `lineVariant(line)`, as data).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
pub struct CodeLineLook {
    /// The line, from 1.
    pub line: u32,
    /// Its look.
    pub variant: CodeLineVariant,
}

/// agentui's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CodeViewerVariant {
    /// A code block with its header.
    #[default]
    Default,
    /// A viewer's, in a frame of its own.
    Embedded,
}

/// agentui's "3 of 12".
pub type SayMatches = dyn Fn(f64, f64) -> SharedString;

/// agentui's `CodeViewerLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CodeViewerLabels {
    /// Its `find`.
    #[prop(default = CodeViewerLabels::default().find)]
    pub find: SharedString,
    /// Its `findHint`.
    #[prop(default = CodeViewerLabels::default().find_hint)]
    pub find_hint: SharedString,
    /// Its `previous`.
    #[prop(default = CodeViewerLabels::default().previous)]
    pub previous: SharedString,
    /// Its `next`.
    #[prop(default = CodeViewerLabels::default().next)]
    pub next: SharedString,
    /// Its `closeFind`.
    #[prop(default = CodeViewerLabels::default().close_find)]
    pub close_find: SharedString,
    /// Its `matches`.
    #[prop(default = CodeViewerLabels::default().matches)]
    pub matches: Func<SayMatches>,
    /// Its `noMatches`.
    #[prop(default = CodeViewerLabels::default().no_matches)]
    pub no_matches: SharedString,
    /// Its `line`: "Line 120".
    #[prop(default = CodeViewerLabels::default().line)]
    pub line: Func<dyn Fn(f64) -> SharedString>,
    /// Its `wrap`.
    #[prop(default = CodeViewerLabels::default().wrap)]
    pub wrap: SharedString,
    /// Its `format`.
    #[prop(default = CodeViewerLabels::default().format)]
    pub format: SharedString,
    /// Its `fold`.
    #[prop(default = CodeViewerLabels::default().fold)]
    pub fold: SharedString,
    /// Its `unfold`.
    #[prop(default = CodeViewerLabels::default().unfold)]
    pub unfold: SharedString,
    /// Its `copy`.
    #[prop(default = CodeViewerLabels::default().copy)]
    pub copy: SharedString,
    /// Its `copied`.
    #[prop(default = CodeViewerLabels::default().copied)]
    pub copied: SharedString,
    /// Its `lines`: "12 lines".
    #[prop(default = CodeViewerLabels::default().lines)]
    pub lines: Func<dyn Fn(f64) -> SharedString>,
}

impl Default for CodeViewerLabels {
    fn default() -> Self {
        use std::rc::Rc;
        Self {
            find: "Find".into(),
            find_hint: "Find, or :line".into(),
            previous: "Previous match".into(),
            next: "Next match".into(),
            close_find: "Close find".into(),
            matches: Func(Rc::new(|c: f64, n: f64| format!("{c} of {n}").into())),
            no_matches: "No results".into(),
            line: Func(Rc::new(|l: f64| {
                format!("Line {}", crate::js::locale_number(l)).into()
            })),
            wrap: "Wrap lines".into(),
            format: "Format JSON".into(),
            fold: "Fold".into(),
            unfold: "Unfold".into(),
            copy: "Copy".into(),
            copied: "Copied".into(),
            lines: Func(Rc::new(|n: f64| {
                if n == 1.0 {
                    "1 line".into()
                } else {
                    format!("{} lines", crate::js::locale_number(n)).into()
                }
            })),
        }
    }
}

/// The props of [`CodeViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeViewerProps {
    /// agentui's `code`.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Its `language`; else the title's extension.
    pub language: Prop<Option<SharedString>>,
    /// Its `title` in its header.
    pub title: Prop<Option<SharedString>>,
    /// Its `wrap`: the app's to keep.
    pub wrap: Prop<Option<bool>>,
    /// Its `defaultWrap`.
    #[prop(default)]
    pub default_wrap: Prop<bool>,
    /// Its `defaultFormatted`: JSON shown formatted at first.
    #[prop(default)]
    pub default_formatted: Prop<bool>,
    /// agentui's `lineVariant`, as the lines that have a look.
    #[prop(default)]
    pub line_variants: Prop<Vec<CodeLineLook>>,
    /// Its `folding` (default true).
    #[prop(default = true)]
    pub folding: Prop<bool>,
    /// Its `labels`: the viewer's words.
    #[prop(default)]
    pub labels: Prop<CodeViewerLabels>,
    /// Embedded, the frame's words.
    #[prop(default)]
    pub frame_labels: Prop<ViewerLabels>,
    /// Its `variant`.
    #[prop(default)]
    pub variant: Prop<CodeViewerVariant>,
    /// Its `actions`: more buttons before its own.
    pub actions: Prop<Option<Slot>>,
    /// Its `controls`: embedded, after Wrap in the status bar.
    pub controls: Prop<Option<Slot>>,
    /// Embedded, the frame's `name` (else the title).
    pub name: Prop<Option<SharedString>>,
    /// Embedded, the frame's `path`.
    #[prop(default)]
    pub path: Prop<Vec<ViewerPathSegment>>,
    /// Embedded, the frame's `details`.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Embedded, the frame's `menu`.
    pub menu: Prop<Option<Slot>>,
    /// Embedded, the frame's `start`.
    pub start: Prop<Option<Slot>>,
    /// Embedded, the frame's `download` URL.
    pub download: Prop<Option<SharedString>>,
    /// Embedded: whether the app listens to `onBack`.
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// Embedded: whether the app listens to `onForward`.
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// Embedded: whether the app listens to `onDownload`.
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// Embedded: whether the app listens to `onAddToChat`.
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// `labels.matches` as text, `\u{1}` the match and `\u{2}` the count
    /// (port-only: a TSX caller's function, which its face says so).
    pub matches_template: Prop<Option<SharedString>>,
    /// `labels.line` as text, `\u{1}` the line (port-only).
    pub line_template: Prop<Option<SharedString>>,
    /// `labels.lines` as text, `\u{1}` the count (port-only).
    pub lines_template: Prop<Option<SharedString>>,
}

/// A template's markers filled.
fn fill(template: &str, first: f64, second: f64) -> SharedString {
    template
        .replace('\u{1}', &first.to_string())
        .replace('\u{2}', &second.to_string())
        .into()
}

/// The events of a [`CodeViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeViewerEvent {
    /// Wrapped or not (`onWrapChange`).
    #[args(wrap)]
    WrapChange(bool),
    /// The frame's `onBack`.
    Back,
    /// The frame's `onForward`.
    Forward,
    /// The frame's `onDownload`.
    Download,
    /// The frame's `onAddToChat`.
    AddToChat,
    /// The frame's `onSelectSegment`.
    #[args(index)]
    SelectSegment(f64),
}

/// Methods exposed on a [`CodeViewer`] ref, forwarding geometry and fold
/// queries to the underlying `nsh_base::Editor`.
pub struct CodeViewerMethods {
    editor: ComponentRef<nsh_base::Editor>,
}

#[methods]
impl CodeViewerMethods {
    /// Focuses the editor.
    pub fn focus(&self) {
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.focus();
        }
    }

    /// Blurs the editor.
    pub fn blur(&self) {
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.blur();
        }
    }

    /// Folds the lines under `line` (0-based).
    pub fn fold(&self, line: u32) {
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.fold(line);
        }
    }

    /// Unfolds `line` (0-based).
    pub fn unfold(&self, line: u32) {
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.unfold(line);
        }
    }

    /// Returns the folded ranges.
    pub fn folds(&self) -> Vec<EditorFoldRange> {
        self.editor
            .api::<EditorApi>()
            .map(|api| api.folds())
            .unwrap_or_default()
    }

    /// Returns the current selections.
    pub fn selections(&self) -> Vec<EditorSelection> {
        self.editor
            .api::<EditorApi>()
            .map(|api| api.selections())
            .unwrap_or_default()
    }

    /// Returns the current scroll offset.
    pub fn scroll_offset(&self) -> Point<Points> {
        self.editor
            .api::<EditorApi>()
            .map(|api| api.scroll_offset())
            .unwrap_or_default()
    }

    /// Sets the scroll offset.
    pub fn set_scroll_offset(&self, offset: Point<Points>) {
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.set_scroll_offset(offset);
        }
    }

    /// Returns the measured bounds for `range`.
    pub fn range_bounds(&self, range: EditorRange) -> Vec<EditorBounds> {
        self.editor
            .api::<EditorApi>()
            .map(|api| api.range_bounds(range))
            .unwrap_or_default()
    }

    /// Returns the visible text range in the viewport.
    pub fn visible_range(&self) -> EditorRange {
        self.editor
            .api::<EditorApi>()
            .map(|api| api.visible_range())
            .unwrap_or_else(|| {
                EditorRange::new(EditorPosition::new(0, 0), EditorPosition::new(0, 0))
            })
    }
}

/// agentui's `CodeViewer`.
#[component(methods = CodeViewerMethods)]
pub fn CodeViewer(props: CodeViewerProps, cx: Scope<CodeViewerEvent>) -> impl IntoElement {
    let labels = move || {
        let mut l = props.labels.get();
        if let Some(t) = props.matches_template.get() {
            l.matches = Func(std::rc::Rc::new(move |c: f64, n: f64| fill(&t, c, n)));
        }
        if let Some(t) = props.line_template.get() {
            l.line = Func(std::rc::Rc::new(move |n: f64| fill(&t, n, 0.0)));
        }
        if let Some(t) = props.lines_template.get() {
            l.lines = Func(std::rc::Rc::new(move |n: f64| fill(&t, n, 0.0)));
        }
        l
    };
    let own_wrap = signal(untracked(|| props.default_wrap.get()));
    let wrap = move || props.wrap.get().unwrap_or(own_wrap.get());
    let set_wrap = move |next: bool| {
        own_wrap.set(next);
        cx.emit(CodeViewerEvent::WrapChange(next));
    };
    let named = move || props.title.get().or_else(|| props.name.get());
    let lang = computed(move || {
        props.language.get().unwrap_or_else(|| {
            named()
                .filter(|n| n.contains('.'))
                .and_then(|n| {
                    n.rsplit('.')
                        .next()
                        .map(|e| SharedString::from(e.to_string()))
                })
                .unwrap_or_default()
        })
    });
    let pretty = computed(move || {
        let l = lang.get();
        is_json(&l)
            .then(|| props.code.with(|c| format_json(c)))
            .flatten()
            .map(SharedString::from)
    });
    let own_formatted = signal(untracked(|| props.default_formatted.get()));
    let formatted = move || own_formatted.get() && pretty.with(Option::is_some);
    let text_of = computed(move || {
        if formatted() {
            pretty.get().unwrap_or_default()
        } else {
            props.code.get()
        }
    });
    // Its lines, a last newline dropped.
    let lines = computed(move || {
        text_of.with(|t| {
            t.strip_suffix('\n')
                .unwrap_or(t)
                .split('\n')
                .map(|l| SharedString::from(l.to_string()))
                .collect::<Vec<_>>()
        })
    });
    let folds = computed(move || {
        if !props.folding.get() {
            return Vec::new();
        }
        lines.with(|l| {
            let refs: Vec<&str> = l.iter().map(|s| s.as_str()).collect();
            fold_ranges(&refs)
                .into_iter()
                .map(|(a, b)| EditorFoldRange::new(a as u32 - 1, b as u32 - 1))
                .collect::<Vec<_>>()
        })
    });

    let finding = signal(false);
    let query = signal(SharedString::default());
    let step = signal(0i64);
    let goto = computed(move || {
        if finding.get() {
            query.with(|q| line_of(q, lines.with(Vec::len)))
        } else {
            None
        }
    });
    let term = computed(move || query.with(|q| q.trim().to_string()));
    // Each match: its line (from 0) and its UTF-16 columns.
    let hits = computed(move || {
        if !finding.get() || goto.get().is_some() {
            return Vec::new();
        }
        let t = term.get();
        if t.is_empty() {
            return Vec::new();
        }
        lines.with(|l| {
            l.iter()
                .enumerate()
                .flat_map(|(i, line)| {
                    text_matches(line, &t)
                        .into_iter()
                        .map(move |(a, b)| (i as u32, a as u32, b as u32))
                })
                .collect::<Vec<_>>()
        })
    });
    let at = computed(move || {
        let n = hits.with(Vec::len) as i64;
        (n > 0).then(|| (step.get() % n + n) % n)
    });
    let hit = move || {
        at.get()
            .and_then(|a| hits.with(|h| h.get(a as usize).copied()))
    };
    // The line gone to, from 1.
    let current = computed(move || current_line(goto.get(), hit()));

    let editor = component_ref::<nsh_base::Editor>();
    cx.methods(CodeViewerMethods { editor });
    // To the match or line gone to: in the middle; the match selected, as
    // the editor's current match.
    effect(move || {
        let target = current.get();
        let h = hit();
        untracked(move || {
            let Some(api) = editor.api::<EditorApi>() else {
                return;
            };
            if let Some((line, a, b)) = h {
                api.set_selections(vec![EditorSelection::new(
                    EditorPosition::new(line, a),
                    EditorPosition::new(line, b),
                )]);
                api.reveal_position(EditorPosition::new(line, a), true);
            } else if let Some(line) = target {
                let pos = EditorPosition::new(line as u32 - 1, 0);
                api.set_selections(vec![EditorSelection::new(pos, pos)]);
                api.reveal_position(pos, true);
            }
        });
    });
    let status = move || {
        let l = labels();
        if term.with(String::is_empty) {
            SharedString::default()
        } else if let Some(g) = goto.get() {
            (l.line)(g as f64)
        } else if hits.with(Vec::is_empty) {
            l.no_matches
        } else {
            (l.matches)(
                at.get().unwrap_or(0) as f64 + 1.0,
                hits.with(Vec::len) as f64,
            )
        }
    };
    let open_find = move || {
        finding.set(true);
    };
    let close_find = move || {
        finding.set(false);
        if let Some(api) = editor.api::<EditorApi>() {
            api.focus();
        }
    };
    // Ctrl+F or ⌘F while the focus is in it: its find, not the page's.
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            };
            on_key_with("cmd+f", keys, move |_| open_find());
            on_key_with("ctrl+f", keys, move |_| open_find());
        });
    });

    let highlighted = use_highlighted_code(move || text_of.get(), move || lang.get());
    let syntax = computed(move || highlighted.with(|lines| syntax_spans(lines)));
    // A selected search match has no caret row in the editor. Give the
    // entire line its own decoration, independent of the token ranges.
    let decorations = move || {
        let current = current.get();
        let formatted = formatted();
        props.line_variants.with(|variants| {
            syntax.with(|tokens| {
                let mut spans = Vec::with_capacity(tokens.len() + variants.len() + 1);
                for &(range, class) in tokens {
                    let mut token = EditorDecoration::default();
                    token.range = range;
                    token.class = Some(class.into());
                    spans.push(token);
                }
                decorate_lines(&mut spans, variants, formatted, current);
                spans
            })
        })
    };
    let classes = editor_classes();
    let embedded = move || props.variant.get() == CodeViewerVariant::Embedded;
    let body = move || {
        nsh_base::editor()
            .component_ref(&editor)
            .test_id("code-editor")
            .value(move || Some(text_of.get()))
            .language(move || Some(lang.get()))
            .highlighting(false)
            .read_only(true)
            .line_numbers(true)
            .soft_wrap(wrap)
            .folding(move || props.folding.get())
            .fold_ranges(move || Some(folds.get()))
            .indent_guides(false)
            .active_line(false)
            .font_family(Some(crate::ui::text::mono_family()))
            .font_size(move || px(if embedded() { 12.0 } else { 13.0 }))
            .line_height(px(20.0))
            .search(move || {
                let t = term.get();
                (!hits.with(Vec::is_empty)).then(|| EditorSearch::new(t))
            })
            .decorations(decorations)
            .classes(classes.clone())
            .accessibility_label(named)
            // A block's code is as tall as its lines (agentui's `<pre>`),
            // shrinking where its place is shorter; a viewer's fills it.
            .min_rows(move || (!embedded()).then_some(1))
            .max_rows(move || (!embedded()).then(|| lines.with(Vec::len) as u32))
            .flex_1()
            .flex_shrink(1.0)
            .min_h_0()
    };
    let find = move || {
        when(
            move || finding.get(),
            move || {
                viewer_find()
                    .test_id("code-find")
                    .value(move || query.get())
                    .on_value_change(move |v: &SharedString| {
                        query.set(v.clone());
                        step.set(0);
                    })
                    .status(text(status))
                    .on_step(move |by: &f64| step.update(|s| *s += *by as i64))
                    .can_step(move || !hits.with(Vec::is_empty))
                    .has_close(true)
                    .on_close(close_find)
                    .label(move || labels().find)
                    .previous_label(move || labels().previous)
                    .next_label(move || labels().next)
                    .close_label(move || labels().close_find)
                    .map(|f| if embedded() { f } else { f.top(px(44.0)) })
            },
        )
    };
    let format_tool = move || {
        when(
            move || pretty.with(Option::is_some),
            move || {
                viewer_tool()
                    .label(move || labels().format)
                    .pressed(move || Some(formatted()))
                    .on_press(move || own_formatted.update(|f| *f = !*f))
                    .child(glyph_stroked(|| IconName::Code, None, "2").size(px(16.0)))
            },
        )
    };
    let copy = move || {
        copy_button().value(move || text_of.get()).labels(move || {
            let l = labels();
            CopyButtonLabels {
                copy: l.copy,
                copied: l.copied,
                ..CopyButtonLabels::default()
            }
        })
    };

    view()
        .element_ref(&root)
        // The TSX library's surface: a press focuses the code.
        .test_id("code-surface")
        .on_press(move || {
            if let Some(api) = editor.api::<EditorApi>() {
                api.focus();
            }
        })
        .relative()
        .flex_col()
        .min_h_0()
        .min_w_0()
        .flex_shrink(1.0)
        // agentui's `embedded && "flex-1"`.
        .style_with(move |s| {
            if embedded() {
                s.flex_grow(1.0).basis(px(0.0))
            } else {
                s
            }
        })
        .child(dynamic(move || {
            if embedded() {
                viewer_frame()
                    .flex_1()
                    .name(move || named().unwrap_or_default())
                    .path(props.path)
                    .download(props.download)
                    .menu(props.menu.place(|e| e))
                    .start(props.start.place(|e| e))
                    .tools(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_0p5()
                            .child(props.actions.place(|e| e))
                            .child(format_tool())
                            .child(
                                viewer_tool()
                                    .label(move || labels().find)
                                    .expanded(move || Some(finding.get()))
                                    .on_press(open_find)
                                    .child(
                                        glyph_stroked(|| IconName::Search01, None, "2")
                                            .size(px(16.0)),
                                    ),
                            )
                            .child(copy()),
                    )
                    .controls(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_0p5()
                            .child(when(
                                move || current.get().is_some(),
                                move || {
                                    [
                                        viewer_status_text()
                                            .child(text(move || {
                                                (labels().line)(current.get().unwrap_or(1) as f64)
                                            }))
                                            .into_element(),
                                        viewer_status_separator().into_element(),
                                    ]
                                },
                            ))
                            .child(
                                viewer_status_button()
                                    .pressed(move || Some(wrap()))
                                    .on_press(move || set_wrap(!wrap()))
                                    .child(text(move || labels().wrap)),
                            )
                            .child(when(
                                move || props.controls.with(Option::is_some),
                                move || {
                                    [
                                        viewer_status_separator().into_element(),
                                        props.controls.place(|e| e).into_element(),
                                    ]
                                },
                            )),
                    )
                    .has_back(props.has_back)
                    .has_forward(props.has_forward)
                    .has_download(props.has_download)
                    .has_add_to_chat(props.has_add_to_chat)
                    .labels(props.frame_labels)
                    .on_back(move || cx.emit(CodeViewerEvent::Back))
                    .on_forward(move || cx.emit(CodeViewerEvent::Forward))
                    .on_download(move || cx.emit(CodeViewerEvent::Download))
                    .on_add_to_chat(move || cx.emit(CodeViewerEvent::AddToChat))
                    .on_select_segment(move |i: &f64| cx.emit(CodeViewerEvent::SelectSegment(*i)))
                    .facts(move || {
                        let mut f = vec![
                            SharedString::from(lang.get().to_uppercase()),
                            (labels().lines)(lines.with(Vec::len) as f64),
                        ];
                        f.extend(props.details.get());
                        f
                    })
                    .child(
                        view()
                            .relative()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .child(find())
                            .child(body()),
                    )
                    .into_element()
            } else {
                let tip = |label: SharedString| tooltip().child(text(label));
                view()
                    .relative()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(find())
                    .child(
                        code_block()
                            .min_h_0()
                            .flex_1()
                            .child(
                                code_block_header()
                                    .child(when(
                                        move || props.title.with(Option::is_some),
                                        move || {
                                            code_block_title().child(text(move || {
                                                props.title.get().unwrap_or_default()
                                            }))
                                        },
                                    ))
                                    .child(
                                        code_block_actions()
                                            .child(props.actions.place(|e| e))
                                            .child(when(
                                                move || pretty.with(Option::is_some),
                                                move || {
                                                    toggle()
                                                        .size(ToggleSize::Sm)
                                                        .accessibility_label(move || {
                                                            Some(labels().format)
                                                        })
                                                        .pressed(move || Some(formatted()))
                                                        .on_pressed_change(move |p: &bool| {
                                                            own_formatted.set(*p)
                                                        })
                                                        .tooltip(tip(untracked(labels).format))
                                                        .child(
                                                            glyph_stroked(
                                                                || IconName::Code,
                                                                None,
                                                                "2",
                                                            )
                                                            .size(px(16.0)),
                                                        )
                                                },
                                            ))
                                            .child(
                                                toggle()
                                                    .size(ToggleSize::Sm)
                                                    .accessibility_label(move || {
                                                        Some(labels().wrap)
                                                    })
                                                    .pressed(move || Some(wrap()))
                                                    .on_pressed_change(move |p: &bool| set_wrap(*p))
                                                    .tooltip(tip(untracked(labels).wrap))
                                                    .child(
                                                        glyph_stroked(
                                                            || IconName::TextWrap,
                                                            None,
                                                            "2",
                                                        )
                                                        .size(px(16.0)),
                                                    ),
                                            )
                                            .child(
                                                button()
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::IconSm)
                                                    .accessibility_label(move || {
                                                        Some(labels().find)
                                                    })
                                                    .on_press(open_find)
                                                    .tooltip(tip(untracked(labels).find))
                                                    .child(
                                                        glyph_stroked(
                                                            || IconName::Search01,
                                                            None,
                                                            "2",
                                                        )
                                                        .size(px(16.0)),
                                                    ),
                                            )
                                            .child(copy()),
                                    ),
                            )
                            .child(body()),
                    )
                    .into_element()
            }
        }))
}

fn current_line(goto: Option<usize>, hit: Option<(u32, u32, u32)>) -> Option<usize> {
    goto.or_else(|| hit.map(|(row, _, _)| row as usize + 1))
}

fn decorate_lines(
    spans: &mut Vec<EditorDecoration>,
    variants: &[CodeLineLook],
    formatted: bool,
    current: Option<usize>,
) {
    let mut add = |line: u32, variant: Option<CodeLineVariant>| {
        let start = EditorPosition::new(line - 1, 0);
        let mut row = EditorDecoration::default();
        row.range = EditorRange::new(start, start);
        row.line_class = variant.map(|look| {
            let class = match look {
                CodeLineVariant::Added => "bg-foreground/5",
                CodeLineVariant::Removed => "text-subtle-foreground line-through",
                CodeLineVariant::Highlighted => "bg-foreground/10",
            };
            class.into()
        });
        spans.push(row);
    };
    if !formatted {
        for look in variants {
            if look.line > 0 {
                // RowContent compares decoration indexes. Keep the variant's
                // slot while masked so the highlight has a distinct index.
                let visible = Some(look.line as usize) != current;
                add(look.line, visible.then_some(look.variant));
            }
        }
    }
    if let Some(line) = current {
        add(line as u32, Some(CodeLineVariant::Highlighted));
    }
}

// The editor takes one owned vector. Cache just the syntax ranges and static
// classes so navigation never rescans UTF-16 columns or clones a decoration tree.
fn syntax_spans(lines: &[CodeLine]) -> Vec<(EditorRange, &'static str)> {
    let mut spans = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let mut byte = 0;
        let mut column = 0;
        for (range, kind) in line.tokens() {
            column += line.text()[byte..range.start].encode_utf16().count() as u32;
            let start = EditorPosition::new(index as u32, column);
            column += line.text()[range.clone()].encode_utf16().count() as u32;
            byte = range.end;
            let end = EditorPosition::new(index as u32, column);
            let class = match kind {
                CodeToken::Comment => "text-code-comment italic",
                CodeToken::String => "text-code-string",
                CodeToken::Keyword => "text-code-keyword",
                CodeToken::Number => "text-code-number",
                CodeToken::Function => "text-code-function",
                CodeToken::Type => "text-code-type",
                CodeToken::Tag => "text-code-tag",
                CodeToken::Property => "text-code-property",
            };
            spans.push((EditorRange::new(start, end), class));
        }
    }
    spans
}

fn editor_classes() -> EditorClasses {
    let mut c = EditorClasses::default();
    c.fold_marker = Some("text-muted-foreground".into());
    c.fold_placeholder = Some("text-muted-foreground".into());
    c.line_number = Some("text-muted-foreground/70".into());
    c.search_match = Some("bg-mark".into());
    c.current_search_match = Some("bg-mark-current".into());
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_and_go_to_highlight_the_whole_line_over_its_variant() {
        let removed = CodeLineLook {
            line: 2,
            variant: CodeLineVariant::Removed,
        };
        let hit = current_line(None, Some((1, 3, 9)));
        let jump = current_line(line_of(":3", 4), None);
        let mut rows = Vec::new();
        decorate_lines(&mut rows, &[removed], false, hit);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].line_class.is_none());
        assert_eq!(rows[1].range.start, EditorPosition::new(1, 0));
        assert_eq!(rows[1].line_class.as_deref(), Some("bg-foreground/10"));

        rows.clear();
        decorate_lines(&mut rows, &[removed], false, jump);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].line_class.as_deref(),
            Some("text-subtle-foreground line-through")
        );
        assert_eq!(rows[1].range.start, EditorPosition::new(2, 0));
        assert_eq!(rows[1].line_class.as_deref(), Some("bg-foreground/10"));

        rows.clear();
        decorate_lines(&mut rows, &[removed], true, jump);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].range.start.line, 2);
        assert_eq!(rows[0].line_class.as_deref(), Some("bg-foreground/10"));
    }

    #[test]
    fn syntax_columns_count_utf16_units_after_an_emoji() {
        let lines = crate::conversation::highlight::highlight_code("[\"🌲\", 42]", "json").unwrap();
        let spans = syntax_spans(&lines);
        let (number, _) = spans
            .iter()
            .find(|(_, class)| *class == "text-code-number")
            .unwrap();
        assert_eq!(number.start.column, 7);
        assert_eq!(number.end.column, 9);
    }

    #[test]
    fn fold_markers_use_the_source_muted_ink() {
        assert_eq!(
            editor_classes().fold_marker.as_deref(),
            Some("text-muted-foreground")
        );
    }

    #[test]
    fn folds_json_and_lines_as_agentuis() {
        let code = [
            "fn a() {",
            "    let x = 1;",
            "",
            "    if x {",
            "        y();",
            "    }",
            "}",
            "fn b() {}",
        ];
        // The function folds to its last indented line; the `if` within it.
        assert_eq!(fold_ranges(&code), vec![(1, 6), (4, 5)]);
        assert_eq!(fold_ranges(&["a", "b"]), vec![]);
        assert_eq!(
            format_json("{\"a\":[1,2.50],\"b\":{},\"c\":\"x\\\"y\"}").as_deref(),
            Some("{\n  \"a\": [\n    1,\n    2.50\n  ],\n  \"b\": {},\n  \"c\": \"x\\\"y\"\n}")
        );
        // Already so, or not JSON: none.
        assert_eq!(format_json("{\n  \"a\": 1\n}\n"), None);
        assert_eq!(format_json("{a:1}"), None);
        assert_eq!(format_json("[1,]"), None);
        assert_eq!(line_of(": 120", 500), Some(120));
        assert_eq!(line_of(":9000", 500), Some(500));
        assert_eq!(line_of(":0", 500), Some(1));
        assert_eq!(line_of("120", 500), None);
        let l = CodeViewerLabels::default();
        assert_eq!((l.lines)(1200.0), "1,200 lines");
        assert_eq!((l.line)(1200.0), "Line 1,200");
        assert_eq!((l.matches)(3.0, 12.0), "3 of 12");
    }
}
