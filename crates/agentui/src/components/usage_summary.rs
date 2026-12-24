//! UsageSummary and UsageSummaryRows: agentui's
//! `src/components/usage-summary.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): its gaps are one-off (a
//! `ReactNode` amount, `React.Children` counted, a labels const and a
//! context of them). An amount, a label, a source, a reason and what has no
//! price are text (`SharedString`); whether there are details is the
//! caller's `children` or `missing`.
// tsx2rs-override: src/components/usage-summary.tsx#UsageSummary
// source-sha256: 802a166f38f5666d8468131db42e364af9bf5ec642b26c552f86e2b51e5fcc5a
// source-rev: 00d0a93
// tsx2rs-override: src/components/usage-summary.tsx#UsageSummaryRows
// source-sha256: d8cfde5d79ac468e6ed51023e361948529f93d90d7d656cfdc2cc038ec7c53ab
// source-rev: 00d0a93
// tsx2rs-override: src/components/usage-summary.tsx#Amount
// source-sha256: 4e76d19a21c822251d6d6df95411ccf57113128309a8f63d06d615597bad062e
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{LineHeight, element::Idiom, prelude::*};

use crate::func::Func;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `UsageCompleteness`: how far an amount is to be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum UsageCompleteness {
    /// Known in full.
    #[default]
    Complete,
    /// Part of it known.
    Partial,
    /// Estimated.
    Estimated,
    /// Not known.
    Unknown,
    /// With no price to put on it.
    Unpriced,
    /// Known but not yet matched with the bill.
    Unreconciled,
}

/// agentui's `UsageAmount`: an amount of one unit ("$1.16", "320 credits").
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UsageAmount {
    /// As shown, the app's formatting; none when it is not known.
    pub value: Option<SharedString>,
    /// What it is counted in: amounts of different units are never added.
    #[prop(default)]
    pub unit: SharedString,
    /// How far it is to be trusted.
    pub completeness: Option<UsageCompleteness>,
}

/// agentui's `UsageSummaryRow`: a line of the breakdown.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct UsageSummaryRow {
    /// The app's key; by default its place.
    pub key: Option<SharedString>,
    /// What was used.
    #[prop(default)]
    pub label: SharedString,
    /// Its amount, the app's formatting; none when it is not known.
    pub value: Option<SharedString>,
    /// What it is counted in.
    #[prop(default)]
    pub unit: SharedString,
    /// How far it is to be trusted.
    pub completeness: Option<UsageCompleteness>,
    /// Where the amount comes from.
    pub source: Option<SharedString>,
    /// Why it is not complete.
    pub reason: Option<SharedString>,
}

impl UsageSummaryRow {
    fn amount(&self) -> UsageAmount {
        UsageAmount {
            value: self.value.clone(),
            unit: self.unit.clone(),
            completeness: self.completeness,
        }
    }
}

/// agentui's `UsageSummaryLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct UsageSummaryLabels {
    /// The summary's name, before its amounts.
    #[prop(default = UsageSummaryLabels::default().title)]
    pub title: SharedString,
    /// While the run goes on, before its amounts.
    #[prop(default = UsageSummaryLabels::default().running)]
    pub running: SharedString,
    /// An amount that is not known.
    #[prop(default = UsageSummaryLabels::default().unknown)]
    pub unknown: SharedString,
    /// After a partial amount.
    #[prop(default = UsageSummaryLabels::default().partial)]
    pub partial: SharedString,
    /// After an estimated amount.
    #[prop(default = UsageSummaryLabels::default().estimated)]
    pub estimated: SharedString,
    /// After an amount with no price.
    #[prop(default = UsageSummaryLabels::default().unpriced)]
    pub unpriced: SharedString,
    /// After an amount not yet reconciled.
    #[prop(default = UsageSummaryLabels::default().unreconciled)]
    pub unreconciled: SharedString,
    /// The button that explains a row: "About Input tokens".
    #[prop(default = UsageSummaryLabels::default().about)]
    pub about: Func<dyn Fn(SharedString) -> SharedString>,
    /// Over what is used but has no price.
    #[prop(default = UsageSummaryLabels::default().missing)]
    pub missing: SharedString,
    /// No amounts at all.
    #[prop(default = UsageSummaryLabels::default().none)]
    pub none: SharedString,
}

impl Default for UsageSummaryLabels {
    fn default() -> Self {
        Self {
            title: "Usage".into(),
            running: "So far".into(),
            unknown: "Unknown".into(),
            partial: "Partial".into(),
            estimated: "Estimated".into(),
            unpriced: "No price".into(),
            unreconciled: "Not reconciled".into(),
            about: Func(Rc::new(|label: SharedString| {
                SharedString::from(format!("About {label}"))
            })),
            missing: "No price for".into(),
            none: "No usage yet".into(),
        }
    }
}

