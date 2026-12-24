//! UsageMeter, UsageMeterGraphic, UsageMeterList, UsageMeterBreakdown:
//! agentui's `src/components/usage-meter.tsx`, written by hand (tools/tsx2rs
//!, "UsageMeter"): its props are a union of a meter's and of
//! rings' (`rings` or `value`), its pictures inline SVG and its meters
//! base-ui's Meter, none of which the translator lowers soundly. The look,
//! states and names are agentui's: a 16-point ring (or two concentric ones,
//! drawn as agentui's SVG with nsh's `svg`) or a 48 by 6 bar, in the tone's
//! colour over the text's at 15%; a meter to screen readers (nsh has no
//! meter role: a progress bar, its range and agentui's value text); a
//! breakdown in a popover with the title and value on a line, a bar of the
//! whole (in parts, a grey each, where rows give amounts), the rows, the
//! actions and a footer.
// tsx2rs-override: src/components/usage-meter.tsx#UsageMeter
// source-sha256: bf6d0697fae0a0efa8f715e09cbeb4ac23f21cf60420c4ab3614beda5ab2d446
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    AccessibilityValue, LineHeight,
    element::{ComponentBuilder, ImageSrc, StyleRefinement},
    prelude::*,
};

use crate::scroll::scroll;
use crate::{
    popup::PopupParts,
    style::PartTestId,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant},
        popover::{PopoverAlign, PopoverSide},
    },
};

/// A meter's fill (agentui's `tone`): the text's colour; `quiet`, the muted
/// text's grey, for a use that is normal; `warning` near a limit,
/// `destructive` at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum UsageMeterTone {
    /// `"default"`.
    #[default]
    Default,
    /// `"quiet"`.
    Quiet,
    /// `"warning"`.
    Warning,
    /// `"destructive"`.
    Destructive,
}

impl UsageMeterTone {
    /// agentui's `toneStroke` / `toneFill`: the fill's colour.
    pub fn color(self) -> AdaptiveColor {
        match self {
            Self::Default => color::foreground(),
            Self::Quiet => color::muted_foreground(),
            Self::Warning => color::warning(),
            Self::Destructive => color::destructive(),
        }
    }
}

/// A meter's picture (agentui's `variant`): a ring, e.g. beside a
/// composer's buttons; or a bar, e.g. in a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum UsageMeterVariant {
    /// `"ring"`.
    #[default]
    Ring,
    /// `"bar"`.
    Bar,
}

/// A `UsageMeterList`'s look (agentui's `variant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum UsageMeterListVariant {
    /// `"default"`: each its label and value on a line, a bar under them.
    #[default]
    Default,
    /// `"compact"`: each one row, in columns shared by them all.
    Compact,
}

/// One meter of a `UsageMeterList`, or a ring of a meter's `rings`
/// (agentui's `UsageMeterListEntry`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UsageMeterListEntry {
    /// The app's, for its row; by default its label.
    pub key: Option<SharedString>,
    /// What is measured: "Requests this hour".
    pub label: SharedString,
    /// Its value, shown at its line's end and said: "82 of 100".
    pub value_text: SharedString,
    /// Under its bar, small and grey: "Resets in 2h".
    pub detail: Option<SharedString>,
    /// Its value, on its scale.
    pub value: f64,
    /// Its scale's start (default 0).
    pub min: Option<f64>,
    /// Its scale's end (default 100).
    pub max: Option<f64>,
    /// Its fill (default `"default"`).
    pub tone: Option<UsageMeterTone>,
}

impl UsageMeterListEntry {
    fn share(&self) -> f64 {
        share_of(
            self.value,
            self.min.unwrap_or(0.0),
            self.max.unwrap_or(100.0),
        )
    }

    fn id(&self) -> SharedString {
        self.key.clone().unwrap_or_else(|| self.label.clone())
    }
}

/// A row of a breakdown (agentui's `UsageMeterRow`): what it is, and how
/// much, as the app words it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UsageMeterRow {
    /// The app's, for its row; by default its place.
    pub key: Option<SharedString>,
    /// What it is.
    pub label: SharedString,
    /// As shown: "3.1k", "12%".
    pub value: SharedString,
    /// Its share of the meter, on the meter's scale: given, the breakdown's
    /// bar is in parts, one a row's, each a grey of its own.
    pub amount: Option<f64>,
    /// A line before it: it starts a group of rows.
    pub separator: Option<bool>,
}

/// A row under a breakdown's to act on what it measures (agentui's
/// `UsageMeterAction`): a button, or with `checked` a switch. What it does
/// is the breakdown's `Action` and `ActionCheckedChange` events, by its
/// place (agentui's `onClick` and `onCheckedChange`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UsageMeterAction {
    /// The app's, for its row; by default its place.
    pub key: Option<SharedString>,
    /// What it does.
    pub label: SharedString,
    /// At its end, in grey: a command or a key, "/compact".
    pub shortcut: Option<SharedString>,
    /// Given, the row is a switch, on or off.
    pub checked: Option<bool>,
    /// Not available.
    pub disabled: Option<bool>,
}

