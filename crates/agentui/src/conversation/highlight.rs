//! Syntax colors: agentui's `src/lib/highlighter.tsx` and
//! `src/hooks/use-highlighted-code.ts` on syntect (tools/tsx2rs rules.md,
//! 11.2, "Syntax colors"), the library nsh-base's own code blocks use,
//! with bat's syntaxes (two-face), at the versions nsh-base pins.
//!
//! agentui's Shiki theme only tells the kinds of token apart (a stand-in
//! color per kind); each kind is a class whose color is a theme variable
//! (`--code-keyword`, …), in greys under `data-code-tone=graphite`. Here the
//! same TextMate scope rules are a syntect theme whose colors are the kinds,
//! and a kind's span reads the theme's `code-*` token, so light, dark and
//! the tone change no tokens, only colors.
//!
//! Highlighting is kept off the engine's hot path as nsh-base's `TextView`
//! keeps it: complete lines are parsed once and the parser's state kept at
//! the last of them, so a block that grows (a reply streaming its code)
//! parses only its new lines; the line still being written is parsed on
//! each change, from that state. A piece that would cost more than a
//! couple of milliseconds (a block first shown, a syntax not yet measured)
//! is parsed on a blocking thread while its lines show plain; its colors
//! then arrive for those lines only. Lines are shared values, compared by
//! identity: a row whose line did not change is not touched.

use std::{cell::RefCell, ops::Range, rc::Rc, str::FromStr, sync::OnceLock, time::Instant};

use nsh_core::{element::StyleRefinement, prelude::*};
use syntect::{
    highlighting::{
        Color, HighlightState, Highlighter, RangedHighlightIterator, ScopeSelectors, StyleModifier,
        Theme, ThemeItem, ThemeSettings,
    },
    parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet},
};

use crate::theme::color;
use crate::ui::code_block::{CodeBlockState, CodeBlockTone};
use crate::viewers::ansi::AnsiLine;

/// What a span of code is (agentui's `code-*` classes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeToken {
    /// `code-comment`: muted and italic.
    Comment,
    /// `code-string`: strings, escapes, a diff's added lines.
    String,
    /// `code-keyword`: keywords and storage, headings, bold.
    Keyword,
    /// `code-number`: numbers and constants.
    Number,
    /// `code-function`: names of functions.
    Function,
    /// `code-type`: types and classes.
    Type,
    /// `code-tag`: tags, a diff's removed lines.
    Tag,
    /// `code-property`: attributes, keys, properties.
    Property,
}

const KINDS: [CodeToken; 8] = [
    CodeToken::Comment,
    CodeToken::String,
    CodeToken::Keyword,
    CodeToken::Number,
    CodeToken::Function,
    CodeToken::Type,
    CodeToken::Tag,
    CodeToken::Property,
];

impl CodeToken {
    /// Its color and weight, as agentui's utility and the tone's variables
    /// give them (graphite: greys, keywords and tags by weight, strings a
    /// step lighter).
    pub fn style(self, s: StyleRefinement, tone: CodeBlockTone) -> StyleRefinement {
        let graphite = tone == CodeBlockTone::Graphite;
        match self {
            CodeToken::Comment => s.text_color(color::code_comment()).italic(),
            CodeToken::String if graphite => s.text_color(color::muted_foreground()),
            CodeToken::String => s.text_color(color::code_string()),
            CodeToken::Keyword | CodeToken::Tag if graphite => s
                .text_color(color::foreground())
                .font_weight(FontWeight::SEMIBOLD),
            CodeToken::Keyword => s.text_color(color::code_keyword()),
            CodeToken::Tag => s.text_color(color::code_tag()),
            _ if graphite => s.text_color(color::foreground()),
            CodeToken::Number => s.text_color(color::code_number()),
            CodeToken::Function => s.text_color(color::code_function()),
            CodeToken::Type => s.text_color(color::code_type()),
            CodeToken::Property => s.text_color(color::code_property()),
        }
    }
}

/// agentui's theme (`agentui-tokens`): each rule's scopes and the kind they
/// are, `None` for the code's own color.
const RULES: &[(&str, Option<CodeToken>)] = &[
    (
        "comment, punctuation.definition.comment, string.comment, meta.diff.range, meta.diff.header",
        Some(CodeToken::Comment),
    ),
    (
        "string, punctuation.definition.string, string.regexp, constant.character.escape, markup.inline.raw, markup.fenced_code, markup.inserted",
        Some(CodeToken::String),
    ),
    (
        "meta.template.expression, punctuation.definition.template-expression, punctuation.section.embedded",
        None,
    ),
    (
        "keyword, storage, storage.type, storage.modifier, keyword.operator.new, keyword.operator.expression, markup.heading, markup.bold",
        Some(CodeToken::Keyword),
    ),
    ("keyword.operator, keyword.operator.assignment", None),
    (
        "constant.numeric, constant.language, constant.character, constant.other, variable.language, support.constant",
        Some(CodeToken::Number),
    ),
    (
        "entity.name.function, support.function, variable.function",
        Some(CodeToken::Function),
    ),
    (
        "entity.name.type, entity.name.class, entity.other.inherited-class, support.type, support.class, support.type.primitive",
        Some(CodeToken::Type),
    ),
    ("entity.name.tag, markup.deleted", Some(CodeToken::Tag)),
    (
        "entity.other.attribute-name, support.type.property-name, meta.object-literal.key, variable.other.key",
        Some(CodeToken::Property),
    ),
    // bat's grammars name what Shiki's call `support.type.property-name`
    // (JSON's keys) a mapping's key: the same kind, over the string scope.
    (
        "meta.mapping.key string, meta.mapping.key punctuation.definition.string",
        Some(CodeToken::Property),
    ),
];

