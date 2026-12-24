//! Terminal output's colors: agentui's `useHighlightedCode(output, "ansi")`
//! (`src/lib/highlighter.tsx`, Shiki's ANSI tokens with agentui's terminal
//! themes), for nsh.
//!
//! Each line is read on its own, as agentui's (ANSI has no grammar state, so
//! a line has the same colors whether it arrives whole or streams). Its SGR
//! sequences give a span's color (the 16 named colors from agentui's light
//! and dark tables, 256 and true colors as they are), weight, slant and
//! line; dim text (2m) takes its color's dimmed step, as agentui's `undim`
//! does, the default text its comment color. Other escape sequences (cursor
//! moves, titles) show nothing. A background (4xm) is not drawn: agentui's
//! token classes take the foreground alone.
//!
//! [`use_ansi_lines`] parses only the lines that are new as the output grows
//! and keeps the others' values (shared, compared by identity), so a list of
//! them rebinds only the line being written.

use std::{cell::RefCell, ops::Range, rc::Rc};

use nsh_core::prelude::*;

/// agentui's terminal colors (`ansi` in its highlighter): each named color
/// and its dimmed step, light then dark.
const NAMED: [[(u32, u32); 2]; 16] = [
    [(0x171717, 0x636363), (0xa4a4a4, 0xa3a3a3)],
    [(0xa2021a, 0xcb1d2b), (0xff9b92, 0xff7b72)],
    [(0x16662c, 0x2b773c), (0x62d86e, 0x3fb950)],
    [(0x704d25, 0x85623a), (0xe9af41, 0xd29922)],
    [(0x0050ad, 0x0064d5), (0x89befe, 0x5aa6fe)],
    [(0x6328b8, 0x7b48d7), (0xc9a7ff, 0xbc8cff)],
    [(0x006168, 0x09737a), (0x48d0da, 0x1ab4be)],
    [(0x5d5d5d, 0x686868), (0xdedede, 0xb7b7b7)],
    [(0x505050, 0x686868), (0xb1b1b1, 0xa3a3a3)],
    [(0xbc001f, 0xcb1d2b), (0xffbfb8, 0xfe7f76)],
    [(0x29753a, 0x2b773c), (0x7af084, 0x50c85e)],
    [(0x7e5b33, 0x85623a), (0xfec764, 0xd99f2c)],
    [(0x015ec7, 0x0064d5), (0xb1d4ff, 0x6aaefe)],
    [(0x703bc9, 0x7b48d7), (0xdac5fe, 0xbe90ff)],
    [(0x037178, 0x09737a), (0x64e7f1, 0x31c0ca)],
    [(0x676767, 0x686868), (0xffffff, 0xd7d7d7)],
];

/// agentui's terminal text and its dimmed step (`syntax`), light then dark.
const TEXT: [(u32, u32); 2] = [(0x171717, 0x636363), (0xededed, 0xaeaeae)];

/// A span's color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnsiColor {
    /// The terminal's text.
    #[default]
    Text,
    /// One of the 16 named colors (30–37, 90–97).
    Named(u8),
    /// A color of its own (38;5;n past 15, 38;2;r;g;b).
    Rgb(u32),
}

/// How a span of a line looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnsiStyle {
    /// Its color.
    pub color: AnsiColor,
    /// 1m: semibold.
    pub bold: bool,
    /// 2m: its color's dimmed step.
    pub dim: bool,
    /// 3m.
    pub italic: bool,
    /// 4m.
    pub underline: bool,
    /// 9m.
    pub strike: bool,
}

impl AnsiStyle {
    /// Its color in light and dark, as agentui's themes give it.
    pub fn adaptive(&self) -> AdaptiveColor {
        let pick = |(c, d): (u32, u32)| if self.dim { d } else { c };
        match self.color {
            AnsiColor::Text => AdaptiveColor::rgb(pick(TEXT[0]), pick(TEXT[1])),
            AnsiColor::Named(n) => {
                let [l, d] = NAMED[n as usize & 15];
                AdaptiveColor::rgb(pick(l), pick(d))
            }
            AnsiColor::Rgb(c) => AdaptiveColor::rgb(c, c),
        }
    }