/// agentui's `shareOf`: the share filled, from 0 to 1.
pub fn share_of(value: f64, min: f64, max: f64) -> f64 {
    if max > min && value.is_finite() {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// agentui's `maxRings`: the rings drawn, two at most.
const MAX_RINGS: usize = 2;

/// agentui's `ringGeometry`: each ring's radius and stroke in the 16 box, by
/// how many there are, outermost first.
fn ring_geometry(count: usize, index: usize) -> (f64, f64) {
    match (count, index) {
        (0 | 1, _) => (6.5, 2.5),
        (_, 0) => (7.25, 1.5),
        _ => (4.25, 1.5),
    }
}

/// One circle of agentui's ring, as its SVG: the track (`share` none) or the
/// fill, turned a quarter back (`-rotate-90`) so it starts at the top. Its
/// paint is `currentColor`, the element's text colour (the tone's).
fn ring_svg(circles: &[(f64, f64, Option<f64>)]) -> ImageSrc {
    let mut body = String::new();
    for &(r, width, share) in circles {
        let length = 2.0 * std::f64::consts::PI * r;
        match share {
            None => body.push_str(&format!(
                r#"<circle cx="8" cy="8" r="{r}" stroke-width="{width}" stroke="currentColor"/>"#
            )),
            Some(share) => body.push_str(&format!(
                r#"<circle cx="8" cy="8" r="{r}" stroke-width="{width}" stroke="currentColor" stroke-linecap="{}" stroke-dasharray="{} {length}"/>"#,
                if share > 0.0 { "round" } else { "butt" },
                share * length,
            )),
        }
    }
    ImageSrc::svg_markup(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none"><g transform="rotate(-90 8 8)">{body}</g></svg>"#
    ))
}

/// A test id of a part, `<id>:<suffix>` (the TSX library's automation ids).
fn part_id(id: Prop<Option<SharedString>>, suffix: &str) -> Option<String> {
    untracked(|| id.get()).map(|id| format!("{id}:{suffix}"))
}

/// Size the painted track itself. Inline graphics have a fixed width,
/// while list and breakdown tracks span their meter column.
fn bar_track(
    id: Option<String>,
    share: impl Fn() -> f64 + 'static,
    tone: impl Fn() -> UsageMeterTone + 'static,
) -> View {
    // grid: mark
    view()
        .accessible(false)
        .when_some(id.as_ref(), |v, id| v.test_id(id))
        .relative()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded_full()
        .style_with(|s| s.bg(color::foreground().opacity(0.15)))
        .child(
            view()
                .when_some(id.map(|id| format!("{id}:fill")), |e, id| e.test_id(&id))
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .rounded_full()
                .style_with(move |s| s.bg(tone().color()).w(relative(share() as f32))),
        )
}

/// The props of [`UsageMeterGraphic`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageMeterGraphicProps {
    /// Its value, on its scale.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Its scale's start (default 0).
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Its scale's end (default 100).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// A ring or a bar (default `"ring"`).
    #[prop(default)]
    pub variant: Prop<UsageMeterVariant>,
    /// Its fill (default `"default"`).
    #[prop(default)]
    pub tone: Prop<UsageMeterTone>,
    /// Concentric rings in the ring's place, outermost first (two at most).
    pub rings: Prop<Option<Vec<UsageMeterListEntry>>>,
    /// Its test id; a bar's fill is `<testID>:fill`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `UsageMeterGraphic`: the meter's picture alone, a ring or a bar
/// filled in the tone's colour; or, with `rings`, concentric rings in the
/// ring's place. Unseen by screen readers.
#[component]
pub fn UsageMeterGraphic(props: UsageMeterGraphicProps) -> impl IntoElement {
    let share = move || share_of(props.value.get(), props.min.get(), props.max.get());
    let is_bar =
        move || props.rings.with(Option::is_none) && props.variant.get() == UsageMeterVariant::Bar;
    when(is_bar, move || {
        bar_track(
            untracked(|| props.test_id.get()).map(|id| id.to_string()),
            share,
            move || props.tone.get(),
        )
        .h_1p5()
        .w_12()
    })
    .otherwise(move || {
        // Each circle of the rings (or the one ring), a layer each: the tracks in the text's
        // colour at 15%, each fill in its tone's.
        let rings = move || -> Vec<(f64, UsageMeterTone)> {
            match props.rings.get() {
                Some(rings) => rings
                    .iter()
                    .take(MAX_RINGS)
                    .map(|r| (r.share(), r.tone.unwrap_or_default()))
                    .collect(),
                None => vec![(share(), props.tone.get())],
            }
        };
        view()
            .accessible(false)
            .part_test_id(props.test_id)
            .relative()
            .size_4()
            .flex_shrink_0()
            .child(
                svg(move || {
                    let rings = rings();
                    let n = rings.len();
                    let tracks: Vec<_> = (0..n)
                        .map(|i| {
                            let (r, w) = ring_geometry(n, i);
                            (r, w, None)
                        })
                        .collect();
                    ring_svg(&tracks)
                })
                .absolute()
                .inset_0()
                .style_with(|s| s.text_color(color::foreground().opacity(0.15))),
            )
            .child(each(
                move || {
                    let rings = rings();
                    let n = rings.len();
                    rings
                        .into_iter()
                        .enumerate()
                        .map(|(i, (share, tone))| {
                            let (r, w) = ring_geometry(n, i);
                            (i, r.to_bits(), w.to_bits(), share.to_bits(), tone)
                        })
                        .collect::<Vec<_>>()
                },
                |it| it.0,
                move |ring, _| {
                    svg(move || {
                        ring.with(|&(_, r, w, share, _)| {
                            ring_svg(&[(
                                f64::from_bits(r),
                                f64::from_bits(w),
                                Some(f64::from_bits(share)),
                            )])
                        })
                    })
                    .absolute()
                    .inset_0()
                    .style_with(move |s| s.text_color(ring.with(|r| r.4).color()))
                },
            ))
    })
}

/// A meter to screen readers (base-ui's Meter): a progress bar, nsh's only
/// read-only range, its value said as `text` (default: the share as a
/// percentage, as base-ui's).
fn meter_value(
    value: impl Fn() -> f64 + 'static,
    min: impl Fn() -> f64 + 'static,
    max: impl Fn() -> f64 + 'static,
    text: impl Fn() -> Option<SharedString> + 'static,
) -> impl Fn() -> Option<AccessibilityValue> + 'static {
    move || {
        let (v, lo, hi) = (value(), min(), max());
        let said = text()
            .map(|t| t.to_string())
            .unwrap_or_else(|| format!("{}%", (share_of(v, lo, hi) * 100.0).round()));
        Some(AccessibilityValue {
            min: Some(lo as f32),
            max: Some(hi as f32),
            now: Some(v.clamp(lo.min(hi), hi.max(lo)) as f32),
            text: Some(said.into()),
        })
    }
}

