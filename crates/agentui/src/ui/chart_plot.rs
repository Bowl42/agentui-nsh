//! Chart plotting primitives (`ChartPlot`, `ChartLine`, `ChartArea`,
//! `ChartBar`, `ChartPie`, `ChartGrid`, `ChartAxis`) wrapping `nsh_base::plot`
//! with agentui's chart config context, tokens, and accessible readouts.

use nsh_base::plot::{
    AppearKey, AreaY0, AxisLabelPlacement, AxisLabelStyle, AxisPlacement, BarBase, BarCornerRadii,
    BarLabelStyle, ColorScale, Curve, OrdinalScale, PieLabelStyle, PlotAccessibilityValue,
    PlotMotion, Scale, SliceClass, TickFormat, TooltipPlacement, ValueScale, area, bar, grid, line,
    pie, plot, plot_axis,
};
use nsh_core::{
    animation::Easing,
    element::{RowAccessor, RowText, Rows, Timing},
    geometry::{DefiniteLength, Percentage, Radians},
    prelude::*,
};

use super::chart::{ChartTooltipItem, chart_tooltip_content};
use crate::theme::{color, ease, motion, number};

/// Resolves a series' color from the enclosing [`crate::chart`] config,
/// falling back to `chart-1` when the key is not configured.
fn series_adaptive_color(key: &str) -> AdaptiveColor {
    crate::chart::series()
        .iter()
        .find(|s| s.key == key)
        .map(crate::chart::ChartSeries::adaptive)
        .unwrap_or_else(|| crate::theme::color_token("chart-1"))
}

fn resolve_adaptive(c: AdaptiveColor) -> Hsla {
    if dark() { c.dark } else { c.light }
}

fn timing_ms(ms: f32, bezier: [f32; 4]) -> Timing {
    Timing::new(
        ms,
        Easing::Bezier(bezier[0], bezier[1], bezier[2], bezier[3]),
    )
}

/// The props of [`ChartPlot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartPlotProps {
    /// Tabular data rows.
    pub data: Prop<Rows>,
    /// X value accessor (optional; defaults to row index on point/band scales).
    pub x: Prop<Option<RowAccessor>>,
    /// Default Y value accessor.
    pub y: Prop<Option<RowAccessor>>,
    /// X-axis scale specification.
    pub x_scale: Prop<Option<Scale>>,
    /// Y-axis scale specification.
    pub y_scale: Prop<Option<Scale>>,
    /// Secondary Y-axis scale specification.
    pub y2_scale: Prop<Option<nsh_base::plot::LinearScale>>,
    /// Align ticks across dual Y axes (default `true`).
    #[prop(default = true)]
    pub align_ticks: Prop<bool>,
    /// Interactive hover and keyboard stepping (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Generation key to trigger mark appear animations.
    pub appear_generation: Prop<Option<AppearKey>>,
    /// Accessible label for the plot.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Explicit accessible value override; computed automatically from the hovered row if omitted.
    pub accessibility_value: Prop<Option<PlotAccessibilityValue>>,
    /// Cross-line Tailwind classes (default `"w-px h-full bg-border"`).
    pub cross_line_class: Prop<Option<SharedString>>,
    /// Hover dot Tailwind classes (default `"size-2 rounded-full border-2 border-background"`).
    pub dot_class: Prop<Option<SharedString>>,
    /// Custom tooltip content; defaults to [`ChartTooltipContent`] when omitted.
    pub tooltip_content: Prop<Option<Slot>>,
    /// Tooltip placement (default `"pointer"`).
    #[prop(default = TooltipPlacement::Pointer)]
    pub tooltip_placement: Prop<TooltipPlacement>,
    /// Tooltip offset in points (default `8`).
    #[prop(default = px(8.0))]
    pub tooltip_offset: Prop<Points>,
    /// Row field name used as the hovered row's label.
    pub label_key: Prop<Option<SharedString>>,
    /// Explicit list of series keys to include in default readouts and tooltips.
    pub series: Prop<Option<Vec<SharedString>>>,
    /// Row field name identifying a pie/category slice's config key.
    pub category_key: Prop<Option<SharedString>>,
    /// Row field name holding a pie/category slice's numeric value (default `"value"`).
    pub value_key: Prop<Option<SharedString>>,
    /// Plot marks and axes.
    pub children: Prop<Children>,
}

