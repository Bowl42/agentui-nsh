//! agentui's fields from Rust, headless: a Label names and activates the
//! control with its `htmlFor` (crate::label), a RadioGroup keeps the value
//! its items read, and an Input's ref has React Native TextInput's methods.

use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;
use nsh_core::{ApproxTextEngine, AttributedText, TextEngine, TextLayout, TextLine};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn June() -> impl IntoElement {
    ui::calendar().default_value(nsh_base::Date::Single(chrono::NaiveDate::from_ymd_opt(
        2026, 6, 12,
    )))
}

#[test]
fn calendar_days_expose_a_spoken_date() {
    let mut app = start::<June>();
    app.wait_for("label:Friday, 12 June 2026, selected")
        .unwrap();
}

#[component]
fn CustomJune() -> impl IntoElement {
    ui::calendar()
        .default_value(nsh_base::Date::Single(chrono::NaiveDate::from_ymd_opt(
            2026, 6, 12,
        )))
        .caption_layout(Some("dropdown".into()))
        .show_outside_days(false)
        .show_week_number(true)
        .render_day(|day: &nsh_base::CalendarEntry| text(format!("Day {}", day.value)))
}

#[test]
fn calendar_custom_days_omit_adjacent_months_and_keep_week_numbers() {
    let mut app = start::<CustomJune>();
    app.wait_for("text:Jun").unwrap();
    app.wait_for("text:Day 12").unwrap();
    app.wait_for("text:23").unwrap();
    assert_eq!(app.screen().count("text:Day 31").unwrap(), 0);
    let outside = app.screen().layout("role:button[2026-05-31]").unwrap();
    assert!(outside.is_none_or(|day| day.hidden));
}

#[component]
fn ScaledSwitch() -> impl IntoElement {
    view().items_start().child(ui::switch().test_id("track"))
}

#[test]
fn the_switch_scales_with_reading_size() {
    let root = Root::of::<ScaledSwitch>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.font_scale = 1.5;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:track").unwrap();
    let track = app.screen().layout("id:track").unwrap().unwrap();
    assert_eq!(track.bounds.size.width, px(48.0));
    assert!((track.bounds.size.height.0 - 26.4).abs() < 1.0);
}

#[component]
fn AlertInk() -> impl IntoElement {
    let ink = agentui::ink::current().unwrap();
    text(move || format!("Icon: {:?}", ink.get()))
}

#[component]
fn Tones() -> impl IntoElement {
    view()
        .child(
            ui::alert()
                .variant(ui::AlertVariant::Success)
                .child(alert_ink()),
        )
        .child(
            ui::alert()
                .variant(ui::AlertVariant::Info)
                .child(alert_ink()),
        )
        .child(
            ui::alert()
                .variant(ui::AlertVariant::Warning)
                .child(alert_ink()),
        )
}

#[test]
fn alert_supplies_its_status_to_the_leading_icon() {
    let mut app = start::<Tones>();
    for tone in ["Success", "Info", "Warning"] {
        app.wait_for(&format!("Icon: {tone}")).unwrap();
    }
}

#[component]
fn LargeGroup() -> impl IntoElement {
    ui::input_group()
        .size(ui::InputGroupSize::Lg)
        .child(ui::input_group_addon().child(ui::icon().name(ui::IconName::Copy01).test_id("icon")))
        .child(ui::input_group_input())
}

#[test]
fn a_large_input_group_supplies_a_twenty_point_icon() {
    let mut app = start::<LargeGroup>();
    app.wait_for("id:icon").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:icon")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width,
        px(20.0)
    );
}

#[component]
fn DescribedSet() -> impl IntoElement {
    ui::field_set()
        .child(ui::field_legend().text("Contact").test_id("legend"))
        .child(
            ui::field_description()
                .test_id("detail")
                .child("Preferred address"),
        )
        .child(ui::input())
}

#[test]
fn the_description_offsets_the_legends_bottom_margin() {
    let mut app = start::<DescribedSet>();
    app.wait_for("id:detail").unwrap();
    app.settle();
    let screen = app.screen();
    let legend = screen.layout("id:legend").unwrap().unwrap().bounds;
    let detail = screen.layout("id:detail").unwrap().unwrap().bounds;
    assert_eq!(
        detail.origin.y - legend.origin.y - legend.size.height,
        px(16.0)
    );
}

#[component]
fn Joined() -> impl IntoElement {
    view()
        .items_start()
        .child(
            ui::button_group()
                .w(px(240.0))
                .child(ui::input().test_id("entry"))
                .child(ui::button().w(px(48.0)).child("Go")),
        )
        .child(
            ui::toggle_group().spacing(0.0).child(
                ui::toggle_group_item()
                    .value("copy")
                    .test_id("toggle")
                    .child(ui::icon().name(ui::IconName::Copy01).test_id("copy"))
                    .child("Copy text"),
            ),
        )
}

#[test]
fn joined_input_uses_the_remaining_width() {
    let mut app = start::<Joined>();
    app.wait_for("id:entry").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:entry")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width,
        px(192.0)
    );
}

#[test]
fn a_joined_toggle_insets_its_leading_icon_one_step() {
    let mut app = start::<Joined>();
    app.wait_for("id:copy").unwrap();
    let screen = app.screen();
    let left = screen.layout("id:toggle").unwrap().unwrap().bounds.origin.x;
    let icon = screen.layout("id:copy").unwrap().unwrap().bounds.origin.x;
    assert!((4.0..=5.0).contains(&(icon - left).0));
}

#[component]
fn Fields() -> impl IntoElement {
    let plan = signal(SharedString::from("basic"));
    view()
        .p_4()
        .gap_2()
        .child(ui::checkbox().test_id("terms").id("terms"))
        .child(ui::label().html_for("terms").text("Accept the terms"))
        .child(ui::checkbox().test_id("off").id("off").disabled(true))
        .child(ui::label().html_for("off").text("Unavailable"))
        .child(
            ui::radio_group()
                .accessibility_label("Plan")
                .value(move || Some(plan.get()))
                .on_value_change(move |v: &SharedString| plan.set(v.clone()))
                .child(
                    ui::radio_group_item()
                        .test_id("basic")
                        .id("basic")
                        .value("basic"),
                )
                .child(ui::label().html_for("basic").text("Basic"))
                .child(ui::radio_group_item().test_id("pro").id("pro").value("pro"))
                .child(ui::label().html_for("pro").text("Pro")),
        )
        .child(ui::input().test_id("name").id("name"))
        .child(ui::label().html_for("name").text("Name"))
        .child(ui::text().child(text(move || format!("Plan: {}", plan.get()))))
}