/// The props of [`UsageMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageMeterProps {
    /// Its value, on its scale.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Its scale's start (default 0).
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Its scale's end (default 100).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// A ring or a bar (default `"ring"`).
    #[prop(default)]
    pub variant: Prop<UsageMeterVariant>,
    /// Its fill (default `"default"`).
    #[prop(default)]
    pub tone: Prop<UsageMeterTone>,
    /// Several in a ring's place, outermost first: a group named by `label`,
    /// each ring a meter of its own.
    pub rings: Prop<Option<Vec<UsageMeterListEntry>>>,
    /// Its name: what is measured, "Requests today" (with `rings`, the
    /// group's: "Plan limits").
    pub label: Prop<SharedString>,
    /// Its value, said: "82 of 100". By default a percentage.
    pub value_text: Prop<Option<SharedString>>,
    /// Its test id; its picture is `<testID>:graphic`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Shown after it: "82%".
    pub children: Prop<Children>,
}

/// agentui's `UsageMeter`: how much of something is used, as a meter, a
/// ring or a bar, its value said (`label`, `value_text`), the app's words
/// after it. With `rings`, several in a ring's place: a group named by
/// `label`, each ring a meter of its own, its label and value said.
#[component]
pub fn UsageMeter(props: UsageMeterProps) -> impl IntoElement {
    let has_rings = move || props.rings.with(Option::is_some);
    let graphic = usage_meter_graphic()
        .value(props.value)
        .min(props.min)
        .max(props.max)
        .variant(props.variant)
        .tone(props.tone)
        .rings(props.rings)
        .test_id(part_id(props.test_id, "graphic").map(SharedString::from));
    view()
        .part_test_id(props.test_id)
        .flex_row()
        .items_center()
        .gap_2()
        .accessible(true)
        .role(move || {
            if has_rings() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::Progressbar
            }
        })
        .optional_label(move || Some(props.label.get()))
        .accessibility_value({
            let v = meter_value(
                move || props.value.get(),
                move || props.min.get(),
                move || props.max.get(),
                move || props.value_text.get(),
            );
            move || if has_rings() { None } else { v() }
        })
        .tabular_nums()
        .child(graphic)
        .child(ring_meters(move || props.rings.get().unwrap_or_default()))
        .child(props.children)
}

/// agentui's `UsageMeterRingMeters`: each ring a meter to a screen reader,
/// unseen, its name and value.
fn ring_meters(rings: impl Fn() -> Vec<UsageMeterListEntry> + 'static) -> AnyElement {
    each(
        move || rings().into_iter().take(MAX_RINGS).collect::<Vec<_>>(),
        UsageMeterListEntry::id,
        move |ring, _| {
            view()
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden()
                .opacity(0.0)
                .accessible(true)
                .role(AccessibilityRole::Progressbar)
                .optional_label(move || Some(ring.with(|r| r.label.clone())))
                .accessibility_value(meter_value(
                    move || ring.with(|r| r.value),
                    move || ring.with(|r| r.min.unwrap_or(0.0)),
                    move || ring.with(|r| r.max.unwrap_or(100.0)),
                    move || Some(ring.with(|r| r.value_text.clone())),
                ))
        },
    )
}

/// The props of [`UsageMeterList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageMeterListProps {
    /// Its meters.
    #[prop(default)]
    pub meters: Prop<Vec<UsageMeterListEntry>>,
    /// Rows of a bar under each label, or one row each (default `"default"`).
    #[prop(default)]
    pub variant: Prop<UsageMeterListVariant>,
    /// Its test id; a compact row is `<testID>:row:<key>`, its meter
    /// `<testID>:meter:<key>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The widest cell of each of a compact list's columns, as the rows report
/// them (CSS's `grid-cols-subgrid`; ui/item.rs's columns, decided for
/// ItemGroup): a cell takes its column's widest as its minimum.
#[derive(Clone)]
struct ListColumns(
    Rc<std::cell::RefCell<Vec<std::collections::HashMap<SharedString, f32>>>>,
    [Signal<f32>; 3],
);

impl ListColumns {
    fn new() -> Self {
        Self(Rc::default(), [signal(0.0), signal(0.0), signal(0.0)])
    }

    /// Row `row`'s cell of `column` measured `width`.
    fn measure(&self, column: usize, row: SharedString, width: f32) {
        let widest = {
            let mut cols = self.0.borrow_mut();
            while cols.len() <= column {
                cols.push(Default::default());
            }
            cols[column].insert(row, width);
            cols[column].values().copied().fold(0.0, f32::max)
        };
        if self.1[column].get_untracked() != widest {
            self.1[column].set(widest);
        }
    }