/// The events of a [`ChartPlot`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartPlotEvent {
    /// Hovered/focused row index changed (`onHoverChange`).
    #[args(index)]
    HoverChange(Option<u32>),
}

/// Styled plot surface wrapping `nsh_base::plot::Plot`, wired to [`ChartContainer`]'s series config.
#[component]
pub fn ChartPlot(props: ChartPlotProps, cx: Scope<ChartPlotEvent>) -> impl IntoElement {
    let config = crate::chart::config();
    let hovered = signal::<Option<u32>>(None);

    let row_label = computed(move || -> SharedString {
        let Some(idx) = hovered.get().map(|i| i as usize) else {
            return SharedString::default();
        };
        let Some(key) = props.label_key.get() else {
            return SharedString::default();
        };
        props.data.with(|rows| {
            if idx >= rows.len() {
                return SharedString::default();
            }
            RowText::key(key)
                .texts_now(rows)
                .and_then(|t| t.get(idx).cloned())
                .unwrap_or_default()
        })
    });

    let payload = computed(move || -> Vec<ChartTooltipItem> {
        let Some(idx) = hovered.get().map(|i| i as usize) else {
            return Vec::new();
        };
        let category_key = props.category_key.get();
        let value_key = props.value_key.get();
        let explicit_series = props.series.get();
        let cfg = config.get();
        props.data.with(|rows| {
            if idx >= rows.len() {
                return Vec::new();
            }
            if let Some(cat_key) = category_key {
                let Some(cat) = RowText::key(cat_key)
                    .texts_now(rows)
                    .and_then(|t| t.get(idx).cloned())
                else {
                    return Vec::new();
                };
                if cat.is_empty() {
                    return Vec::new();
                }
                let val_field = value_key.as_deref().unwrap_or("value");
                if let Some(col) = rows.column(val_field) {
                    let v = col[idx];
                    if v.is_finite() {
                        return vec![ChartTooltipItem {
                            key: cat,
                            value: v,
                            ..ChartTooltipItem::default()
                        }];
                    }
                }
                return Vec::new();
            }
            let keys: Vec<SharedString> = match explicit_series {
                Some(list) => list,
                None => cfg.iter().map(|s| s.key.clone()).collect(),
            };
            let mut items = Vec::with_capacity(keys.len());
            for key in keys {
                if let Some(col) = rows.column(&key) {
                    let v = col[idx];
                    if v.is_finite() {
                        items.push(ChartTooltipItem {
                            key,
                            value: v,
                            ..ChartTooltipItem::default()
                        });
                    }
                }
            }
            items
        })
    });

    let value_text = computed(move || -> SharedString {
        let cfg = config.get();
        let lbl = row_label.get();
        let items = payload.get();
        let mut parts: Vec<String> = Vec::new();
        if !lbl.is_empty() {
            parts.push(lbl.to_string());
        }
        for item in &items {
            let name = cfg
                .iter()
                .find(|s| s.key == item.key)
                .and_then(|s| s.label.as_ref())
                .unwrap_or(&item.key);
            let val = if item.value.fract() == 0.0 {
                format!("{}", item.value as i64)
            } else {
                format!("{}", item.value)
            };
            parts.push(format!("{name}: {val}"));
        }
        SharedString::from(parts.join(", "))
    });

    let p = plot()
        .data(props.data)
        .x(props.x)
        .y(props.y)
        .x_scale(props.x_scale)
        .y_scale(props.y_scale)
        .y2_scale(props.y2_scale)
        .align_ticks(props.align_ticks)
        .interactive(props.interactive)
        .appear_generation(props.appear_generation)
        .accessibility_label(props.accessibility_label)
        .accessibility_value(move || {
            props.accessibility_value.get().or_else(|| {
                let text = value_text.get();
                Some(PlotAccessibilityValue {
                    text: Some(text),
                    ..PlotAccessibilityValue::default()
                })
            })
        })
        .color_scale(move || {
            let cfg = config.get();
            let domain: Vec<SharedString> = cfg.iter().map(|s| s.key.clone()).collect();
            let range: Vec<Hsla> = cfg.iter().map(|s| resolve_adaptive(s.adaptive())).collect();
            Some(ColorScale::Ordinal(OrdinalScale::new(domain, range)))
        })
        .cross_line_class(move || {
            props
                .cross_line_class
                .get()
                .or_else(|| Some("w-px h-full bg-border".into()))
        })
        .dot_class(move || {
            props
                .dot_class
                .get()
                .or_else(|| Some("size-2 rounded-full border-2 border-background".into()))
        })
        .tooltip_placement(props.tooltip_placement)
        .tooltip_offset(props.tooltip_offset)
        .motion(move || {
            let dur = if reduce_motion() { 0.0 } else { motion::FADE };
            Some(PlotMotion {
                enter: Some(timing_ms(dur, ease::ENTER)),
                exit: Some(timing_ms(dur, ease::EXIT)),
                ..PlotMotion::default()
            })
        })
        .on_hover_change(move |index: &Option<u32>| {
            hovered.set(*index);
            cx.emit(ChartPlotEvent::HoverChange(*index));
        })
        .min_w_0()
        .h_48()
        .style_with(move |s| s.rounded(px(number::radius_md())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(props.children);

    p.tooltip_content(view().child(props.tooltip_content.place(|c| c)).child(when(
        move || props.tooltip_content.with(Option::is_none),
        move || {
            chart_tooltip_content()
                .active(move || hovered.get().is_some())
                .label(move || {
                    let l = row_label.get();
                    (!l.is_empty()).then_some(l)
                })
                .payload(move || payload.get())
        },
    )))
}

/// The props of [`ChartLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLineProps {
    /// Row field key for this line series.
    pub data_key: Prop<SharedString>,
    /// Optional series-specific rows.
    pub data: Prop<Option<Rows>>,
    /// Optional X accessor for series-specific rows.
    pub x: Prop<Option<RowAccessor>>,
    /// Y scale (`"y"` or `"y2"`).
    #[prop(default)]
    pub scale: Prop<ValueScale>,
    /// Curve interpolation (`"natural"`, `"linear"`, `"stepAfter"`).
    #[prop(default)]
    pub curve: Prop<Curve>,
    /// Show point dots.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Tailwind classes for point dots.
    pub dot_class: Prop<Option<SharedString>>,
    /// Tailwind classes for the hover dot.
    pub hover_dot_class: Prop<Option<SharedString>>,
}

/// A line series colored by its `dataKey` in [`ChartContainer`]'s config.
#[component]
pub fn ChartLine(props: ChartLineProps) -> impl IntoElement {
    line()
        .data(props.data)
        .x(props.x)
        .y(move || Some(RowAccessor::from(props.data_key.get().as_ref())))
        .scale(props.scale)
        .curve(props.curve)
        .dot(props.dot)
        .dot_class(props.dot_class)
        .hover_dot_class(props.hover_dot_class)
        .hover_dot_style(move |s| {
            s.style_with(move |s| s.bg(series_adaptive_color(&props.data_key.get())))
        })
        .style_with(move |s| {
            s.stroke_width(px(2.0))
                .stroke_color(series_adaptive_color(&props.data_key.get()))
        })
}

/// The props of [`ChartArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartAreaProps {
    /// Row field key for this area series' top edge.
    pub data_key: Prop<SharedString>,
    /// Optional series-specific rows.
    pub data: Prop<Option<Rows>>,
    /// Optional X accessor for series-specific rows.
    pub x: Prop<Option<RowAccessor>>,
    /// Optional baseline (`y0`).
    pub y0: Prop<Option<AreaY0>>,
    /// Y scale (`"y"` or `"y2"`).
    #[prop(default)]
    pub scale: Prop<ValueScale>,
    /// Curve interpolation.
    #[prop(default)]
    pub curve: Prop<Curve>,
    /// Tailwind classes for the hover dot.
    pub hover_dot_class: Prop<Option<SharedString>>,
}