/// agentui's `Partial<UsageSummaryLabels>`: the words a UsageSummaryRows sets
/// over its UsageSummary's (the rest stay the summary's).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PartialUsageSummaryLabels {
    /// Its `title`, or the one around it.
    #[prop(default)]
    pub title: Option<SharedString>,
    /// Its `running`, or the one around it.
    #[prop(default)]
    pub running: Option<SharedString>,
    /// Its `unknown`, or the one around it.
    #[prop(default)]
    pub unknown: Option<SharedString>,
    /// Its `partial`, or the one around it.
    #[prop(default)]
    pub partial: Option<SharedString>,
    /// Its `estimated`, or the one around it.
    #[prop(default)]
    pub estimated: Option<SharedString>,
    /// Its `unpriced`, or the one around it.
    #[prop(default)]
    pub unpriced: Option<SharedString>,
    /// Its `unreconciled`, or the one around it.
    #[prop(default)]
    pub unreconciled: Option<SharedString>,
    /// Its `about`, or the one around it.
    #[prop(default)]
    pub about: Option<Func<dyn Fn(SharedString) -> SharedString>>,
    /// Its `missing`, or the one around it.
    #[prop(default)]
    pub missing: Option<SharedString>,
    /// Its `none`, or the one around it.
    #[prop(default)]
    pub none: Option<SharedString>,
}

impl UsageSummaryLabels {
    /// These labels with `own`'s set over them (JS's `{ ...inherited, ...own }`).
    pub fn merged(mut self, own: &PartialUsageSummaryLabels) -> Self {
        if let Some(v) = &own.title {
            self.title = v.clone();
        }
        if let Some(v) = &own.running {
            self.running = v.clone();
        }
        if let Some(v) = &own.unknown {
            self.unknown = v.clone();
        }
        if let Some(v) = &own.partial {
            self.partial = v.clone();
        }
        if let Some(v) = &own.estimated {
            self.estimated = v.clone();
        }
        if let Some(v) = &own.unpriced {
            self.unpriced = v.clone();
        }
        if let Some(v) = &own.unreconciled {
            self.unreconciled = v.clone();
        }
        if let Some(v) = &own.about {
            self.about = v.clone();
        }
        if let Some(v) = &own.missing {
            self.missing = v.clone();
        }
        if let Some(v) = &own.none {
            self.none = v.clone();
        }
        self
    }
}

/// The labels a UsageSummary gives the rows in it.
#[derive(Clone, Copy)]
struct UsageSummaryContext(Memo<UsageSummaryLabels>);

/// The words after an amount for how far it is to be trusted; none if whole.
fn completeness_of(amount: &UsageAmount, labels: &UsageSummaryLabels) -> Option<SharedString> {
    amount.value.as_ref()?;
    match amount.completeness? {
        UsageCompleteness::Partial => Some(labels.partial.clone()),
        UsageCompleteness::Estimated => Some(labels.estimated.clone()),
        UsageCompleteness::Unpriced => Some(labels.unpriced.clone()),
        UsageCompleteness::Unreconciled => Some(labels.unreconciled.clone()),
        _ => None,
    }
}

/// An amount as words, as a screen reader is told it: "≈ $1.16 Estimated".
fn spoken(amount: &UsageAmount, labels: &UsageSummaryLabels) -> String {
    match &amount.value {
        None => labels.unknown.to_string(),
        Some(value) => {
            let approx = if amount.completeness == Some(UsageCompleteness::Estimated) {
                "≈ "
            } else {
                ""
            };
            match completeness_of(amount, labels) {
                Some(said) => format!("{approx}{value} {said}"),
                None => format!("{approx}{value}"),
            }
        }
    }
}

