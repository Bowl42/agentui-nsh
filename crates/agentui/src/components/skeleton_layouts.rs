//! SkeletonLines, ConversationSkeleton, ItemSkeleton, FieldSkeleton, Bar:
//! agentui's `src/components/skeleton-layouts.tsx`, hand-pinned so its parts
//! expose the stable part test IDs (`<id>:bubble`, `<id>:lines`, `<id>:line:N`)
//! and `SkeletonLines` `size` / `aria-hidden` parity for the skeleton pages.
// tsx2rs-override: src/components/skeleton-layouts.tsx#SkeletonLines
// source-sha256: a214121c0905ed7cff44a5febbba125998374488bbed04dbfd79ba58ec5e9aa3
// source-rev: af666c4
// tsx2rs-override: src/components/skeleton-layouts.tsx#ConversationSkeleton
// source-sha256: 4a60c20281eb6b979c7c79f8df4faaceef0e762795fcd5376a9e8e968575f2ca
// source-rev: af666c4
// tsx2rs-override: src/components/skeleton-layouts.tsx#Bar
// source-sha256: 6295698f55e6a32b19625c3704dee1cb22ce5c9030863e44b9a10adea527829e
// source-rev: af666c4
// tsx2rs-override: src/components/skeleton-layouts.tsx#ItemSkeleton
// source-sha256: 6fcfde3fe863f77b1accade4df08d0e377f5f2bd5b3c02a620ec7cd1ad0eb945
// source-rev: af666c4
// tsx2rs-override: src/components/skeleton-layouts.tsx#FieldSkeleton
// source-sha256: a01ad2d64200bee1847af8654fc72b790de88f6bf8febb0c1f3087ecfb0d37b8
// source-rev: af666c4

use nsh_core::{LineHeight, element::Idiom, prelude::*};

use crate::style::PartTestId;
use crate::ui::field::FieldOrientation;
use crate::ui::item::{ItemMediaVariant, ItemSize, ItemVariant};

use crate::{platform::idiom, theme::number};

/// A FieldSkeleton's `control`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FieldSkeletonControl {
    /// `"input"`.
    #[default]
    Input,
    /// `"switch"`.
    Switch,
}

/// Optional line-height preset on [`SkeletonLines`] (port-only `"body"` / `"sm"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum SkeletonLinesSize {
    /// Conversation body lines (`28pt`).
    Body,
    /// Small text lines (`20pt`).
    Sm,
}

/// The props of [`SkeletonLines`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonLinesProps {
    /// agentui's `widths` (default `["w-4/5", "w-3/5", "w-2/3"]`).
    #[prop(default = vec![SharedString::from("w-4/5"), SharedString::from("w-3/5"), SharedString::from("w-2/3")])]
    pub widths: Prop<Vec<SharedString>>,
    /// Optional line-height preset (`"body"` 28pt or `"sm"` 20pt); when omitted,
    /// inherits the surrounding line height (`h-lh`).
    pub size: Prop<Option<SkeletonLinesSize>>,
    /// Its test id, mirrored onto `<id>:line:<index>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `SkeletonLines`.
#[component]
pub fn SkeletonLines(props: SkeletonLinesProps) -> impl IntoElement {
    view()
        .part_test_id(props.test_id)
        .accessibility_elements_hidden(true)
        .style_with(move |s| match props.size.get() {
            Some(SkeletonLinesSize::Body) => s
                .text_size(px(number::text_base()))
                .line_height(LineHeight::Points(px(28.0))),
            Some(SkeletonLinesSize::Sm) => s
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm()))),
            None => s,
        })
        .child(each(
            move || {
                props
                    .widths
                    .get()
                    .into_iter()
                    .enumerate()
                    .collect::<Vec<_>>()
            },
            |it: &(usize, SharedString)| it.0,
            move |row, _| {
                let idx = row.with_untracked(|r| r.0);
                view()
                    .when_some(untracked(|| props.test_id.get()), |e, id| {
                        e.test_id(&format!("{id}:line:{idx}"))
                    })
                    .flex_row()
                    .items_center()
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .w_0()
                            .child("\u{200B}"),
                    )
                    .child(
                        crate::ui::skeleton::skeleton()
                            .h_2p5()
                            .rounded_full()
                            .app_class(move || Some(row.with(|r| r.1.clone()))),
                    )
            },
        ))
}

