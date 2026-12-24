//! Attachment, AttachmentMedia, AttachmentContent, AttachmentTitle, AttachmentDescription, AttachmentActions, AttachmentAction, AttachmentTrigger, AttachmentGroup from agentui.
// tsx2rs-override: src/components/ui/attachment.tsx#AttachmentGroup
// source-sha256: d6f6d3d3daa3c6759f62746edef5e234eda8d2f68de27ff592fa4f3ff45c7451
// source-rev: af666c4

use nsh_core::{LineHeight, element::Idiom, element::StyleRefinement, prelude::*};

use super::{
    button::{ButtonSize, ButtonVariant},
    icon::IconTone,
};

use crate::scroll::scroll;
use crate::{
    platform::idiom,
    style::PartTestId,
    theme::{color, number},
};

/// How many of a [`Attachment`]'s parts of each slot are there (its `has-*` classes test them).
#[derive(Clone, Copy)]
struct AttachmentParts {
    triggers: Signal<u32>,
    attachment_content: Signal<u32>,
    attachment_media: Signal<u32>,
}

/// What a [`Attachment`] says of itself to its parts' `group-*` and container classes.
#[derive(Clone, Copy)]
pub(crate) struct AttachmentAttachmentGroup {
    pub(crate) variant: Prop<AttachmentVariant>,
    pub(crate) state: Prop<AttachmentState>,
    pub(crate) size: Prop<AttachmentSize>,
    pub(crate) orientation: Prop<AttachmentOrientation>,
}

#[derive(Clone, Copy)]
struct InAttachmentGroup;

/// A Attachment's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AttachmentVariant {
    /// `"default"`.
    #[default]
    Default,
    /// `"tile"`.
    Tile,
    /// `"filled"`.
    Filled,
}

impl AttachmentVariant {
    /// `variant` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            AttachmentVariant::Default => s,
            AttachmentVariant::Tile => s
                .size_16()
                .min_w_0()
                .overflow_hidden()
                .rounded(px(number::radius_lg()))
                .bg(color::muted())
                .p_0(),
            AttachmentVariant::Filled => s
                .h_11()
                .rounded(px(number::radius_md()))
                .border(px(0.0))
                .bg(color::muted()),
        }
    }
}

/// A Attachment's `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AttachmentSize {
    /// `"default"`.
    #[default]
    Default,
    /// `"sm"`.
    Sm,
    /// `"xs"`.
    Xs,
}

impl AttachmentSize {
    /// `size` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            AttachmentSize::Default => s
                .gap_2()
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm()))),
            AttachmentSize::Sm => s
                .gap_2()
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs()))),
            AttachmentSize::Xs => s
                .gap_1()
                .rounded(px(number::radius_lg()))
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs()))),
        }
    }
}

/// A Attachment's `orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AttachmentOrientation {
    /// `"horizontal"`.
    #[default]
    Horizontal,
    /// `"vertical"`.
    Vertical,
}

impl AttachmentOrientation {
    /// `orientation` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            AttachmentOrientation::Horizontal => s.min_w_40().items_center(),
            AttachmentOrientation::Vertical => s.w_24().flex_col(),
        }
    }
}

/// A Attachment's `state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AttachmentState {
    /// `"idle"`.
    Idle,
    /// `"uploading"`.
    Uploading,
    /// `"processing"`.
    Processing,
    /// `"error"`.
    Error,
    /// `"done"`.
    #[default]
    Done,
}

/// A AttachmentMedia's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AttachmentMediaVariant {
    /// `"icon"`.
    #[default]
    Icon,
    /// `"image"`.
    Image,
}

impl AttachmentMediaVariant {
    /// `variant` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            AttachmentMediaVariant::Icon => s,
            AttachmentMediaVariant::Image => s.opacity(0.6),
        }
    }
}

/// The props of [`Attachment`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentProps {
    /// agentui's `variant` (default `"default"`).
    #[prop(default)]
    pub variant: Prop<AttachmentVariant>,
    /// agentui's `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<AttachmentSize>,
    /// agentui's `orientation` (default `"horizontal"`).
    #[prop(default)]
    pub orientation: Prop<AttachmentOrientation>,
    /// agentui's `state` (default `"done"`).
    #[prop(default)]
    pub state: Prop<AttachmentState>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `Attachment`.
