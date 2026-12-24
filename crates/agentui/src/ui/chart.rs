//! ChartContainer, ChartTooltipContent, ChartLegendContent from agentui.
// tsx2rs-override: src/components/ui/chart.tsx#ChartLegendContent
// source-sha256: d189efd7667358ba0861859b20d99679ce7f529dbdbebbc429f32954fc21e311
// source-rev: af666c4

use nsh_core::{LineHeight, prelude::*};

use super::text::mono_family;

use crate::theme::{color, number};

/// A PlotAxis's labels (`labelClass`): recharts' axis ticks' text.
pub const CHART_AXIS_CLASS: &str = "text-muted-foreground";

/// A Grid's lines (its `class`): recharts' cartesian grid's.
pub const CHART_GRID_CLASS: &str = "stroke-border/50";

/// The plot's cross line (`crossLineClass`) of a line or area chart: recharts' curve cursor.
pub const CHART_CURSOR_CLASS: &str = "w-px h-full bg-border";

/// The plot's cross line of a bar chart, filling the row's band: recharts' rectangle cursor.
pub const CHART_BAND_CURSOR_CLASS: &str = "w-full h-full bg-muted";

/// The hover's dots (`dotClass`): recharts' active dot, four points round, no white ring.
pub const CHART_DOT_CLASS: &str = "size-2 rounded-full border-0";

/// A RadialGrid's lines: recharts' polar grid's.
pub const CHART_POLAR_GRID_CLASS: &str = "stroke-border";

/// A Rule (a reference line): recharts' reference line's.
pub const CHART_REFERENCE_LINE_CLASS: &str = "stroke-border";

/// An Arc's track: recharts' radial bar background.
pub const CHART_RADIAL_BACKGROUND_CLASS: &str = "fill-muted";

fn series_icon(renderer: Renderer<SharedString>, key: SharedString, size: f32) -> AnyElement {
    crate::node::provided(
        move || {
            crate::ink::provide_size(size);
            crate::ink::provide_fixed(crate::ui::IconTone::Muted);
        },
        move || renderer.render(key.clone(), key),
    )
}

/// A value the tooltip shows (an item of recharts' `payload`): its series' key, its value, its colour.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ChartTooltipItem {
    /// The series it is of (a key of the chart's config).
    pub key: SharedString,
    /// Its value.
    pub value: f64,
    /// Caller-formatted value, including locale-specific grouping.
    #[prop(skip_none)]
    pub formatted: Option<SharedString>,
    /// Fallback name when the series has no configured label.
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// Its colour, over its series'.
    #[prop(skip_none)]
    pub color: Option<SharedString>,
}

/// A ChartTooltipContent's `indicator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ChartTooltipContentIndicator {
    /// `"line"`.
    Line,
    /// `"dot"`.
    #[default]
    Dot,
    /// `"dashed"`.
    Dashed,
}

/// A ChartLegendContent's `verticalAlign`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ChartLegendContentVerticalAlign {
    /// `"top"`.
    Top,
    /// `"bottom"`.
    #[default]
    Bottom,
    /// `"middle"`.
    Middle,
}

/// The props of [`ChartContainer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartContainerProps {
    /// The series (agentui's `ChartConfig`): each key's label and colour.
    #[prop(default)]
    pub config: Prop<Vec<crate::chart::ChartSeries>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `ChartContainer`.