#[test]
fn a_label_names_and_activates_its_control() {
    let mut app = start::<Fields>();
    app.wait_for("Plan: basic").unwrap();
    let screen = app.screen();
    let terms = screen.accessibility(Some("id:terms")).unwrap().unwrap();
    assert_eq!(terms.name, "Accept the terms");
    app.press("text:Accept the terms").unwrap();
    let state = app.screen().accessibility_state("id:terms").unwrap();
    assert_eq!(format!("{:?}", state.checked), "Some(True)");
    // The label of a disabled control is disabled too.
    assert!(!app.screen().enabled("text:Unavailable").unwrap());
}

#[test]
fn a_radio_group_keeps_the_value_its_items_read() {
    let mut app = start::<Fields>();
    app.wait_for("Plan: basic").unwrap();
    app.press("text:Pro").unwrap();
    app.wait_for("Plan: pro").unwrap();
    let state = app.screen().accessibility_state("id:pro").unwrap();
    assert!(state.selected);
}

#[test]
fn an_input_label_focuses_it() {
    let mut app = start::<Fields>();
    app.wait_for("Plan: basic").unwrap();
    app.press("text:Name").unwrap();
    app.press_key("a").unwrap();
    assert_eq!(app.screen().input_text("id:name").unwrap(), Some("a"));
}

/// A field that names its control directly: a Label without `htmlFor` and
/// a checkbox without an `id` beside it, associated through the field.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectProps {
    /// Its label and control.
    pub children: Prop<Children>,
}

/// The field (as a Field does: crate::label::direct).
#[component]
fn Direct(props: DirectProps) -> impl IntoElement {
    agentui::label::direct();
    view().child(props.children)
}

#[component]
fn DirectFields() -> impl IntoElement {
    view()
        .p_4()
        .child(
            direct()
                .child(ui::label().text("Send a copy"))
                .child(ui::checkbox().test_id("copy")),
        )
        .child(
            direct()
                .child(ui::label().text("Unavailable"))
                .child(ui::checkbox().test_id("gone").disabled(true)),
        )
}

#[test]
fn a_field_names_and_activates_its_control_directly() {
    let mut app = start::<DirectFields>();
    app.wait_for("Send a copy").unwrap();
    let copy = app
        .screen()
        .accessibility(Some("id:copy"))
        .unwrap()
        .unwrap();
    assert_eq!(copy.name, "Send a copy");
    app.press("text:Send a copy").unwrap();
    let state = app.screen().accessibility_state("id:copy").unwrap();
    assert_eq!(format!("{:?}", state.checked), "Some(True)");
    assert!(!app.screen().enabled("text:Unavailable").unwrap());
}

#[component]
fn Code() -> impl IntoElement {
    view()
        .p_4()
        .items_start()
        .child(
            ui::input_otp()
                .test_id("code")
                .length(6u32)
                .groups(2u32)
                .accessibility_label("Code"),
        )
        .child(text("Ready"))
}

#[test]
fn an_otp_input_draws_its_separator_between_groups() {
    let mut app = start::<Code>();
    app.wait_for("Ready").unwrap();
    let screen = app.screen();
    let code = screen.layout("id:code").unwrap().unwrap();
    // agentui: three 32pt slots, the separator's 16pt icon, three slots.
    assert_eq!(code.bounds.size.width, px(208.0));
    let icons: Vec<_> = screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.kind == nsh_core::ViewKind::Image)
        .collect();
    assert_eq!(icons.len(), 1, "one separator between two groups");
    let icon = &icons[0];
    assert_eq!(icon.bounds.origin.x, code.bounds.origin.x + px(96.0));
    assert_eq!(icon.bounds.size.width, px(16.0));
    // Centered on the slots.
    assert_eq!(
        icon.bounds.origin.y + px(8.0),
        code.bounds.origin.y + code.bounds.size.height / 2.0
    );
}

#[component]
fn ChoiceCard() -> impl IntoElement {
    view()
        .p_4()
        .child(
            ui::field_label().test_id("card").child(
                ui::field()
                    .orientation(ui::FieldOrientation::Horizontal)
                    .child(ui::field_content().child(ui::field_title().child("Pro plan")))
                    .child(ui::checkbox().test_id("pro")),
            ),
        )
        .child(text("Ready"))
}

#[test]
fn a_choice_card_takes_its_checked_look() {
    let mut app = start::<ChoiceCard>();
    app.wait_for("Ready").unwrap();
    let rest = app.screen().view_style("id:card").unwrap().unwrap();
    // agentui: no fill at rest; `has-data-checked:bg-primary/5` once its checkbox is checked.
    assert_eq!(rest.background_color, None);
    app.press("id:pro").unwrap();
    let checked = app.screen().view_style("id:card").unwrap().unwrap();
    assert!(checked.background_color.is_some());
    app.press("id:pro").unwrap();
    let again = app.screen().view_style("id:card").unwrap().unwrap();
    assert_eq!(again.background_color, None);
}

#[component]
fn RichSelect() -> impl IntoElement {
    view().p_4().child(
        ui::select()
            .test_id("tools")
            .items(vec![nsh_base::SelectItem::new("git", "Git")])
            .render_item(move |value: &SharedString| {
                view()
                    .test_id("custom-item")
                    .child(text(format!("Tool {value}")))
            }),
    )
}

#[test]
fn select_places_composed_item_content() {
    let mut app = start::<RichSelect>();
    app.wait_for("id:tools").unwrap();
    app.press("id:tools").unwrap();
    app.wait_for("id:custom-item").unwrap();
    app.press("id:custom-item").unwrap();
    app.wait_for("text:Git").unwrap();
}