/// A kind as the theme's stand-in color: its place among the kinds, plus
/// one (0 is the code's own color).
fn stand_in(kind: Option<CodeToken>) -> Color {
    let r = kind.map_or(0, |k| {
        KINDS.iter().position(|x| *x == k).unwrap_or(0) as u8 + 1
    });
    Color {
        r,
        g: 0,
        b: 0,
        a: 0xff,
    }
}

fn kind_of(c: Color) -> Option<CodeToken> {
    (c.r as usize)
        .checked_sub(1)
        .and_then(|i| KINDS.get(i).copied())
}

fn theme() -> &'static Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    THEME.get_or_init(|| Theme {
        name: Some("agentui-tokens".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(stand_in(None)),
            ..Default::default()
        },
        scopes: RULES
            .iter()
            .map(|(scopes, kind)| ThemeItem {
                scope: ScopeSelectors::from_str(scopes).expect("agentui's scopes parse"),
                style: StyleModifier {
                    foreground: Some(stand_in(*kind)),
                    background: None,
                    font_style: None,
                },
            })
            .collect(),
    })
}

static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

/// bat's syntaxes (two-face's, lines with their breaks), loaded on first
/// use (a few milliseconds: on a blocking thread where it can).
fn syntaxes() -> &'static SyntaxSet {
    SYNTAXES.get_or_init(two_face::syntax::extra_newlines)
}

/// agentui's languages (`languages` and `aliases` in its highlighter): the
/// syntax token bat's set knows each by. A language not listed is plain,
/// as agentui leaves it.
fn token_of(language: &str) -> Option<&'static str> {
    let name = language.trim().to_ascii_lowercase();
    let name = match name.as_str() {
        "c++" | "hpp" => "cpp",
        "cjs" | "js" | "mjs" => "javascript",
        "cs" | "c#" => "csharp",
        "cts" | "mts" | "ts" => "typescript",
        "dockerfile" => "docker",
        "f#" => "fsharp",
        "golang" => "go",
        "h" => "c",
        "hs" => "haskell",
        "kt" | "kts" => "kotlin",
        "make" => "makefile",
        "md" => "markdown",
        "objc" => "objective-c",
        "pl" => "perl",
        "protobuf" => "proto",
        "ps1" => "powershell",
        "py" => "python",
        "rb" => "ruby",
        "rs" => "rust",
        "sh" | "shell" | "shellscript" | "zsh" => "bash",
        "svg" => "xml",
        "tex" => "latex",
        "tf" => "terraform",
        "yml" => "yaml",
        other => other,
    };
    Some(match name {
        "astro" | "html" | "svelte" | "vue" => "html",
        "bash" => "sh",
        "bat" => "bat",
        "c" => "c",
        "clojure" => "clj",
        "cmake" => "cmake",
        "cpp" => "cpp",
        "csharp" => "cs",
        "css" => "css",
        "csv" => "csv",
        "dart" => "dart",
        "diff" => "diff",
        "docker" => "Dockerfile",
        "dotenv" => "env",
        "elixir" => "ex",
        "erlang" => "erl",
        "fish" => "fish",
        "fsharp" => "fs",
        "glsl" => "glsl",
        "go" => "go",
        "graphql" => "graphql",
        "groovy" => "groovy",
        "haskell" => "hs",
        "hcl" => "hcl",
        "ini" => "ini",
        "java" => "java",
        "javascript" => "js",
        "json" | "json5" | "jsonc" => "json",
        "jsx" | "tsx" => "tsx",
        "julia" => "jl",
        "kotlin" => "kt",
        "latex" => "tex",
        "less" => "less",
        "lua" => "lua",
        "makefile" => "Makefile",
        "markdown" | "mdx" => "md",
        "matlab" => "matlab",
        "nginx" => "nginx",
        "nix" => "nix",
        "objective-c" => "m",
        "ocaml" => "ml",
        "perl" => "pl",
        "php" => "php",
        "powershell" => "ps1",
        "prisma" => "prisma",
        "proto" => "proto",
        "python" => "py",
        "r" => "r",
        "ruby" => "rb",
        "rust" => "rs",
        "sass" => "sass",
        "scala" => "scala",
        "scss" => "scss",
        "solidity" => "sol",
        "sql" => "sql",
        "swift" => "swift",
        "terraform" => "tf",
        "toml" => "toml",
        "typescript" => "ts",
        "vim" => "vim",
        "wgsl" => "wgsl",
        "xml" => "xml",
        "yaml" => "yaml",
        "zig" => "zig",
        _ => return None,
    })
}

