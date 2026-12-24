//! CodeReadout: agentui's `src/components/code-readout.tsx`, written by
//! hand.
// tsx2rs-override: src/components/code-readout.tsx#CodeReadout
// source-sha256: 1e305a40bc54e344acde24c40a9b0fd823723a144c0630ea6b0c886e1364ddc4
// source-rev: 00d0a93

use nsh_core::{LineHeight, prelude::*};

use crate::theme::number;

/// The props of [`CodeReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeReadoutProps {
    /// The code, as it is typed: "ABCD1234".
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Characters to a group; 0 for none (default 4).
    #[prop(default = 4.0)]
    pub group: Prop<f64>,
    /// What the code is, for a screen reader: "Your code".
    pub label: Prop<Option<SharedString>>,
}

/// The groups `value` shows in: a code with separators of its own
/// ("ABCD-1234") keeps them, as typed, and is not grouped again.
fn groups(value: &str, group: usize) -> Vec<String> {
    let separated = value.chars().any(|c| !c.is_alphanumeric());
    if group == 0 || separated {
        return vec![value.to_string()];
    }
    let chars: Vec<char> = value.chars().collect();
    chars.chunks(group).map(|c| c.iter().collect()).collect()
}

/// agentui's `CodeReadout`: a short code read out to be typed elsewhere (a
/// sign-in's one-time code, a device's pairing code): large (32 points on
/// 40-point lines), monospaced, medium, its characters in groups apart by
/// 12 points that are no space, so it is selected whole. Read out character
/// by character to a screen reader, its `label` first.
#[component]
pub fn CodeReadout(props: CodeReadoutProps) -> impl IntoElement {
    let parts = computed(move || {
        let group = props.group.get().max(0.0) as usize;
        props.value.with(|v| groups(v, group))
    });
    let spoken = move || {
        let spoken = props
            .value
            .with(|v| v.chars().map(String::from).collect::<Vec<_>>().join(" "));
        Some(SharedString::from(match props.label.get() {
            Some(label) if !label.is_empty() => format!("{label}: {spoken}"),
            _ => spoken,
        }))
    };
    view()
        .flex_row()
        .gap_3()
        .role(AccessibilityRole::Image)
        .accessible(true)
        .optional_label(spoken)
        .selectable(true)
        .style_with(|s| {
            s.font_family(crate::ui::text::mono_family())
                .text_size(px(number::text_readout()))
                .line_height(LineHeight::Points(px(number::leading_readout())))
                .font_weight(FontWeight::MEDIUM)
                // `tracking-wider`: 0.05em.
                .letter_spacing(px(number::text_readout() * 0.05))
                .whitespace_nowrap()
                .tabular_nums()
        })
        .child(each(
            move || parts.get().into_iter().enumerate().collect::<Vec<_>>(),
            |p: &(usize, String)| p.0,
            |part, _| text(move || SharedString::from(part.with(|p| p.1.clone()))),
        ))
}

#[cfg(test)]
mod tests {
    use super::groups;

    #[test]
    fn a_code_reads_in_groups_unless_it_has_separators() {
        assert_eq!(groups("ABCD1234", 4), ["ABCD", "1234"]);
        assert_eq!(groups("ABCDE", 2), ["AB", "CD", "E"]);
        assert_eq!(groups("ABCD-1234", 4), ["ABCD-1234"]);
        assert_eq!(groups("ABCD", 0), ["ABCD"]);
    }
}
