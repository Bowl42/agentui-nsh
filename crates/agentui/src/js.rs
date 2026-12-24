//! JavaScript's string and number semantics where Rust's differ, for the
//! components generated from agentui's React source (tools/tsx2rs, rules.md
//! rules.md): a JS string's `length` and `slice` count UTF-16 code
//! units, and `toLocaleString("en")` groups digits; a regular expression
//! (`/\\S{1025,}/g`, `new RegExp(..)`) is a [`Pattern`], its matches'
//! indexes in UTF-16 units as JS gives them.
//!
//! The generated components call this module; apps do not need to.

use nsh_core::prelude::SharedString;

/// `s.length`: its UTF-16 code units.
pub fn len(s: &str) -> f64 {
    if s.is_ascii() {
        s.len() as f64
    } else {
        s.encode_utf16().count() as f64
    }
}

/// `s.slice(start, end)`: by UTF-16 code units, negative indexes from the
/// end, clamped to the string.
pub fn slice(s: &str, start: f64, end: Option<f64>) -> SharedString {
    let n = len(s);
    let at = |i: f64| -> usize {
        let i = if i.is_nan() { 0.0 } else { i.trunc() };
        (if i < 0.0 { (n + i).max(0.0) } else { i.min(n) }) as usize
    };
    let (a, b) = (at(start), end.map_or(n as usize, at));
    if b <= a {
        return SharedString::default();
    }
    if s.is_ascii() {
        return SharedString::from(s[a..b].to_string());
    }
    let units: Vec<u16> = s.encode_utf16().collect();
    SharedString::from(String::from_utf16_lossy(&units[a..b]))
}

/// `s.indexOf(pat)` (`last` false) or `s.lastIndexOf(pat)`: where `pat`
/// starts, in UTF-16 code units, or -1.
pub fn index_of(s: &str, pat: &str, last: bool) -> f64 {
    let at = if last { s.rfind(pat) } else { s.find(pat) };
    at.map_or(-1.0, |i| len(&s[..i]))
}

/// `list.slice(start, end)`: JS's indices, a negative one counted from the end.
pub fn slice_list<T: Clone>(v: &[T], start: f64, end: Option<f64>) -> Vec<T> {
    let n = v.len() as f64;
    let at = |i: f64| -> usize {
        let i = if i.is_nan() { 0.0 } else { i.trunc() };
        (if i < 0.0 { (n + i).max(0.0) } else { i.min(n) }) as usize
    };
    let (a, b) = (at(start), end.map_or(v.len(), at));
    if b <= a { Vec::new() } else { v[a..b].to_vec() }
}

/// JS's `Number(text)`: the number the text spells, trimmed; an empty text
/// is 0, a text that spells none NaN.
pub fn number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ if t
            .chars()
            .any(|c| c.is_ascii_alphabetic() && c != 'e' && c != 'E') =>
        {
            f64::NAN
        }
        _ => t.parse::<f64>().unwrap_or(f64::NAN),
    }
}

/// `n.toLocaleString("en")`: grouped by thousands, up to three decimals.
pub fn locale_number(n: f64) -> SharedString {
    if !n.is_finite() {
        return SharedString::from(if n.is_nan() {
            "NaN"
        } else if n > 0.0 {
            "∞"
        } else {
            "-∞"
        });
    }
    let rounded = (n.abs() * 1000.0).round() / 1000.0;
    let whole = rounded.trunc() as u128;
    let digits = whole.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 6);
    if n < 0.0 && rounded != 0.0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    let frac = rounded - rounded.trunc();
    if frac > 0.0 {
        let f = format!("{frac:.3}");
        out.push_str(f.trim_start_matches('0').trim_end_matches('0'));
    }
    SharedString::from(out)
}

/// A JS regular expression: its source in Rust's syntax (which agentui's
/// patterns share: classes, counts, anchors) and its flags (`i`, `m`, `s`
/// inline; `g` is how it is used).
pub struct Pattern(regex::Regex);

