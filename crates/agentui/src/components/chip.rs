//! Chip, ChipDetail, ChipList from agentui.
// tsx2rs-override: src/components/chip.tsx#Chip
// source-sha256: 5543c4ae018605911c5e1ab25be1d230cf035d560a2e72326a4ed61ae89864e6
// source-rev: af666c4

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

use crate::ui::icon::IconTone;

use crate::theme::{color, number};

/// A Chip's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ChipVariant {
    /// `"muted"`.
    #[default]
    Muted,
    /// `"raised"`.
    Raised,
    /// `"outline"`.
    Outline,
}

impl ChipVariant {
    /// `variant` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            ChipVariant::Muted => s.bg(color::muted()).dark(|s| {
                s.bg(color::background())
                    .inset_ring_color(color::foreground().opacity(0.15))
            }),
            ChipVariant::Raised => s.bg(color::background()),
            ChipVariant::Outline => s
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground()),
        }
    }

    /// `variant` classes under `hover`.
    fn hover_style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            ChipVariant::Muted | ChipVariant::Raised => s,
            ChipVariant::Outline => s.text_color(color::foreground()),
        }
    }
}

/// A Chip's `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ChipSize {
    /// `"default"`.
    #[default]
    Default,
    /// `"md"`.
    Md,
}

impl ChipSize {
    /// `size` classes.
    fn style(self, s: StyleRefinement) -> StyleRefinement {
        match self {
            ChipSize::Default => s,
            ChipSize::Md => s
                .h_7()
                .ps_2()
                .pe_3()
                .line_height(LineHeight::Points(px(28.0))),
        }
    }
}

/// The props of [`Chip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipProps {
    /// A leading image, cropped to a square.
    pub thumbnail: Prop<Option<SharedString>>,
    /// agentui's `variant`.
    #[prop(default)]
    pub variant: Prop<ChipVariant>,
    /// agentui's `size`.
    #[prop(default)]
    pub size: Prop<ChipSize>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `Chip`.
#[component]
pub fn Chip(props: ChipProps) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Muted);
    crate::ink::provide_size(14.0);
    view()
        .flex_row()
        .h_6()
        .max_w_64()
        .min_w_0()
        .items_center()
        .gap_1()
        .overflow_hidden()
        .ps_2()
        .pe_2()
        .font_weight(FontWeight::NORMAL)
        .whitespace_nowrap()
        .inset_ring(px(1.0))
        .style_with(move |s| {
            let s = s
                .rounded(px(number::radius_md()))
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
                .line_height(LineHeight::Points(px(24.0)))
                .text_color(color::foreground())
                .inset_ring_color(color::border());
            let s = props.variant.get().style(s);
            let sized = props.size.get().style(s);
            if props.thumbnail.with(Option::is_some) {
                sized.ps_1()
            } else {
                sized
            }
        })
        .hover(|s| s.style_with(move |s| props.variant.get().hover_style(s)))
        .child(when(
            move || props.thumbnail.with(Option::is_some),
            move || {
                image(move || {
                    nsh_core::element::ImageSrc::from(props.thumbnail.get().unwrap_or_default())
                })
                .test_id("chip-thumbnail")
                .size_4()
                .flex_shrink_0()
                .object_fit(nsh_core::ResizeMode::Cover)
                .style_with(|style| style.rounded(px(number::radius_xs())))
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

/// The props of [`ChipDetail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipDetailProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `ChipDetail`.
#[component]
pub fn ChipDetail(props: ChipDetailProps) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Muted);
    view()
        .flex_shrink(100.0)
        .min_w_0()
        .truncate()
        .style_with(move |s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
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

/// The props of [`ChipList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipListProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `ChipList`.
#[component]
pub fn ChipList(props: ChipListProps) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .flex_row()
        .min_w_0()
        .flex_wrap()
        .gap_1()
        .style_with(move |s| s.text_color(color::foreground()))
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