/// agentui's `Amount`: the amount and how far it is to be trusted, in words,
/// not a colour ("≈ $1.16 Estimated"; one not known "Unknown", never 0).
fn amount_text(
    amount: impl Fn() -> UsageAmount + Copy + 'static,
    labels: impl Fn() -> UsageSummaryLabels + Copy + 'static,
) -> AnyElement {
    let known = move || amount().value.is_some();
    dynamic(move || {
        let a = amount();
        let l = labels();
        let said = completeness_of(&a, &l);
        let shown = match &a.value {
            Some(value) => {
                let approx = if a.completeness == Some(UsageCompleteness::Estimated) {
                    "≈ "
                } else {
                    ""
                };
                text(SharedString::from(format!("{approx}{value}")))
                    .tabular_nums()
                    .style_with(|s| s.text_color(color::foreground()))
            }
            None => text(l.unknown.clone()).style_with(|s| s.text_color(color::muted_foreground())),
        };
        let mut t = text("").child(shown);
        if let Some(said) = said {
            // The muted grey, not the subtle: on a hovered row's tint too.
            t = t.child(text(" ")).child(text(said).style_with(|s| {
                s.text_size(px(number::text_xs()))
                    .text_color(color::muted_foreground())
            }));
        }
        let _ = known;
        t
    })
}

fn phone() -> bool {
    matches!(idiom(), Idiom::Phone)
}

/// The props of [`UsageSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageSummaryProps {
    /// Its totals, one a unit, in the app's order.
    #[prop(default = vec![])]
    pub totals: Prop<Vec<UsageAmount>>,
    /// The run goes on: its totals are so far.
    #[prop(default)]
    pub running: Prop<bool>,
    /// What was used and has no price, by name.
    #[prop(default = vec![])]
    pub missing: Prop<Vec<SharedString>>,
    /// Open (controlled; `default_open` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<UsageSummaryLabels>,
    /// Its breakdown (`UsageSummaryRows`), shown open.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`UsageSummary`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageSummaryEvent {
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `UsageSummary`: what a run used and what it cost, by unit,
/// never added across units: a button of its totals, each saying how far
/// it is to be trusted, that opens its breakdown and what has no price.
#[component]
pub fn UsageSummary(props: UsageSummaryProps, cx: Scope<UsageSummaryEvent>) -> impl IntoElement {
    let labels = computed(move || props.labels.get());
    provide_context(UsageSummaryContext(labels));
    let state = signal(untracked(|| props.default_open.get()));
    let open = move || props.open.get().unwrap_or_else(|| state.get());
    let details =
        move || props.children.with(|c| !c.is_empty()) || props.missing.with(|m| !m.is_empty());
    let name = move || {
        let l = labels.get();
        let head = if props.running.get() {
            l.running.clone()
        } else {
            l.title.clone()
        };
        let totals = props.totals.with(|t| {
            if t.is_empty() {
                l.none.to_string()
            } else {
                t.iter()
                    .map(|a| spoken(a, &l))
                    .collect::<Vec<_>>()
                    .join(" · ")
            }
        });
        SharedString::from(format!("{head} · {totals}"))
    };
    let totals = view()
        .flex_row()
        .flex_wrap()
        .min_w_0()
        .flex_1()
        .items_baseline()
        .gap_x_3()
        .gap_y_0p5()
        .child(when(
            move || props.totals.with(Vec::is_empty),
            move || {
                text(move || labels.get().none)
                    .style_with(|s| s.text_color(color::muted_foreground()))
            },
        ))
        .child(each(
            move || props.totals.get(),
            |a: &UsageAmount| a.unit.clone(),
            move |a, _| amount_text(move || a.get(), move || labels.get()),
        ));
    let trigger = nsh_base::button()
        .accessibility_label(name)
        .expanded(move || details().then(open))
        .disabled(move || !details())
        .on_press(move || {
            let next = !open();
            state.set(next);
            cx.emit(UsageSummaryEvent::OpenChange(next));
        })
        // A row of the page's text; its chevron says it opens.
        .flex_row()
        .min_w_0()
        .items_center()
        .gap_x_3()
        .gap_y_1()
        .mx(px(-8.0))
        .px_2()
        .rounded(px(number::radius_md()))
        .style_with(|s| s.min_h(px(if phone() { 44.0 } else { 32.0 })))
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .disabled_style(|s| s.style_with(|s| s.bg(Hsla::transparent_black())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(
            text(move || {
                let l = labels.get();
                if props.running.get() {
                    l.running
                } else {
                    l.title
                }
            })
            .flex_shrink_0()
            .style_with(|s| s.text_color(color::muted_foreground())),
        )
        .child(totals)
        .child(when(details, move || {
            glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2")
                .size_4()
                .flex_shrink_0()
                .style_with(move |s| {
                    let s = s
                        .transition_transform()
                        .duration(crate::theme::motion::FADE);
                    if open() { s.rotate(deg(180.0)) } else { s }
                })
        }));
    view()
        .flex_col()
        .min_w_0()
        .style_with(|s| {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        })
        .child(trigger)
        .child(when(
            move || details() && open(),
            move || {
                view()
                    .flex_col()
                    .gap_2()
                    .pt_1()
                    .child(props.children)
                    .child(when(
                        move || props.missing.with(|m| !m.is_empty()),
                        move || {
                            let names = move || {
                                props.missing.with(|m| {
                                    m.iter()
                                        .enumerate()
                                        .flat_map(|(i, n)| {
                                            let comma = (i > 0).then(|| text(", ").into_element());
                                            comma.into_iter().chain(std::iter::once(
                                                text(n.clone())
                                                    .style_with(|s| {
                                                        s.text_color(color::muted_foreground())
                                                    })
                                                    .into_element(),
                                            ))
                                        })
                                        .collect::<Vec<_>>()
                                })
                            };
                            dynamic(move || {
                                text("")
                                    .style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_xs(),
                                            )))
                                            .text_color(color::subtle_foreground())
                                    })
                                    .child(text(move || format!("{} ", labels.get().missing)))
                                    .children(names())
                            })
                        },
                    ))
            },
        ))
}

