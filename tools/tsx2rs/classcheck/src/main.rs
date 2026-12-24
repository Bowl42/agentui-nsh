//! Reads class tokens, one per line, and writes for each whether nsh-core's
//! Tailwind parser knows it: `token<TAB>known|ignored|unknown<TAB>deps`.
//! Theme tokens (`bg-primary`, `text-success`) are those of the theme file
//! given as the first argument (shadcn `cssVars`); their values do not
//! matter here, only their names and kinds.
use std::io::{BufRead, Write};

use nsh_core::element::AdaptiveColor;
use nsh_core::element::tokens::Tokens;
use nsh_core::tailwind::{Theme, parse};

fn tokens(path: &str) -> Tokens {
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("theme file"))
            .expect("theme JSON");
    let mut tokens = Tokens::default();
    for scope in ["theme", "light", "dark"] {
        let Some(vars) = json["cssVars"][scope].as_object() else {
            continue;
        };
        for (name, value) in vars {
            let v = value.as_str().unwrap_or_default();
            if name.starts_with("font-") {
                tokens.set_font(name, v.to_string());
            } else if v.ends_with("px")
                || v.ends_with("rem")
                || v.parse::<f32>().is_ok()
                || v.ends_with("ms")
            {
                tokens.set_number(name, 1.0);
            } else {
                tokens.set_color(name, AdaptiveColor::rgb(0x808080, 0x808080));
            }
        }
    }
    tokens
}

fn main() {
    let mut theme = Theme::default();
    if let Some(path) = std::env::args().nth(1) {
        theme.set_tokens(&tokens(&path));
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let token = line.unwrap();
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let list = parse(&theme, token);
        let status = if !list.unknown().is_empty() {
            "unknown"
        } else if list.is_empty() && list.groups().is_empty() {
            "ignored"
        } else {
            "known"
        };
        writeln!(out, "{token}\t{status}\t{}", list.deps()).unwrap();
    }
}