/// An area series colored by its `dataKey` in [`ChartContainer`]'s config.
#[component]
pub fn ChartArea(props: ChartAreaProps) -> impl IntoElement {
    area()
        .data(props.data)
        .x(props.x)
        .y1(move || Some(RowAccessor::from(props.data_key.get().as_ref())))
        .y0(props.y0)
        .scale(props.scale)
        .curve(props.curve)
        .hover_dot_class(props.hover_dot_class)
        .hover_dot_style(move |s| {
            s.style_with(move |s| s.bg(series_adaptive_color(&props.data_key.get())))
        })
        .style_with(move |s| {
            s.opacity(0.2)
                .fill_color(series_adaptive_color(&props.data_key.get()))
        })
}

/// The props of [`ChartBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartBarProps {
    /// Row field key for this bar series.
    pub data_key: Prop<SharedString>,
    /// Baseline value or field (default `0`).
    #[prop(default)]
    pub base: Prop<BarBase>,
    /// Stack group name; bars with the same stack pile up.
    pub stack: Prop<Option<SharedString>>,
    /// Value scale (`"y"` or `"y2"`).
    #[prop(default)]
    pub scale: Prop<ValueScale>,
    /// Corner radii (defaults to `radius-xs`).
    pub corner_radii: Prop<Option<BarCornerRadii>>,
    /// Appear stagger spread (0..0.95).
    #[prop(default)]
    pub stagger: Prop<Percentage>,
    /// Dimming opacity for non-hovered bars.
    pub inactive_opacity: Prop<Option<Percentage>>,
    /// Optional bar label accessor.
    pub label: Prop<Option<RowText>>,
    /// Tailwind classes for bar labels.
    pub label_class: Prop<Option<SharedString>>,
    /// Inline style for bar labels.
    #[prop(default)]
    pub label_style: Prop<BarLabelStyle>,
    /// Per-row color category field or function (uses the plot's colorScale when set).
    pub color: Prop<Option<RowText>>,
}