#[component]
fn LabelledCombo() -> impl IntoElement {
    view()
        .p_4()
        .child(ui::label().html_for("tool").text("Tool"))
        .child(
            ui::combobox()
                .id("tool")
                .input_test_id("query")
                .items(vec![nsh_base::SelectItem::new("git", "Git")]),
        )
}

#[test]
fn combobox_label_focuses_the_editor() {
    let mut app = start::<LabelledCombo>();
    app.wait_for("id:query").unwrap();
    app.press("text:Tool").unwrap();
    app.press_key("g").unwrap();
    assert_eq!(app.screen().input_text("id:query").unwrap(), Some("g"));
}

#[component]
fn Chips() -> impl IntoElement {
    let chosen = signal(vec![SharedString::from("shell"), SharedString::from("git")]);
    view()
        .p_4()
        .w(px(320.0))
        .child(
            ui::combobox()
                .multiple(true)
                .accessibility_label("Tools")
                .input_test_id("tools")
                .items(vec![
                    nsh_base::SelectItem::new("shell", "Shell"),
                    nsh_base::SelectItem::new("git", "GitHub"),
                ])
                .value(move || Some(chosen.get()))
                .on_change(move |v: &Vec<SharedString>| chosen.set(v.clone())),
        )
        .child(ui::text().child(text(move || format!("Chosen: {}", chosen.get().join(",")))))
}

#[test]
fn a_multiple_combobox_shows_and_removes_chips() {
    let mut app = start::<Chips>();
    app.wait_for("Chosen: shell,git").unwrap();
    let screen = app.screen();
    assert!(screen.texts().contains(&"GitHub"));
    assert_eq!(screen.count("role:button[Remove]").unwrap(), 2);
    app.press("role:button[Remove] >> nth=0").unwrap();
    app.wait_for("Chosen: git").unwrap();
    assert_eq!(app.screen().count("role:button[Remove]").unwrap(), 1);
}

#[component]
fn Addons() -> impl IntoElement {
    view().p_4().w(px(320.0)).child(
        ui::input_group()
            .child(ui::input_group_input().test_id("query"))
            .child(
                ui::input_group_addon()
                    .align(ui::InputGroupAddonAlign::InlineStart)
                    .child(ui::text().test_id("start").child("Find")),
            )
            .child(
                ui::input_group_addon()
                    .align(ui::InputGroupAddonAlign::InlineEnd)
                    .child(ui::text().test_id("end").child("12")),
            ),
    )
}

#[test]
fn an_input_group_places_its_add_ons_by_their_side() {
    let mut app = start::<Addons>();
    app.wait_for("Find").unwrap();
    let screen = app.screen();
    let start = screen.layout("id:start").unwrap().unwrap().bounds;
    let query = screen.layout("id:query").unwrap().unwrap().bounds;
    let end = screen.layout("id:end").unwrap().unwrap().bounds;
    // agentui's `order-first`: the start add-on before the input, though written after it.
    assert!(start.origin.x < query.origin.x, "{start:?} {query:?}");
    assert!(
        query.origin.x.0 + query.size.width.0 <= end.origin.x.0 + 0.5,
        "{query:?} {end:?}"
    );
}

/// Three NumberInputs in Fields: one described by its Field's description,
/// one whose Field shows an error on a press, one with a description of its own.
#[component]
fn DescribedNumbers() -> impl IntoElement {
    let failed = signal(false);
    let note = element_ref();
    view()
        .p_4()
        .gap_2()
        .child(
            ui::field()
                .child(ui::field_label().text("Retries"))
                .child(ui::number_input().min(0.0).max(10.0))
                .child(ui::field_description().child(text("From 0 to 10."))),
        )
        .child(
            ui::field()
                .child(ui::field_label().text("Workers"))
                .child(ui::number_input().min(1.0))
                .child(ui::field_description().child(text("At least one.")))
                .child(ui::field_error().errors(move || {
                    if failed.get() {
                        vec![ui::FieldErrorItem {
                            message: Some("Too many workers.".into()),
                        }]
                    } else {
                        Vec::new()
                    }
                })),
        )
        .child(
            nsh_base::button()
                .test_id("fail")
                .on_press(move || failed.update(|f| *f = !*f))
                .child("Check"),
        )
        .child(view().element_ref(&note).child(text("Counted per run.")))
        .child(
            ui::field()
                .child(ui::field_label().text("Batch"))
                .child(
                    ui::number_input()
                        .accessibility_described_by(Option::<ElementTarget>::from(note)),
                )
                .child(ui::field_description().child(text("Ignored here."))),
        )
}

fn description(app: &Headless, name: &str) -> Option<String> {
    app.screen()
        .accessibility(Some(&format!("role:spinbutton[{name}]")))
        .unwrap()
        .unwrap()
        .description
}

#[test]
fn a_number_input_is_described_by_its_fields_description() {
    let mut app = start::<DescribedNumbers>();
    app.wait_for("role:spinbutton[Retries]").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Retries").as_deref(),
        Some("From 0 to 10.")
    );
}

#[test]
fn a_number_input_is_described_by_its_fields_error_while_one_shows() {
    let mut app = start::<DescribedNumbers>();
    app.wait_for("role:spinbutton[Workers]").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Workers").as_deref(),
        Some("At least one.")
    );
    app.press("id:fail").unwrap();
    app.wait_for("Too many workers.").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Workers").as_deref(),
        Some("Too many workers.")
    );
    app.press("id:fail").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Workers").as_deref(),
        Some("At least one.")
    );
}

#[test]
fn a_number_inputs_own_description_comes_before_its_fields() {
    let mut app = start::<DescribedNumbers>();
    app.wait_for("role:spinbutton[Batch]").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Batch").as_deref(),
        Some("Counted per run.")
    );
}