    /// Row `row` went.
    fn remove(&self, row: &SharedString) {
        let widths: Vec<f32> = {
            let mut cols = self.0.borrow_mut();
            cols.iter_mut()
                .map(|c| {
                    c.remove(row);
                    c.values().copied().fold(0.0, f32::max)
                })
                .collect()
        };
        // A row's cleanup may come after the list's own state went (the
        // list taken down whole): nothing left to size then.
        for (i, w) in widths.into_iter().enumerate() {
            if untracked(|| self.1[i].try_get()).is_some_and(|was| was != w) {
                self.1[i].try_set(w);
            }
        }
    }
}

/// A cell of a compact list's `column`: as wide as the column's widest, its
/// content's width reported (its content does not stretch: a row).
fn measured(
    columns: &ListColumns,
    column: usize,
    row: SharedString,
    content: AnyElement,
) -> AnyElement {
    let widest = columns.1[column];
    let columns = columns.clone();
    view()
        .flex_row()
        .min_w_0()
        .style_with(move |s| s.min_w(px(widest.get())))
        .child(
            view()
                .flex_row()
                .min_w_0()
                .on_layout(move |l: &Bounds<Points>| {
                    columns.measure(column, row.clone(), l.size.width.0)
                })
                .child(content),
        )
        .into_element()
}

/// A list's meter: a bar across its row (agentui's `h-2`, compact `h-4`
/// with a 4-point bar), a meter to screen readers named by its label.
fn list_meter(
    entry: ReadSignal<UsageMeterListEntry>,
    compact: bool,
    test_id: Option<String>,
) -> AnyElement {
    let fill = test_id.as_ref().map(|t| format!("{t}:graphic"));
    view()
        .when_some(test_id, |e, t| e.test_id(&t))
        .flex_row()
        .items_center()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(move || Some(entry.with(|e| e.label.clone())))
        .accessibility_value(meter_value(
            move || entry.with(|e| e.value),
            move || entry.with(|e| e.min.unwrap_or(0.0)),
            move || entry.with(|e| e.max.unwrap_or(100.0)),
            move || Some(entry.with(|e| e.value_text.clone())),
        ))
        .style_with(move |s| if compact { s.h_4() } else { s.h_2() })
        .child(
            bar_track(
                fill,
                move || entry.with(UsageMeterListEntry::share),
                move || entry.with(|e| e.tone.unwrap_or_default()),
            )
            .w_full()
            .style_with(move |s| if compact { s.h_1() } else { s.h_1p5() }),
        )
        .into_element()
}

/// agentui's `UsageMeterList`: several meters at a glance, each its label
/// and value on a line, a bar across under them and a line of detail,
/// 12 points apart; compact, each one row in columns shared by them all
/// (its label, a thin bar, its value and its detail). Each a meter to a
/// screen reader, named by its label, its value said.
#[component]
pub fn UsageMeterList(props: UsageMeterListProps) -> impl IntoElement {
    let columns = ListColumns::new();
    let test_id = untracked(|| props.test_id.get()).map(|t| t.to_string());
    view()
        .part_test_id(props.test_id)
        .min_w_0()
        .text_color(color::foreground)
        .style_with(move |s| {
            if props.variant.get() == UsageMeterListVariant::Compact {
                s.gap_y_1()
                    .text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(number::leading_xs())))
            } else {
                s.gap_3()
                    .text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
            }
        })
        .child(each(
            move || props.meters.get(),
            UsageMeterListEntry::id,
            move |entry, _| {
                let columns = columns.clone();
                let test_id = test_id.clone();
                when(
                    move || props.variant.get() == UsageMeterListVariant::Compact,
                    move || compact_row(entry, &columns, test_id.clone()),
                )
                .otherwise(move || {
                    view()
                        .min_w_0()
                        .gap_1()
                        .child(
                            view()
                                .flex_row()
                                .min_w_0()
                                .items_baseline()
                                .gap_2()
                                .child(
                                    nsh_core::prelude::text(move || {
                                        entry.with(|e| e.label.clone())
                                    })
                                    .min_w_0()
                                    .truncate(),
                                )
                                .child(
                                    nsh_core::prelude::text(move || {
                                        entry.with(|e| e.value_text.clone())
                                    })
                                    .accessible(false)
                                    .ml(Length::Auto)
                                    .flex_shrink_0()
                                    .tabular_nums()
                                    .style_with(|s| s.text_color(color::muted_foreground())),
                                ),
                        )
                        .child(list_meter(entry, false, None))
                        .child(when(
                            move || {
                                entry.with(|e| e.detail.as_ref().is_some_and(|d| !d.is_empty()))
                            },
                            move || {
                                nsh_core::prelude::text(move || {
                                    entry.with(|e| e.detail.clone().unwrap_or_default())
                                })
                                .style_with(|s| {
                                    s.text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(number::leading_xs())))
                                        .text_color(color::subtle_foreground())
                                })
                            },
                        ))
                })
            },
        ))
}