#[component]
pub fn ChartContainer(props: ChartContainerProps) -> impl IntoElement {
    crate::chart::provide(move || props.config.get());
    view()
        .flex_row()
        .aspect_ratio(16.0 / 9.0)
        .justify_center()
        .style_with(move |s| {
            s.text_color(color::foreground())
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .rounded(px(number::radius_md()))
        })
        .focus_within(|s| {
            s.ring(px(3.0))
                .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(props.children)
}

/// The props of [`ChartTooltipContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipContentProps {
    /// A caller-supplied replacement for the entire tooltip row.
    pub render_item: Prop<Option<Renderer<u32>>>,
    /// An icon in place of the indicator for a configured series.
    pub render_icon: Prop<Option<Renderer<SharedString>>>,
    /// Series with a configured icon.
    #[prop(default)]
    pub icon_keys: Prop<Vec<SharedString>>,
    /// Shown (recharts' `active`; nsh-base's plot shows its tooltip only while a row is hovered).
    #[prop(default = true)]
    pub active: Prop<bool>,
    /// The values of the row the pointer is on.
    #[prop(default)]
    pub payload: Prop<Vec<ChartTooltipItem>>,
    /// The row's label (a config key's label stands for its key).
    pub label: Prop<Option<SharedString>>,
    /// No label.
    #[prop(default)]
    pub hide_label: Prop<bool>,
    /// No swatch before each value.
    #[prop(default)]
    pub hide_indicator: Prop<bool>,
    /// The swatches' colour, over each series' (a theme token or a CSS colour).
    pub color: Prop<Option<SharedString>>,
    /// The swatch: a dot, a line or a dashed line (default `"dot"`).
    #[prop(default)]
    pub indicator: Prop<ChartTooltipContentIndicator>,
}

/// agentui's `ChartTooltipContent`.
#[component]
pub fn ChartTooltipContent(props: ChartTooltipContentProps) -> impl IntoElement {
    let nest = computed(move || {
        props.payload.with(Vec::len) == 1
            && props.indicator.get() != ChartTooltipContentIndicator::Dot
    });
    let config = crate::chart::config();
    let title = computed(move || {
        if props.hide_label.get() {
            return None;
        }
        let l = props.label.get()?;
        Some(
            config
                .with(|c| c.iter().find(|s| s.key == l).and_then(|s| s.label.clone()))
                .unwrap_or(l),
        )
    });
    view()
        .flex_col()
        .min_w_32()
        .gap_2()
        .border_1()
        .px_3()
        .py_2()
        .shadow_xl()
        .style_with(move |s| {
            s.text_color(color::foreground())
                .rounded(px(number::radius_lg()))
                .border_color(color::border().opacity(0.5))
                .bg(color::background())
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
        })
        .style_with(move |st| {
            if props.active.get() && props.payload.with(|p| !p.is_empty()) {
                st
            } else {
                st.hidden()
            }
        })
        .child(when(
            move || !nest.get() && title.with(Option::is_some),
            move || {
                nsh_core::prelude::text(move || title.get().unwrap_or_default())
                    .font_weight(FontWeight::MEDIUM)
            },
        ))
        .child(view().gap_1().child(each(
            move || {
                props
                    .payload
                    .get()
                    .into_iter()
                    .enumerate()
                    .collect::<Vec<_>>()
            },
            |(index, _)| *index,
            move |row, index| {
                let item = computed(move || row.with(|(_, item)| item.clone()));
                let custom = computed(move || {
                    props.render_item.get().is_some()
                        && item.with(|i| i.name.as_ref().is_some_and(|name| !name.is_empty()))
                });
                view()
                    .flex_row()
                    .w_full()
                    .flex_wrap()
                    .items_stretch()
                    .gap_2()
                    .style_with(move |s| match props.indicator.get() {
                        ChartTooltipContentIndicator::Dot => s.items_center(),
                        _ => s,
                    })
                    .child(when(
                        move || custom.get(),
                        move || {
                            dynamic(move || {
                                let index = index.get() as u32;
                                if let Some(render) = props.render_item.get() {
                                    return render.render(index.to_string(), index).into_element();
                                }
                                view().hidden().into_element()
                            })
                        },
                    ))
                    .child(dynamic(move || {
                        if custom.get() {
                            return None;
                        }
                        let key = item.with(|i| i.key.clone());
                        if props.icon_keys.with(|keys| keys.contains(&key))
                            && let Some(renderer) = props.render_icon.get()
                        {
                            return Some(series_icon(renderer, key, 10.0));
                        }
                        if props.hide_indicator.get() {
                            return None;
                        }
                        Some(
                            view()
                                .test_id("chart-tooltip-indicator")
                                .flex_shrink_0()
                                .rounded(px(2.0))
                                .style_with(move |s| {
                                    let s = if props.indicator.get()
                                        == ChartTooltipContentIndicator::Dot
                                    {
                                        s.size_2p5()
                                    } else {
                                        s
                                    };
                                    let s = if props.indicator.get()
                                        == ChartTooltipContentIndicator::Line
                                    {
                                        s.w_1()
                                    } else {
                                        s
                                    };
                                    let s = if props.indicator.get()
                                        == ChartTooltipContentIndicator::Dashed
                                    {
                                        s.w_0()
                                            .border(px(1.5))
                                            .border_dashed()
                                            .bg(AdaptiveColor::TRANSPARENT)
                                    } else {
                                        s
                                    };
                                    if nest.get()
                                        && props.indicator.get()
                                            == ChartTooltipContentIndicator::Dashed
                                    {
                                        s.my_0p5()
                                    } else {
                                        s
                                    }
                                })
                                .style_with(move |st| {
                                    if props.indicator.get() == ChartTooltipContentIndicator::Dashed
                                    {
                                        return st.bg(AdaptiveColor::TRANSPARENT);
                                    }
                                    st.bg(props
                                        .color
                                        .get()
                                        .map(|c| crate::chart::paint(&c))
                                        .or_else(|| {
                                            item.with(|i: &ChartTooltipItem| {
                                                i.color.as_deref().map(crate::chart::paint)
                                            })
                                        })
                                        .unwrap_or_else(|| {
                                            let k = item.with(|i: &ChartTooltipItem| i.key.clone());
                                            config
                                                .with(|c| {
                                                    c.iter()
                                                        .find(|s| s.key == k)
                                                        .map(crate::chart::ChartSeries::adaptive)
                                                })
                                                .unwrap_or_else(color::foreground)
                                        }))
                                })
                                .style_with(move |st| {
                                    st.border_color(
                                        props
                                            .color
                                            .get()
                                            .map(|c| crate::chart::paint(&c))
                                            .or_else(|| {
                                                item.with(|i: &ChartTooltipItem| {
                                                    i.color.as_deref().map(crate::chart::paint)
                                                })
                                            })
                                            .unwrap_or_else(|| {
                                                crate::chart::color(
                                                    &item
                                                        .with(|i: &ChartTooltipItem| i.key.clone()),
                                                )
                                            }),
                                    )
                                })
                                .into_element(),
                        )
                    }))
                    .child(when(
                        move || !custom.get(),
                        move || {
                            view()
                                .flex_row()
                                .flex_1()
                                .justify_between()
                                .line_height(LineHeight::Multiple(1.0))
                                .style_with(move |s| {
                                    let s = if nest.get() { s.items_end() } else { s };
                                    if !nest.get() { s.items_center() } else { s }
                                })
                                .child(
                                    view()
                                        .gap_1()
                                        .child(when(
                                            move || nest.get() && title.with(Option::is_some),
                                            move || {
                                                nsh_core::prelude::text(move || {
                                                    title.get().unwrap_or_default()
                                                })
                                                .font_weight(FontWeight::MEDIUM)
                                            },
                                        ))
                                        .child(
                                            nsh_core::prelude::text(move || {
                                                item.with(|i: &ChartTooltipItem| {
                                                    config
                                                        .with(|c| {
                                                            c.iter()
                                                                .find(|s| s.key == i.key)
                                                                .and_then(|s| s.label.clone())
                                                        })
                                                        .or_else(|| i.name.clone())
                                                        .unwrap_or_default()
                                                })
                                            })
                                            .style_with(move |s| {
                                                s.text_color(color::muted_foreground())
                                            }),
                                        ),
                                )
                                .child(
                                    nsh_core::prelude::text(move || {
                                        item.with(|item| {
                                            item.formatted.clone().unwrap_or_else(|| {
                                                crate::chart::format_number(item.value)
                                            })
                                        })
                                    })
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular_nums()
                                    .style_with(move |s| s.text_color(color::foreground()))
                                    .font_family(mono_family()),
                                )
                        },
                    ))
                    .into_element()
            },
        )))
}

/// The props of [`ChartLegendContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendContentProps {
    /// The series to show in caller order, with optional name and color overrides.
    pub payload: Prop<Option<Vec<crate::chart::ChartSeries>>>,
    /// The caller's icon for a series.
    pub render_icon: Prop<Option<Renderer<SharedString>>>,
    /// Keys whose icon replaces the color swatch.
    #[prop(default)]
    pub icon_keys: Prop<Vec<SharedString>>,
    /// Show the series swatch even when it has a custom icon.
    #[prop(default)]
    pub hide_icon: Prop<bool>,
    /// Where the legend is, over or under the chart (its room on the other side).
    #[prop(default)]
    pub vertical_align: Prop<ChartLegendContentVerticalAlign>,
}