#[component]
pub fn Attachment(props: AttachmentProps) -> impl IntoElement {
    let has_attachment_content = signal(0u32);
    let has_attachment_media = signal(0u32);
    let triggers = signal(0u32);
    provide_context(AttachmentParts {
        triggers,
        attachment_content: has_attachment_content,
        attachment_media: has_attachment_media,
    });
    provide_context(AttachmentAttachmentGroup {
        variant: props.variant,
        state: props.state,
        size: props.size,
        orientation: props.orientation,
    });
    let grp_group = use_context::<InAttachmentGroup>();
    view()
        .group_named("attachment")
        .relative()
        .flex_row()
        .self_start()
        .max_w(relative(1.0))
        .min_w_0()
        .flex_shrink_0()
        .flex_wrap()
        .border_1()
        .style_with(move |s| {
            let s = s
                .rounded(px(number::radius_xl()))
                .bg(color::card())
                .text_color(color::card_foreground());
            let s = props.size.get().style(s);
            let s = props.orientation.get().style(s);
            let s = props.variant.get().style(s);
            let s = if props.state.get() == AttachmentState::Error {
                s.border_color(color::destructive().opacity(0.3))
            } else {
                s
            };
            let s = if dashed_border(props.variant.get(), props.state.get()) {
                s.border_dashed()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Default
                && has_attachment_content.get() > 0
            {
                s.px_3().py_2()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Default && has_attachment_media.get() > 0
            {
                s.p_2()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Sm && has_attachment_content.get() > 0 {
                s.px_2().py_2()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Sm && has_attachment_media.get() > 0 {
                s.p_2()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Xs && has_attachment_content.get() > 0 {
                s.px_2().py_1()
            } else {
                s
            };
            let s = if props.size.get() == AttachmentSize::Xs && has_attachment_media.get() > 0 {
                s.p_1()
            } else {
                s
            };
            let s = if props.orientation.get() == AttachmentOrientation::Vertical
                && has_attachment_content.get() > 0
            {
                s.w_32()
            } else {
                s
            };
            let s = if props.variant.get() == AttachmentVariant::Tile
                && has_attachment_content.get() > 0
            {
                s.p_0()
            } else {
                s
            };
            let s = if props.variant.get() == AttachmentVariant::Tile
                && has_attachment_media.get() > 0
            {
                s.p_0()
            } else {
                s
            };
            let s = if props.variant.get() == AttachmentVariant::Filled
                && has_attachment_content.get() > 0
            {
                s.px_3().py_2()
            } else {
                s
            };
            let s = if props.variant.get() == AttachmentVariant::Filled
                && has_attachment_media.get() > 0
            {
                s.px_3().py_2()
            } else {
                s
            };
            if grp_group.is_some() {
                s.flex_none().basis(Length::Auto)
            } else {
                s
            }
        })
        .hover(|style| {
            style.style_with(move |style| {
                if props.variant.get() == AttachmentVariant::Default && triggers.get() > 0 {
                    style.bg(color::muted().opacity(0.5))
                } else {
                    style
                }
            })
        })
        .focus_within(|s| {
            s.ring(px(1.0))
                .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AttachmentMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentMediaProps {
    /// An image cropped to the media box.
    pub src: Prop<Option<SharedString>>,
    /// agentui's `variant` (default `"icon"`).
    #[prop(default)]
    pub variant: Prop<AttachmentMediaVariant>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AttachmentMedia`.
#[component]
pub fn AttachmentMedia(props: AttachmentMediaProps) -> impl IntoElement {
    if let Some(h) = use_context::<AttachmentParts>() {
        h.attachment_media.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = h.attachment_media.try_get() {
                h.attachment_media.try_set(n.saturating_sub(1));
            }
        });
    }
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    crate::ink::provide_fixed(IconTone::Default);
    crate::ink::provide_size(16.0);
    view()
        .style_with(move |s| {
            let s = s
                .relative()
                .flex_row()
                .aspect_square()
                .w_10()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .rounded(px(number::radius_lg()))
                .bg(color::muted())
                .text_color(color::foreground());
            let s = props.variant.get().style(s);
            let s = if props.variant.get() == AttachmentMediaVariant::Image
                && grp_attachment.is_none_or(|group| {
                    matches!(
                        group.state.get(),
                        AttachmentState::Idle | AttachmentState::Done
                    )
                }) {
                s.opacity(1.0)
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile) {
                s.absolute().inset_0().size_full().w_full().rounded_none()
            } else {
                s
            };
            let s = if grp_attachment
                .is_some_and(|g| g.orientation.get() == AttachmentOrientation::Vertical)
            {
                s.w_full()
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.size.get() == AttachmentSize::Sm) {
                s.w_8()
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.size.get() == AttachmentSize::Xs) {
                s.w_7().rounded(px(number::radius_md()))
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.state.get() == AttachmentState::Error) {
                s.bg(color::destructive().opacity(0.1))
                    .text_color(color::destructive())
            } else {
                s
            };
            if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Filled) {
                s.w_8()
                    .rounded(px(number::radius_md()))
                    .bg(color::card())
                    .inset_ring(px(1.0))
                    .inset_ring_color(color::border())
            } else {
                s
            }
        })
        .child(when(
            move || props.src.with(Option::is_some),
            move || {
                image(move || {
                    nsh_core::element::ImageSrc::from(props.src.get().unwrap_or_default())
                })
                .test_id("attachment-image")
                .size_full()
                .object_fit(nsh_core::ResizeMode::Cover)
            },
        ))
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AttachmentContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentContentProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AttachmentContent`.
#[component]
pub fn AttachmentContent(props: AttachmentContentProps) -> impl IntoElement {
    if let Some(h) = use_context::<AttachmentParts>() {
        h.attachment_content.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = h.attachment_content.try_get() {
                h.attachment_content.try_set(n.saturating_sub(1));
            }
        });
    }
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    view()
        .max_w(relative(1.0))
        .min_w_0()
        .flex_1()
        .line_height(LineHeight::Points(px(16.0)))
        .style_with(move |s| {
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile) {
                s.absolute()
                    .w(px(1.0))
                    .h(px(1.0))
                    .overflow_hidden()
                    .opacity(0.0)
            } else {
                s
            };
            if grp_attachment
                .is_some_and(|g| g.orientation.get() == AttachmentOrientation::Vertical)
            {
                s.px_1()
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AttachmentTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentTitleProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AttachmentTitle`.
#[component]
pub fn AttachmentTitle(props: AttachmentTitleProps) -> impl IntoElement {
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    crate::shimmer::shimmer(
        move || {
            (grp_attachment.is_some_and(|g| g.state.get() == AttachmentState::Processing))
                || (grp_attachment.is_some_and(|g| g.state.get() == AttachmentState::Uploading))
        },
        14.0,
        view()
            .style_with(move |s| {
                let s = s
                    .max_w(relative(1.0))
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM);
                if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Filled) {
                    s.text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                        .font_weight(FontWeight::NORMAL)
                } else {
                    s
                }
            })
            .children_each(props.children, move |child, _| -> AnyElement {
                if child.is_text() {
                    text("")
                        .flex_shrink(1.0)
                        .min_w_0()
                        .truncate()
                        .child(child)
                        .into_element()
                } else {
                    child.into_element()
                }
            }),
    )
}

/// The props of [`AttachmentDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentDescriptionProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AttachmentDescription`.
#[component]
pub fn AttachmentDescription(props: AttachmentDescriptionProps) -> impl IntoElement {
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    crate::ink::provide_fixed(IconTone::Muted);
    view()
        .style_with(move |s| {
            let s = s
                .mt_0p5()
                .min_w_0()
                .truncate()
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
                .max_w(relative(1.0));
            if grp_attachment.is_some_and(|g| g.state.get() == AttachmentState::Error) {
                s.text_color(color::destructive().opacity(0.8))
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .truncate()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AttachmentActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentActionsProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AttachmentActions`.
#[component]
pub fn AttachmentActions(props: AttachmentActionsProps) -> impl IntoElement {
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    view()
        .relative()
        .z_index(20)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .style_with(move |s| {
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile) {
                s.absolute()
                    .top_1()
                    .right_1()
                    .gap_0p5()
                    .opacity(0.0)
                    .group_hover_named("attachment", |s| s.opacity(1.0))
                    .group_focus_within_named("attachment", |s| s.opacity(1.0))
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile)
                && !matches!(idiom(), Idiom::Desktop)
            {
                s.opacity(1.0)
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile)
                && grp_attachment.is_some_and(|g| g.state.get() == AttachmentState::Error)
            {
                s.opacity(1.0)
            } else {
                s
            };
            let s = if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile)
                && !reduce_motion()
            {
                s.transition_opacity()
            } else {
                s
            };
            if grp_attachment
                .is_some_and(|g| g.orientation.get() == AttachmentOrientation::Vertical)
            {
                s.absolute().top_3().right_3().gap_1()
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AttachmentAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentActionProps {
    /// agentui's `variant`.
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size` (default `"icon-xs"`).
    #[prop(default = ButtonSize::IconXs)]
    pub size: Prop<ButtonSize>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// On or off (`aria-pressed`): a toggle button, which screen readers say is pressed or not, and `aria-pressed:` styles follow; `None`, a plain button (crate::press).
    pub pressed: Prop<Option<bool>>,
    /// The current one of a set (`aria-current`, a page's row): screen readers say it is selected, as React Native's `accessibilityState.selected` (nsh-base's button has no current state).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Expanded or collapsed (`aria-expanded`), for a button that shows something: `None` says neither. The element it shows is the host prop `accessibilityControls` (`aria-controls`).
    pub expanded: Prop<Option<bool>>,
    /// Busy (`aria-busy`): what it starts is under way (a list's next rows loading).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Extra press area on each side, in points (agentui's touch hit areas: `pointer-coarse:after:-inset-N`, `touch-target`).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`AttachmentAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentActionEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `AttachmentAction`.
#[component]
pub fn AttachmentAction(
    props: AttachmentActionProps,
    cx: Scope<AttachmentActionEvent>,
) -> impl IntoElement {
    let grp_attachment = use_context::<AttachmentAttachmentGroup>();
    super::button::button()
        .variant(props.variant)
        .size(props.size)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .pressed(props.pressed)
        .current(props.current)
        .expanded(props.expanded)
        .busy(props.busy)
        .hit_slop(move || {
            props
                .hit_slop
                .get()
                .max(if !matches!(idiom(), Idiom::Desktop) {
                    10.0
                } else {
                    0.0
                })
        })
        .on_press(move || cx.emit(AttachmentActionEvent::Press))
        .relative()
        .style_with(move |s| {
            if grp_attachment.is_some_and(|g| g.variant.get() == AttachmentVariant::Tile) {
                s.rounded_full()
                    .bg(color::background().opacity(0.9))
                    .text_color(color::foreground())
                    .shadow_xs()
            } else {
                s
            }
        })
        .child(props.children)
}

/// The props of [`AttachmentTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentTriggerProps {
    /// Where it goes: rendered as a link (agentui: `render={<a href>}`).
    pub href: Prop<Option<SharedString>>,
    /// Its test id, on whichever element it renders as.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes for whichever element it renders as.
    pub class: Prop<Option<SharedString>>,
    /// Rendered as a button (default `true`; pass `false` inside another trigger such as a DropdownMenu).
    #[prop(default = true)]
    pub pressable: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`AttachmentTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentTriggerEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `AttachmentTrigger`.
#[component]
pub fn AttachmentTrigger(
    props: AttachmentTriggerProps,
    cx: Scope<AttachmentTriggerEvent>,
) -> impl IntoElement {
    if let Some(parts) = use_context::<AttachmentParts>() {
        effect(move || {
            if props.href.with(Option::is_some) || props.pressable.get() {
                parts.triggers.update(|count| *count += 1);
                cleanup(move || {
                    if let Some(count) = parts.triggers.try_get() {
                        parts.triggers.try_set(count.saturating_sub(1));
                    }
                });
            }
        });
    }
    when(
        move || props.href.get().is_some(),
        move || {
            nsh_base::link()
                .href(move || props.href.get())
                .app_class(props.class)
                .part_test_id(props.test_id)
                .on_press(move || cx.emit(AttachmentTriggerEvent::Press))
                .accessibility_label(props.accessibility_label)
                .disabled(props.disabled)
                .absolute()
                .inset_0()
                .z_index(10)
                .outline_none()
                .children_each(props.children, move |child, _| -> AnyElement {
                    if child.is_text() {
                        text("")
                            .flex_shrink(1.0)
                            .min_w_0()
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    }
                })
        },
    )
    .otherwise(move || {
        when(props.pressable, move || {
            nsh_base::button()
                .app_class(props.class)
                .part_test_id(props.test_id)
                .disabled(props.disabled)
                .on_press(move || cx.emit(AttachmentTriggerEvent::Press))
                .accessibility_label(props.accessibility_label)
                .absolute()
                .inset_0()
                .z_index(10)
                .outline_none()
                .children_each(props.children, move |child, _| -> AnyElement {
                    if child.is_text() {
                        text("")
                            .flex_shrink(1.0)
                            .min_w_0()
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    }
                })
        })
        .otherwise(move || {
            view()
                .app_class(props.class)
                .part_test_id(props.test_id)
                .absolute()
                .inset_0()
                .z_index(10)
                .outline_none()
                .children_each(props.children, move |child, _| -> AnyElement {
                    if child.is_text() {
                        text("")
                            .flex_shrink(1.0)
                            .min_w_0()
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    }
                })
        })
    })
}

/// The props of [`AttachmentGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentGroupProps {
    /// Its content.
    pub children: Prop<Children>,
}

fn dashed_border(variant: AttachmentVariant, state: AttachmentState) -> bool {
    state == AttachmentState::Idle
        || (variant == AttachmentVariant::Tile && state == AttachmentState::Error)
}

fn snap_start(x: f32) -> Points {
    const SCROLL_PADDING: f32 = 4.0;
    px((x - SCROLL_PADDING).max(0.0))
}

fn edge_fades(room: f32, left: f32, end: f32) -> Option<(f32, bool, bool)> {
    const EDGE_FADE: f32 = 16.0;
    (room > 0.0 && end > room).then(|| (EDGE_FADE.min(room / 2.0), left > 0.0, left + room < end))
}

/// agentui's `AttachmentGroup`.
#[component]
pub fn AttachmentGroup(props: AttachmentGroupProps) -> impl IntoElement {
    let positions = signal(Vec::<(usize, f32, f32)>::new());
    let offset = signal(0.0f32);
    let width = signal(0.0f32);
    let next = stored(0usize);
    provide_context(InAttachmentGroup);
    scroll()
        .horizontal()
        .snap_offsets(move || {
            positions.with(|tiles| {
                tiles
                    .iter()
                    .map(|tile| snap_start(tile.1))
                    .collect::<Vec<_>>()
            })
        })
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .on_scroll(move |event: &ScrollEvent| offset.set(event.offset.x.0))
        .flex_row()
        .min_w_0()
        .gap_3()
        .py_1()
        .style_with(move |s| {
            let room = width.get();
            let left = offset.get();
            let end = positions.with(|tiles| tiles.last().map_or(0.0, |tile| tile.2));
            let s = s.text_color(color::foreground());
            let Some((fade, at_start, at_end)) = edge_fades(room, left, end) else {
                return s;
            };
            s.mask_linear(
                deg(90.0),
                [
                    (
                        if at_start {
                            transparent_black()
                        } else {
                            black()
                        },
                        px(0.0),
                    ),
                    (black(), px(fade)),
                    (black(), px(room - fade)),
                    (if at_end { transparent_black() } else { black() }, px(room)),
                ],
            )
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                let id = next.get();
                next.replace(id + 1);
                cleanup(move || {
                    if let Some(mut tiles) = positions.try_get() {
                        tiles.retain(|tile| tile.0 != id);
                        positions.try_set(tiles);
                    }
                });
                view()
                    .flex_shrink_0()
                    .on_layout(move |bounds: &Bounds<Points>| {
                        let start = bounds.origin.x.0;
                        let tile = (id, start, start + bounds.size.width.0);
                        if positions.with_untracked(|tiles| tiles.contains(&tile)) {
                            return;
                        }
                        positions.update(|tiles| {
                            tiles.retain(|entry| entry.0 != id);
                            tiles.push(tile);
                            tiles.sort_by(|left, right| left.1.total_cmp(&right.1));
                        });
                    })
                    .child(child)
                    .into_element()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_inset_and_visible_edges_follow_the_scroll_position() {
        assert_eq!(snap_start(0.0), px(0.0));
        assert_eq!(snap_start(76.0), px(72.0));
        assert_eq!(edge_fades(100.0, 0.0, 100.0), None);
        assert_eq!(edge_fades(100.0, 0.0, 250.0), Some((16.0, false, true)));
        assert_eq!(edge_fades(100.0, 72.0, 250.0), Some((16.0, true, true)));
        assert_eq!(edge_fades(100.0, 150.0, 250.0), Some((16.0, true, false)));
    }

    #[test]
    fn only_tile_errors_are_dashed() {
        assert!(dashed_border(
            AttachmentVariant::Tile,
            AttachmentState::Error
        ));
        assert!(!dashed_border(
            AttachmentVariant::Default,
            AttachmentState::Error
        ));
    }
}