/// A compact list's row: its label, a thin bar taking the rest, its value
/// and its detail, each cell in the list's column.
fn compact_row(
    entry: ReadSignal<UsageMeterListEntry>,
    columns: &ListColumns,
    test_id: Option<String>,
) -> AnyElement {
    let id = untracked(|| entry.with(UsageMeterListEntry::id));
    let gone = (columns.clone(), id.clone());
    cleanup(move || gone.0.remove(&gone.1));
    view()
        .when_some(test_id.as_ref().map(|t| format!("{t}:row:{id}")), |e, t| {
            e.test_id(&t)
        })
        .flex_row()
        .min_h_6()
        .items_center()
        .gap_x_2()
        .child(measured(
            columns,
            0,
            id.clone(),
            nsh_core::prelude::text(move || entry.with(|e| e.label.clone()))
                .min_w_0()
                .truncate()
                .into_element(),
        ))
        .child(view().flex_1().min_w_8().child(list_meter(
            entry,
            true,
            test_id.as_ref().map(|t| format!("{t}:meter:{id}")),
        )))
        .child(measured(
            columns,
            1,
            id.clone(),
            nsh_core::prelude::text(move || entry.with(|e| e.value_text.clone()))
                .accessible(false)
                .text_right()
                .tabular_nums()
                .style_with(|s| s.text_color(color::muted_foreground()))
                .into_element(),
        ))
        .child(measured(
            columns,
            2,
            id,
            nsh_core::prelude::text(move || entry.with(|e| e.detail.clone().unwrap_or_default()))
                .min_w_0()
                .truncate()
                .style_with(|s| s.text_color(color::subtle_foreground()))
                .into_element(),
        ))
        .into_element()
}

/// The props of [`UsageMeterBreakdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageMeterBreakdownProps {
    /// Its value, on its scale.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Its scale's start (default 0).
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Its scale's end (default 100).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// The button's picture, a ring or a bar (default `"ring"`).
    #[prop(default)]
    pub variant: Prop<UsageMeterVariant>,
    /// Its fill (default `"default"`).
    #[prop(default)]
    pub tone: Prop<UsageMeterTone>,
    /// Several in a ring's place; the popover shows them as a list.
    pub rings: Prop<Option<Vec<UsageMeterListEntry>>>,
    /// What is measured: the button's name, and the popover's title.
    pub label: Prop<SharedString>,
    /// Its value, said, and at the title's end: "62k of 200k".
    pub value_text: Prop<Option<SharedString>>,
    /// The popover's title, by default `label`.
    pub title: Prop<Option<SharedString>>,
    /// At the title's end, by default `value_text`.
    pub description: Prop<Option<SharedString>>,
    /// Under its bar: the app's rows of label and value.
    #[prop(default)]
    pub rows: Prop<Vec<UsageMeterRow>>,
    /// Under the rows, a line above them: rows that act, a button or a
    /// switch (the `Action` and `ActionCheckedChange` events).
    #[prop(default)]
    pub actions: Prop<Vec<UsageMeterAction>>,
    /// At its end: a note, or a button of the app's own.
    pub footer: Prop<Option<Slot>>,
    /// Where the popover lines up with the button (default `"end"`).
    #[prop(default = PopoverAlign::End)]
    pub align: Prop<PopoverAlign>,
    /// Which side of the button it opens on (default `"top"`).
    #[prop(default = PopoverSide::Top)]
    pub side: Prop<PopoverSide>,
    /// Open (controlled; `defaultOpen` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The popover's classes, after its own: e.g. its width (agentui's
    /// `contentClassName`).
    pub content_class: Prop<Option<SharedString>>,
    /// The button's picture's classes (port-only: agentui's composer sizes
    /// it with its own classes).
    pub graphic_class: Prop<Option<SharedString>>,
    /// Words after the picture in the button: "31%" (the button is then a
    /// small button named by them after `label`, not an icon button).
    pub value_label: Prop<Option<SharedString>>,
    /// The app's own content follows the picture (agentui's `children`
    /// given, which Rust cannot test for): a small button, not an icon
    /// button, as with `value_label`.
    #[prop(default)]
    pub has_children: Prop<bool>,
    /// Its test id, on its button; its parts are `<testID>:graphic`,
    /// `:meter`, `:rows`, `:actions`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// After the picture in the button, the app's own (agentui's
    /// `children`: its words, a value).
    pub children: Prop<Children>,
}

/// The events of a [`UsageMeterBreakdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageMeterBreakdownEvent {
    /// The popover opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// An action's button was pressed (its `onClick`), by its place.
    #[args(index)]
    Action(f64),
    /// An action's switch was turned (its `onCheckedChange`), by its place.
    #[args(index, checked)]
    ActionCheckedChange(f64, bool),
}

/// agentui's `actionRow` classes: a row to act on, as tall as a menu's.
const ACTION_ROW: &str = "flex min-h-8 w-full flex-row cursor-default items-center gap-2 rounded-md px-2 py-1 text-start text-(length:--text-2sm) leading-(--leading-2sm) outline-none select-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50";