/// The syntax of one of agentui's languages, if bat's set has one (loads
/// the syntaxes).
fn find_syntax(language: &str) -> Option<&'static SyntaxReference> {
    let token = token_of(language)?;
    let set = syntaxes();
    set.find_syntax_by_token(token)
        .or_else(|| set.find_syntax_by_name(token))
        .filter(|s| s.name != "Plain Text")
}

/// Where parsing stands after a line: syntect's parser and the theme's
/// scopes open there.
#[derive(Clone)]
struct Parse {
    state: ParseState,
    styles: HighlightState,
}

// SAFETY: as nsh-base's own (`syntax::Parse`): with Oniguruma's regexes a
// parser keeps the captures of the match that pushed a context as an
// `onig::Region`, raw pointers to arrays it allocated and frees alone;
// nothing in it is shared or tied to a thread, so it can move to the
// blocking thread and back. fancy-regex's state is `Send` already.
unsafe impl Send for Parse {}

impl Parse {
    fn new(syntax: &SyntaxReference) -> Parse {
        Parse {
            state: ParseState::new(syntax),
            styles: HighlightState::new(&Highlighter::new(theme()), ScopeStack::new()),
        }
    }
}

/// The kinds of a line's text, in order, adjacent equal kinds merged.
type Tokens = Vec<(Range<usize>, CodeToken)>;

/// The tokens of each of `text`'s lines (`\n` ends each), parsed on from
/// `parse`, which ends after the last.
fn tokenize(parse: &mut Parse, text: &str) -> Vec<Tokens> {
    let highlighter = Highlighter::new(theme());
    let set = syntaxes();
    let mut out = Vec::new();
    let mut line = String::new();
    for piece in text.split_inclusive('\n') {
        // The syntaxes expect each line with its break, the last one too.
        line.clear();
        line.push_str(piece);
        if !line.ends_with('\n') {
            line.push('\n');
        }
        let len = piece.strip_suffix('\n').unwrap_or(piece).len();
        let mut tokens = Tokens::new();
        if let Ok(ops) = parse.state.parse_line(&line, set) {
            for (style, _, range) in
                RangedHighlightIterator::new(&mut parse.styles, &ops, &line, &highlighter)
            {
                let range = range.start.min(len)..range.end.min(len);
                let Some(kind) = kind_of(style.foreground) else {
                    continue;
                };
                if range.is_empty() {
                    continue;
                }
                match tokens.last_mut() {
                    Some((r, k)) if *k == kind && r.end == range.start => r.end = range.end,
                    _ => tokens.push((range, kind)),
                }
            }
        }
        out.push(tokens);
    }
    out
}

/// A line of code and the kinds of its text. Lines are shared and compared
/// by identity: a line that did not change is the same value.
#[derive(Debug, Clone)]
pub struct CodeLine(Rc<LineData>);

#[derive(Debug)]
struct LineData {
    text: SharedString,
    tokens: Tokens,
    /// A terminal's line (`ansi`): its own colors in place of tokens.
    ansi: Option<AnsiLine>,
}

impl PartialEq for CodeLine {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl CodeLine {
    fn new(text: &str, tokens: Tokens) -> CodeLine {
        CodeLine(Rc::new(LineData {
            text: SharedString::from(text.to_string()),
            tokens,
            ansi: None,
        }))
    }

    /// A plain uncolored line of code.
    pub fn plain(text: &str) -> CodeLine {
        Self::new(text, Vec::new())
    }

    /// A terminal's line in its colors (agentui's `ansi` language: Shiki's
    /// ANSI tokens in agentui's terminal themes, `crate::viewers::ansi`).
    fn from_ansi(line: AnsiLine) -> CodeLine {
        CodeLine(Rc::new(LineData {
            text: line.text().clone(),
            tokens: Tokens::new(),
            ansi: Some(line),
        }))
    }

    /// Its text, without its break.
    pub fn text(&self) -> &SharedString {
        &self.0.text
    }

    /// Its tokens: byte ranges of its text, in order, and their kinds.
    pub fn tokens(&self) -> &[(Range<usize>, CodeToken)] {
        &self.0.tokens
    }

    /// Its text in spans, each token's in its color, after `lead` (a
    /// break that joins it to the line before, in one text).
    pub fn spans(&self, lead: &str, tone: CodeBlockTone) -> Vec<AnyElement> {
        let t = self.text();
        let mut out = Vec::with_capacity(self.tokens().len() * 2 + 1);
        let mut at = 0;
        let plain = |s: &str, out: &mut Vec<AnyElement>| {
            if !s.is_empty() {
                out.push(text(SharedString::from(s.to_string())).into_element());
            }
        };
        plain(lead, &mut out);
        if let Some(ansi) = &self.0.ansi {
            out.extend(ansi.spans_of());
            return out;
        }
        for (range, kind) in self.tokens() {
            plain(&t[at..range.start], &mut out);
            let mut span = text(SharedString::from(t[range.clone()].to_string()));
            let s = std::mem::take(span.style());
            *span.style() = kind.style(s, tone);
            out.push(span.into_element());
            at = range.end;
        }
        plain(&t[at..], &mut out);
        out
    }

