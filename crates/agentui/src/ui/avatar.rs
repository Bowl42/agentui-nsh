//! Avatar, AvatarFallback, AvatarBadge, AvatarGroup, AvatarGroupCount from agentui.
// tsx2rs-override: src/components/ui/avatar.tsx#AvatarBadge
// source-sha256: 70812fb77a3b14f790648bf174c5279c5d3dd31fda97acf52c5b58e1328845db
// source-rev: af666c4

use nsh_core::{LineHeight, prelude::*};

use super::icon::IconTone;

use crate::theme::{color, number};

/// What a [`Avatar`] says of itself to its parts' `group-*` and container classes.
#[derive(Clone, Copy)]
pub(crate) struct AvatarAvatarGroup {
    pub(crate) size: Prop<AvatarSize>,
}

/// The fallback's classes (agentui's AvatarFallback's) (default).
const AVATAR_FALLBACK_CLASS_DEFAULT: &str = "items-center justify-center rounded-full bg-muted text-(length:--text-sm) leading-(--leading-sm) text-muted-foreground";

/// The fallback's classes (agentui's AvatarFallback's) (sm).
const AVATAR_FALLBACK_CLASS_SM: &str = "items-center justify-center rounded-full bg-muted text-(length:--text-sm) leading-(--leading-sm) text-muted-foreground text-(length:--text-xs) leading-(--leading-xs)";

/// The fallback's classes (agentui's AvatarFallback's) (lg).
const AVATAR_FALLBACK_CLASS_LG: &str = "items-center justify-center rounded-full bg-muted text-(length:--text-sm) leading-(--leading-sm) text-muted-foreground";

/// The picture's classes (agentui's AvatarImage's).
const AVATAR_IMAGE_CLASS: &str = "rounded-full object-cover";

/// How many avatars of each size an AvatarGroup holds (AvatarGroupCount's `group-has-data-[size=x]` classes).
#[derive(Clone, Copy)]
struct AvatarGroupSizes {
    lg: Signal<u32>,
    sm: Signal<u32>,
}

/// A Avatar's `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AvatarSize {
    /// `"default"`.
    #[default]
    Default,
    /// `"sm"`.
    Sm,
    /// `"lg"`.
    Lg,
}

/// A AvatarBadge's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AvatarBadgeVariant {
    /// `"default"`.
    #[default]
    Default,
    /// `"success"`.
    Success,
    /// `"warning"`.
    Warning,
    /// `"info"`.
    Info,
    /// `"destructive"`.
    Destructive,
}

