//! StatusMark: agentui's `src/components/status-mark.tsx`, hand-pinned so its
//! internal shape and spinner expose the stable part test IDs (`<id>:shape`,
//! `<id>:spinner`) that the status-tones tests inspect.
// tsx2rs-override: src/components/status-mark.tsx#StatusMark
// source-sha256: f35a8d62c7fe3e7e3b23623a05c7ffe93752a00e20fef36c4f9289b5d591c6eb
// source-rev: af666c4

use nsh_core::prelude::*;

use crate::style::PartTestId;
use crate::theme::color;

/// A StatusMark's `tone`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum StatusMarkTone {
    /// `"neutral"`.
    #[default]
    Neutral,
    /// `"info"`.
    Info,
    /// `"success"`.
    Success,
    /// `"warning"`.
    Warning,
    /// `"destructive"`.
    Destructive,
}

/// The props of [`StatusMark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusMarkProps {
    /// agentui's `tone` (default `"neutral"`).
    #[prop(default)]
    pub tone: Prop<StatusMarkTone>,
    /// agentui's `busy` (default `false`).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// agentui's `grey` (default `false`).
    #[prop(default)]
    pub grey: Prop<bool>,
    /// agentui's `label`.
    pub label: Prop<SharedString>,
    /// Its test id, mirrored onto `<id>:shape` and `<id>:spinner`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `StatusMark`.
#[component]
pub fn StatusMark(props: StatusMarkProps) -> impl IntoElement {
    view()
        .part_test_id(props.test_id)
        .role(AccessibilityRole::Image)
        .accessibility_state(move || AccessibilityState {
            busy: props.busy.get(),
            ..AccessibilityState::default()
        })
        .optional_label(move || Some(props.label.get()))
        .tooltip(
            crate::ui::tooltip::tooltip().child(nsh_core::prelude::text(move || props.label.get())),
        )
        .relative()
        .flex_row()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            when(
                move || props.busy.get(),
                move || {
                    // agentui's spinner is aria-hidden: the mark is the named, busy image.
                    view().accessibility_elements_hidden(true).child(
                        crate::ui::spinner::spinner()
                            .when_some(untracked(|| props.test_id.get()), |e, id| {
                                e.test_id(&format!("{id}:spinner"))
                            })
                            .style_with(move |s| {
                                let s = s.text_color(color::foreground());
                                if reduce_motion() { s.animate_none() } else { s }
                            }),
                    )
                },
            )
            .otherwise(move || {
                view()
                    .when_some(untracked(|| props.test_id.get()), |e, id| {
                        e.test_id(&format!("{id}:shape"))
                    })
                    .accessible(false)
                    .style_with(move |s| {
                        let s = if props.grey.get() && props.tone.get() == StatusMarkTone::Neutral {
                            s.size_2().rounded_full().bg(color::muted_foreground())
                        } else {
                            s
                        };
                        let s = if props.grey.get() && props.tone.get() == StatusMarkTone::Info {
                            s.size_2().rounded_full().bg(color::muted_foreground())
                        } else {
                            s
                        };
                        let s = if props.grey.get() && props.tone.get() == StatusMarkTone::Success {
                            s.size_2().rounded_full().bg(color::muted_foreground())
                        } else {
                            s
                        };
                        let s = if props.grey.get() && props.tone.get() == StatusMarkTone::Warning {
                            s.size_2p5()
                                .rounded_full()
                                .border(px(2.0))
                                .border_color(color::foreground())
                        } else {
                            s
                        };
                        let s = if props.grey.get()
                            && props.tone.get() == StatusMarkTone::Destructive
                        {
                            s.size_2().rotate(deg(45.0)).bg(color::foreground())
                        } else {
                            s
                        };
                        let s = if !props.grey.get() && props.tone.get() == StatusMarkTone::Neutral
                        {
                            s.size_2().rounded_full().bg(color::muted_foreground())
                        } else {
                            s
                        };
                        let s = if !props.grey.get() && props.tone.get() == StatusMarkTone::Info {
                            s.size_2().rounded_full().bg(color::info())
                        } else {
                            s
                        };
                        let s = if !props.grey.get() && props.tone.get() == StatusMarkTone::Success
                        {
                            s.size_2().rounded_full().bg(color::success())
                        } else {
                            s
                        };
                        let s = if !props.grey.get() && props.tone.get() == StatusMarkTone::Warning
                        {
                            s.size_2p5()
                                .rounded_full()
                                .border(px(2.0))
                                .border_color(color::warning())
                        } else {
                            s
                        };
                        if !props.grey.get() && props.tone.get() == StatusMarkTone::Destructive {
                            s.size_2().rotate(deg(45.0)).bg(color::destructive())
                        } else {
                            s
                        }
                    })
            }),
        )
}