/// A NumberInput whose Field's error is empty, then real, then cleared, one
/// step per press.
#[component]
fn EmptyErrorNumber() -> impl IntoElement {
    let step = signal(0u8);
    view()
        .p_4()
        .gap_2()
        .child(
            ui::field()
                .child(ui::field_label().text("Shards"))
                .child(ui::number_input().min(1.0))
                .child(ui::field_description().child(text("One per disk.")))
                .child(ui::field_error().errors(move || match step.get() {
                    0 => vec![ui::FieldErrorItem {
                        message: Some("".into()),
                    }],
                    1 => vec![ui::FieldErrorItem {
                        message: Some("Too many shards.".into()),
                    }],
                    _ => Vec::new(),
                })),
        )
        .child(
            nsh_base::button()
                .test_id("next")
                .on_press(move || step.update(|s| *s += 1))
                .child("Next"),
        )
}

#[test]
fn an_empty_field_error_leaves_the_number_input_described_by_the_description() {
    let mut app = start::<EmptyErrorNumber>();
    app.wait_for("role:spinbutton[Shards]").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Shards").as_deref(),
        Some("One per disk.")
    );
    app.press("id:next").unwrap();
    app.wait_for("Too many shards.").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Shards").as_deref(),
        Some("Too many shards.")
    );
    app.press("id:next").unwrap();
    app.wait(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        description(&app, "Shards").as_deref(),
        Some("One per disk.")
    );
}

#[component]
fn Summer() -> impl IntoElement {
    ui::calendar()
        .number_of_months(2)
        .default_value(nsh_base::Date::Single(chrono::NaiveDate::from_ymd_opt(
            2026, 6, 12,
        )))
}

#[test]
fn each_month_caption_is_centered_above_its_grid() {
    for idiom in [
        nsh_core::platform::Idiom::Desktop,
        nsh_core::platform::Idiom::Phone,
    ] {
        for scale in [1.0, 1.5] {
            check_months(idiom, scale);
        }
    }
}

fn check_months(idiom: nsh_core::platform::Idiom, scale: f32) {
    let root = Root::of::<Summer>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.font_scale = scale;
    let phone = idiom == nsh_core::platform::Idiom::Phone;
    let width = if phone { 320.0 } else { 800.0 };
    config.viewport = Size::new(px(width), px(900.0));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:July 2026").unwrap();
    app.settle();
    if phone {
        let screen = app.screen();
        let mid_y = |selector| {
            let b = screen.layout(selector).unwrap().unwrap().bounds;
            b.origin.y.0 + b.size.height.0 / 2.0
        };
        let title = mid_y("role:header[6 2026] >> text:June 2026");
        for nav in [
            "label:Go to the Previous Month",
            "label:Go to the Next Month",
        ] {
            assert!((mid_y(nav) - title).abs() <= 1.0);
        }
        assert!(mid_y("role:header[7 2026] >> text:July 2026") > mid_y("label:2026-06-24"));
        let july = app
            .screen()
            .layout("text:July 2026")
            .unwrap()
            .unwrap()
            .bounds;
        let june = app
            .screen()
            .layout("label:2026-06-10")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(july.origin.y > june.origin.y);
        assert!(july.origin.x >= px(0.0) && july.origin.x + july.size.width <= px(width));
    }
    let screen = app.screen();
    let center = |selector| {
        let b = screen.layout(selector).unwrap().unwrap().bounds;
        b.origin.x.0 + b.size.width.0 / 2.0
    };
    for (caption, wednesday) in [
        ("text:June 2026", "label:2026-06-10"),
        ("text:July 2026", "label:2026-07-15"),
    ] {
        assert!(
            (center(caption) - center(wednesday)).abs() <= 1.0,
            "{caption}: {} vs {}",
            center(caption),
            center(wednesday)
        );
    }
}

#[component]
fn LabelSet() -> impl IntoElement {
    ui::field_set()
        .child(
            ui::field_legend()
                .variant(ui::FieldLegendVariant::Label)
                .text("Contact")
                .test_id("label"),
        )
        .child(ui::field_description().test_id("first").child("Address"))
        .child(ui::field_description().test_id("second").child("Details"))
}

#[test]
fn label_variant_does_not_cancel_the_margin() {
    let mut app = start::<LabelSet>();
    app.wait_for("id:second").unwrap();
    let screen = app.screen();
    let bounds = |selector| screen.layout(selector).unwrap().unwrap().bounds;
    let label = bounds("id:label");
    let first = bounds("id:first");
    assert_eq!(
        first.origin.y - label.origin.y - label.size.height,
        px(24.0)
    );
    assert_eq!(
        bounds("id:second").origin.y - first.origin.y - first.size.height,
        px(16.0)
    );
}

#[component]
fn AddonChildren() -> impl IntoElement {
    let padded = signal(false);
    view()
        .child(
            ui::button()
                .child("Pad wrapper")
                .on_press(move || padded.set(true)),
        )
        .items_start()
        .child(ui::input_group_addon().test_id("plain").child("Hint"))
        .child(
            ui::input_group_addon().test_id("nested").p_0().child(
                view()
                    .style_when(move || padded.get(), |s| s.p_2())
                    .child(ui::button().child("Nested")),
            ),
        )
        .child(
            ui::input_group_addon()
                .test_id("specialized")
                .child(ui::input_group_button().child("Action"))
                .child(view().child(ui::kbd().child("K"))),
        )
        .child(
            ui::input_group_addon()
                .test_id("key")
                .child(ui::button().child("Go"))
                .child(ui::kbd().child("K")),
        )
        .child(
            ui::input_group_addon()
                .test_id("direct")
                .child(ui::button().child("Go")),
        )
}

#[test]
fn addon_margin_uses_direct_children_and_scaled_keyboard_precedence() {
    let root = Root::of::<AddonChildren>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.font_scale = 2.0;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:direct").unwrap();
    app.settle();
    let screen = app.screen();
    let x = |selector| screen.layout(selector).unwrap().unwrap().bounds.origin.x.0;
    assert_eq!(x("id:nested"), x("id:plain"));
    assert!((x("id:key") - x("id:plain") + 4.8).abs() < 1.0);
    assert!((x("id:direct") - x("id:plain") + 9.6).abs() < 1.0);
    assert_eq!(x("id:specialized"), x("id:direct"));
    let plain = x("id:plain");
    app.press("Pad wrapper").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .layout("id:nested")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .x
            .0,
        plain
    );
}

