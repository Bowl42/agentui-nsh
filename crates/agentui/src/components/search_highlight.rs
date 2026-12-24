//! SearchMark and SearchHighlight: agentui's `src/components/search-highlight.tsx`,
//! written by hand: NFKC + case-folded multi-term
//! matching that keeps combining marks and Hangul Jamo runs whole, marking each
//! match in place with a stronger tint on the current match.
// tsx2rs-override: src/components/search-highlight.tsx#SearchMark
// source-sha256: 6dcae889f6328d6dfa229b1fe9657bfb4ffaa07a09643f9e54579f9eac7d11a9
// source-rev: af666c4
// tsx2rs-override: src/components/search-highlight.tsx#SearchHighlight
// source-sha256: ac7236146a27001bfba3d68a80933c5198babd044d047453ea0fdfeaf1719c3e
// source-rev: af666c4

use std::sync::LazyLock;

use icu_normalizer::ComposingNormalizerBorrowed;
use nsh_core::prelude::*;
use regex::Regex;

use crate::theme::{color, number};
use crate::ui::icon::IconTone;

/// Where a match sits in a UTF-8 string: byte range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextMatch {
    /// Start byte offset in the original string.
    pub start: usize,
    /// Exclusive end byte offset in the original string.
    pub end: usize,
}

static SEGMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\u{1100}-\u{11ff}]+|\P{M}\p{M}*|\p{M}+").unwrap());

fn normalize(s: &str) -> String {
    ComposingNormalizerBorrowed::new_nfkc()
        .normalize(s)
        .to_lowercase()
}

fn push_merged(matches: &mut Vec<TextMatch>, start: usize, end: usize) {
    if let Some(prev) = matches.last_mut()
        && start <= prev.end
    {
        prev.end = prev.end.max(end);
    } else {
        matches.push(TextMatch { start, end });
    }
}

/// Where `terms` occur in `source`: case-insensitive, NFKC-normalized (full-width
/// and compatibility forms match), keeping combining marks with their base letter,
/// returning byte ranges in `source` with overlapping or adjacent matches merged.
pub fn search_matches(source: &str, terms: &[SharedString]) -> Vec<TextMatch> {
    let mut needles: Vec<String> = Vec::new();
    for term in terms {
        let folded = normalize(term);
        if !folded.is_empty() && !needles.contains(&folded) {
            needles.push(folded);
        }
    }
    if needles.is_empty() || source.is_empty() {
        return Vec::new();
    }
    needles.sort_by_key(|n| std::cmp::Reverse(n.len()));

    let whole = normalize(source);
    if !needles.iter().any(|n| whole.contains(n.as_str())) {
        return Vec::new();
    }

    let pattern_src = needles
        .iter()
        .map(|n| regex::escape(n))
        .collect::<Vec<_>>()
        .join("|");
    let Ok(pattern) = Regex::new(&pattern_src) else {
        return Vec::new();
    };

    let mut matches = Vec::new();
    if source.is_ascii() {
        for m in pattern.find_iter(&whole) {
            push_merged(&mut matches, m.start(), m.end());
        }
        return matches;
    }

    let mut normalized = String::with_capacity(whole.len());
    let mut places: Vec<TextMatch> = Vec::with_capacity(whole.len());
    for seg in SEGMENT_RE.find_iter(source) {
        let folded = normalize(seg.as_str());
        normalized.push_str(&folded);
        for _ in 0..folded.len() {
            places.push(TextMatch {
                start: seg.start(),
                end: seg.end(),
            });
        }
    }
    for m in pattern.find_iter(&normalized) {
        let Some(first) = places.get(m.start()) else {
            continue;
        };
        let Some(last) = places.get(m.end().saturating_sub(1)) else {
            continue;
        };
        push_merged(&mut matches, first.start, last.end);
    }
    matches
}