/// A bar series colored by its `dataKey` or per-row `color` category.
#[component]
pub fn ChartBar(props: ChartBarProps) -> impl IntoElement {
    bar()
        .value(move || Some(RowAccessor::from(props.data_key.get().as_ref())))
        .base(props.base)
        .stack(props.stack)
        .scale(props.scale)
        .corner_radii(move || {
            props
                .corner_radii
                .get()
                .unwrap_or_else(|| BarCornerRadii::all(px(number::radius_xs())))
        })
        .stagger(props.stagger)
        .inactive_opacity(props.inactive_opacity)
        .label(props.label)
        .label_class(props.label_class)
        .label_style(props.label_style)
        .color(props.color)
        .style_with(move |s| {
            if props.color.with(Option::is_some) {
                s
            } else {
                s.fill_color(series_adaptive_color(&props.data_key.get()))
            }
        })
}

/// The props of [`ChartPie`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartPieProps {
    /// Slice value accessor.
    pub value: Prop<Option<RowAccessor>>,
    /// Start angle in radians (default `0`).
    #[prop(default)]
    pub start_angle: Prop<Radians>,
    /// End angle in radians (default `2π`).
    #[prop(default = Radians(std::f32::consts::TAU))]
    pub end_angle: Prop<Radians>,
    /// Gap angle between slices in radians.
    #[prop(default)]
    pub pad_angle: Prop<Radians>,
    /// Inner hole radius (default `0`).
    #[prop(default)]
    pub inner_radius: Prop<DefiniteLength>,
    /// Outer radius (default `"100%"`).
    #[prop(default = DefiniteLength::Fraction(Percentage(1.0)))]
    pub outer_radius: Prop<DefiniteLength>,
    /// Slice corner radius in points.
    #[prop(default)]
    pub corner_radius: Prop<Points>,
    /// Tailwind classes for slices.
    pub slice_class: Prop<Option<SliceClass>>,
    /// Hover lift distance in points.
    #[prop(default)]
    pub hover_lift: Prop<Points>,
    /// Dimming for inactive slices on hover.
    #[prop(default)]
    pub hover_dim: Prop<Percentage>,
    /// Per-slice color category field or function.
    pub color: Prop<Option<RowText>>,
    /// Optional slice label accessor.
    pub label: Prop<Option<RowText>>,
    /// Tailwind classes for slice labels.
    pub label_class: Prop<Option<SharedString>>,
    /// Inline style for slice labels.
    #[prop(default)]
    pub label_style: Prop<PieLabelStyle>,
    /// Distance past the rim for slice labels (default `15`).
    #[prop(default = px(15.0))]
    pub label_gap: Prop<Points>,
}

fn pie_slice_class(class: Option<SliceClass>) -> SliceClass {
    class.unwrap_or_else(|| SliceClass::All("stroke-transparent".into()))
}