/// agentui's `ChartLegendContent`.
#[component]
pub fn ChartLegendContent(props: ChartLegendContentProps) -> impl IntoElement {
    let series = crate::chart::config();
    let entries = computed(move || props.payload.get().unwrap_or_else(|| series.get()));
    when(
        move || entries.with(|s| !s.is_empty()),
        move || {
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap_4()
                .style_with(move |s| {
                    let s = s.text_color(color::foreground());
                    let s = if props.vertical_align.get() == ChartLegendContentVerticalAlign::Top {
                        s.pb_3()
                    } else {
                        s
                    };
                    if props.vertical_align.get() != ChartLegendContentVerticalAlign::Top {
                        s.pt_3()
                    } else {
                        s
                    }
                })
                .child(each(
                    move || entries.get(),
                    |s| s.key.clone(),
                    move |s, _| {
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .child(dynamic(move || {
                                let key = s.with(|series| series.key.clone());
                                if !props.hide_icon.get()
                                    && props.icon_keys.with(|keys| keys.contains(&key))
                                    && let Some(renderer) = props.render_icon.get()
                                {
                                    return series_icon(renderer, key, 12.0);
                                }
                                view()
                                    .h_2()
                                    .w_2()
                                    .flex_shrink_0()
                                    .rounded(px(2.0))
                                    .style_with(move |st| {
                                        st.bg(s.with(crate::chart::ChartSeries::adaptive))
                                    })
                                    .into_element()
                            }))
                            .child(nsh_core::prelude::text(move || {
                                s.with(|s| s.label.clone().unwrap_or_default())
                            }))
                    },
                ))
        },
    )
}