/// Same as [`search_matches`], returning UTF-16 code-unit offsets (agentui's
/// JS `textMatches`).
pub fn search_matches_utf16(source: &str, terms: &[SharedString]) -> Vec<TextMatch> {
    let byte_matches = search_matches(source, terms);
    if source.is_ascii() {
        return byte_matches;
    }
    let to_utf16 = |byte_idx: usize| source[..byte_idx].encode_utf16().count();
    byte_matches
        .into_iter()
        .map(|m| TextMatch {
            start: to_utf16(m.start),
            end: to_utf16(m.end),
        })
        .collect()
}

/// The props of [`SearchMark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchMarkProps {
    /// Whether this mark is the currently focused match (stronger tint).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `SearchMark`: a highlighted search match in neutral greys, darker
/// when `current` is true, and inverted inside a tooltip.
#[component]
pub fn SearchMark(props: SearchMarkProps) -> impl IntoElement {
    let in_tooltip_content = crate::slot::inside("tooltip-content");
    crate::ink::provide_fixed(IconTone::Default);
    text("")
        .style_with(move |s| {
            let current = props.current.get();
            let s = s
                .rounded(px(number::radius_xs()))
                .font_weight(FontWeight::SEMIBOLD);
            if in_tooltip_content {
                s.bg(color::background().opacity(if current { 0.3 } else { 0.2 }))
                    .text_color(color::background())
            } else {
                s.bg(color::foreground().opacity(if current { 0.2 } else { 0.1 }))
                    .text_color(color::foreground())
            }
        })
        .child(props.children)
}

/// The props of [`SearchHighlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchHighlightProps {
    /// Search terms to highlight.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Zero-based index of the current match (stronger mark tint).
    pub current: Prop<Option<f64>>,
    /// Plain text to match and mark; when omitted, renders `children` as-is.
    pub text: Prop<Option<SharedString>>,
    /// Fallback content when `text` is not provided.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// agentui's `SearchHighlight`: text with every match of `terms` wrapped in a
/// [`SearchMark`], with `current` rendered stronger.
#[component]
pub fn SearchHighlight(props: SearchHighlightProps) -> impl IntoElement {
    dynamic(move || {
        let Some(source) = props.text.get() else {
            return crate::ui::text::text().child(props.children).into_element();
        };
        let terms = props.terms.get();
        let current = props
            .current
            .get()
            .and_then(|n| (n >= 0.0).then_some(n as usize));
        let matches = search_matches(&source, &terms);
        let mut out = crate::ui::text::text();
        if matches.is_empty() {
            out = out.child(nsh_core::prelude::text(source));
            return out.into_element();
        }
        let mut at = 0usize;
        for (idx, m) in matches.into_iter().enumerate() {
            if m.start > at {
                out = out.child(nsh_core::prelude::text(SharedString::from(
                    source[at..m.start].to_owned(),
                )));
            }
            out = out.child(search_mark().current(current == Some(idx)).child(
                nsh_core::prelude::text(SharedString::from(source[m.start..m.end].to_owned())),
            ));
            at = m.end;
        }
        if at < source.len() {
            out = out.child(nsh_core::prelude::text(SharedString::from(
                source[at..].to_owned(),
            )));
        }
        out.into_element()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_matches_handles_nfkc_accents_overlaps_and_empty_terms() {
        let terms = vec![SharedString::from("CAFÉ")];
        let src = "Cafe\u{0301} café";
        let m = search_matches(src, &terms);
        assert_eq!(m.len(), 2);
        assert_eq!(&src[m[0].start..m[0].end], "Cafe\u{0301}");
        assert_eq!(&src[m[1].start..m[1].end], "café");

        let full = "Deploy the images, then ＤＥＰＬＯＹ the cache.";
        let fm = search_matches(full, &[SharedString::from("deploy")]);
        assert_eq!(fm.len(), 2);
        assert_eq!(&full[fm[0].start..fm[0].end], "Deploy");
        assert_eq!(&full[fm[1].start..fm[1].end], "ＤＥＰＬＯＹ");

        let ov = search_matches("aaa", &[SharedString::from("aa"), SharedString::from("a")]);
        assert_eq!(ov, vec![TextMatch { start: 0, end: 3 }]);

        let empty = search_matches(
            "anything",
            &[SharedString::from(" "), SharedString::from("")],
        );
        assert!(empty.is_empty());
    }
}