    fn sgr(&mut self, params: &[u32]) {
        let mut i = 0;
        if params.is_empty() {
            *self = AnsiStyle::default();
        }
        while i < params.len() {
            match params[i] {
                0 => *self = AnsiStyle::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 => self.underline = true,
                9 => self.strike = true,
                22 => {
                    self.bold = false;
                    self.dim = false;
                }
                23 => self.italic = false,
                24 => self.underline = false,
                29 => self.strike = false,
                n @ 30..=37 => self.color = AnsiColor::Named((n - 30) as u8),
                n @ 90..=97 => self.color = AnsiColor::Named((n - 90 + 8) as u8),
                39 => self.color = AnsiColor::Text,
                38 | 48 => {
                    let fg = params[i] == 38;
                    let color = match params.get(i + 1) {
                        Some(5) => {
                            let n = params.get(i + 2).copied().unwrap_or(0);
                            i += 2;
                            Some(color256(n))
                        }
                        Some(2) => {
                            let c = |k: usize| params.get(i + k).copied().unwrap_or(0).min(255);
                            let rgb = (c(2) << 16) | (c(3) << 8) | c(4);
                            i += 4;
                            Some(AnsiColor::Rgb(rgb))
                        }
                        _ => None,
                    };
                    if fg && let Some(c) = color {
                        self.color = c;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

/// xterm's 256 colors: the 16 named, a 6×6×6 cube, 24 greys.
fn color256(n: u32) -> AnsiColor {
    match n {
        0..=15 => AnsiColor::Named(n as u8),
        16..=231 => {
            let n = n - 16;
            let step = |v: u32| if v == 0 { 0 } else { v * 40 + 55 };
            AnsiColor::Rgb((step(n / 36) << 16) | (step(n / 6 % 6) << 8) | step(n % 6))
        }
        _ => {
            let g = (n.min(255) - 232) * 10 + 8;
            AnsiColor::Rgb((g << 16) | (g << 8) | g)
        }
    }
}

/// A line of terminal output: its text without escapes, and its spans.
/// Shared and compared by identity.
#[derive(Debug, Clone)]
pub struct AnsiLine(Rc<AnsiLineData>);

#[derive(Debug)]
struct AnsiLineData {
    text: SharedString,
    spans: Vec<(Range<usize>, AnsiStyle)>,
}

impl PartialEq for AnsiLine {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Default for AnsiLine {
    fn default() -> Self {
        AnsiLine::parse("")
    }
}

impl AnsiLine {
    /// A line read from `raw` (no line break in it).
    pub fn parse(raw: &str) -> AnsiLine {
        let mut text = String::with_capacity(raw.len());
        let mut spans: Vec<(Range<usize>, AnsiStyle)> = Vec::new();
        let mut style = AnsiStyle::default();
        let mut start = 0;
        let mut chars = raw.char_indices().peekable();
        let close = |text: &str, start: &mut usize, style: AnsiStyle, spans: &mut Vec<_>| {
            if text.len() > *start {
                spans.push((*start..text.len(), style));
            }
            *start = text.len();
        };
        while let Some((_, c)) = chars.next() {
            if c != '\u{1b}' {
                text.push(c);
                continue;
            }
            match chars.peek().map(|&(_, c)| c) {
                Some('[') => {
                    chars.next();
                    let mut params = String::new();
                    let mut fin = None;
                    for (_, c) in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&c) {
                            fin = Some(c);
                            break;
                        }
                        params.push(c);
                    }
                    if fin == Some('m') {
                        let ps: Vec<u32> = if params.is_empty() {
                            Vec::new()
                        } else {
                            params
                                .split([';', ':'])
                                .map(|p| p.parse().unwrap_or(0))
                                .collect()
                        };
                        let mut next = style;
                        next.sgr(&ps);
                        if next != style {
                            close(&text, &mut start, style, &mut spans);
                            style = next;
                        }
                    }
                }
                Some(']') => {
                    // An operating system command (a title, a link): up to BEL or ST.
                    chars.next();
                    while let Some((_, c)) = chars.next() {
                        if c == '\u{7}' {
                            break;
                        }
                        if c == '\u{1b}' && chars.peek().map(|&(_, c)| c) == Some('\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
        }
        close(&text, &mut start, style, &mut spans);
        AnsiLine(Rc::new(AnsiLineData {
            text: text.into(),
            spans,
        }))
    }

    /// Its text, without escapes.
    pub fn text(&self) -> &SharedString {
        &self.0.text
    }

    /// Its spans: byte ranges of its text and how each looks.
    pub fn spans(&self) -> &[(Range<usize>, AnsiStyle)] {
        &self.0.spans
    }

    /// It, as one text of its spans in their colors.
    pub fn place(&self) -> AnyElement {
        let mut line = text("");
        for span in self.spans_of() {
            line = line.child(span);
        }
        line.into_element()
    }

    /// Its spans as texts in their colors, for a text that holds them.
    pub fn spans_of(&self) -> Vec<AnyElement> {
        let t = self.text();
        let mut out = Vec::with_capacity(self.spans().len());
        for (range, style) in self.spans() {
            let mut span =
                text(SharedString::from(t[range.clone()].to_string())).text_color(style.adaptive());
            if style.bold {
                span = span.font_weight(FontWeight::SEMIBOLD);
            }
            if style.italic {
                span = span.italic();
            }
            if style.underline {
                span = span.underline();
            }
            if style.strike {
                span = span.line_through();
            }
            out.push(span.into_element());
        }
        out
    }
}

/// The lines of terminal output `code` gives (a last break is no line),
/// parsed as agentui's `useHighlightedCode(code, "ansi")` parses them. As
/// the output grows, only the lines after the last complete one are read
/// again; the others keep their values.
pub fn use_ansi_lines(code: impl Fn() -> SharedString + 'static) -> Memo<Vec<AnsiLine>> {
    // The complete lines parsed so far, and the text they came from.
    let done: Rc<RefCell<(String, Vec<AnsiLine>)>> = Rc::default();
    computed(move || {
        let code = code();
        let code = code.strip_suffix('\n').unwrap_or(&code);
        let mut d = done.borrow_mut();
        if !code.starts_with(d.0.as_str()) {
            *d = (String::new(), Vec::new());
        }
        let end = code.rfind('\n').map_or(0, |i| i + 1);
        if end > d.0.len() {
            let fresh: Vec<AnsiLine> = code[d.0.len()..end - 1]
                .split('\n')
                .map(AnsiLine::parse)
                .collect();
            d.1.extend(fresh);
            d.0 = code[..end].to_string();
        }
        let mut lines = d.1.clone();
        lines.push(AnsiLine::parse(&code[end..]));
        lines
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spans(raw: &str) -> Vec<(String, AnsiStyle)> {
        let l = AnsiLine::parse(raw);
        l.spans()
            .iter()
            .map(|(r, s)| (l.text()[r.clone()].to_string(), *s))
            .collect()
    }

    #[test]
    fn sgr_colors_weights_and_resets() {
        let s = spans("ok \u{1b}[1;31merror\u{1b}[0m done \u{1b}[2;92mdim\u{1b}[22m");
        assert_eq!(s.len(), 4);
        assert_eq!(s[0].0, "ok ");
        assert_eq!(s[0].1, AnsiStyle::default());
        assert_eq!(s[1].0, "error");
        assert_eq!(s[1].1.color, AnsiColor::Named(1));
        assert!(s[1].1.bold);
        assert_eq!(s[2].0, " done ");
        assert_eq!(s[3].1.color, AnsiColor::Named(10));
        assert!(s[3].1.dim);
        // Dimmed: the color's dimmed step, as agentui's undim.
        assert_eq!(s[3].1.adaptive(), AdaptiveColor::rgb(0x2b773c, 0x50c85e));
    }

    #[test]
    fn extended_colors_and_other_escapes() {
        let s = spans("\u{1b}[38;5;196mred\u{1b}[38;2;1;2;3mrgb\u{1b}[2K\u{1b}]0;title\u{7}!");
        assert_eq!(s[0].1.color, AnsiColor::Rgb(0xff0000));
        assert_eq!(s[1].0, "rgb!");
        assert_eq!(s[1].1.color, AnsiColor::Rgb(0x010203));
    }

    #[test]
    fn growing_output_keeps_complete_lines() {
        let rt = nsh_core::element::Runtime::default();
        let _in = rt.enter();
        let out = signal(SharedString::from("a\nb"));
        let lines = use_ansi_lines(move || out.get());
        let first = lines.get();
        assert_eq!(first.len(), 2);
        out.set("a\nbc\nd\n".into());
        let next = lines.get();
        assert_eq!(next.len(), 3);
        assert_eq!(next[0], first[0]);
        assert_eq!(next[1].text().as_ref() as &str, "bc");
        assert_eq!(next[2].text().as_ref() as &str, "d");
    }
}
