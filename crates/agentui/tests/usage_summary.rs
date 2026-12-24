//! UsageSummary and UsageSummaryRows from Rust, headless: displays totals per unit
//! with completeness words, discloses breakdown rows & missing-price items, and shows
//! empty state when no totals are present.

use agentui::components::{self, UsageAmount, UsageCompleteness, UsageSummaryRow};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(560.0), px(520.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Usage() -> impl IntoElement {
    let open = signal(false);
    view()
        .p_4()
        .gap_4()
        .child(
            components::usage_summary()
                .totals(vec![
                    UsageAmount {
                        value: Some("$1.16".into()),
                        unit: "USD".into(),
                        completeness: Some(UsageCompleteness::Estimated),
                    },
                    UsageAmount {
                        value: Some("320 credits".into()),
                        unit: "credits".into(),
                        completeness: Some(UsageCompleteness::Complete),
                    },
                ])
                .missing(vec!["Web search".into()])
                .open(move || Some(open.get()))
                .on_open_change(move |v: &bool| open.set(*v))
                .child(components::usage_summary_rows().rows(vec![
                    UsageSummaryRow {
                        key: Some("tokens".into()),
                        label: "Input tokens".into(),
                        value: Some("$0.80".into()),
                        unit: "USD".into(),
                        completeness: Some(UsageCompleteness::Complete),
                        source: Some("acme-api".into()),
                        reason: None,
                    },
                    UsageSummaryRow {
                        key: Some("cache".into()),
                        label: "Cache reads".into(),
                        value: None,
                        unit: "USD".into(),
                        completeness: Some(UsageCompleteness::Unknown),
                        source: None,
                        reason: Some("Provider omitted cache usage".into()),
                    },
                ])),
        )
        .child(components::usage_summary().totals(vec![]))
        .child(text(move || {
            SharedString::from(format!("Open: {}", open.get()))
        }))
}

#[test]
fn usage_summary_shows_totals_discloses_rows_and_handles_empty() {
    let mut app = start::<Usage>();
    app.wait_for("text:Usage").unwrap();
    app.wait_for("text:≈ $1.16 Estimated").unwrap();
    app.wait_for("text:320 credits").unwrap();
    app.wait_for("text:No usage yet").unwrap();
    app.wait_for("Open: false").unwrap();
    assert!(!app.screen().texts().contains(&"Input tokens"));

    // Pressing the summary trigger discloses breakdown rows and missing-price items.
    app.press("text:≈ $1.16 Estimated").unwrap();
    app.wait_for("Open: true").unwrap();
    app.wait_for("text:Input tokens").unwrap();
    app.wait_for("text:Cache reads").unwrap();
    app.wait_for("text:Unknown").unwrap();
    app.wait_for("text:No price for Web search").unwrap();

    // Closing collapses the breakdown again.
    app.press("text:≈ $1.16 Estimated").unwrap();
    app.wait_for("Open: false").unwrap();
}

#[component]
fn LabelledUsage() -> impl IntoElement {
    view().p_4().child(
        components::usage_summary()
            .default_open(true)
            .labels(components::UsageSummaryLabels {
                unknown: "Not known".into(),
                partial: "Some part".into(),
                estimated: "Guess".into(),
                ..Default::default()
            })
            .totals(vec![UsageAmount {
                value: Some("$1.00".into()),
                unit: "USD".into(),
                completeness: Some(UsageCompleteness::Estimated),
            }])
            .child(
                components::usage_summary_rows()
                    .labels(components::PartialUsageSummaryLabels {
                        estimated: Some("About right".into()),
                        about: Some(agentui::func::Func(std::rc::Rc::new(
                            |label: SharedString| SharedString::from(format!("Why {label}")),
                        ))),
                        ..Default::default()
                    })
                    .rows(vec![
                        UsageSummaryRow {
                            key: Some("input".into()),
                            label: "Input tokens".into(),
                            value: Some("$0.10".into()),
                            unit: "USD".into(),
                            completeness: Some(UsageCompleteness::Estimated),
                            source: None,
                            reason: None,
                        },
                        UsageSummaryRow {
                            key: Some("output".into()),
                            label: "Output tokens".into(),
                            value: Some("$0.20".into()),
                            unit: "USD".into(),
                            completeness: Some(UsageCompleteness::Partial),
                            source: None,
                            reason: None,
                        },
                        UsageSummaryRow {
                            key: Some("cache".into()),
                            label: "Cache reads".into(),
                            value: None,
                            unit: "USD".into(),
                            completeness: Some(UsageCompleteness::Unknown),
                            source: None,
                            reason: Some("Provider omitted cache usage".into()),
                        },
                    ]),
            ),
    )
}

#[test]
fn mounted_rows_show_their_own_labels_and_inherit_the_summary_s_others() {
    let mut app = start::<LabelledUsage>();
    app.wait_for("text:Input tokens").unwrap();
    let screen = app.screen();
    // The summary's own trigger keeps its own word for an estimate.
    assert_eq!(screen.count("text:≈ $1.00 Guess").unwrap(), 1);
    // The rows' `estimated` is set over the summary's.
    assert_eq!(screen.count("text:≈ $0.10 About right").unwrap(), 1);
    assert_eq!(screen.count("text:≈ $0.10 Guess").unwrap(), 0);
    // The words the rows leave out are the summary's, not the defaults.
    assert_eq!(screen.count("text:$0.20 Some part").unwrap(), 1);
    assert_eq!(screen.count("text:$0.20 Partial").unwrap(), 0);
    assert_eq!(screen.count("text:Not known").unwrap(), 1);
    assert_eq!(screen.count("text:Unknown").unwrap(), 0);
    // The rows' `about` names the button that explains a row.
    assert_eq!(screen.count("role:button[Why Cache reads]").unwrap(), 1);
    assert_eq!(screen.count("role:button[About Cache reads]").unwrap(), 0);
}

#[test]
fn rows_labels_set_over_the_summary_ones_keep_the_rest() {
    let summary = components::UsageSummaryLabels {
        unknown: "Not known".into(),
        ..Default::default()
    };
    let rows = summary.merged(&components::PartialUsageSummaryLabels {
        estimated: Some("About".into()),
        ..Default::default()
    });
    assert_eq!(rows.unknown, "Not known");
    assert_eq!(rows.estimated, "About");
    assert_eq!(rows.title, "Usage");
}