/// The props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// agentui's `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    /// The picture's URL (agentui's AvatarImage's `src`): it shows once loaded, the fallback until then and when it fails.
    pub src: Prop<Option<SharedString>>,
    /// The person's name: what screen readers say, and the initials without a `fallback`.
    pub name: Prop<Option<SharedString>>,
    /// The fallback's content in place of the initials (agentui's AvatarFallback).
    pub fallback: Prop<Option<Slot>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`Avatar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarEvent {
    /// The picture started loading, loaded or failed (base-ui's `onLoadingStatusChange`).
    #[args(status)]
    StatusChange(nsh_base::AvatarStatus),
}

/// agentui's `Avatar`.
#[component]
pub fn Avatar(props: AvatarProps, cx: Scope<AvatarEvent>) -> impl IntoElement {
    provide_context(AvatarAvatarGroup { size: props.size });
    let in_group = crate::slot::inside("avatar-group");
    if let Some(h) = use_context::<AvatarGroupSizes>() {
        effect(move || {
            let count = match props.size.get() {
                AvatarSize::Lg => h.lg,
                AvatarSize::Sm => h.sm,
                AvatarSize::Default => return,
            };
            count.update(|n| *n += 1);
            cleanup(move || {
                if let Some(n) = count.try_get() {
                    count.try_set(n.saturating_sub(1));
                }
            });
        });
    }
    nsh_base::avatar()
        .src(move || props.src.get().map(nsh_core::element::ImageSrc::from))
        .name(props.name)
        .image_class(Some(SharedString::from(AVATAR_IMAGE_CLASS)))
        .fallback_class(move || {
            Some(SharedString::from(match props.size.get() {
                AvatarSize::Default => AVATAR_FALLBACK_CLASS_DEFAULT,
                AvatarSize::Sm => AVATAR_FALLBACK_CLASS_SM,
                AvatarSize::Lg => AVATAR_FALLBACK_CLASS_LG,
            }))
        })
        .when(untracked(|| props.fallback.with(Option::is_some)), |a| {
            a.fallback(props.fallback.place(|e| e))
        })
        .on_status_change(move |s: &nsh_base::AvatarStatus| cx.emit(AvatarEvent::StatusChange(*s)))
        .relative()
        .flex_row()
        .size_8()
        .flex_shrink_0()
        .rounded_full()
        .style_with(move |s| {
            let s = if props.size.get() == AvatarSize::Lg {
                s.size_10()
            } else {
                s
            };
            let s = if props.size.get() == AvatarSize::Sm {
                s.size_6()
            } else {
                s
            };
            if in_group {
                s.ring(px(2.0)).ring_color(color::background())
            } else {
                s
            }
        })
        .child(
            view()
                .test_id("avatar-ring")
                .absolute()
                .inset_0()
                .rounded_full()
                .border_1()
                .style_with(move |s| {
                    s.border_color(color::border()).mix_blend_mode(if dark() {
                        BlendMode::Lighten
                    } else {
                        BlendMode::Darken
                    })
                })
                .pointer_events(PointerEvents::None),
        )
        .child(props.children)
}

/// The props of [`AvatarFallback`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarFallbackProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AvatarFallback`.
#[component]
pub fn AvatarFallback(props: AvatarFallbackProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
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

/// The props of [`AvatarBadge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarBadgeProps {
    /// agentui's `variant` (default `"default"`).
    #[prop(default)]
    pub variant: Prop<AvatarBadgeVariant>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AvatarBadge`.
#[component]
pub fn AvatarBadge(props: AvatarBadgeProps) -> impl IntoElement {
    let grp_avatar = use_context::<AvatarAvatarGroup>();
    crate::ink::provide_bound_size(move || {
        if grp_avatar.is_some_and(|group| group.size.get() == AvatarSize::Sm) {
            0.0
        } else {
            8.0
        }
    });
    crate::ink::provide_fixed(IconTone::PrimaryForeground);
    view()
        .style_with(move |s| {
            let s = s
                .absolute()
                .right_0()
                .bottom_0()
                .z_index(10)
                .flex_row()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(color::primary())
                .text_color(color::primary_foreground())
                .ring(px(2.0))
                .ring_color(color::background());
            let s = if props.variant.get() == AvatarBadgeVariant::Success {
                s.bg(color::success()).text_color(color::background())
            } else {
                s
            };
            let s = if props.variant.get() == AvatarBadgeVariant::Warning {
                s.bg(color::warning()).text_color(color::background())
            } else {
                s
            };
            let s = if props.variant.get() == AvatarBadgeVariant::Info {
                s.bg(color::info()).text_color(color::background())
            } else {
                s
            };
            let s = if props.variant.get() == AvatarBadgeVariant::Destructive {
                s.bg(color::destructive()).text_color(color::background())
            } else {
                s
            };
            let s = if grp_avatar.is_some_and(|g| g.size.get() == AvatarSize::Sm) {
                s.size_2().overflow_hidden()
            } else {
                s
            };
            let s = if grp_avatar.is_some_and(|g| g.size.get() == AvatarSize::Default) {
                s.size_2p5()
            } else {
                s
            };
            if grp_avatar.is_some_and(|g| g.size.get() == AvatarSize::Lg) {
                s.size_3()
            } else {
                s
            }
        })
        .child(props.children)
}

/// The props of [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    /// At most this many of its avatars show (default: all, as agentui's).
    #[prop(default = u32::MAX)]
    pub limit: Prop<u32>,
    /// How many people it stands for, when only the first are its children.
    pub total: Prop<Option<u32>>,
    /// What stands for the people not shown (an AvatarGroupCount).
    pub overflow: Prop<Option<Slot>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AvatarGroup`.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> impl IntoElement {
    provide_context(AvatarGroupSizes {
        lg: signal(0u32),
        sm: signal(0u32),
    });
    crate::slot::provide("avatar-group");
    nsh_base::avatar_group()
        .limit(props.limit)
        .total(props.total)
        .when(untracked(|| props.overflow.with(Option::is_some)), |g| {
            g.overflow(props.overflow.place(|e| e))
        })
        .app_class(Some(SharedString::from("-space-x-2")))
        .flex_row()
        .child(props.children)
}

/// The props of [`AvatarGroupCount`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupCountProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AvatarGroupCount`.
#[component]
pub fn AvatarGroupCount(props: AvatarGroupCountProps) -> impl IntoElement {
    let group_sizes = use_context::<AvatarGroupSizes>();
    crate::ink::provide_fixed(IconTone::Muted);
    crate::ink::provide_bound_size(move || {
        if group_sizes.is_some_and(|group| group.sm.get() > 0) {
            12.0
        } else if group_sizes.is_some_and(|group| group.lg.get() > 0) {
            20.0
        } else {
            16.0
        }
    });
    view()
        .relative()
        .flex_row()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .ring(px(2.0))
        .style_with(move |s| {
            let s = s
                .bg(color::muted())
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .text_color(color::muted_foreground())
                .ring_color(color::background());
            let s = if group_sizes.is_some_and(|h| h.lg.get() > 0) {
                s.size_10()
            } else {
                s
            };
            if group_sizes.is_some_and(|h| h.sm.get() > 0) {
                s.size_6()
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
