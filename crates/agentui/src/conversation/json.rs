//! JSON as JavaScript reads and writes it: `JSON.parse` keeping an object's
//! keys in their order, and `JSON.stringify(value, null, 2)`. agentui shows
//! a tool call's fields in the order they came; serde_json's map sorts
//! them unless a build turns on its `preserve_order`, which this crate does
//! not choose for its apps.

/// A JSON value, an object's keys in their order.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true`, `false`.
    Bool(bool),
    /// A number.
    Num(f64),
    /// A string.
    Str(String),
    /// An array.
    Arr(Vec<Json>),
    /// An object: its keys in order (a key given twice keeps its first
    /// place and its last value, as `JSON.parse`).
    Obj(Vec<(String, Json)>),
}

/// `JSON.parse(text)`: none when it is not JSON.
pub fn parse(text: &str) -> Option<Json> {
    let mut p = Parser {
        s: text.as_bytes(),
        at: 0,
        src: text,
    };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    (p.at == p.s.len()).then_some(v)
}

/// agentui's `parseJson`: text that is a JSON object or array, parsed.
pub fn parse_json(text: &str) -> Option<Json> {
    let t = text.trim();
    if !t.starts_with(['[', '{']) {
        return None;
    }
    parse(t)
}

struct Parser<'a> {
    s: &'a [u8],
    at: usize,
    src: &'a str,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && matches!(self.s[self.at], b' ' | b'\t' | b'\n' | b'\r') {
            self.at += 1;
        }
    }

    fn eat(&mut self, b: u8) -> Option<()> {
        (self.s.get(self.at) == Some(&b)).then(|| self.at += 1)
    }

    fn word(&mut self, w: &str) -> Option<()> {
        self.src[self.at..]
            .starts_with(w)
            .then(|| self.at += w.len())
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > 512 {
            return None;
        }
        match *self.s.get(self.at)? {
            b'n' => self.word("null").map(|_| Json::Null),
            b't' => self.word("true").map(|_| Json::Bool(true)),
            b'f' => self.word("false").map(|_| Json::Bool(false)),
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                self.ws();
                if self.eat(b']').is_some() {
                    return Some(Json::Arr(items));
                }
                loop {
                    self.ws();
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    if self.eat(b',').is_some() {
                        continue;
                    }
                    self.eat(b']')?;
                    return Some(Json::Arr(items));
                }
            }
            b'{' => {
                self.at += 1;
                let mut fields: Vec<(String, Json)> = Vec::new();
                self.ws();
                if self.eat(b'}').is_some() {
                    return Some(Json::Obj(fields));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.ws();
                    self.eat(b':')?;
                    self.ws();
                    let value = self.value(depth + 1)?;
                    match fields.iter_mut().find(|(k, _)| *k == key) {
                        Some(field) => field.1 = value,
                        None => fields.push((key, value)),
                    }
                    self.ws();
                    if self.eat(b',').is_some() {
                        continue;
                    }
                    self.eat(b'}')?;
                    return Some(Json::Obj(fields));
                }
            }
            _ => self.number().map(Json::Num),
        }
    }

    fn number(&mut self) -> Option<f64> {
        let start = self.at;
        self.eat(b'-');
        let digits = |p: &mut Self| {
            let from = p.at;
            while p.at < p.s.len() && p.s[p.at].is_ascii_digit() {
                p.at += 1;
            }
            p.at > from
        };
        if self.eat(b'0').is_none() && !digits(self) {
            return None;
        }
        if self.eat(b'.').is_some() && !digits(self) {
            return None;
        }
        if matches!(self.s.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.s.get(self.at), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if !digits(self) {
                return None;
            }
        }
        self.src[start..self.at].parse().ok()
    }

    fn hex4(&mut self) -> Option<u32> {
        let h = self.src.get(self.at..self.at + 4)?;
        self.at += 4;
        u32::from_str_radix(h, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out = String::new();
        loop {
            let rest = &self.src[self.at..];
            let end = rest.find(['"', '\\'])?;
            let run = &rest[..end];
            if run.chars().any(|c| (c as u32) < 0x20) {
                return None;
            }
            out.push_str(run);
            self.at += end;
            if self.eat(b'"').is_some() {
                return Some(out);
            }
            self.at += 1;
            let c = *self.s.get(self.at)?;
            self.at += 1;
            out.push(match c {
                b'"' => '"',
                b'\\' => '\\',
                b'/' => '/',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'u' => {
                    let hi = self.hex4()?;
                    if (0xD800..0xDC00).contains(&hi) && self.src[self.at..].starts_with("\\u") {
                        let save = self.at;
                        self.at += 2;
                        let lo = self.hex4()?;
                        if (0xDC00..0xE000).contains(&lo) {
                            char::from_u32(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00))?
                        } else {
                            self.at = save;
                            '\u{FFFD}'
                        }
                    } else {
                        char::from_u32(hi).unwrap_or('\u{FFFD}')
                    }
                }
                _ => return None,
            });
        }
    }
}

