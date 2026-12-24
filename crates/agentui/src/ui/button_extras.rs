//! Port-only button companions (`IconButton`, `ButtonLink`) sharing agentui's
//! [`Button`] variants, sizes, joined button-group edges, and touch hit slop.

use nsh_base::LinkOpenWith;
use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

use super::{
    button::{ButtonSize, ButtonVariant, button},
    icon::{IconName, IconSize, IconTone, icon},
    spinner::spinner,
    tooltip::tooltip,
};
use crate::theme::{color, number};

/// Maps any [`ButtonSize`] to its square icon-button equivalent.
fn icon_button_size(size: ButtonSize) -> ButtonSize {
    match size {
        ButtonSize::Xs | ButtonSize::IconXs => ButtonSize::IconXs,
        ButtonSize::Sm | ButtonSize::IconSm => ButtonSize::IconSm,
        ButtonSize::Default | ButtonSize::Icon => ButtonSize::Icon,
        ButtonSize::Lg | ButtonSize::IconLg => ButtonSize::IconLg,
    }
}

/// Maps a [`ButtonSize`] to its icon size in points.
fn button_icon_size(size: ButtonSize) -> IconSize {
    match size {
        ButtonSize::Xs | ButtonSize::IconXs => IconSize::Xs,
        ButtonSize::Sm | ButtonSize::IconSm => IconSize::Sm,
        ButtonSize::Default | ButtonSize::Icon | ButtonSize::Lg | ButtonSize::IconLg => {
            IconSize::Md
        }
    }
}

/// The props of [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// Visual style (default `"ghost"`).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// Control size (default `"default"`, mapped to square icon dimensions).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Hugeicons glyph name.
    pub icon: Prop<IconName>,
    /// Override the icon tone when it must differ from the variant's ink.
    pub icon_tone: Prop<Option<IconTone>>,
    /// Accessible name and default tooltip text.
    pub label: Prop<SharedString>,
    /// Action in progress: disables presses, marks busy, and swaps icon for a spinner.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Show activity spinner without disabling presses.
    #[prop(default)]
    pub show_spinner: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pressed toggle state (`aria-pressed`), if toggleable.
    pub pressed: Prop<Option<bool>>,
    /// Expanded disclosure state (`aria-expanded`), if controlling a region.
    pub expanded: Prop<Option<bool>>,
    /// Extra press area on each side, in points.
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Suppress the default label tooltip (used when the caller supplies its own or removes it).
    #[prop(default)]
    pub hide_tooltip: Prop<bool>,
}

/// The events of an [`IconButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// It was pressed (`onPress`).
    Press,
}

/// A square icon-only button with an accessible name and default label tooltip.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    let suppress_tooltip = untracked(|| props.hide_tooltip.get());
    let btn = button()
        .variant(props.variant)
        .size(move || icon_button_size(props.size.get()))
        .disabled(move || props.disabled.get() || props.loading.get())
        .busy(props.loading)
        .pressed(props.pressed)
        .expanded(props.expanded)
        .hit_slop(props.hit_slop)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(IconButtonEvent::Press))
        .child(
            when(
                move || props.loading.get() || props.show_spinner.get(),
                move || {
                    spinner().style_with(move |s| {
                        let side = button_icon_size(props.size.get()).points();
                        s.w(px(side)).h(px(side))
                    })
                },
            )
            .otherwise(move || {
                icon()
                    .name(props.icon)
                    .size(move || Some(button_icon_size(props.size.get())))
                    .tone(props.icon_tone)
            }),
        );
    if suppress_tooltip {
        btn
    } else {
        btn.tooltip(
            tooltip()
                .disabled(props.hide_tooltip)
                .child(nsh_core::prelude::text(move || props.label.get())),
        )
    }
}

/// Variant surface styles shared with [`ButtonLink`].
fn link_variant_style(variant: ButtonVariant, s: StyleRefinement) -> StyleRefinement {
    match variant {
        ButtonVariant::Default => s
            .bg(color::primary())
            .text_color(color::primary_foreground()),
        ButtonVariant::Outline => s
            .border_color(color::border())
            .bg(color::background())
            .dark(|s| s.bg(AdaptiveColor::TRANSPARENT)),
        ButtonVariant::Secondary => s
            .bg(color::secondary())
            .text_color(color::secondary_foreground()),
        ButtonVariant::Ghost => s.text_color(color::foreground()),
        ButtonVariant::Destructive => s
            .bg(color::destructive().opacity(0.1))
            .text_color(color::destructive())
            .dark(|s| s.bg(color::destructive().opacity(0.2))),
        ButtonVariant::Link => s.text_color(color::primary()),
    }
}

fn link_variant_hover(variant: ButtonVariant, s: StyleRefinement) -> StyleRefinement {
    match variant {
        ButtonVariant::Default => s.bg(color::primary().opacity(0.8)),
        ButtonVariant::Outline => s.bg(color::muted()).text_color(color::foreground()),
        ButtonVariant::Secondary => s.bg(color::secondary_hover()),
        ButtonVariant::Ghost => s
            .bg(color::muted())
            .text_color(color::foreground())
            .dark(|s| s.bg(color::muted().opacity(0.5))),
        ButtonVariant::Destructive => s
            .bg(color::destructive().opacity(0.2))
            .dark(|s| s.bg(color::destructive().opacity(0.3))),
        ButtonVariant::Link => s.underline(),
    }
}

