//! TooltipText: inverted-surface text helper for rich [`Tooltip`] content.

use nsh_core::prelude::*;

use super::text::{TextSize, TextTone, TextWeight, text as ui_text};
use crate::theme::color;

/// The props of [`TooltipText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipTextProps {
    /// Dimmed secondary text (`background/80`) instead of full inverted ink.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Font weight (default `"medium"`).
    #[prop(default = TextWeight::Medium)]
    pub weight: Prop<TextWeight>,
    /// Text content.
    pub children: Prop<Children>,
}

/// Text on an inverted tooltip surface; secondary copy fades its ink, not the whole panel.
#[component]
pub fn TooltipText(props: TooltipTextProps) -> impl IntoElement {
    ui_text()
        .size(TextSize::Xs)
        .weight(props.weight)
        .tone(TextTone::Inherit)
        .style_with(move |s| {
            s.text_color(if props.muted.get() {
                color::background().opacity(0.8)
            } else {
                color::background()
            })
        })
        .child(props.children)
}