/// agentui's `UsageMeterBreakdown`: a meter that opens its breakdown, a
/// button with the ring or bar (and the app's words after it), and a
/// popover with the meter's title and value on one line, a bar of the
/// whole (in parts, a grey each, where rows give amounts) and the app's
/// rows, actions and footer.
#[component]
pub fn UsageMeterBreakdown(
    props: UsageMeterBreakdownProps,
    cx: Scope<UsageMeterBreakdownEvent>,
) -> impl IntoElement {
    let has_rings = move || props.rings.with(Option::is_some);
    let rings_said = move || -> SharedString {
        let rings = props.rings.get().unwrap_or_default();
        rings
            .iter()
            .take(MAX_RINGS)
            .map(|r| format!("{}: {}", r.label, r.value_text))
            .collect::<Vec<_>>()
            .join(", ")
            .into()
    };
    // Named by what is measured and its value; with words of the app's, by them after the label.
    let name = move || -> SharedString {
        let label = props.label.get();
        match (has_rings(), props.value_label.get()) {
            (true, Some(words)) => format!("{label}: {}, {words}", rings_said()).into(),
            (true, None) => format!("{label}: {}", rings_said()).into(),
            (false, Some(words)) => format!("{label}: {words}").into(),
            (false, None) => {
                format!("{label}: {}", props.value_text.get().unwrap_or_default()).into()
            }
        }
    };
    let id = untracked(|| props.test_id.get()).map(|t| t.to_string());
    let usage = id.clone().unwrap_or_else(|| "usage".into());
    let parts = move || {
        props
            .rows
            .with(|rows| rows.iter().any(|r| r.amount.is_some()))
    };
    let in_composer = use_context::<crate::components::ComposerCx>().is_some();
    let is_bar =
        move || props.rings.with(Option::is_none) && props.variant.get() == UsageMeterVariant::Bar;
    let standalone_bar = move || !in_composer && is_bar();
    let trigger = crate::ui::button::button()
        .variant(ButtonVariant::Ghost)
        .style_when(standalone_bar, |s| s.self_start())
        .size(move || {
            if standalone_bar()
                || props.value_label.with(Option::is_some)
                || props.has_children.get()
            {
                ButtonSize::Sm
            } else {
                ButtonSize::IconSm
            }
        })
        .accessibility_label(move || Some(name()))
        .when_some(id.clone(), |e, t| e.test_id(&t))
        .tabular_nums()
        .child(when(
            move || !(in_composer && is_bar()),
            move || {
                usage_meter_graphic()
                    .value(props.value)
                    .min(props.min)
                    .max(props.max)
                    .variant(props.variant)
                    .tone(props.tone)
                    .rings(props.rings)
                    .test_id(part_id(props.test_id, "graphic").map(SharedString::from))
                    .app_class(props.graphic_class)
            },
        ))
        // In a composer's toolbar, agentui's composer draws the bar smaller:
        // 22 by 4 points on a muted track inside a hairline, a default fill
        // in the muted text's grey.
        .child(when(
            move || in_composer && is_bar(),
            move || {
                view()
                    .accessible(false)
                    .when_some(part_id(props.test_id, "graphic"), |e, id| e.test_id(&id))
                    .relative()
                    .h_1()
                    .w(px(22.0))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .rounded_full()
                    .ring(px(1.0))
                    .style_with(|s| s.bg(color::muted()).ring_color(color::border()))
                    .child(
                        view()
                            .when_some(part_id(props.test_id, "graphic:fill"), |e, id| {
                                e.test_id(&id)
                            })
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .rounded_full()
                            .style_with(move |s| {
                                let tone = props.tone.get();
                                let fill = if tone == UsageMeterTone::Default {
                                    color::muted_foreground()
                                } else {
                                    tone.color()
                                };
                                let share =
                                    share_of(props.value.get(), props.min.get(), props.max.get());
                                s.bg(fill).w(relative(share as f32))
                            }),
                    )
            },
        ))
        .child(when(
            move || props.value_label.with(Option::is_some),
            move || nsh_core::prelude::text(move || props.value_label.get().unwrap_or_default()),
        ))
        .child(props.children);
    let meter_id = id.as_ref().map(|t| format!("{t}:meter"));
    // agentui's PopoverContent placed by the composer's input group: 8 points
    // above it, its end where the send column starts
    // (`inputGroupPopupOffset`, `inputGroupPopupEndOffset`).
    let held: Stored<Option<crate::popup::Popup>> = stored(None);
    let touch = !crate::platform::is_desktop();
    let popup = crate::popup::Popup::held(
        move || props.open.get(),
        untracked(|| props.default_open.get()),
        move |open| {
            // Escape gives the keyboard focus back to the trigger (base-ui's
            // `finalFocus`), so Return or Space opens it again.
            if !open
                && !touch
                && let Some(p) = held.with(|p| *p)
                && !p.closed_outside()
            {
                p.anchor.focus();
            }
            cx.emit(UsageMeterBreakdownEvent::OpenChange(open))
        },
        false,
    );
    held.replace(Some(popup));
    let place = crate::popup::toolbar_place(popup.anchor, 4.0, true, move || popup.is_open());
    let content: std::rc::Rc<dyn Fn() -> AnyElement> = std::rc::Rc::new(move || {
        let meter_id = meter_id.clone();
        let id = id.clone();
        let usage = usage.clone();
        view()
            .flex_col()
            .min_h_0()
            .flex_shrink(1.0)
            .child(
                crate::ui::popover::popover_header()
                    .h_7()
                    .flex_shrink_0()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .child(
                        crate::ui::popover::popover_title()
                            .text(move || {
                                Some(props.title.get().unwrap_or_else(|| props.label.get()))
                            })
                            .style_with(|s| {
                                s.text_size(px(number::text_2xs()))
                                    .line_height(LineHeight::Points(px(number::leading_2xs())))
                                    .text_color(color::subtle_foreground())
                            }),
                    )
                    .child(when(
                        move || {
                            props.description.with(Option::is_some)
                                || props.value_text.with(Option::is_some)
                        },
                        move || {
                            crate::ui::popover::popover_description()
                                .text(move || {
                                    props.description.get().or_else(|| props.value_text.get())
                                })
                                .tabular_nums()
                                .style_with(|s| {
                                    s.text_size(px(number::text_2xs()))
                                        .line_height(LineHeight::Points(px(number::leading_2xs())))
                                })
                        },
                    )),
            )
            .child(
                when(has_rings, move || {
                    usage_meter_list()
                        .meters(move || {
                            props
                                .rings
                                .get()
                                .unwrap_or_default()
                                .into_iter()
                                .take(MAX_RINGS)
                                .collect::<Vec<_>>()
                        })
                        .flex_shrink_0()
                        .px_2()
                        .pt_1()
                        .pb_3()
                })
                .otherwise(move || {
                    let meter_id = meter_id.clone();
                    view()
                        .when_some(meter_id.clone(), |e, t| e.test_id(&t))
                        .flex_shrink_0()
                        .px_2()
                        .pt_1()
                        .pb_3()
                        .accessible(true)
                        .role(AccessibilityRole::Progressbar)
                        .optional_label(move || Some(props.label.get()))
                        .accessibility_value(meter_value(
                            move || props.value.get(),
                            move || props.min.get(),
                            move || props.max.get(),
                            move || props.value_text.get(),
                        ))
                        .child(
                            when(parts, move || {
                                // grid: mark
                                view()
                                    .accessible(false)
                                    .test_id("usage:parts")
                                    .flex_row()
                                    .h_1p5()
                                    .w_full()
                                    .gap(px(1.0))
                                    .overflow_hidden()
                                    .rounded_full()
                                    .style_with(|s| s.bg(color::muted()))
                                    .child(each(
                                        move || {
                                            props.rows.with(|rows| {
                                                rows.iter()
                                                    .enumerate()
                                                    .filter(|(_, r)| {
                                                        r.amount.is_some_and(|a| a != 0.0)
                                                    })
                                                    .map(|(i, r)| {
                                                        (i, r.amount.unwrap_or(0.0).to_bits())
                                                    })
                                                    .collect::<Vec<_>>()
                                            })
                                        },
                                        |it| it.0,
                                        move |part, at| {
                                            view()
                                                .test_id(&format!(
                                                    "usage:part:{}",
                                                    at.get_untracked()
                                                ))
                                                .h_full()
                                                .style_with(move |s| {
                                                    let (i, amount) = part.get();
                                                    let span = props.max.get() - props.min.get();
                                                    let share = if span > 0.0 {
                                                        (f64::from_bits(amount) / span).max(0.0)
                                                    } else {
                                                        0.0
                                                    };
                                                    part_grey(i, s).w(relative(share as f32))
                                                })
                                        },
                                    ))
                            })
                            .otherwise(move || {
                                bar_track(
                                    meter_id.as_ref().map(|t| format!("{t}:graphic")),
                                    move || {
                                        share_of(
                                            props.value.get(),
                                            props.min.get(),
                                            props.max.get(),
                                        )
                                    },
                                    move || props.tone.get(),
                                )
                                .h_1p5()
                                .w_full()
                            }),
                        )
                }),
            )
            .child(when(
                move || props.rows.with(|r| !r.is_empty()),
                move || {
                    scroll()
                        .test_id(&format!("{usage}:rows"))
                        .mx(px(-4.0))
                        .min_h_0()
                        .flex_shrink(1.0)
                        .px_1()
                        .outline_none()
                        .child(each(
                            move || props.rows.get().into_iter().enumerate().collect::<Vec<_>>(),
                            |(i, r): &(usize, UsageMeterRow)| {
                                r.key.clone().unwrap_or_else(|| i.to_string().into())
                            },
                            move |row, _| {
                                let separator =
                                    move || row.with(|r| r.1.separator.unwrap_or(false));
                                view()
                                    .flex_row()
                                    .h_7()
                                    .items_center()
                                    .gap_2()
                                    .px_2()
                                    .style_with(move |s| {
                                        let s = s
                                            .text_size(px(number::text_2sm()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_2sm(),
                                            )))
                                            .text_color(color::muted_foreground());
                                        if separator() {
                                            s.mx(px(-4.0))
                                                .mt_1()
                                                .h_8()
                                                .border_t_1()
                                                .px_3()
                                                .pt_1()
                                                .border_color(color::border())
                                        } else {
                                            s
                                        }
                                    })
                                    .child(
                                        nsh_core::prelude::text(move || {
                                            row.with(|r| r.1.label.clone())
                                        })
                                        .min_w_0()
                                        .flex_1()
                                        .truncate(),
                                    )
                                    .child(
                                        nsh_core::prelude::text(move || {
                                            row.with(|r| r.1.value.clone())
                                        })
                                        .flex_shrink_0()
                                        .text_right()
                                        .tabular_nums()
                                        .style_with(|s| {
                                            s.text_size(px(number::text_xs()))
                                                .line_height(LineHeight::Points(px(
                                                    number::leading_xs(),
                                                )))
                                                .text_color(color::subtle_foreground())
                                        }),
                                    )
                            },
                        ))
                },
            ))
            .child(when(
                move || props.actions.with(|a| !a.is_empty()),
                move || {
                    let usage = id.clone().unwrap_or_else(|| "usage".into());
                    view()
                        .test_id(&format!("{usage}:actions"))
                        .mx(px(-4.0))
                        .mt_1()
                        .flex_shrink_0()
                        .border_t_1()
                        .px_1()
                        .pt_1()
                        .style_with(|s| s.border_color(color::border()))
                        .child(each(
                            move || {
                                props
                                    .actions
                                    .get()
                                    .into_iter()
                                    .enumerate()
                                    .collect::<Vec<_>>()
                            },
                            |(i, a): &(usize, UsageMeterAction)| {
                                a.key.clone().unwrap_or_else(|| i.to_string().into())
                            },
                            move |action, _| action_row(action, cx),
                        ))
                },
            ))
            .child(when(
                move || props.footer.with(Option::is_some),
                move || {
                    // A note in grey; a button in the text's colour.
                    view()
                        .flex_shrink_0()
                        .px_2()
                        .pt_2()
                        .pb_1()
                        .style_with(|s| {
                            s.text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                                .text_color(color::muted_foreground())
                        })
                        .child(props.footer.place(|e| e))
                },
            ))
            .into_element()
    });
    view()
        .child(
            trigger
                .element_ref(&popup.anchor)
                .on_press(move || popup.set_open(!popup.is_open())),
        )
        .child(crate::popup::positioner(
            Some(popup),
            None,
            || {},
            move |o| {
                let content = content.clone();
                let ends = move || place.anchor.get().is_some();
                let o = o
                    .anchor_to(move || match place.anchor.get() {
                        Some(b) => nsh_core::overlay::OverlayAnchor::Bounds(b),
                        None => popup.anchor.node().map_or(
                            nsh_core::overlay::OverlayAnchor::None,
                            nsh_core::overlay::OverlayAnchor::Node,
                        ),
                    })
                    .align(move || {
                        if ends() {
                            return Align::End;
                        }
                        match props.align.get() {
                            PopoverAlign::Start => Align::Start,
                            PopoverAlign::Center => Align::Center,
                            PopoverAlign::End => Align::End,
                        }
                    })
                    .placement(move || {
                        if ends() {
                            return Placement::Top;
                        }
                        match props.side.get() {
                            PopoverSide::Top => Placement::Top,
                            PopoverSide::Bottom => Placement::Bottom,
                            PopoverSide::Left | PopoverSide::InlineStart => Placement::Left,
                            PopoverSide::Right | PopoverSide::InlineEnd => Placement::Right,
                        }
                    });
                o.offset(move || px(place.offset.get())).z_index(50).child(
                    // A column whose rows scroll once it reaches the room it
                    // has (agentui's `max-h-(--available-height)`, the
                    // rows' `min-h-0 overflow-y-auto`).
                    view()
                        .popup_dialog()
                        .flex_col()
                        .overflow_hidden()
                        .z_index(50)
                        .w(px(304.0))
                        .p_1()
                        .max_h(crate::popup::available_height())
                        .max_w(crate::popup::available_width())
                        .style_with(move |s| {
                            s.shadow(crate::theme::shadow::FLOAT.layers())
                                .rounded(px(number::radius_lg()))
                                .bg(color::popover())
                                .text_size(px(number::text_sm()))
                                .line_height(LineHeight::Points(px(number::leading_sm())))
                                .text_color(color::popover_foreground())
                        })
                        .app_class(props.content_class)
                        .child(content()),
                )
            },
        ))
}

