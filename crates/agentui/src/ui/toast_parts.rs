//! Standalone [`Toast`] and [`ToastStack`] primitives wrapping `nsh_base::toast`
//! and `nsh_base::toast_stack` with agentui's notification surface tokens.

use std::time::Duration;

use nsh_base::{Anchor, SwipeDirection, ToastMotion, ToastTransitionStatus};
use nsh_core::prelude::*;

use super::{
    button::ButtonSize,
    button_extras::icon_button,
    icon::{IconName, IconTone, icon},
    spinner::spinner,
    text::{TextTone, TextWeight, text as ui_text},
};
use crate::theme::{color, motion, number, shadow};

/// Visual severity of a standalone [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ToastVariant {
    /// Plain notification.
    #[default]
    Default,
    /// Success check icon.
    Success,
    /// Informational icon.
    Info,
    /// Warning icon.
    Warning,
    /// Destructive error icon.
    Error,
    /// Activity spinner.
    Loading,
}

impl ToastVariant {
    fn severity_icon(self) -> Option<(IconName, IconTone)> {
        match self {
            ToastVariant::Success => Some((IconName::Tick02, IconTone::Success)),
            ToastVariant::Info => Some((IconName::InformationCircle, IconTone::Info)),
            ToastVariant::Warning => Some((IconName::Alert02, IconTone::Warning)),
            ToastVariant::Error => Some((IconName::Cancel01, IconTone::Destructive)),
            ToastVariant::Default | ToastVariant::Loading => None,
        }
    }
}

/// The props of [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// Notification heading.
    pub title: Prop<SharedString>,
    /// Optional supporting description.
    pub description: Prop<Option<SharedString>>,
    /// Severity variant (default `"default"`).
    #[prop(default)]
    pub variant: Prop<ToastVariant>,
    /// Optional trailing action control.
    pub action: Prop<Option<Slot>>,
    /// Accessible name for the dismiss button (default `"Dismiss notification"`).
    pub close_label: Prop<Option<SharedString>>,
    /// Lifecycle transition phase.
    #[prop(default)]
    pub transition_status: Prop<ToastTransitionStatus>,
    /// Swipe dismissal direction (`None` disables swipe).
    #[prop(default = Some(SwipeDirection::Right))]
    pub swipe_direction: Prop<Option<SwipeDirection>>,
    /// Whether to show the dismiss button (set automatically by the JS face when `onDismissRequest` is provided).
    #[prop(default)]
    pub dismissible: Prop<bool>,
}

/// The events of a [`Toast`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// The user swiped the toast or pressed its dismiss button (`onDismissRequest`).
    DismissRequest,
}

/// Styled notification card wrapping `nsh_base::Toast`.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    nsh_base::toast()
        .transition_status(props.transition_status)
        .swipe_direction(props.swipe_direction)
        .starting_class("opacity-0")
        .ending_class("opacity-0")
        .swiping_class("transition-none")
        .accessibility_label(move || {
            let title = props.title.get();
            match props.description.get() {
                Some(desc) if !desc.is_empty() => {
                    Some(SharedString::from(format!("{title}. {desc}")))
                }
                _ => Some(title),
            }
        })
        .on_dismiss_request(move || cx.emit(ToastEvent::DismissRequest))
        .style_with(move |s| {
            s.flex_row()
                .items_center()
                .gap_3()
                .p_4()
                .rounded(px(number::radius_lg()))
                .border_1()
                .border_color(color::border())
                .bg(color::popover())
                .text_color(color::popover_foreground())
                .shadow(shadow::FLOAT.layers())
        })
        .child(when(
            move || props.variant.get() == ToastVariant::Loading,
            spinner,
        ))
        .child(when(
            move || props.variant.get().severity_icon().is_some(),
            move || {
                icon()
                    .name(move || {
                        props
                            .variant
                            .get()
                            .severity_icon()
                            .map_or(IconName::InformationCircle, |(n, _)| n)
                    })
                    .tone(move || props.variant.get().severity_icon().map(|(_, t)| t))
            },
        ))
        .child(
            view()
                .flex_1()
                .gap_1()
                .child(
                    ui_text()
                        .weight(TextWeight::Medium)
                        .child(text(move || props.title.get())),
                )
                .child(when(
                    move || {
                        props
                            .description
                            .with(|d| d.as_ref().is_some_and(|s| !s.is_empty()))
                    },
                    move || {
                        ui_text()
                            .tone(TextTone::Muted)
                            .child(text(move || props.description.get().unwrap_or_default()))
                    },
                )),
        )
        .child(when(
            move || props.action.with(Option::is_some),
            move || props.action.place(|c| c),
        ))
        .child(when(props.dismissible, move || {
            icon_button()
                .size(ButtonSize::Xs)
                .icon(IconName::Cancel01)
                .label(move || {
                    props
                        .close_label
                        .get()
                        .unwrap_or_else(|| "Dismiss notification".into())
                })
                .on_press(move || cx.emit(ToastEvent::DismissRequest))
        }))
}

/// The props of [`ToastStack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastStackProps {
    /// Viewport corner/edge the stack anchors to (default `"topRight"`).
    #[prop(default)]
    pub placement: Prop<Anchor>,
    /// Dismiss newest toast on Escape (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Toast children, oldest first.
    pub children: Prop<Children>,
}

/// The events of a [`ToastStack`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastStackEvent {
    /// Pointer or touch expanded or collapsed the stack (`onExpandedChange`).
    #[args(expanded)]
    ExpandedChange(bool),
    /// Escape pressed while stack holds toasts (`onCancel`).
    Cancel,
}

/// Styled toast stack wrapping `nsh_base::ToastStack`.
#[component]
pub fn ToastStack(props: ToastStackProps, cx: Scope<ToastStackEvent>) -> impl IntoElement {
    nsh_base::toast_stack()
        .placement(props.placement)
        .close_on_escape(props.close_on_escape)
        .motion(move || {
            let mut m = ToastMotion::sonner();
            m.duration = if reduce_motion() {
                Duration::ZERO
            } else {
                Duration::from_millis(motion::SLIDE as u64)
            };
            m.exit_duration = if reduce_motion() {
                Duration::ZERO
            } else {
                Duration::from_millis(motion::FADE as u64)
            };
            m.expanded_gap = px(8.0);
            m
        })
        .on_expanded_change(move |expanded: &bool| {
            cx.emit(ToastStackEvent::ExpandedChange(*expanded))
        })
        .on_cancel(move || cx.emit(ToastStackEvent::Cancel))
        .w_80()
        .child(props.children)
}