#[component]
fn TodayLabel() -> impl IntoElement {
    let mut entry = nsh_base::CalendarEntry::default();
    entry.date = Some("2026-06-12".into());
    entry.today = true;
    text(agentui::dates::day_details(&entry, 0).0)
}

#[test]
fn calendar_prefixes_today() {
    let mut app = start::<TodayLabel>();
    app.wait_for("Today, Friday, 12 June 2026").unwrap();
}
#[component]
fn NestedDescriptions() -> impl IntoElement {
    view()
        .child(
            ui::field_set().child(ui::field_legend().text("A")).child(
                view()
                    .test_id("wrapper")
                    .absolute()
                    .top_0()
                    .left_0()
                    .child(ui::field_description().test_id("inside").child("Nested"))
                    .child(
                        ui::field_description()
                            .test_id("second-inside")
                            .child("Second"),
                    ),
            ),
        )
        .child(
            ui::field_set()
                .child(
                    view()
                        .test_id("legend-wrapper")
                        .child(ui::field_legend().text("Wrapped")),
                )
                .child(
                    ui::field_description()
                        .test_id("after-wrapper")
                        .child("After"),
                ),
        )
        .child(
            ui::field_set().child(ui::field_legend().text("B")).child(
                ui::field_group()
                    .test_id("group")
                    .child(ui::field_description().test_id("grouped").child("Grouped")),
            ),
        )
        .child(
            ui::field_set()
                .child(ui::field_legend().text("C"))
                .child(view().test_id("between").h_4())
                .child(ui::field_description().test_id("later").child("Later")),
        )
}

#[test]
fn only_the_immediate_description_shares_the_legend_margin() {
    let mut app = start::<NestedDescriptions>();
    app.wait_for("id:later").unwrap();
    app.settle();
    let bounds = |selector| app.screen().layout(selector).unwrap().unwrap().bounds;
    assert_eq!(bounds("id:inside").origin.y, bounds("id:wrapper").origin.y);
    let inside = bounds("id:inside");
    assert_eq!(
        bounds("id:second-inside").origin.y,
        inside.origin.y + inside.size.height
    );
    let wrapped = bounds("id:legend-wrapper");
    assert_eq!(
        bounds("id:after-wrapper").origin.y - wrapped.origin.y - wrapped.size.height,
        px(16.0)
    );
    assert_eq!(bounds("id:grouped").origin.y, bounds("id:group").origin.y);
    let between = bounds("id:between");
    assert_eq!(
        bounds("id:later").origin.y - between.origin.y - between.size.height,
        px(16.0)
    );
}

#[component]
fn ChangingField() -> impl IntoElement {
    let disabled = signal(true);
    let horizontal = signal(true);
    let width = signal(180.0);
    view()
        .child(
            ui::button()
                .child("Enable")
                .on_press(move || disabled.set(false)),
        )
        .child(
            ui::button()
                .child("Widen")
                .on_press(move || width.set(480.0)),
        )
        .child(ui::button().child("Stack").on_press(move || {
            width.set(180.0);
            horizontal.set(false);
        }))
        .child(
            ui::field()
                .disabled(disabled)
                .child(ui::field_label().test_id("label").text("Name"))
                .child(ui::field_title().test_id("title").child("Name"))
                .child(ui::field_description().test_id("hint").child("Public name"))
                .child(ui::input().test_id("control")),
        )
        .child(
            view().style_with(move |s| s.w(px(width.get()))).child(
                ui::field()
                    .orientation(move || {
                        if horizontal.get() {
                            ui::FieldOrientation::Horizontal
                        } else {
                            ui::FieldOrientation::Vertical
                        }
                    })
                    .child(
                        ui::field_description()
                            .test_id("balanced")
                            .child("Choose the name people see when you send a message."),
                    ),
            ),
        )
}

#[test]
fn field_disabled_dims_both_names_and_penultimate_hint_closes_one_step() {
    let mut app = start::<ChangingField>();
    app.wait_for("id:hint").unwrap();
    app.settle();
    for selector in ["id:label", "id:title"] {
        assert_eq!(
            app.screen().view_style(selector).unwrap().unwrap().opacity,
            0.5
        );
    }
    let bounds = |selector| app.screen().layout(selector).unwrap().unwrap().bounds;
    let title = bounds("id:title");
    let hint = bounds("id:hint");
    assert_eq!(hint.origin.y - title.origin.y - title.size.height, px(4.0));
    assert_eq!(
        bounds("id:control").origin.y - hint.origin.y - hint.size.height,
        px(8.0)
    );
    app.press("Enable").unwrap();
    for selector in ["id:label", "id:title"] {
        assert_eq!(
            app.screen().view_style(selector).unwrap().unwrap().opacity,
            1.0
        );
    }
}

// ApproxTextEngine measures wrapped height but reports one line for every
// layout. Expose the individual lines of this fixed-advance ASCII fixture
// to on_text_layout, keeping the headless engine's font and measurements.
struct WrappedText;

impl TextEngine for WrappedText {
    type Prepared = <ApproxTextEngine as TextEngine>::Prepared;

    fn prepare(&self, text: &AttributedText) -> Self::Prepared {
        ApproxTextEngine.prepare(text)
    }

    fn measure(&self, prepared: &Self::Prepared, width: Option<Points>) -> Size<Points> {
        ApproxTextEngine.measure(prepared, width)
    }

    fn layout(&self, prepared: &Self::Prepared, size: Size<Points>) -> TextLayout {
        let layout = ApproxTextEngine.layout(prepared, size);
        let mut lines = ApproxTextEngine.lines(&layout);
        let line = lines.pop().unwrap();
        let natural = self.measure(prepared, None).width.0;
        if line.end == 0 || natural <= size.width.0 {
            lines.push(line);
        } else {
            let advance = natural / line.end as f32;
            let capacity = ((size.width.0 / advance).floor() as u32).max(1);
            let mut start = 0;
            while start < line.end {
                let end = (start + capacity).min(line.end);
                lines.push(TextLine {
                    start,
                    end,
                    width: px((end - start) as f32 * advance),
                    y: line.height * lines.len() as f32,
                    ..line.clone()
                });
                start = end;
            }
        }
        TextLayout(std::sync::Arc::new(lines))
    }