/// JavaScript's `String(n)` of a number.
pub fn js_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if n == 0.0 {
        return "0".into();
    }
    let a = n.abs();
    if (1e-6..1e21).contains(&a) {
        return format!("{n}");
    }
    let e = format!("{n:e}");
    match e.split_once('e') {
        Some((m, x)) if !x.starts_with('-') => format!("{m}e+{x}"),
        _ => e,
    }
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

impl Json {
    /// `JSON.stringify(value, null, 2)`.
    pub fn pretty(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, 0);
        out
    }

    /// `String(value)` of a value that is not an object or an array.
    pub fn to_js_string(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => js_number(*n),
            Json::Str(s) => s.clone(),
            _ => self.pretty(),
        }
    }

    fn write(&self, out: &mut String, depth: usize) {
        let pad = |out: &mut String, d: usize| {
            out.push('\n');
            out.extend(std::iter::repeat_n("  ", d));
        };
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) if n.is_finite() => out.push_str(&js_number(*n)),
            Json::Num(_) => out.push_str("null"),
            Json::Str(s) => quote(s, out),
            Json::Arr(items) if items.is_empty() => out.push_str("[]"),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pad(out, depth + 1);
                    item.write(out, depth + 1);
                }
                pad(out, depth);
                out.push(']');
            }
            Json::Obj(fields) if fields.is_empty() => out.push_str("{}"),
            Json::Obj(fields) => {
                out.push('{');
                for (i, (k, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pad(out, depth + 1);
                    quote(k, out);
                    out.push_str(": ");
                    v.write(out, depth + 1);
                }
                pad(out, depth);
                out.push('}');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_keep_their_order_and_print_as_javascript_does() {
        let v =
            parse(r#"{"z":1,"a":[true,null,{"x":"\"q\"\n"}],"e":{},"n":1.5e300,"z":2}"#).unwrap();
        assert_eq!(
            v.pretty(),
            "{\n  \"z\": 2,\n  \"a\": [\n    true,\n    null,\n    {\n      \"x\": \"\\\"q\\\"\\n\"\n    }\n  ],\n  \"e\": {},\n  \"n\": 1.5e+300\n}"
        );
        assert_eq!(parse_json(" [1, 2] ").unwrap().pretty(), "[\n  1,\n  2\n]");
        assert_eq!(parse_json("12"), None);
        assert_eq!(parse_json("{bad}"), None);
        assert_eq!(parse("\"\\ud83d\\ude00\""), Some(Json::Str("😀".into())));
        assert_eq!(js_number(120.0), "120");
        assert_eq!(js_number(0.1), "0.1");
        assert_eq!(js_number(1e-7), "1e-7");
        assert_eq!(js_number(1e21), "1e+21");
    }
}