/// agentui's `partGreys`: the parts' greys, in order, each a step apart.
fn part_grey(index: usize, s: StyleRefinement) -> StyleRefinement {
    match index % 5 {
        0 => s.bg(color::subtle_foreground().opacity(0.7)),
        1 => s.bg(color::subtle_foreground().opacity(0.4)),
        2 => s.bg(color::muted_foreground()),
        3 => s.bg(color::foreground()),
        _ => s.bg(color::foreground().opacity(0.6)),
    }
}

/// agentui's `UsageMeterActionRow`: a button, or a switch the whole row
/// toggles, its label, its shortcut in grey at its end.
fn action_row(
    action: ReadSignal<(usize, UsageMeterAction)>,
    cx: Scope<UsageMeterBreakdownEvent>,
) -> AnyElement {
    let index = move || action.with(|a| a.0) as f64;
    let label = move || action.with(|a| a.1.label.clone());
    let shortcut = move || action.with(|a| a.1.shortcut.clone().filter(|s| !s.is_empty()));
    let disabled = move || action.with(|a| a.1.disabled.unwrap_or(false));
    let words = move || {
        view()
            .flex_row()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .child(nsh_core::prelude::text(label).min_w_0().flex_1().truncate())
            .child(when(
                move || shortcut().is_some(),
                move || {
                    nsh_core::prelude::text(move || shortcut().unwrap_or_default())
                        .flex_shrink_0()
                        .style_with(|s| {
                            s.text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                                .text_color(color::subtle_foreground())
                        })
                },
            ))
    };
    when(
        move || action.with(|a| a.1.checked.is_some()),
        move || {
            nsh_base::switch()
                .checked(move || action.with(|a| a.1.checked.unwrap_or(false)))
                .disabled(disabled)
                .on_change(move |v: &bool| cx.emit(UsageMeterBreakdownEvent::ActionCheckedChange(index(), *v)))
                .app_class(Some(SharedString::from(format!("{ACTION_ROW} flex-row-reverse"))))
                .track_class(Some(SharedString::from(
                    "relative inline-flex shrink-0 items-center rounded-full border border-transparent transition-all outline-none checked:bg-primary bg-muted inset-ring inset-ring-border disabled:opacity-50 h-[14px] w-6",
                )))
                .thumb_class(Some(SharedString::from(
                    "pointer-events-none block rounded-full checked:bg-background ring-0 transition-transform dark:checked:bg-primary-foreground bg-muted-foreground size-3 checked:translate-x-[10px] translate-x-0",
                )))
                .child(words())
        },
    )
    .otherwise(move || {
        nsh_base::button()
            .disabled(disabled)
            .accessibility_label(move || {
                Some(match shortcut() {
                    Some(s) => format!("{} {s}", label()).into(),
                    None => label(),
                })
            })
            .on_press(move || cx.emit(UsageMeterBreakdownEvent::Action(index())))
            .app_class(Some(SharedString::from(ACTION_ROW)))
            .child(words())
    })
    .into_element()
}