    /// Its text in spans, with case-insensitive matches of `terms`
    /// highlighted (`bg-foreground/20`), after `lead`.
    pub fn spans_marked(
        &self,
        lead: &str,
        tone: CodeBlockTone,
        terms: &[SharedString],
    ) -> Vec<AnyElement> {
        if terms.is_empty() || terms.iter().all(|t| t.is_empty()) {
            return self.spans(lead, tone);
        }
        let t = self.text();
        let marks = find_term_ranges(t, terms);
        if marks.is_empty() {
            return self.spans(lead, tone);
        }
        let mut out = Vec::with_capacity(self.tokens().len() * 2 + marks.len() * 2 + 1);
        if !lead.is_empty() {
            out.push(text(SharedString::from(lead.to_string())).into_element());
        }
        if let Some(ansi) = &self.0.ansi {
            out.extend(ansi.spans_of());
            return out;
        }
        let push_piece =
            |range: Range<usize>, kind: Option<CodeToken>, out: &mut Vec<AnyElement>| {
                if range.start >= range.end {
                    return;
                }
                let mut pos = range.start;
                for m in &marks {
                    if m.end <= pos {
                        continue;
                    }
                    if m.start >= range.end {
                        break;
                    }
                    let s0 = m.start.max(pos);
                    let s1 = m.end.min(range.end);
                    if s0 > pos {
                        let mut span = text(SharedString::from(t[pos..s0].to_string()));
                        if let Some(k) = kind {
                            let st = std::mem::take(span.style());
                            *span.style() = k.style(st, tone);
                        }
                        out.push(span.into_element());
                    }
                    if s1 > s0 {
                        let mut span = text(SharedString::from(t[s0..s1].to_string()));
                        let st = std::mem::take(span.style());
                        let st = match kind {
                            Some(k) => k.style(st, tone),
                            None => st,
                        };
                        *span.style() = st.bg(color::foreground().opacity(0.2));
                        out.push(span.into_element());
                    }
                    pos = s1;
                }
                if pos < range.end {
                    let mut span = text(SharedString::from(t[pos..range.end].to_string()));
                    if let Some(k) = kind {
                        let st = std::mem::take(span.style());
                        *span.style() = k.style(st, tone);
                    }
                    out.push(span.into_element());
                }
            };
        let mut at = 0;
        for (range, kind) in self.tokens() {
            push_piece(at..range.start, None, &mut out);
            push_piece(range.clone(), Some(*kind), &mut out);
            at = range.end;
        }
        push_piece(at..t.len(), None, &mut out);
        out
    }
}

/// Non-overlapping case-insensitive byte ranges of `terms` in `haystack`.
fn find_term_ranges(haystack: &str, terms: &[SharedString]) -> Vec<Range<usize>> {
    // Map lowercase chars back to byte offsets in `haystack`.
    let mut lower = String::with_capacity(haystack.len());
    let mut map: Vec<usize> = Vec::with_capacity(haystack.len() + 1);
    for (byte_idx, ch) in haystack.char_indices() {
        for lc in ch.to_lowercase() {
            let len = lc.len_utf8();
            for _ in 0..len {
                map.push(byte_idx);
            }
            lower.push(lc);
        }
    }
    map.push(haystack.len());
    let mut raw: Vec<Range<usize>> = Vec::new();
    for term in terms {
        let needle = term.to_lowercase();
        if needle.is_empty() {
            continue;
        }
        let mut from = 0;
        while let Some(found) = lower[from..].find(&needle) {
            let start_l = from + found;
            let end_l = start_l + needle.len();
            let start_b = map[start_l];
            let end_b = map[end_l];
            if end_b > start_b
                && haystack.is_char_boundary(start_b)
                && haystack.is_char_boundary(end_b)
            {
                raw.push(start_b..end_b);
            }
            from = end_l;
        }
    }
    raw.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(raw.len());
    for r in raw {
        if let Some(last) = merged.last_mut()
            && r.start <= last.end
        {
            last.end = last.end.max(r.end);
        } else {
            merged.push(r);
        }
    }
    merged
}

/// `code`'s lines highlighted in `language` at once, however long that
/// takes (agentui's `highlightCode`); `None` for a language it does not
/// color.
pub fn highlight_code(code: &str, language: &str) -> Option<Vec<CodeLine>> {
    let syntax = find_syntax(language)?;
    let code = code.strip_suffix('\n').unwrap_or(code);
    let mut parse = Parse::new(syntax);
    let tokens = tokenize(&mut parse, code);
    let lines = split_lines(code);
    Some(
        lines
            .iter()
            .zip(
                tokens
                    .into_iter()
                    .chain(std::iter::repeat_with(Tokens::new)),
            )
            .map(|(l, t)| CodeLine::new(l, t))
            .collect(),
    )
}

/// Its lines, an empty text one empty line (JS's `split("\n")`).
fn split_lines(code: &str) -> Vec<&str> {
    code.split('\n').collect()
}

/// The parsing the engine thread may do for one change, in nanoseconds.
const BUDGET: f64 = 2_000_000.0;

/// The parsing of the line being written the engine thread may do for one
/// change (a token streamed in), in nanoseconds: a longer line is parsed on
/// the blocking thread, one parse at a time, its last colors kept meanwhile.
const TAIL_BUDGET: f64 = 50_000.0;

/// What the blocks highlighted on this thread know: how fast each syntax
/// parses (nanoseconds per byte), and the last blocks' complete lines.
#[derive(Default)]
struct Memory {
    rates: Vec<(&'static str, f64)>,
    blocks: Vec<Done>,
}

/// How many blocks are remembered: more than a long conversation shows at
/// once (a row scrolled back into view costs nothing).
const REMEMBERED: usize = 64;

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::default();
}

/// A block's complete lines, highlighted, and the parser after them.
#[derive(Clone)]
struct Done {
    syntax: Option<&'static str>,
    text: String,
    lines: Vec<CodeLine>,
    parse: Option<Parse>,
}

impl Done {
    fn new(syntax: Option<&'static SyntaxReference>) -> Done {
        Done {
            syntax: syntax.map(|s| s.name.as_str()),
            text: String::new(),
            lines: Vec::new(),
            parse: syntax.map(Parse::new),
        }
    }

