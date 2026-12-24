//! AspectRatioIcon: agentui's `src/components/aspect-ratio-icon.tsx`, written
//! by hand (tools/tsx2rs rules.md, "Hand-written modules"): agentui's
//! 24-point SVG, its rounded rectangle of the ratio's shape (its long side
//! 20 points, its short one at least 6, stroked 2, dashed when the ratio is
//! not known), drawn as the same SVG in an image tinted the current color.
// tsx2rs-override: src/components/aspect-ratio-icon.tsx#AspectRatioIcon
// source-sha256: 5d24903a9df3f8eea3c5d24e204752b76aabef765eb4c122e1bd78b91ad830e6
// source-rev: 00d0a93

use nsh_core::{element::ImageSrc, prelude::*};

use crate::ui::icon::IconTone;

/// agentui's `parseRatio`: `"16:9"`, `"4/3"`, `"3x2"`, `"1×1"` (or a number
/// as its text, `"1.5"`) as a width and a height, both positive; none
/// otherwise.
pub fn parse_ratio(ratio: &str) -> Option<(f64, f64)> {
    let parts: Vec<&str> = ratio.split([':', '/', 'x', '×']).map(str::trim).collect();
    let num = |s: &str| s.parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0);
    match parts.as_slice() {
        [w] => num(w).map(|w| (w, 1.0)),
        [w, h] => Some((num(w)?, num(h)?)),
        _ => None,
    }
}

/// The props of [`AspectRatioIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AspectRatioIconProps {
    /// agentui's `ratio`: `"16:9"`, `"4/3"`, a number as text; none or
    /// unknown draws a dashed square.
    pub ratio: Prop<Option<SharedString>>,
}

/// agentui's `AspectRatioIcon`.
#[component]
pub fn AspectRatioIcon(props: AspectRatioIconProps) -> impl IntoElement {
    let ink = crate::ink::current();
    let src = move || {
        let known = props.ratio.get().and_then(|r| parse_ratio(&r));
        let (w, h) = match known {
            Some((w, h)) => {
                let scale = 20.0 / w.max(h);
                ((w * scale).max(6.0), (h * scale).max(6.0))
            }
            None => (16.0, 16.0),
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><rect x="{}" y="{}" width="{w}" height="{h}" rx="2" {}/></svg>"#,
            (24.0 - w) / 2.0,
            (24.0 - h) / 2.0,
            if known.is_some() {
                ""
            } else {
                r#"stroke-dasharray="3 3""#
            },
        );
        ImageSrc::from(format!(
            "data:image/svg+xml;utf8,{}",
            crate::ui::icon::encode_uri_component(&svg)
        ))
    };
    image(src)
        .size(px(24.0))
        .flex_shrink_0()
        .accessible(false)
        .style_with(move |s| {
            s.tint_color(ink.map(|i| i.get()).unwrap_or(IconTone::Default).color())
        })
}

#[cfg(test)]
mod tests {
    use super::parse_ratio;

    #[test]
    fn ratios_parse_as_agentuis() {
        assert_eq!(parse_ratio("16:9"), Some((16.0, 9.0)));
        assert_eq!(parse_ratio("4 / 3"), Some((4.0, 3.0)));
        assert_eq!(parse_ratio("3x2"), Some((3.0, 2.0)));
        assert_eq!(parse_ratio("1×1"), Some((1.0, 1.0)));
        assert_eq!(parse_ratio("1.5"), Some((1.5, 1.0)));
        assert_eq!(parse_ratio("0:1"), None);
        assert_eq!(parse_ratio("1:2:3"), None);
        assert_eq!(parse_ratio("wide"), None);
    }
}
