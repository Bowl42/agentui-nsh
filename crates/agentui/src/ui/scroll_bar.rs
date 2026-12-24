//! ScrollBar: wraps `nsh_base::Scrollbar` with agentui's compact track,
//! rounded thumb, and motion timings.

use nsh_base::{ScrollbarMode, ScrollbarMotion, ScrollbarTarget};
use nsh_core::{geometry::Axis, prelude::*};

use crate::theme::motion;

/// The props of [`ScrollBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollBarProps {
    /// Scroll view or list this bar tracks and controls.
    #[prop(default)]
    pub scroll: Prop<ScrollbarTarget>,
    /// Axis along which the track runs (default `"vertical"`).
    #[prop(default = Axis::Vertical)]
    pub axis: Prop<Axis>,
    /// Visibility mode (`"scrolling"`, `"hover"`, or `"always"`).
    #[prop(default)]
    pub mode: Prop<ScrollbarMode>,
    /// Minimum thumb length in points (default `48`).
    #[prop(default = px(48.0))]
    pub min_thumb_length: Prop<Points>,
    /// Accessible name for the scrollbar.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Standalone styled scrollbar linked to a scroll view or list.
#[component]
pub fn ScrollBar(props: ScrollBarProps) -> impl IntoElement {
    let mut bar_motion = ScrollbarMotion::default();
    bar_motion.idle = motion::PULSE as f64;
    bar_motion.enter = motion::HOVER as f64;
    bar_motion.exit = motion::FADE as f64;
    nsh_base::scrollbar()
        .scroll(props.scroll)
        .axis(props.axis)
        .mode(props.mode)
        .motion(bar_motion)
        .min_thumb_length(props.min_thumb_length)
        .accessibility_label(props.accessibility_label)
        .thumb_class("rounded-full bg-border hover:bg-muted-foreground active:bg-muted-foreground")
        .style_with(move |s| {
            let s = s.p(px(1.0));
            match props.axis.get() {
                Axis::Horizontal => s.h_2p5(),
                Axis::Vertical => s.w_2p5(),
            }
        })
}