/// The props of [`ConversationSkeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationSkeletonProps {
    /// agentui's `label` (default `"Loading conversation"`).
    #[prop(default = "Loading conversation".into())]
    pub label: Prop<SharedString>,
    /// Its test id, mirrored onto `<id>:bubble` and `<id>:lines`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `ConversationSkeleton`.
#[component]
pub fn ConversationSkeleton(props: ConversationSkeletonProps) -> impl IntoElement {
    view()
        .part_test_id(props.test_id)
        .role(AccessibilityRole::Progressbar)
        .optional_label(move || Some(props.label.get()))
        .style_with(crate::style::wait_in())
        .gap_6()
        .child(
            crate::ui::skeleton::skeleton()
                .when_some(untracked(|| props.test_id.get()), |e, id| {
                    e.test_id(&format!("{id}:bubble"))
                })
                .app_class(Some(SharedString::from("box-content")))
                .style_with(move |s| {
                    let s = s
                        .ms(Length::Auto)
                        .h_11()
                        .w(relative(0.4))
                        .max_w(relative(0.75))
                        .rounded(px(number::radius_xl()))
                        .border_1()
                        .border_color(AdaptiveColor::TRANSPARENT);
                    if matches!(idiom(), Idiom::Phone) {
                        s.rounded(px(number::radius_2xl()))
                    } else {
                        s
                    }
                }),
        )
        .child(
            self::skeleton_lines()
                .test_id(move || {
                    props
                        .test_id
                        .get()
                        .map(|id| SharedString::from(format!("{id}:lines")))
                })
                .style_with(move |s| {
                    s.text_size(px(number::text_base()))
                        .line_height(LineHeight::Points(px(number::leading_base())))
                        .line_height(LineHeight::Points(px(28.0)))
                }),
        )
}

/// The props of [`ItemSkeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemSkeletonProps {
    /// agentui's `title` (default `"w-2/5"`).
    #[prop(default = "w-2/5".into())]
    pub title: Prop<SharedString>,
    /// agentui's `variant`.
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// agentui's `size`.
    #[prop(default)]
    pub size: Prop<ItemSize>,
    /// agentui's `media`.
    pub media: Prop<Option<ItemMediaVariant>>,
    /// agentui's `description` (default `[]`).
    #[prop(default = vec![])]
    pub description: Prop<Vec<SharedString>>,
    /// The row target's test id (TSX gives it the target, not the row).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Layout classes of the row target (TSX `class`).
    pub class: Prop<Option<SharedString>>,
}

/// agentui's `ItemSkeleton`.
#[component]
pub fn ItemSkeleton(props: ItemSkeletonProps) -> impl IntoElement {
    view()
        .part_test_id(props.test_id)
        .accessibility_elements_hidden(true)
        .child(
            crate::ui::item::item()
                .size(props.size)
                .variant(props.variant)
                .class(props.class)
                .child(when(
                    move || props.media.get().is_some(),
                    move || {
                        crate::ui::item::item_media()
                            .variant(move || props.media.get().unwrap_or_default())
                            .child(crate::ui::skeleton::skeleton().style_with(move |s| {
                                let s = if props.media.get() == Some(ItemMediaVariant::Icon) {
                                    s.size_4().rounded(px(number::radius_xs()))
                                } else {
                                    s
                                };
                                if !(props.media.get() == Some(ItemMediaVariant::Icon)) {
                                    s.size_full()
                                } else {
                                    s
                                }
                            }))
                    },
                ))
                .child(
                    crate::ui::item::item_content().child(
                        view()
                            .style_with(move |s| {
                                let s = if props.size.get() == ItemSize::Xs {
                                    s.gap_0()
                                } else {
                                    s.gap_1()
                                };
                                if props.size.get() == ItemSize::Compact
                                    && props.description.with(|w| !w.is_empty())
                                {
                                    if matches!(idiom(), Idiom::Phone) {
                                        s.py_2()
                                    } else {
                                        s.py_1()
                                    }
                                } else {
                                    s
                                }
                            })
                            .child(self::bar().width(props.title))
                            .child(when(
                                move || props.description.with(|w| w.len() as f64) > 0.0,
                                move || {
                                    view().child(each(
                                        move || {
                                            props
                                                .description
                                                .get()
                                                .into_iter()
                                                .enumerate()
                                                .collect::<Vec<_>>()
                                        },
                                        |it: &(usize, SharedString)| it.0,
                                        move |row, _| {
                                            self::bar()
                                                .width(move || row.with(|r| r.1.clone()))
                                                .small(move || props.size.get() == ItemSize::Xs)
                                        },
                                    ))
                                },
                            )),
                    ),
                ),
        )
}