    /// The remembered block `code` starts with (the longest), else none.
    fn recall(syntax: Option<&'static SyntaxReference>, code: &str) -> Done {
        let name = syntax.map(|s| s.name.as_str());
        MEMORY
            .with_borrow(|m| {
                m.blocks
                    .iter()
                    .filter(|d| d.syntax == name && code.starts_with(&d.text))
                    .max_by_key(|d| d.text.len())
                    .cloned()
            })
            .unwrap_or_else(|| Done::new(syntax))
    }

    fn remember(&self) {
        if self.text.is_empty() {
            return;
        }
        let me = self.clone();
        MEMORY.with_borrow_mut(|m| {
            m.blocks
                .retain(|d| !(d.syntax == me.syntax && me.text.starts_with(&d.text)));
            if m.blocks.len() >= REMEMBERED {
                m.blocks.remove(0);
            }
            m.blocks.push(me);
        });
    }

    fn push(&mut self, text: &str, tokens: Vec<Tokens>) {
        let mut tokens = tokens.into_iter();
        for line in text.split_inclusive('\n') {
            let line = line.strip_suffix('\n').unwrap_or(line);
            self.lines
                .push(CodeLine::new(line, tokens.next().unwrap_or_default()));
        }
        self.text.push_str(text);
    }
}

fn rate(syntax: &str) -> Option<f64> {
    MEMORY.with_borrow(|m| m.rates.iter().find(|(n, _)| *n == syntax).map(|r| r.1))
}

fn measured(syntax: &'static str, bytes: usize, took: f64) {
    // A few bytes say more about the call than about the syntax (a rate
    // from a short line overstates it: the next is sent away sooner).
    if bytes < 32 {
        return;
    }
    let r = took / bytes as f64;
    MEMORY.with_borrow_mut(|m| match m.rates.iter_mut().find(|(n, _)| *n == syntax) {
        Some((_, old)) => *old = r,
        None => m.rates.push((syntax, r)),
    });
}

/// One hook's state: the block's language and its complete lines so far.
struct Highlighting {
    language: Option<SharedString>,
    syntax: Option<&'static SyntaxReference>,
    /// The language's syntax was looked up.
    resolved: bool,
    code: SharedString,
    done: Done,
    /// Lines being parsed on a blocking thread (the generation that asked):
    /// they show plain until then.
    pending: Option<u64>,
    generation: u64,
    out: Signal<Vec<CodeLine>>,
    /// The line being written as last parsed: its text, its tokens and the
    /// length of the complete lines it was parsed after.
    tail: Option<(String, Tokens, usize)>,
    /// The line being written is being parsed on the blocking thread.
    tail_pending: bool,
    /// The hook's owner: its tasks are its, not the effect run's that
    /// started them (a run again would end them).
    owner: Owner,
    /// A terminal's output (`ansi`): the complete lines read so far and the
    /// text they came from (ANSI has no grammar state: a line is read once).
    ansi: (String, Vec<CodeLine>),
}

/// agentui's `useHighlightedCode`: `code`'s lines (a last break is no
/// line), each with its tokens in `language`; plain where agentui does not
/// color the language, and until a long piece's colors come from the
/// blocking thread. As `code` grows only its new lines are parsed, and a
/// line already shown keeps its value.
pub fn use_highlighted_code(
    code: impl Fn() -> SharedString + 'static,
    language: impl Fn() -> SharedString + 'static,
) -> ReadSignal<Vec<CodeLine>> {
    let out = signal(Vec::<CodeLine>::new());
    let state = Rc::new(RefCell::new(Highlighting {
        language: None,
        syntax: None,
        resolved: false,
        code: SharedString::default(),
        done: Done::new(None),
        pending: None,
        generation: 0,
        out,
        tail: None,
        tail_pending: false,
        owner: Owner::current(),
        ansi: (String::new(), Vec::new()),
    }));
    effect(move || {
        let (code, language) = (code(), language());
        {
            let mut s = state.borrow_mut();
            s.code = code;
            if s.language.as_ref() != Some(&language) {
                s.language = Some(language);
                s.syntax = None;
                s.resolved = false;
                s.generation += 1;
                s.pending = None;
                s.done = Done::new(None);
            }
        }
        untracked(|| update(&state));
    });
    out.read_only()
}

/// Shows the hook's lines for its current code, parsing what is cheap to
/// parse here and sending the rest to a blocking thread.
fn update(state: &Rc<RefCell<Highlighting>>) {
    let mut s = state.borrow_mut();
    let language = s.language.clone().unwrap_or_default();
    if language == "ansi" {
        let lines = ansi_lines(&mut s);
        let out = s.out;
        drop(s);
        out.set(lines);
        return;
    }
    let colored = token_of(&language).is_some();
    if colored && SYNTAXES.get().is_none() {
        // The syntaxes load off the engine thread; plain until then.
        if s.pending.is_none() {
            let generation = s.generation;
            s.pending = Some(generation);
            let state = state.clone();
            let owner = s.owner;
            owner.run(|| {
                spawn(async move {
                    let _ = blocking(|| {
                        syntaxes();
                    })
                    .await;
                    let again = {
                        let mut s = state.borrow_mut();
                        let again = s.pending == Some(generation);
                        if again {
                            s.pending = None;
                        }
                        again
                    };
                    if again {
                        update(&state);
                    }
                })
            });
        }
        show(state, &mut s, false);
        return;
    }
    if !s.resolved {
        s.resolved = true;
        s.syntax = if colored {
            find_syntax(&language)
        } else {
            None
        };
        s.done = Done::new(s.syntax);
    }
    let code = s.code.clone();
    let code = code.strip_suffix('\n').unwrap_or(&code);
    if s.pending.is_some() {
        show(state, &mut s, false);
        return;
    }
    if !code.starts_with(&s.done.text) {
        s.done = Done::recall(s.syntax, code);
    } else if s.done.text.is_empty() {
        let recalled = Done::recall(s.syntax, code);
        if !recalled.text.is_empty() {
            s.done = recalled;
        }
    }
    let end = code.rfind('\n').map_or(0, |i| i + 1);
    let from = s.done.text.len();
    if end > from {
        let new = &code[from..end];
        match (s.syntax, s.done.parse.clone()) {
            (Some(syntax), Some(mut parse)) => {
                let name = syntax.name.as_str();
                let cheap = rate(name).is_some_and(|r| r * new.len() as f64 <= BUDGET);
                if cheap {
                    let started = Instant::now();
                    let tokens = tokenize(&mut parse, new);
                    measured(name, new.len(), started.elapsed().as_nanos() as f64);
                    s.done.push(new, tokens);
                    s.done.parse = Some(parse);
                    s.done.remember();
                } else {
                    let generation = s.generation;
                    s.pending = Some(generation);
                    let new = new.to_string();
                    let task_state = state.clone();
                    let owner = s.owner;
                    owner.run(|| {
                        spawn(async move {
                            let len = new.len();
                            let job = blocking(move || {
                                let started = Instant::now();
                                let tokens = tokenize(&mut parse, &new);
                                (new, tokens, parse, started.elapsed().as_nanos() as f64)
                            })
                            .await;
                            let again = {
                                let mut s = task_state.borrow_mut();
                                if s.pending != Some(generation) {
                                    false
                                } else {
                                    s.pending = None;
                                    if let Ok((new, tokens, parse, took)) = job
                                        && s.done.text.len() == from
                                    {
                                        measured(name, len, took);
                                        s.done.push(&new, tokens);
                                        s.done.parse = Some(parse);
                                        s.done.remember();
                                    }
                                    true
                                }
                            };
                            if again {
                                update(&task_state);
                            }
                        })
                    });
                    show(state, &mut s, false);
                    return;
                }
            }
            _ => {
                let n = new.split_inclusive('\n').count();
                s.done.push(new, vec![Tokens::new(); n]);
            }
        }
    }
    show(state, &mut s, true);
}

/// Sets the hook's lines: its complete lines, then the rest (the line
/// being written, parsed from the state after them, or, while a piece is
/// parsed elsewhere, plain lines).
fn show(state: &Rc<RefCell<Highlighting>>, s: &mut Highlighting, parse_tail: bool) {
    let code = s.code.clone();
    let code = code.strip_suffix('\n').unwrap_or(&code);
    let done = &s.done;
    let complete = code.starts_with(&done.text);
    let rest = if complete {
        &code[done.text.len()..]
    } else {
        code
    };
    let mut lines = if complete {
        done.lines.clone()
    } else {
        Vec::new()
    };
    if parse_tail && done.parse.is_some() {
        let tokens = tail_tokens(state, s, rest);
        lines.push(CodeLine::new(rest, tokens));
    } else {
        lines.extend(
            split_lines(rest)
                .into_iter()
                .map(|l| CodeLine::new(l, Tokens::new())),
        );
    }
    // Plain rows already shown keep their value (same text, no tokens).
    let out = s.out;
    let lines = untracked(|| {
        out.with(|old| {
            lines
                .into_iter()
                .enumerate()
                .map(|(i, l)| match old.get(i) {
                    Some(o)
                        if o.tokens().is_empty()
                            && l.tokens().is_empty()
                            && o.text() == l.text() =>
                    {
                        o.clone()
                    }
                    _ => l,
                })
                .collect::<Vec<_>>()
        })
    });
    if untracked(|| out.with(|old| old != &lines)) {
        out.set(lines);
    }
}

/// The tokens of the line being written, `rest`: parsed here while that is
/// cheap; else the last parse's tokens for the part they cover (the rest
/// plain) while the line is parsed again on the blocking thread, one parse
/// at a time, the latest text each time. agentui parses it on every render:
/// the colors are its, a moment later on a long line.
fn tail_tokens(state: &Rc<RefCell<Highlighting>>, s: &mut Highlighting, rest: &str) -> Tokens {
    let at = s.done.text.len();
    let kept = s
        .tail
        .as_ref()
        .filter(|(text, _, from)| *from == at && rest.starts_with(text.as_str()));
    if let Some((text, tokens, _)) = kept
        && text.len() == rest.len()
    {
        return tokens.clone();
    }
    let Some(mut parse) = s.done.parse.clone() else {
        return Tokens::new();
    };
    let name = s.syntax.map(|syntax| syntax.name.as_str());
    let cheap = name
        .and_then(rate)
        .is_none_or(|r| r * rest.len() as f64 <= TAIL_BUDGET);
    if cheap {
        let started = Instant::now();
        let tokens = tokenize(&mut parse, rest).pop().unwrap_or_default();
        if let Some(name) = name {
            measured(name, rest.len(), started.elapsed().as_nanos() as f64);
        }
        s.tail = Some((rest.to_string(), tokens.clone(), at));
        return tokens;
    }
    let shown = kept
        .map(|(_, tokens, _)| tokens.clone())
        .unwrap_or_default();
    if !s.tail_pending {
        s.tail_pending = true;
        let generation = s.generation;
        let text = rest.to_string();
        let state = state.clone();
        s.owner.run(|| {
            spawn(async move {
                let job = blocking(move || {
                    let tokens = tokenize(&mut parse, &text).pop().unwrap_or_default();
                    (text, tokens)
                })
                .await;
                let mut s = state.borrow_mut();
                s.tail_pending = false;
                if s.generation != generation {
                    return;
                }
                if let Ok((text, tokens)) = job {
                    s.tail = Some((text, tokens, at));
                }
                if s.pending.is_none() {
                    show(&state, &mut s, true);
                }
            })
        });
    }
    shown
}

/// A terminal's output as lines in their colors: the lines after the last
/// complete one read again, the others kept (shared values).
fn ansi_lines(s: &mut Highlighting) -> Vec<CodeLine> {
    let code = s.code.clone();
    let code = code.strip_suffix('\n').unwrap_or(&code);
    let (done, lines) = &mut s.ansi;
    if !code.starts_with(done.as_str()) {
        done.clear();
        lines.clear();
    }
    let end = code.rfind('\n').map_or(0, |i| i + 1);
    if end > done.len() {
        lines.extend(
            code[done.len()..end - 1]
                .split('\n')
                .map(|l| CodeLine::from_ansi(AnsiLine::parse(l))),
        );
        *done = code[..end].to_string();
    }
    let mut out = lines.clone();
    out.push(CodeLine::from_ansi(AnsiLine::parse(&code[end..])));
    out
}

/// The tone of the code block around (agentui's `data-code-tone`).
pub fn code_tone() -> impl Fn() -> CodeBlockTone + Copy {
    let block = use_context::<CodeBlockState>();
    move || block.map_or(CodeBlockTone::Color, |b| b.tone.get())
}

/// A line's spans, rebuilt when the line or the block's tone changes.
pub fn code_line_spans(line: impl Fn() -> CodeLine + 'static) -> AnyElement {
    let tone = code_tone();
    dynamic(move || line().spans("", tone())).into_element()
}

/// Lines as one text's spans, a break before each but the first: a row per
/// line, so a line that changes rebuilds alone.
pub fn code_lines_spans(lines: impl Fn() -> Vec<CodeLine> + 'static) -> AnyElement {
    let tone = code_tone();
    each(
        move || lines().into_iter().enumerate().collect::<Vec<_>>(),
        |it: &(usize, CodeLine)| it.0,
        move |line, _| {
            dynamic(move || line.with(|(i, l)| l.spans(if *i > 0 { "\n" } else { "" }, tone())))
        },
    )
}

/// As [`code_lines_spans`], highlighting matches of `terms`.
pub fn code_lines_spans_marked(
    lines: impl Fn() -> Vec<CodeLine> + 'static,
    terms: impl Fn() -> Vec<SharedString> + Copy + 'static,
) -> AnyElement {
    let tone = code_tone();
    each(
        move || lines().into_iter().enumerate().collect::<Vec<_>>(),
        |it: &(usize, CodeLine)| it.0,
        move |line, _| {
            dynamic(move || {
                let ts = terms();
                line.with(|(i, l)| l.spans_marked(if *i > 0 { "\n" } else { "" }, tone(), &ts))
            })
        },
    )
}

/// A line's spans, highlighting matches of `terms`.
pub fn code_line_spans_marked(
    line: impl Fn() -> CodeLine + 'static,
    terms: impl Fn() -> Vec<SharedString> + Copy + 'static,
) -> AnyElement {
    let tone = code_tone();
    dynamic(move || {
        let ts = terms();
        line().spans_marked("", tone(), &ts)
    })
    .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str, language: &str) -> Vec<Vec<(String, CodeToken)>> {
        highlight_code(code, language)
            .unwrap()
            .iter()
            .map(|l| {
                l.tokens()
                    .iter()
                    .map(|(r, k)| (l.text()[r.clone()].to_string(), *k))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn tokens_are_agentuis_kinds() {
        let k = kinds(
            "// a note\nconst n = 1;\nfunction f() { return \"s\" }\n",
            "ts",
        );
        assert_eq!(k.len(), 3);
        assert!(
            k[0].iter()
                .any(|(t, k)| t.contains("a note") && *k == CodeToken::Comment)
        );
        assert!(k[1].contains(&("const".into(), CodeToken::Keyword)));
        assert!(k[1].contains(&("1".into(), CodeToken::Number)));
        // `=` is an operator: the code's own color.
        assert!(!k[1].iter().any(|(t, _)| t.contains('=')));
        assert!(k[2].contains(&("f".into(), CodeToken::Function)));
        assert!(
            k[2].iter()
                .any(|(t, k)| t.contains('s') && *k == CodeToken::String)
        );
    }

    #[test]
    fn json_keys_are_properties() {
        let k = kinds("{\n  \"name\": \"acme\",\n  \"n\": 2\n}", "json");
        assert!(
            k[1].iter()
                .any(|(t, k)| t.contains("name") && *k == CodeToken::Property)
        );
        assert!(
            k[1].iter()
                .any(|(t, k)| t.contains("acme") && *k == CodeToken::String)
        );
        assert!(k[2].contains(&("2".into(), CodeToken::Number)));
    }

    #[test]
    fn unlisted_languages_are_plain() {
        assert!(highlight_code("x", "").is_none());
        assert!(highlight_code("x", "text").is_none());
        assert!(highlight_code("x", "brainfunk").is_none());
    }

    #[test]
    fn most_of_agentuis_languages_have_a_syntax() {
        let names = [
            "astro",
            "bash",
            "bat",
            "c",
            "clojure",
            "cmake",
            "cpp",
            "csharp",
            "css",
            "csv",
            "dart",
            "diff",
            "docker",
            "dotenv",
            "elixir",
            "erlang",
            "fish",
            "fsharp",
            "glsl",
            "go",
            "graphql",
            "groovy",
            "haskell",
            "hcl",
            "html",
            "ini",
            "java",
            "javascript",
            "json",
            "json5",
            "jsonc",
            "jsx",
            "julia",
            "kotlin",
            "latex",
            "less",
            "lua",
            "makefile",
            "markdown",
            "matlab",
            "mdx",
            "nginx",
            "nix",
            "objective-c",
            "ocaml",
            "perl",
            "php",
            "powershell",
            "prisma",
            "proto",
            "python",
            "r",
            "ruby",
            "rust",
            "sass",
            "scala",
            "scss",
            "solidity",
            "sql",
            "svelte",
            "swift",
            "terraform",
            "toml",
            "tsx",
            "typescript",
            "vim",
            "vue",
            "wgsl",
            "xml",
            "yaml",
            "zig",
        ];
        let missing: Vec<_> = names.iter().filter(|n| find_syntax(n).is_none()).collect();
        // bat's set has no grammar for these two (agentui's Shiki does): plain.
        assert_eq!(missing, [&"powershell", &"prisma"]);
    }

    #[test]
    fn a_grown_block_parses_on_from_its_last_line() {
        let syntax = find_syntax("rust").unwrap();
        let whole = "let a = 1;\nlet s = \"x\";\n";
        let mut parse = Parse::new(syntax);
        let once = tokenize(&mut parse, whole);
        let mut parse = Parse::new(syntax);
        let mut twice = tokenize(&mut parse, "let a = 1;\n");
        twice.extend(tokenize(&mut parse, "let s = \"x\";\n"));
        assert_eq!(once, twice);
    }
}