/// A pie/donut series wrapping `nsh_base::plot::Pie`.
#[component]
pub fn ChartPie(props: ChartPieProps) -> impl IntoElement {
    pie()
        .value(props.value)
        .start_angle(props.start_angle)
        .end_angle(props.end_angle)
        .pad_angle(props.pad_angle)
        .inner_radius(props.inner_radius)
        .outer_radius(props.outer_radius)
        .corner_radius(props.corner_radius)
        .slice_class(move || Some(pie_slice_class(props.slice_class.get())))
        .hover_lift(props.hover_lift)
        .hover_dim(props.hover_dim)
        .color(props.color)
        .label(props.label)
        .label_class(props.label_class)
        .label_style(props.label_style)
        .label_gap(props.label_gap)
}

/// The props of [`ChartGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartGridProps {
    /// Explicit vertical grid line values along the X scale.
    pub x: Prop<Option<Vec<f64>>>,
    /// Explicit horizontal grid line values along the Y scale.
    pub y: Prop<Option<Vec<f64>>>,
    /// Y scale for horizontal grid lines.
    #[prop(default)]
    pub scale: Prop<ValueScale>,
    /// Target tick count when `x` and `y` are omitted.
    pub ticks: Prop<Option<u32>>,
}

/// Styled plot grid lines wrapping `nsh_base::plot::Grid`.
#[component]
pub fn ChartGrid(props: ChartGridProps) -> impl IntoElement {
    grid()
        .x(props.x)
        .y(props.y)
        .scale(props.scale)
        .ticks(props.ticks)
        .style_with(move |s| {
            s.stroke_width(px(1.0))
                .stroke_color(color::border().opacity(0.5))
        })
}

/// The props of [`ChartAxis`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartAxisProps {
    /// Edge of the plot (`"bottom"`, `"top"`, `"left"`, `"right"`).
    #[prop(default)]
    pub placement: Prop<AxisPlacement>,
    /// Label placement (`"outside"` or `"inside"`).
    #[prop(default)]
    pub label_placement: Prop<AxisLabelPlacement>,
    /// Value scale for left/right axes.
    #[prop(default)]
    pub scale: Prop<ValueScale>,
    /// Approximate tick count.
    pub ticks: Prop<Option<u32>>,
    /// Explicit tick values.
    pub tick_values: Prop<Option<Vec<f64>>>,
    /// Tick label formatter.
    pub format: Prop<Option<TickFormat>>,
    /// Extra Tailwind classes for axis tick labels.
    pub label_class: Prop<Option<SharedString>>,
    /// Inline style for axis tick labels.
    #[prop(default)]
    pub label_style: Prop<AxisLabelStyle>,
    /// Tailwind classes for tick marks.
    pub tick_class: Prop<Option<SharedString>>,
    /// Tailwind classes for the axis domain line.
    pub line_class: Prop<Option<SharedString>>,
}

/// Styled plot axis wrapping `nsh_base::plot::PlotAxis`.
#[component]
pub fn ChartAxis(props: ChartAxisProps) -> impl IntoElement {
    plot_axis()
        .placement(props.placement)
        .label_placement(props.label_placement)
        .scale(props.scale)
        .ticks(props.ticks)
        .tick_values(props.tick_values)
        .format(props.format)
        .label_class(move || {
            let pad = match props.placement.get() {
                AxisPlacement::Left | AxisPlacement::Right => "px-2",
                AxisPlacement::Bottom | AxisPlacement::Top => "pt-2",
            };
            let extra = props.label_class.get();
            Some(SharedString::from(format!(
                "text-(length:--text-xs) leading-(--leading-xs) text-muted-foreground {pad} {}",
                extra.as_deref().unwrap_or("")
            )))
        })
        .label_style(props.label_style)
        .tick_class(props.tick_class)
        .line_class(props.line_class)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pie_slices_only_default_to_a_transparent_stroke() {
        assert!(matches!(pie_slice_class(None), SliceClass::All(s) if &*s == "stroke-transparent"));
        let custom = SliceClass::All("stroke-border".into());
        assert!(
            matches!(pie_slice_class(Some(custom)), SliceClass::All(s) if &*s == "stroke-border")
        );
    }
}