    fn lines(&self, layout: &TextLayout) -> Vec<TextLine> {
        layout.downcast::<Vec<TextLine>>().unwrap().clone()
    }
}

#[test]
fn horizontal_balancing_keeps_a_stable_container_and_releases_on_resize() {
    let root = Root::of::<ChangingField>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(600.0));
    let mut app = Headless::start_with_text_engine(config, || WrappedText).unwrap();
    app.wait_for("id:balanced").unwrap();
    app.settle();
    let size =
        |app: &Headless, selector| app.screen().layout(selector).unwrap().unwrap().bounds.size;
    let narrow = size(&app, "id:balanced");
    assert_eq!(narrow.width, px(180.0));
    let run = "text:Choose the name people see when you send a message.";
    let balanced = size(&app, run);
    assert!(balanced.width > px(0.0) && balanced.width < narrow.width);
    app.settle();
    assert_eq!(size(&app, run), balanced);
    assert_eq!(size(&app, "id:balanced"), narrow);
    app.press("Widen").unwrap();
    app.settle();
    let wide = size(&app, "id:balanced");
    assert_eq!(wide.width, px(480.0));
    assert!(size(&app, run).width > narrow.width);
    assert!(wide.height < narrow.height);
    app.press("Stack").unwrap();
    app.settle();
    assert_eq!(size(&app, run).width, narrow.width);
}

#[component]
fn GroupFocus() -> impl IntoElement {
    let visible = signal(false);
    view()
        .child(
            ui::button()
                .child("Reveal focus targets")
                .on_press(move || visible.set(true)),
        )
        .child(when(
            move || visible.get(),
            || {
                view()
                    .child(ui::input().test_id("anchor"))
                    .child(ui::switch().test_id("standalone"))
                    .child(
                        ui::field_label()
                            .test_id("plain-label")
                            .child(ui::switch().test_id("labelled")),
                    )
                    .child(
                        ui::field_label()
                            .test_id("card-label")
                            .child(ui::field().child(ui::switch().test_id("card-switch"))),
                    )
                    .child(
                        ui::button_group()
                            .child(
                                ui::input_group()
                                    .test_id("plain-group")
                                    .child(ui::input_group_input().test_id("plain-input")),
                            )
                            .child(
                                ui::input_group()
                                    .test_id("next-group")
                                    .child(ui::input_group_input().test_id("next-input")),
                            ),
                    )
                    .child(
                        agentui::components::composer().child(
                            ui::input_group()
                                .test_id("rich-group")
                                .child(agentui::components::composer_editor()),
                        ),
                    )
            },
        ))
}

fn has_ring(style: &nsh_core::ViewStyle) -> bool {
    style.effects.as_ref().is_some_and(|fx| {
        fx.box_shadows
            .iter()
            .any(|shadow| !shadow.inset && shadow.spread > px(0.0))
    })
}

// Observe the core's actual painted shadows, which the screen's reduced
// view style omits. Start before the first Tab.
fn keyboard_rings<C: Component<Props = ()>>() -> (Headless, impl Fn(nsh_core::NodeId) -> bool) {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let rings = Arc::new(Mutex::new(HashMap::new()));
    let paints = rings.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewStyle { id, style } = item {
                // Against a clipping ancestor the core turns a ring inward.
                let ring = style
                    .effects
                    .as_ref()
                    .is_some_and(|fx| fx.box_shadows.iter().any(|s| s.spread == px(3.0)));
                paints.lock().unwrap().insert(*id, ring);
            }
        }
    });
    app.settle();
    (app, move |id| {
        rings.lock().unwrap().get(&id).copied().unwrap_or(false)
    })
}

#[test]
fn keyboard_focus_moves_between_the_calendar_caption_toggles() {
    let (mut app, ring) = keyboard_rings::<June>();
    app.wait_for("id:calendar:month-toggle").unwrap();
    let month = app.screen().id("id:calendar:month-toggle").unwrap();
    let year = app.screen().id("id:calendar:year-toggle").unwrap();
    assert!(!ring(month) && !ring(year));
    app.press_key("tab").unwrap(); // Previous
    app.press_key("tab").unwrap();
    app.settle();
    assert!(ring(month) && !ring(year));
    app.press_key("tab").unwrap();
    app.settle();
    assert!(!ring(month) && ring(year));
}

#[component]
fn SearchFocus() -> impl IntoElement {
    ui::command()
        .items(vec![nsh_base::CommandItem::new("plan", "Plan")])
        .search_accessibility_label(Some("Search commands".into()))
}

#[test]
fn tab_rings_the_command_search_frame() {
    let (mut app, ring) = keyboard_rings::<SearchFocus>();
    app.wait_for("label:Search commands").unwrap();
    let screen = app.screen();
    let field = screen.id("label:Search commands").unwrap();
    let frame = screen
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == field)
        .unwrap()
        .parent;
    assert!(!ring(frame));
    app.press_key("tab").unwrap();
    app.settle();
    assert!(ring(frame));
}

fn focus_targets() -> (
    Headless,
    impl Fn(&Headless, &str) -> Box<nsh_core::ViewStyle>,
) {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let root = nsh_testing::windowed_root::<GroupFocus>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Reveal focus targets").unwrap();
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let paints = styles.clone();
    app.observe(move |_, batch| {
        let mut styles = paints.lock().unwrap();
        for item in &batch.items {
            match item {
                // Core omits the initial ViewStyle for a default-painted view.
                // Require a real Create for each ID, then apply its paint updates.
                nsh_core::MountItem::Create { id, .. } => {
                    styles.insert(*id, Box::<nsh_core::ViewStyle>::default());
                }
                nsh_core::MountItem::ViewStyle { id, style } => {
                    styles.insert(*id, style.clone());
                }
                _ => {}
            }
        }
    });
    app.press("Reveal focus targets").unwrap();
    app.wait_for("id:composer:editor").unwrap();
    app.settle();
    (app, move |app: &Headless, selector: &str| {
        let id = app.screen().id(selector).unwrap();
        styles.lock().unwrap()[&id].clone()
    })
}