impl Pattern {
    /// The pattern of `source` and `flags`; a source Rust's syntax does
    /// not take (a lookbehind, a backreference) matches nothing.
    pub fn new(source: &str, flags: &str) -> Self {
        let mut inline = String::new();
        for f in ['i', 'm', 's'] {
            if flags.contains(f) {
                inline.push(f);
            }
        }
        let source = if inline.is_empty() {
            source.to_string()
        } else {
            format!("(?{inline}){source}")
        };
        Self(
            regex::Regex::new(&source)
                .unwrap_or_else(|_| regex::Regex::new("[^\\s\\S]").expect("a pattern of nothing")),
        )
    }

    /// `pattern.test(s)`.
    pub fn test(&self, s: &str) -> bool {
        self.0.is_match(s)
    }
}

/// A match of `s.matchAll(pattern)`: its `index` (UTF-16 units) and its
/// groups (`match[0]` the whole, `match[n]` the nth, empty where a group
/// took nothing).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JsMatch {
    /// `match.index`.
    pub index: f64,
    /// `match[0]`, `match[1]`, ...
    pub groups: Vec<SharedString>,
}

impl JsMatch {
    /// `match[n]`.
    pub fn group(&self, n: usize) -> SharedString {
        self.groups.get(n).cloned().unwrap_or_default()
    }
}

/// `s.matchAll(pattern)`: every match, its index in UTF-16 units.
pub fn match_all(s: &str, pattern: &Pattern) -> Vec<JsMatch> {
    let ascii = s.is_ascii();
    let mut units = 0usize;
    let mut last = 0usize;
    pattern
        .0
        .captures_iter(s)
        .map(|c| {
            let at = c.get(0).map_or(0, |m| m.start());
            units += if ascii {
                at - last
            } else {
                s[last..at].encode_utf16().count()
            };
            last = at;
            JsMatch {
                index: units as f64,
                groups: c
                    .iter()
                    .map(|g| {
                        g.map_or_else(SharedString::default, |g| {
                            SharedString::from(g.as_str().to_string())
                        })
                    })
                    .collect(),
            }
        })
        .collect()
}

/// `s.replace(pattern, with)`: the first match (every one with `g`), `$&`
/// and `$1` as Rust's `${0}` and `${1}`.
pub fn replace(s: &str, pattern: &Pattern, with: &str, all: bool) -> SharedString {
    let with = with.replace("$&", "${0}");
    SharedString::from(if all {
        pattern.0.replace_all(s, with.as_str()).into_owned()
    } else {
        pattern.0.replace(s, with.as_str()).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_slices_count_utf16_units() {
        assert_eq!(len("abc"), 3.0);
        assert_eq!(len("a😀"), 3.0);
        assert_eq!(&*slice("hello", 1.0, Some(3.0)), "el");
        assert_eq!(&*slice("hello", -3.0, None), "llo");
        assert_eq!(&*slice("hello", 4.0, Some(2.0)), "");
        assert_eq!(&*slice("a😀b", 1.0, Some(3.0)), "😀");
    }

    #[test]
    fn patterns_match_with_utf16_indexes() {
        let p = Pattern::new("\\S{3,}", "g");
        let m = match_all("a 😀bcd ef ghij", &p);
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].index, 2.0);
        assert_eq!(&*m[0].group(0), "😀bcd");
        assert_eq!(m[1].index, 11.0);
        assert!(Pattern::new("ACME", "i").test("acme"));
        assert_eq!(&*replace("a\n", &Pattern::new("\\n$", ""), "", false), "a");
    }

    #[test]
    fn numbers_of_text_are_jss() {
        assert_eq!(number(" 1.25 "), 1.25);
        assert_eq!(number(""), 0.0);
        assert_eq!(number("1e3"), 1000.0);
        assert!(number("nan").is_nan() && number("12px").is_nan());
        assert_eq!(number("-Infinity"), f64::NEG_INFINITY);
    }

    #[test]
    fn locale_numbers_group_thousands() {
        assert_eq!(&*locale_number(261120.0), "261,120");
        assert_eq!(&*locale_number(1.0), "1");
        assert_eq!(&*locale_number(-1234.5), "-1,234.5");
        assert_eq!(&*locale_number(999.0), "999");
    }
}