/// The props of [`UsageSummaryRows`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UsageSummaryRowsProps {
    /// Its rows.
    #[prop(default = vec![])]
    pub rows: Prop<Vec<UsageSummaryRow>>,
    /// Accessible provenance names resolved by the caller in row order.
    #[prop(default)]
    pub about_labels: Prop<Vec<SharedString>>,
    /// Its words, each set one over the UsageSummary's around it.
    #[prop(default)]
    pub labels: Prop<PartialUsageSummaryLabels>,
}

/// agentui's `UsageSummaryRows`: a row a line, its label, its amount and how
/// far it is to be trusted, and, given its `source` or `reason`, a button
/// that explains it (a popover, by touch too).
#[component]
pub fn UsageSummaryRows(props: UsageSummaryRowsProps) -> impl IntoElement {
    let inherited = use_context::<UsageSummaryContext>();
    let labels = computed(move || {
        inherited
            .map(|c| c.0.get())
            .unwrap_or_default()
            .merged(&props.labels.get())
    });
    view().flex_col().min_w_0().child(each(
        move || props.rows.get().into_iter().enumerate().collect::<Vec<_>>(),
        |(i, row): &(usize, UsageSummaryRow)| {
            row.key
                .clone()
                .unwrap_or_else(|| SharedString::from(i.to_string()))
        },
        move |row, _| {
            let r = move || row.with(|(_, r)| r.clone());
            let explained = move || row.with(|(_, r)| r.source.is_some() || r.reason.is_some());
            let about = move || {
                row.with(|(index, item)| {
                    props.about_labels.with(|names| names.get(*index).cloned())
                        .unwrap_or_else(|| (labels.get().about)(item.label.clone()))
                })
            };
            view()
                .flex_row()
                .min_h_7()
                .min_w_0()
                .items_center()
                .gap_3()
                .style_with(|s| {
                    s.text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                })
                .child(
                    // The label's side takes the room, the amount at the end (agentui's `ms-auto`).
                    view()
                        .flex_row()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .child(
                            text(move || r().label)
                                .min_w_0()
                                .style_with(|s| s.text_color(color::subtle_foreground())),
                        )
                        .child(when(explained, move || {
                            crate::ui::popover::popover()
                                .class(Some(SharedString::from(
                                    "flex w-64 flex-col gap-1 text-(length:--text-2sm) leading-(--leading-2sm)",
                                )))
                                .trigger(
                                    crate::ui::button::button()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconXs)
                                        .accessibility_label(move || Some(about()))
                                        .style_with(|s| s.text_color(color::subtle_foreground()))
                                        .hover(|s| {
                                            s.style_with(|s| s.text_color(color::foreground()))
                                        })
                                        .child(glyph_stroked(
                                            || IconName::InformationCircle,
                                            None,
                                            "2",
                                        )),
                                )
                                .child(
                                    view()
                                        .optional_label(move || Some(about()))
                                        .flex_col()
                                        .gap_1()
                                        .child(when(
                                            move || r().source.is_some(),
                                            move || {
                                                text(move || r().source.unwrap_or_default())
                                                    .style_with(|s| {
                                                        s.text_color(color::foreground())
                                                    })
                                            },
                                        ))
                                        .child(when(
                                            move || r().reason.is_some(),
                                            move || {
                                                text(move || r().reason.unwrap_or_default())
                                                    .style_with(|s| {
                                                        s.text_color(color::muted_foreground())
                                                    })
                                            },
                                        )),
                                )
                        })),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .child(amount_text(move || r().amount(), move || labels.get())),
                )
        },
    ))
}