#[test]
fn group_focus_keeps_tab_order_and_rich_editors_use_the_quiet_border() {
    let (mut app, style) = focus_targets();
    let idle = style(&app, "id:rich-group");
    app.type_text("id:plain-input", "a").unwrap();
    assert!(has_ring(&style(&app, "id:plain-group")));
    app.press_key("tab").unwrap();
    app.press_key("b").unwrap();
    assert_eq!(app.screen().input_text("id:next-input").unwrap(), Some("b"));
    app.press_key("shift+tab").unwrap();
    app.press_key("c").unwrap();
    assert!(
        app.screen()
            .input_text("id:plain-input")
            .unwrap()
            .unwrap()
            .contains('c')
    );
    app.type_text("id:composer:editor", "Draft").unwrap();
    app.settle();
    let focused = style(&app, "id:rich-group");
    assert!(!has_ring(&focused));
    assert_ne!(idle.borders.colors, focused.borders.colors);
}

#[test]
fn keyboard_focus_draws_one_ring_on_the_switch_or_its_field_card() {
    let (mut app, style) = focus_targets();
    app.type_text("id:anchor", "a").unwrap();
    for selector in ["id:standalone", "id:labelled", "id:card-switch"] {
        app.press_key("tab").unwrap();
        app.settle();
        let card = selector == "id:card-switch";
        assert_eq!(has_ring(&style(&app, selector)), !card, "{selector}");
        assert!(!has_ring(&style(&app, "id:plain-label")));
        assert_eq!(has_ring(&style(&app, "id:card-label")), card, "{selector}");
        app.press_key("space").unwrap();
        app.settle();
        assert_eq!(
            app.screen().accessibility_state(selector).unwrap().checked,
            Some(nsh_core::Checked::True)
        );
    }
}

#[component]
fn MountedControls() -> impl IntoElement {
    let visible = signal(false);
    view()
        .child(
            ui::button()
                .child("Reveal")
                .on_press(move || visible.set(true)),
        )
        .child(when(
            move || visible.get(),
            || {
                view()
                    .child(
                        ui::input_group()
                            .size(ui::InputGroupSize::Lg)
                            .child(ui::input_group_input()),
                    )
                    .child(
                        ui::input_group()
                            .size(ui::InputGroupSize::Lg)
                            .child(ui::input_group_textarea()),
                    )
                    .child(ui::switch().disabled(true).test_id("disabled"))
                    .child(
                        ui::button_group()
                            .child(ui::button().child("Before"))
                            .child(ui::select().placeholder("Choose one"))
                            .child(ui::button().child("After")),
                    )
                    .child(
                        agentui::components::connection_details()
                            .state(agentui::components::ConnectionDetailsState::Loading),
                    )
                    .child(custom_june())
            },
        ))
}

#[test]
fn mounted_controls_expose_their_input_metrics_switch_targets_and_live_region() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let mut app = start::<MountedControls>();
    app.wait_for("Reveal").unwrap();
    let inputs = Arc::new(Mutex::new(HashMap::new()));
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let properties = Arc::new(Mutex::new(HashMap::new()));
    let (fonts, paints, views) = (inputs.clone(), styles.clone(), properties.clone());
    app.observe(move |_, batch| {
        for item in &batch.items {
            match item {
                nsh_core::MountItem::Input { id, config } => {
                    fonts.lock().unwrap().insert(*id, config.style.font_size);
                }
                nsh_core::MountItem::ViewStyle { id, style } => {
                    paints.lock().unwrap().insert(*id, style.clone());
                }
                nsh_core::MountItem::ViewProps { id, props } => {
                    views
                        .lock()
                        .unwrap()
                        .insert(*id, (props.hit_slop, props.accessibility.live_region));
                }
                _ => {}
            }
        }
    });
    app.press("Reveal").unwrap();
    app.wait_for("text:Jun").unwrap();
    app.settle();
    let screen = app.screen();
    let id = |selector| screen.id(selector).unwrap();
    let fonts = inputs.lock().unwrap();
    assert_eq!(fonts.len(), 2);
    assert!(fonts.values().all(|font| *font == px(16.0)));
    let views = properties.lock().unwrap();
    let loading = "role:progressbar[Loading connections…]";
    assert!(screen.accessibility_state(loading).unwrap().busy);
    assert_eq!(views[&id(loading)].1, nsh_core::LiveRegion::Polite);
    let slop = views[&id("id:disabled")].0;
    assert_eq!(
        (slop.left, slop.right, slop.top, slop.bottom),
        (px(12.0), px(12.0), px(8.0), px(8.0))
    );
    let paints = styles.lock().unwrap();
    assert_eq!(
        paints[&id("id:disabled")].cursor,
        nsh_core::Cursor::NotAllowed
    );
    let nodes = screen.layout_nodes();
    let parent = |selector| nodes.iter().find(|n| n.id == id(selector)).unwrap().parent;
    let trigger = &paints[&parent("text:Choose one")];
    assert_eq!(trigger.borders.widths.left, px(0.0));
    assert_eq!(trigger.borders.widths.right, px(1.0));
    assert_eq!(
        trigger
            .corner_radius
            .top_left
            .unwrap_or(trigger.border_radius),
        px(0.0)
    );
    assert_eq!(
        trigger
            .corner_radius
            .top_right
            .unwrap_or(trigger.border_radius),
        px(0.0)
    );
    let month = parent("text:Jun");
    let caption = &paints[&month];
    assert_eq!(caption.border_radius, px(8.0));
    assert_eq!(caption.borders.widths.left, px(0.0));
    let arrow = nodes
        .iter()
        .find(|n| n.parent == month && n.id != id("text:Jun"))
        .unwrap();
    assert_eq!(arrow.bounds.size, Size::new(px(14.0), px(14.0)));
    let label = screen.layout("text:Jun").unwrap().unwrap().bounds;
    let container = nodes.iter().find(|n| n.id == month).unwrap();
    assert_eq!(container.bounds.origin.x, label.origin.x);
}

