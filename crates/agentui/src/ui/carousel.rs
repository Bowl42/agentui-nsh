//! Carousel, CarouselContent, CarouselItem, CarouselPrevious, CarouselNext from agentui.
// tsx2rs-override: src/components/ui/carousel.tsx#CarouselPrevious
// source-sha256: 752a7bdf5985a28b333d9353c24aebeabc3327fd4b58ba14ad4c246936d6f6ff
// source-rev: af666c4

use nsh_core::prelude::*;

use super::icon::{IconName, IconTone, glyph_stroked};

use crate::style::PartTestId;

/// The orientation a [`Carousel`] gives its parts (agentui's CarouselContext's).
#[derive(Clone, Copy)]
struct CarouselAxis(bool);

use super::button::{ButtonSize, ButtonVariant};

fn control_ink(variant: Prop<ButtonVariant>) {
    crate::ink::provide(move || match variant.get() {
        ButtonVariant::Outline | ButtonVariant::Ghost => IconTone::Default,
        ButtonVariant::Default => IconTone::PrimaryForeground,
        ButtonVariant::Secondary => IconTone::SecondaryForeground,
        ButtonVariant::Destructive => IconTone::Destructive,
        ButtonVariant::Link => IconTone::Primary,
    });
}

fn arrow_size(size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Xs | ButtonSize::IconXs => 12.0,
        ButtonSize::Sm => 14.0,
        _ => 16.0,
    }
}

fn control_class(
    vertical: bool,
    next: bool,
    variant: ButtonVariant,
    size: ButtonSize,
) -> Option<SharedString> {
    let position = match (vertical, next) {
        (true, false) => "-top-12 left-1/2 -translate-x-1/2",
        (true, true) => "-bottom-12 left-1/2 -translate-x-1/2",
        (false, false) => "top-0 bottom-0 -left-12 my-auto",
        (false, true) => "top-0 bottom-0 -right-12 my-auto",
    };
    let look = match variant {
        ButtonVariant::Outline => {
            "border-border bg-background hover:bg-muted hover:text-foreground dark:bg-transparent dark:hover:bg-muted"
        }
        ButtonVariant::Default => {
            "bg-primary text-primary-foreground hover:bg-primary/80 disabled:bg-muted disabled:text-muted-foreground disabled:opacity-100"
        }
        ButtonVariant::Secondary => {
            "bg-secondary text-secondary-foreground hover:bg-secondary-hover"
        }
        ButtonVariant::Destructive => {
            "bg-destructive/10 text-destructive hover:bg-destructive/20 focus-visible:border-destructive/40 focus-visible:ring-destructive/20 dark:bg-destructive/20 dark:hover:bg-destructive/30 dark:focus-visible:ring-destructive/40"
        }
        ButtonVariant::Ghost => "hover:bg-muted hover:text-foreground dark:hover:bg-muted/50",
        ButtonVariant::Link => "text-primary underline-offset-4 hover:underline",
    };
    let side = match size {
        ButtonSize::Xs => "h-6 gap-1 px-2 text-(length:--text-xs) leading-(--leading-xs)",
        ButtonSize::Sm => "h-7 gap-1 px-2 text-(length:--text-2sm) leading-(--leading-2sm)",
        ButtonSize::Default => "h-8 gap-2 px-3",
        ButtonSize::Lg => "h-9 gap-2 px-3",
        ButtonSize::IconXs => "size-6",
        ButtonSize::IconSm => "size-7",
        ButtonSize::Icon => "size-8",
        ButtonSize::IconLg => "size-9",
    };
    Some(format!("absolute shrink-0 border border-transparent rounded-full items-center justify-center text-(length:--text-sm) leading-(--leading-sm) font-medium focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 {position} {look} {side}").into())
}

/// A Carousel's `orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CarouselOrientation {
    /// `"horizontal"`.
    #[default]
    Horizontal,
    /// `"vertical"`.
    Vertical,
}

/// Embla options with a native carousel equivalent.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct CarouselOptions {
    /// Wrap at the end of the track.
    #[prop(rename = "loop")]
    pub looping: Option<bool>,
    /// Initial zero-based slide.
    pub start_index: Option<u32>,
}

/// The props of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Source options take precedence over the corresponding shorthand props.
    pub opts: Prop<Option<CarouselOptions>>,
    /// The direction the slides follow each other (default `"horizontal"`), read when it is made.
    #[prop(default)]
    pub orientation: Prop<CarouselOrientation>,
    /// The slide shown, from 0 (controlled: set it in `onChange`; embla's API's `selectedScrollSnap`).
    pub index: Prop<Option<u32>>,
    /// The slide shown at first, uncontrolled.
    #[prop(default)]
    pub default_index: Prop<u32>,
    /// The slides go around (embla's `opts.loop`), read when it is made.
    #[prop(default)]
    pub looping: Prop<bool>,
    /// What screen readers call the carousel (a region): what its slides are.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// The user moved to another slide (embla's `select`): its index.
    #[args(index)]
    Change(u32),
}