/// The props of [`FieldSkeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSkeletonProps {
    /// agentui's `orientation` (default `"vertical"`).
    #[prop(default = FieldOrientation::Vertical)]
    pub orientation: Prop<FieldOrientation>,
    /// agentui's `control` (default `"input"`).
    #[prop(default)]
    pub control: Prop<FieldSkeletonControl>,
    /// agentui's `label`.
    pub label: Prop<Option<SharedString>>,
    /// agentui's `description`.
    pub description: Prop<Option<SharedString>>,
    /// agentui's `data-invalid` on it, which its classes read.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `FieldSkeleton`.
#[component]
pub fn FieldSkeleton(props: FieldSkeletonProps) -> impl IntoElement {
    let label = move || -> SharedString {
        props.label.get().unwrap_or_else(|| {
            if props.orientation.get() == FieldOrientation::Horizontal {
                SharedString::from("w-12")
            } else {
                SharedString::from("w-1/4")
            }
        })
    };
    view()
        .part_test_id(props.test_id)
        .accessibility_elements_hidden(true)
        .child(
            crate::ui::field::field()
                .orientation(props.orientation)
                .invalid(props.invalid)
                .child(
                    when(
                        move || props.orientation.get() == FieldOrientation::Horizontal,
                        move || {
                            view()
                                .min_w_16()
                                .flex_1()
                                .gap_0p5()
                                .style_with(move |s| {
                                    if !props.description.get().is_some() {
                                        s.self_center()
                                    } else {
                                        s
                                    }
                                })
                                .child([
                                    self::bar().width(label).into_element(),
                                    when(
                                        move || props.description.get().is_some(),
                                        move || {
                                            self::bar().width(move || {
                                                props.description.get().unwrap_or_default()
                                            })
                                        },
                                    )
                                    .into_element(),
                                ])
                        },
                    )
                    .otherwise(move || {
                        [
                            self::bar().width(label).into_element(),
                            when(
                                move || props.description.get().is_some(),
                                move || {
                                    self::bar()
                                        .mt(px(-crate::theme::space(1.0)))
                                        .width(move || props.description.get().unwrap_or_default())
                                },
                            )
                            .into_element(),
                        ]
                    }),
                )
                .child(
                    when(
                        move || props.control.get() == FieldSkeletonControl::Switch,
                        move || {
                            crate::ui::skeleton::skeleton()
                                .h_4()
                                .w_8()
                                .flex_shrink_0()
                                .rounded_full()
                        },
                    )
                    .otherwise(move || {
                        crate::ui::skeleton::skeleton().h_8().style_with(move |s| {
                            let s = s.rounded(px(number::radius_lg()));
                            if props.orientation.get() == FieldOrientation::Horizontal {
                                s.w_48().min_w_0().flex_shrink(1.0)
                            } else {
                                s
                            }
                        })
                    }),
                ),
        )
}

/// The props of [`Bar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarProps {
    /// agentui's `width`.
    pub width: Prop<SharedString>,
    /// Compact line height (`16pt` vs `20pt`, for `ItemSize::Xs` descriptions).
    #[prop(default)]
    pub small: Prop<bool>,
}

/// agentui's `Bar`.
#[component]
pub fn Bar(props: BarProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .style_with(move |s| if props.small.get() { s.h_4() } else { s.h_5() })
        .child(
            crate::ui::skeleton::skeleton()
                .h_2p5()
                .rounded_full()
                .app_class(move || Some(props.width.get())),
        )
}
