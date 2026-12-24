//! agentui's usage meters from Rust, headless: the
//! breakdown is not registered for TSX yet (agentui's places it by the
//! composer's input group, which is still the TSX library's), so its
//! behaviour is checked here.

use agentui::components::{
    UsageMeterAction, UsageMeterBreakdownEvent, UsageMeterListEntry, UsageMeterRow, UsageMeterTone,
    usage_meter, usage_meter_breakdown,
};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

fn row(label: &str, value: &str, amount: Option<f64>) -> UsageMeterRow {
    UsageMeterRow {
        label: label.to_owned().into(),
        value: value.to_owned().into(),
        amount,
        ..Default::default()
    }
}

#[component]
fn Tracks() -> impl IntoElement {
    use agentui::components::{
        UsageMeterListVariant, UsageMeterVariant, usage_meter_graphic, usage_meter_list,
    };
    view()
        .w(px(320.0))
        .child(text("Reference").text_color(agentui::theme::color::foreground))
        .child(usage_meter_list().meters(vec![UsageMeterListEntry {
            label: "Month".into(),
            value: 25.0,
            value_text: "25%".into(),
            ..Default::default()
        }]))
        .child(
            usage_meter_graphic()
                .test_id(Some("inline".into()))
                .variant(UsageMeterVariant::Bar),
        )
        .child(
            usage_meter_list()
                .test_id(Some("limits".into()))
                .variant(UsageMeterListVariant::Compact)
                .meters(vec![UsageMeterListEntry {
                    label: "Week".into(),
                    value: 50.0,
                    value_text: "50%".into(),
                    ..Default::default()
                }]),
        )
}

#[test]
fn both_list_layouts_use_the_theme_foreground_in_dark_mode() {
    let root = Root::of::<Tracks>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Dark;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:Week").unwrap();
    let screen = app.screen();
    let ink = |label: &str| screen.span_style(label).unwrap().color;
    assert_eq!(ink("text:Week"), ink("text:Reference"));
    assert_eq!(ink("text:Month"), ink("text:Reference"));
}

#[test]
fn compact_tracks_span_the_column_and_inline_tracks_keep_their_size() {
    let mut app = start::<Tracks>();
    app.wait_for("id:limits:meter:Week:graphic:fill").unwrap();
    app.settle();
    let screen = app.screen();
    let size = |id: &str| screen.layout(id).unwrap().unwrap().bounds.size;
    assert_eq!(size("id:inline"), Size::new(px(48.0), px(6.0)));
    let width = size("id:limits:meter:Week").width;
    assert!(width > px(48.0));
    assert_eq!(
        size("id:limits:meter:Week:graphic"),
        Size::new(width, px(4.0))
    );
    let fill = size("id:limits:meter:Week:graphic:fill");
    assert!((fill.width.0 * 2.0 - width.0).abs() <= 1.0);
}

#[component]
fn Breakdowns() -> impl IntoElement {
    let pressed = signal(0u32);
    let automatic = signal(true);
    view()
        .p_4()
        .gap_4()
        .child(
            usage_meter()
                .test_id(Some("rings".into()))
                .label("Plan limits")
                .rings(Some(vec![
                    UsageMeterListEntry {
                        label: "Week".into(),
                        value: 41.0,
                        value_text: "41%".into(),
                        ..Default::default()
                    },
                    UsageMeterListEntry {
                        label: "5 hours".into(),
                        value: 78.0,
                        value_text: "78%".into(),
                        tone: Some(UsageMeterTone::Warning),
                        ..Default::default()
                    },
                    UsageMeterListEntry {
                        label: "Ignored".into(),
                        value: 99.0,
                        value_text: "99%".into(),
                        ..Default::default()
                    },
                ])),
        )
        .child(
            usage_meter_breakdown()
                .test_id(Some("tokens".into()))
                .label("Tokens")
                .value(62_000.0)
                .max(200_000.0)
                .value_text(Some("62k of 200k".into()))
                .rows(vec![
                    row("Instructions", "3.1k", Some(3_100.0)),
                    row("Messages", "41.2k", Some(41_200.0)),
                    row("Free", "138k", None),
                ])
                .actions(move || {
                    vec![
                        UsageMeterAction {
                            label: "Compact older messages".into(),
                            shortcut: Some("/compact".into()),
                            ..Default::default()
                        },
                        UsageMeterAction {
                            label: "Compact automatically".into(),
                            checked: Some(automatic.get()),
                            ..Default::default()
                        },
                    ]
                })
                .on_action(move |_: &f64| pressed.update(|n| *n += 1))
                .on_action_checked_change(move |e: &UsageMeterBreakdownEvent| {
                    if let UsageMeterBreakdownEvent::ActionCheckedChange(_, on) = e {
                        automatic.set(*on)
                    }
                }),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Actions: {}", pressed.get()))
        }))
}

#[component]
fn InlineBar() -> impl IntoElement {
    view().test_id("column").flex_col().w(px(500.0)).child(
        usage_meter_breakdown()
            .test_id(Some("quota".into()))
            .label("Plain quota")
            .value(82.0)
            .variant(agentui::components::UsageMeterVariant::Bar),
    )
}

#[test]
fn inline_bar_fits_inside_its_trigger() {
    let mut app = start::<InlineBar>();
    app.wait_for("id:quota:graphic").unwrap();
    app.settle();
    let screen = app.screen();
    let button = screen.layout("id:quota").unwrap().unwrap().bounds;
    let track = screen.layout("id:quota:graphic").unwrap().unwrap().bounds;
    let column = screen.layout("id:column").unwrap().unwrap().bounds;
    assert_eq!(column.size.width, px(500.0));
    assert_eq!(button.origin.x, column.origin.x);
    assert!(button.size.width < px(100.0));
    assert_eq!(track.size, Size::new(px(48.0), px(6.0)));
    assert!(track.origin.x.0 >= button.origin.x.0);
    assert!(track.origin.x.0 + track.size.width.0 <= button.origin.x.0 + button.size.width.0);
}

#[test]
fn rings_are_a_group_of_two_meters() {
    let mut app = start::<Breakdowns>();
    app.wait_for("id:rings").unwrap();
    let screen = app.screen();
    assert_eq!(
        screen
            .layout("id:rings:graphic")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        16.0
    );
    assert!(screen.matches("label:Week").unwrap());
    assert!(screen.matches("label:5 hours").unwrap());
    assert!(!screen.matches("label:Ignored").unwrap());
}

#[test]
fn a_breakdown_opens_its_parts_rows_and_actions() {
    let mut app = start::<Breakdowns>();
    app.wait_for("label:Tokens: 62k of 200k").unwrap();
    app.press("id:tokens").unwrap();
    app.wait_for("Instructions").unwrap();
    app.wait_for("138k").unwrap();
    // Two rows give amounts: two parts of the bar, each its share of the scale.
    let screen = app.screen();
    let whole = screen
        .layout("id:usage:parts")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let first = screen
        .layout("id:usage:part:0")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let second = screen
        .layout("id:usage:part:1")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    assert!((first / whole - 3_100.0 / 200_000.0).abs() < 0.01);
    assert!((second / whole - 41_200.0 / 200_000.0).abs() < 0.01);
    // A button row acts; a switch row toggles from its words.
    app.press("label:Compact older messages /compact").unwrap();
    app.wait_for("Actions: 1").unwrap();
    app.press("text:Compact automatically").unwrap();
    app.wait_until("switched off", std::time::Duration::from_secs(1), |s| {
        s.accessibility_state("role:switch")
            .is_ok_and(|a| a.checked == Some(nsh_core::Checked::False))
    })
    .unwrap();
}
