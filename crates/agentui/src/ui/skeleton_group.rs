//! SkeletonGroup: a named loading region that waits `motion::WAIT` (300ms)
//! before fading in so quick loads do not flash.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::theme::{ease, motion};

/// The props of [`SkeletonGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonGroupProps {
    /// Accessible name for the loading region.
    pub label: Prop<SharedString>,
    /// Skeleton placeholders inside the group.
    pub children: Prop<Children>,
}

/// A named loading region that waits before appearing, avoiding flashes for quick loads.
#[component]
pub fn SkeletonGroup(props: SkeletonGroupProps) -> impl IntoElement {
    let shown = signal(false);
    let timer = set_timeout(Duration::from_millis(motion::WAIT as u64), move || {
        shown.set(true);
    });
    cleanup(move || timer.cancel());
    view()
        .role(AccessibilityRole::Group)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .optional_label(move || Some(props.label.get()))
        .style_with(move |s| {
            let duration = if reduce_motion() { 0.0 } else { motion::FADE };
            s.opacity(if shown.get() { 1.0 } else { 0.0 })
                .transition_opacity()
                .duration(duration)
                .ease_bezier(
                    ease::ENTER[0],
                    ease::ENTER[1],
                    ease::ENTER[2],
                    ease::ENTER[3],
                )
        })
        .child(props.children)
}