#[component]
fn SkeletonDescription() -> impl IntoElement {
    agentui::components::field_skeleton()
        .test_id("skeleton")
        .description("w-20")
}

#[test]
fn vertical_skeleton_description_closes_one_spacing_step() {
    let mut app = start::<SkeletonDescription>();
    app.wait_for("id:skeleton").unwrap();
    let nodes = app.screen().layout_nodes();
    let root = app.screen().id("id:skeleton").unwrap();
    let field = nodes.iter().find(|node| node.parent == root).unwrap();
    let mut parts: Vec<_> = nodes
        .iter()
        .filter(|node| node.parent == field.id)
        .collect();
    parts.sort_by(|a, b| a.bounds.origin.y.0.total_cmp(&b.bounds.origin.y.0));
    let gap = |i: usize| {
        parts[i + 1].bounds.origin.y - parts[i].bounds.origin.y - parts[i].bounds.size.height
    };
    assert_eq!(parts.len(), 3);
    assert_eq!(gap(0), px(4.0));
    assert_eq!(gap(1), px(8.0));
}

#[component]
fn CalendarOverrides() -> impl IntoElement {
    use agentui::dates::{CalendarContent, CalendarPart, CalendarText};
    use agentui::func::Func;
    use nsh_base::CalendarItemKind::*;
    use std::rc::Rc;

    let format: CalendarText = Func(Rc::new(|part: &CalendarPart| {
        if let Some(week) = part.week_number {
            return Some(format!("W{week}").into());
        }
        match part.entry.kind {
            MonthToggle => Some(format!("M{}", part.entry.month).into()),
            YearToggle => Some(format!("Y{}", part.entry.year).into()),
            Weekday if part.entry.value == 1 => Some("Mo.".into()),
            Day => Some(format!("D{}", part.entry.value).into()),
            _ => None,
        }
    }));
    let label: CalendarText = Func(Rc::new(|part: &CalendarPart| {
        (part.entry.kind == Day && part.selected).then(|| format!("Picked {}", part.text).into())
    }));
    let render: CalendarContent = Func(Rc::new(|part: &CalendarPart| match part.entry.kind {
        Next => Some(text("Forward").into_element()),
        Day if part.entry.value == 13 && part.week_number.is_none() => {
            Some(text("Star").into_element())
        }
        _ => None,
    }));
    ui::calendar()
        .default_value(nsh_base::Date::Single(chrono::NaiveDate::from_ymd_opt(
            2026, 6, 12,
        )))
        .button_variant(ui::ButtonVariant::Outline)
        .next_accessibility_label(Some("Later".into()))
        .show_week_number(true)
        .format_item(Some(format))
        .label_item(Some(label))
        .render_part(Some(render))
}

#[test]
fn calendar_overrides_preserve_native_selection_and_navigation() {
    let mut app = start::<CalendarOverrides>();
    for selector in [
        "text:M6",
        "text:Y2026",
        "text:Mo.",
        "text:D12",
        "label:Picked D12",
        "label:2026-06-13 >> text:Star",
        "label:Later >> text:Forward",
    ] {
        app.wait_for(selector).unwrap();
    }
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.starts_with('W') && s[1..].parse::<u32>().is_ok())
    );
    for arrow in ["id:calendar:previous", "id:calendar:next"] {
        let style = app.screen().view_style(arrow).unwrap().unwrap();
        assert!(style.background_color.is_some(), "outline fill on {arrow}");
    }
    app.press("label:2026-06-13").unwrap();
    app.wait_for("label:Picked D13").unwrap();
    assert_eq!(app.screen().matches("label:Picked D12"), Ok(false));
    app.press("label:Later").unwrap();
    app.wait_for("text:M7").unwrap();
}

#[component]
fn SecondaryCalendar() -> impl IntoElement {
    let direction = signal(ui::Direction::Ltr);
    on_key("cmd+shift+d", move |_| direction.set(ui::Direction::Rtl));
    ui::direction_provider()
        .direction(move || direction.get())
        .child(ui::calendar().button_variant(ui::ButtonVariant::Secondary))
}

#[test]
fn calendar_secondary_arrows_use_secondary_ink_and_mirror_in_rtl() {
    use nsh_core::{MountItem, NodeId, TransformKind};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    // The snapshot gives foreground and secondary-foreground the same color.
    let json = agentui::theme::THEME_JSON.replace(
        "\"secondary-foreground\": \"oklch(0.205 0 0)\"",
        "\"secondary-foreground\": \"#cc2222\"",
    );
    let theme = nsh_base::Theme::from_json(&json).unwrap();
    let root = nsh_testing::windowed_root::<SecondaryCalendar>().tokens(theme.into_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let styles: Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>> = Arc::default();
    let seen = Arc::clone(&styles);
    app.observe(move |_, batch| {
        let mut seen = seen.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.insert(*id, (**style).clone());
            }
        }
    });
    app.wait_for("id:calendar:next").unwrap();
    let check = |app: &Headless, degrees: f32| {
        let nodes = app.screen().layout_nodes();
        let styles = styles.lock().unwrap();
        for arrow in ["id:calendar:previous", "id:calendar:next"] {
            let parent = app.screen().id(arrow).unwrap();
            let icon = nodes.iter().find(|node| node.parent == parent).unwrap();
            let style = &styles[&icon.id];
            assert_eq!(
                style.tint_color,
                Some(nsh_core::Color(0xcc2222ff)),
                "{arrow}"
            );
            let rotation = style
                .transform
                .ops()
                .iter()
                .find(|op| op.kind == TransformKind::Rotate)
                .map_or(0.0, |op| op.value);
            assert!((rotation - degrees).abs() < 0.01, "{arrow}: {rotation}");
        }
    };
    check(&app, 0.0);
    app.press_key("cmd+shift+d").unwrap();
    check(&app, 180.0);
}