/// agentui's `Carousel`.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let vertical = untracked(|| props.orientation.get()) == CarouselOrientation::Vertical;
    let options = untracked(|| props.opts.get()).unwrap_or_default();
    provide_context(CarouselAxis(vertical));
    nsh_base::carousel()
        .index(props.index)
        .default_index(move || {
            options
                .start_index
                .unwrap_or_else(|| props.default_index.get())
        })
        .axis(if vertical {
            nsh_core::geometry::Axis::Vertical
        } else {
            nsh_core::geometry::Axis::Horizontal
        })
        .looping(move || options.looping.unwrap_or_else(|| props.looping.get()))
        .accessibility_label(props.accessibility_label)
        .on_change(move |i: &u32| cx.emit(CarouselEvent::Change(*i)))
        .relative()
        .child(props.children)
}

/// The props of [`CarouselContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    /// Its test id, on the track (agentui's props reach the inner element).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes for the track (agentui's `className`): its size, a gap.
    pub class: Prop<Option<SharedString>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `CarouselContent`.
#[component]
pub fn CarouselContent(props: CarouselContentProps) -> impl IntoElement {
    let vertical = use_context::<CarouselAxis>().is_some_and(|a| a.0);
    view().m(px(-1.0)).overflow_hidden().p(px(1.0)).child(
        nsh_base::carousel_content()
            .flex_row()
            .style_with(move |s| {
                let s = if !vertical { s.ml(px(-16.0)) } else { s };
                if vertical {
                    s.mt(px(-16.0)).flex_col()
                } else {
                    s
                }
            })
            .part_test_id(props.test_id)
            .app_class(props.class)
            .child(props.children),
    )
}

/// The props of [`CarouselItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    /// What screen readers call the slide (a group): its place and what it shows.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `CarouselItem`.
#[component]
pub fn CarouselItem(props: CarouselItemProps) -> impl IntoElement {
    let vertical = use_context::<CarouselAxis>().is_some_and(|a| a.0);
    nsh_base::carousel_item()
        .accessibility_label(props.accessibility_label)
        .min_w_0()
        .flex_shrink_0()
        .flex_grow(0.0)
        .style_with(move |s| {
            let s = if !vertical { s.pl_4() } else { s };
            let s = if vertical { s.pt_4() } else { s };
            let s = if !vertical { s.w_full() } else { s };
            if vertical { s.h_full() } else { s }
        })
        .child(props.children)
}

/// The props of [`CarouselPrevious`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselPreviousProps {
    /// The control's button variant.
    #[prop(default = ButtonVariant::Outline)]
    pub variant: Prop<ButtonVariant>,
    /// The control's button size.
    #[prop(default = ButtonSize::IconSm)]
    pub size: Prop<ButtonSize>,
    /// What screen readers call it (agentui's `sr-only` "Previous slide").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// agentui's `CarouselPrevious`.
#[component]
pub fn CarouselPrevious(props: CarouselPreviousProps) -> impl IntoElement {
    control_ink(props.variant);
    let vertical = use_context::<CarouselAxis>().is_some_and(|a| a.0);
    nsh_base::carousel_previous()
        .accessibility_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| "Previous slide".into()),
            )
        })
        .app_class(move || control_class(vertical, false, props.variant.get(), props.size.get()))
        .child(
            glyph_stroked(
                move || {
                    if vertical {
                        IconName::ArrowUp01
                    } else {
                        IconName::ArrowLeft01
                    }
                },
                None,
                "2",
            )
            .style_with(move |s| s.size(px(arrow_size(props.size.get())))),
        )
}

/// The props of [`CarouselNext`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselNextProps {
    /// The control's button variant.
    #[prop(default = ButtonVariant::Outline)]
    pub variant: Prop<ButtonVariant>,
    /// The control's button size.
    #[prop(default = ButtonSize::IconSm)]
    pub size: Prop<ButtonSize>,
    /// What screen readers call it (agentui's `sr-only` "Next slide").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// agentui's `CarouselNext`.
#[component]
pub fn CarouselNext(props: CarouselNextProps) -> impl IntoElement {
    control_ink(props.variant);
    let vertical = use_context::<CarouselAxis>().is_some_and(|a| a.0);
    nsh_base::carousel_next()
        .accessibility_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| "Next slide".into()),
            )
        })
        .app_class(move || control_class(vertical, true, props.variant.get(), props.size.get()))
        .child(
            glyph_stroked(
                move || {
                    if vertical {
                        IconName::ArrowDown01
                    } else {
                        IconName::ArrowRight01
                    }
                },
                None,
                "2",
            )
            .style_with(move |s| s.size(px(arrow_size(props.size.get())))),
        )
}