fn link_size_style(size: ButtonSize, s: StyleRefinement) -> StyleRefinement {
    match size {
        ButtonSize::Default => s.h_8().gap_2().px_3(),
        ButtonSize::Xs => s
            .h_6()
            .gap_1()
            .rounded(px(number::radius_md()))
            .px_2()
            .text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs()))),
        ButtonSize::Sm => s
            .h_7()
            .gap_1()
            .rounded(px(number::radius_md()))
            .px_2()
            .text_size(px(number::text_2sm()))
            .line_height(LineHeight::Points(px(number::leading_2sm()))),
        ButtonSize::Lg => s.h_9().gap_2().px_3(),
        ButtonSize::Icon => s.size_8(),
        ButtonSize::IconXs => s.size_6().rounded(px(number::radius_md())),
        ButtonSize::IconSm => s.size_7().rounded(px(number::radius_md())),
        ButtonSize::IconLg => s.size_9(),
    }
}

/// The props of [`ButtonLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonLinkProps {
    /// Destination URL or in-app path.
    pub href: Prop<Option<SharedString>>,
    /// Optional title shown in the link hover hint.
    pub title: Prop<Option<SharedString>>,
    /// Whether the system or the app handles opening (`"system"` by default).
    #[prop(default)]
    pub open_with: Prop<LinkOpenWith>,
    /// Visual style (default `"default"`).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control size (default `"default"`).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Optional leading icon.
    pub icon: Prop<Option<IconName>>,
    /// Disabled state.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks the link as the current page (`aria-current="page"`).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Accessible name when children are not sufficient.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessible hint.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Extra press hit area.
    #[prop(default)]
    pub hit_slop: Prop<EdgeInsets>,
    /// Label or content.
    pub children: Prop<Children>,
}

/// The events of a [`ButtonLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonLinkEvent {
    /// The link opened its `href`.
    #[args(href)]
    Open(SharedString),
    /// The link was pressed.
    Press,
}

/// A navigation target with button dimensions and appearance, retaining native link semantics.
#[component]
pub fn ButtonLink(props: ButtonLinkProps, cx: Scope<ButtonLinkEvent>) -> impl IntoElement {
    crate::slot::provide("link");
    let marker = crate::slot::inside("marker-content");
    let joined = crate::joined::take();
    let in_panel = crate::slot::inside("accordion-content");
    crate::ink::provide(move || match props.variant.get() {
        ButtonVariant::Default => IconTone::PrimaryForeground,
        ButtonVariant::Outline | ButtonVariant::Ghost => IconTone::Default,
        ButtonVariant::Secondary => IconTone::SecondaryForeground,
        ButtonVariant::Destructive => IconTone::Destructive,
        ButtonVariant::Link => IconTone::Primary,
    });
    nsh_base::link()
        .href(props.href)
        .title(props.title)
        .open_with(props.open_with)
        .disabled(props.disabled)
        .current(props.current)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .hit_slop(props.hit_slop)
        .on_open(move |href: &SharedString| cx.emit(ButtonLinkEvent::Open(href.clone())))
        .on_press(move || cx.emit(ButtonLinkEvent::Press))
        .style_with(move |s| {
            let s = s
                .text_color(color::foreground())
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(px(number::radius_lg()))
                .border_1()
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .outline_none();
            let s = link_variant_style(props.variant.get(), s);
            let s = link_size_style(props.size.get(), s);
            let s = if marker {
                s.underline().underline_offset(px(3.0))
            } else {
                s
            };
            let s = if joined.is_some_and(|j| !j.vertical()) {
                s.rounded_r(px(0.0))
            } else {
                s
            };
            let s = if joined.is_some_and(|j| !j.vertical() && j.last()) {
                s.rounded_r(px(number::radius_lg()))
            } else {
                s
            };
            let s = if joined.is_some_and(|j| !j.vertical() && !j.first()) {
                s.rounded_l(px(0.0)).border_l(px(0.0))
            } else {
                s
            };
            let s = if joined.is_some_and(|j| j.vertical()) {
                s.rounded_b(px(0.0))
            } else {
                s
            };
            let s = if joined.is_some_and(|j| j.vertical() && j.last()) {
                s.rounded_b(px(number::radius_lg()))
            } else {
                s
            };
            if joined.is_some_and(|j| j.vertical() && !j.first()) {
                s.rounded_t(px(0.0)).border_t(px(0.0))
            } else {
                s
            }
        })
        .when(in_panel, |s| s.underline().underline_offset(px(3.0)))
        .hover(move |s| {
            s.style_with(move |s| {
                let s = link_variant_hover(props.variant.get(), s);
                if marker || in_panel {
                    s.text_color(color::foreground())
                } else {
                    s
                }
            })
        })
        .focus_visible(|s| {
            s.ring(px(3.0)).style_with(move |s| {
                let s = s
                    .border_color(color::ring())
                    .ring_color(color::ring().opacity(0.5));
                if props.variant.get() == ButtonVariant::Destructive {
                    s.border_color(color::destructive().opacity(0.4))
                        .ring_color(color::destructive().opacity(0.2))
                } else {
                    s
                }
            })
        })
        .disabled_style(|s| s.pointer_events(PointerEvents::None).opacity(0.5))
        .child(when(
            move || props.icon.with(Option::is_some),
            move || {
                icon()
                    .name(move || props.icon.get().unwrap_or(IconName::ArrowRight01))
                    .size(move || Some(button_icon_size(props.size.get())))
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
