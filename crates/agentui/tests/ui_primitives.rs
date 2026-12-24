//! Headless Rust tests for the UI companion primitives: IconButton, ButtonLink,
//! DirectionProvider, SkeletonGroup, NumberInput, ScrollBar, Toolbar,
//! TooltipText, DialogCloseButton, Toast, ToastStack, and ChartPlot marks.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use agentui::{
    chart::ChartSeries,
    ui::{
        self, AttachmentState, ButtonSize, ButtonVariant, Direction, IconName, InputSize,
        ToastVariant, TraceLineStatus, use_direction,
    },
};
use nsh_base::{
    Anchor, LinkOpenWith, ScrollbarMode, ToastTransitionStatus,
    plot::{AxisPlacement, BandScale, Scale, TickFormat},
};
use nsh_core::{
    MountItem, NodeId,
    element::{ComponentBuilder, RowAccessor, RowText, Rows},
    geometry::Axis,
    prelude::*,
    shader::{ShaderLayer, ShaderRole},
};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn ScrollerFocus() -> impl IntoElement {
    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .test_id("ring-ink")
                .size_4()
                .bg(agentui::theme::color::ring().opacity(0.5)),
        )
        .child(
            ui::message_scroller()
                .test_id(Some("messages".into()))
                .keys(vec![SharedString::from("first")])
                .render_item(|_: &ui::MessageScrollerRow| text("Hello").into_element()),
        )
}

#[test]
fn tab_paints_an_inset_ring_on_the_message_scroller() {
    let mut app = start::<ScrollerFocus>();
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let painted = styles.clone();
    app.observe(move |_, batch| {
        let mut styles = painted.lock().unwrap();
        for item in &batch.items {
            match item {
                // Default-painted nodes can mount without a ViewStyle event.
                MountItem::Create { id, .. } => {
                    styles.insert(*id, Box::<nsh_core::ViewStyle>::default());
                }
                MountItem::ViewStyle { id, style } => {
                    styles.insert(*id, style.clone());
                }
                _ => {}
            }
        }
    });
    app.wait_for("id:messages").unwrap();
    app.settle();
    let screen = app.screen();
    let messages = screen.id("id:messages").unwrap();
    let ink = screen.id("id:ring-ink").unwrap();
    let expected = styles.lock().unwrap()[&ink].background_color;
    assert!(!expected.is_transparent());
    let ring = || {
        let styles = styles.lock().unwrap();
        styles[&messages].effects.as_ref().and_then(|fx| {
            fx.box_shadows
                .iter()
                .find(|shadow| shadow.inset && shadow.spread == px(3.0))
                .map(|shadow| shadow.color)
        })
    };
    assert_eq!(ring(), None);
    app.press_key("Tab").unwrap();
    app.settle();
    assert_eq!(ring(), Some(expected));
}

#[component]
fn ButtonsAndLinks() -> impl IntoElement {
    let presses = signal(0u32);
    let opened = signal(SharedString::default());
    view()
        .p_4()
        .gap_2()
        .child(
            ui::icon_button()
                .test_id("copy")
                .icon(IconName::Copy01)
                .label("Copy")
                .size(ButtonSize::Sm)
                .on_press(move || presses.update(|n| *n += 1)),
        )
        .child(
            ui::icon_button()
                .test_id("busy")
                .icon(IconName::Copy01)
                .label("Saving")
                .loading(true)
                .on_press(move || presses.update(|n| *n += 1)),
        )
        .child(
            ui::button_link()
                .test_id("docs")
                .href("/docs")
                .open_with(LinkOpenWith::App)
                .variant(ButtonVariant::Outline)
                .icon(IconName::ArrowRight01)
                .on_open(move |h: &SharedString| opened.set(h.clone()))
                .child("Documentation"),
        )
        .child(
            ui::dialog_close_button()
                .test_id("close")
                .label("Dismiss")
                .on_press(move || {
                    presses.update(|n| *n += 10);
                }),
        )
        .child(text(move || format!("Presses: {}", presses.get())))
        .child(text(move || format!("Opened: {}", opened.get())))
}

#[test]
fn icon_button_button_link_and_dialog_close_work() {
    let mut app = start::<ButtonsAndLinks>();
    app.wait_for("Presses: 0").unwrap();
    let copy = app.screen().layout("id:copy").unwrap().unwrap();
    assert_eq!(
        (copy.bounds.size.width, copy.bounds.size.height),
        (px(28.0), px(28.0))
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("id:copy"))
            .unwrap()
            .unwrap()
            .name,
        "Copy"
    );
    assert!(!app.screen().enabled("id:busy").unwrap());

    app.press("id:copy").unwrap();
    app.wait_for("Presses: 1").unwrap();

    app.press("id:docs").unwrap();
    app.wait_for("Opened: /docs").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:docs"))
            .unwrap()
            .unwrap()
            .role,
        Some(AccessibilityRole::Link)
    );

    app.press("role:button[Dismiss]").unwrap();
    app.wait_for("Presses: 11").unwrap();
}

#[component]
fn DirectionReader() -> impl IntoElement {
    let dir = use_direction();
    text(match dir {
        Direction::Ltr => "dir:ltr",
        Direction::Rtl => "dir:rtl",
    })
}

#[component]
fn DirectionDemo() -> impl IntoElement {
    view().p_4().child(
        ui::direction_provider()
            .test_id("rtl-box")
            .direction(Direction::Rtl)
            .child(direction_reader()),
    )
}

#[test]
fn direction_provider_exposes_rtl_context() {
    let mut app = start::<DirectionDemo>();
    app.wait_for("text:dir:rtl").unwrap();
}

#[component]
fn DirectionTabs() -> impl IntoElement {
    ui::direction_provider().direction(Direction::Rtl).child(
        ui::tabs().default_value("chat").child(
            ui::tabs_list()
                .child(ui::tabs_trigger().value("chat").child("Chat"))
                .child(
                    ui::tabs_trigger()
                        .value("files")
                        .disabled(true)
                        .child("Files"),
                )
                .child(ui::tabs_trigger().value("runs").child("Runs"))
                .child(ui::tabs_trigger().value("tools").child("Tools")),
        ),
    )
}

#[test]
fn direction_tabs_follow_reading_order() {
    let mut app = start::<DirectionTabs>();
    app.wait_for("role:tab[Chat]").unwrap();
    for (key, tab) in [
        ("tab", "Chat"),
        ("left", "Runs"),
        ("right", "Chat"),
        ("right", "Tools"),
        ("home", "Chat"),
        ("end", "Tools"),
        ("down", "Tools"),
        ("home", "Chat"),
        ("left", "Runs"),
    ] {
        app.press_key(key).unwrap();
        assert!(
            app.screen().selected(&format!("role:tab[{tab}]")).unwrap(),
            "{key} selects {tab}"
        );
    }
}

#[component]
fn DirectionMenu() -> impl IntoElement {
    let selected = signal(false);
    let direction = signal(Direction::Rtl);
    on_key("cmd+shift+d", move |_| {
        direction.set(match direction.get_untracked() {
            Direction::Rtl => Direction::Ltr,
            Direction::Ltr => Direction::Rtl,
        });
    });
    ui::direction_provider()
        .direction(move || direction.get())
        .p_8()
        .items_center()
        .child(
            ui::dropdown_menu()
                .trigger(ui::button().child("Chat actions"))
                .child(ui::dropdown_menu_item().child("Rename"))
                .child(
                    ui::dropdown_menu_sub()
                        .child(ui::dropdown_menu_sub_trigger().text(Some("Move to".into())))
                        .child(
                            ui::dropdown_menu_sub_content()
                                .child(ui::dropdown_menu_item().disabled(true).child("Unavailable"))
                                .child(
                                    ui::dropdown_menu_item()
                                        .on_press(move || selected.set(true))
                                        .child("Research"),
                                )
                                .child(ui::dropdown_menu_item().child("Ops")),
                        ),
                )
                .child(ui::dropdown_menu_item().child("Delete")),
        )
        .child(text(move || {
            if selected.get() {
                "Moved to Research"
            } else {
                ""
            }
        }))
}

#[component]
fn NestedTabs() -> impl IntoElement {
    ui::direction_provider().direction(Direction::Rtl).child(
        ui::direction_provider().direction(Direction::Ltr).child(
            ui::tabs().default_value("chat").child(
                ui::tabs_list()
                    .child(ui::tabs_trigger().value("chat").child("Chat"))
                    .child(ui::tabs_trigger().value("runs").child("Runs"))
                    .child(ui::tabs_trigger().value("tools").child("Tools")),
            ),
        ),
    )
}

#[test]
fn direction_nested_ltr_tabs_ignore_vertical_arrows() {
    let mut app = start::<NestedTabs>();
    app.wait_for("role:tab[Chat]").unwrap();
    for key in ["tab", "right", "up"] {
        app.press_key(key).unwrap();
        if key != "tab" {
            assert!(app.screen().selected("role:tab[Runs]").unwrap(), "{key}");
        }
    }
}

#[component]
fn VerticalTabs() -> impl IntoElement {
    ui::tabs()
        .orientation(ui::TabsOrientation::Vertical)
        .default_value("chat")
        .child(
            ui::tabs_list()
                .child(ui::tabs_trigger().value("chat").child("Chat"))
                .child(ui::tabs_trigger().value("runs").child("Runs")),
        )
}

#[test]
fn direction_vertical_tabs_use_only_vertical_arrows_without_a_provider() {
    let mut app = start::<VerticalTabs>();
    app.wait_for("role:tab[Chat]").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.screen().selected("role:tab[Chat]").unwrap());
    app.press_key("down").unwrap();
    assert!(app.screen().selected("role:tab[Runs]").unwrap());
}

#[test]
fn direction_changes_while_the_parent_menu_is_open() {
    let mut app = start::<DirectionMenu>();
    app.wait_for("role:button[Chat actions]").unwrap();
    for key in ["tab", "down"] {
        app.press_key(key).unwrap();
    }
    for (open, close) in [("right", "left"), ("left", "right")] {
        for key in ["cmd+shift+d", "home", "down", close] {
            app.press_key(key).unwrap();
        }
        let item = "role:menuitem[Research]";
        assert_eq!(app.screen().count(item).unwrap(), 0);
        app.press_key(open).unwrap();
        app.wait_for(item).unwrap();
        app.press_key(close).unwrap();
        app.wait_for_gone(item, Duration::from_secs(1)).unwrap();
    }
}

#[test]
fn direction_menu_opens_left_and_returns_right() {
    let mut app = start::<DirectionMenu>();
    app.wait_for("role:button[Chat actions]").unwrap();
    for key in ["tab", "down", "down", "right"] {
        app.press_key(key).unwrap();
    }
    let trigger = "role:menuitem[Move to]";
    let state = app.screen().accessibility_state(trigger).unwrap();
    assert!(state.has_popup);
    assert_eq!(state.expanded, Some(false));
    let item = "role:menuitem[Research]";
    assert_eq!(app.screen().count(item).unwrap(), 0);
    app.press_key("left").unwrap();
    app.wait_for(item).unwrap();
    let state = app.screen().accessibility_state(trigger).unwrap();
    assert!(state.has_popup);
    assert_eq!(state.expanded, Some(true));
    app.press_key("right").unwrap();
    app.wait_for_gone(item, Duration::from_secs(1)).unwrap();
    app.press_key("left").unwrap();
    app.wait_for(item).unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Moved to Research").unwrap();
    app.wait_for_gone("role:menu", Duration::from_secs(1))
        .unwrap();
}

#[component]
fn SkeletonGroupDemo() -> impl IntoElement {
    view().p_4().child(
        ui::skeleton_group()
            .test_id("skel")
            .label("Loading items")
            .child(ui::skeleton().h_4().w_32()),
    )
}

#[test]
fn skeleton_group_waits_before_showing() {
    let root = Root::of::<SkeletonGroupDemo>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).expect("engine starts");
    app.wait_for("id:skel").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:skel"))
            .unwrap()
            .unwrap()
            .name,
        "Loading items"
    );
    assert_eq!(
        app.screen().view_style("id:skel").unwrap().unwrap().opacity,
        0.0
    );
    app.run_for(Duration::from_millis(350)).unwrap();
    assert_eq!(
        app.screen().view_style("id:skel").unwrap().unwrap().opacity,
        1.0
    );
}

#[component]
fn NumberToolbarTooltipDemo() -> impl IntoElement {
    let val = signal(Some(5.0));
    let picked = signal(SharedString::from("none"));
    let scroll_ref = element_ref();
    view()
        .p_4()
        .gap_3()
        .child(
            ui::number_input()
                .test_id("qty")
                .accessibility_label("Quantity")
                .size(InputSize::Sm)
                .min(0.0)
                .max(10.0)
                .default_value(5.0)
                .on_change(move |v: &Option<f64>| val.set(*v)),
        )
        .child(
            ui::toolbar()
                .test_id("bar")
                .accessibility_label("Formatting")
                .child(
                    ui::button()
                        .test_id("bold")
                        .on_press(move || picked.set("bold".into()))
                        .child("Bold"),
                )
                .child(
                    ui::button()
                        .test_id("italic")
                        .on_press(move || picked.set("italic".into()))
                        .child("Italic"),
                ),
        )
        .child(
            ui::button()
                .test_id("tip-btn")
                .tooltip(
                    ui::tooltip()
                        .open(true)
                        .child(ui::tooltip_text().child("Shortcut"))
                        .child(ui::tooltip_text().muted(true).child("Cmd+K")),
                )
                .child("Help"),
        )
        .child(
            view()
                .flex_row()
                .h_16()
                .child(
                    scroll()
                        .element_ref(&scroll_ref)
                        .flex_1()
                        .child(view().h_48().child(text("Scroll body"))),
                )
                .child(
                    ui::scroll_bar()
                        .test_id("vbar")
                        .scroll(scroll_ref)
                        .axis(Axis::Vertical)
                        .mode(ScrollbarMode::Always),
                ),
        )
        .child(text(move || format!("Qty: {:?}", val.get())))
        .child(text(move || format!("Picked: {}", picked.get())))
}

#[test]
fn number_input_toolbar_tooltip_text_and_scrollbar_work() {
    let mut app = start::<NumberToolbarTooltipDemo>();
    app.wait_for("Qty: Some(5.0)").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:qty")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height,
        px(28.0)
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("id:bar"))
            .unwrap()
            .unwrap()
            .role,
        Some(AccessibilityRole::Toolbar)
    );
    app.press("id:italic").unwrap();
    app.wait_for("Picked: italic").unwrap();
    assert!(app.screen().texts().iter().any(|t| t.contains("Shortcut")));
    assert!(app.screen().texts().iter().any(|t| t.contains("Cmd+K")));
    assert!(app.screen().layout("id:vbar").unwrap().is_some());
}

#[component]
fn ToastPartsDemo() -> impl IntoElement {
    let dismissed = signal(0u32);
    view().p_4().child(
        ui::toast_stack()
            .test_id("stack")
            .placement(Anchor::BottomRight)
            .child(
                ui::toast_parts::toast()
                    .test_id("notice")
                    .title("Workspace saved")
                    .description("All files synced")
                    .variant(ToastVariant::Success)
                    .transition_status(ToastTransitionStatus::Present)
                    .dismissible(true)
                    .on_dismiss_request(move || dismissed.update(|n| *n += 1)),
            )
            .child(text(move || format!("Dismissed: {}", dismissed.get()))),
    )
}

#[test]
fn standalone_toast_and_toast_stack_render_and_dismiss() {
    let mut app = start::<ToastPartsDemo>();
    app.wait_for("Workspace saved").unwrap();
    app.wait_for("All files synced").unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for("Dismissed: 1").unwrap();
}

#[component]
fn ChartPrimitivesDemo() -> impl IntoElement {
    let rows = Rows::from_columns(
        3,
        [
            (SharedString::from("runs"), vec![12.0, 24.0, 36.0]),
            (SharedString::from("failures"), vec![4.0, 6.0, 8.0]),
        ],
    );
    let shares = Rows::from_columns(2, [(SharedString::from("value"), vec![70.0, 30.0])]);
    let cfg = vec![
        ChartSeries::new("runs", "Runs", "chart-2"),
        ChartSeries::new("failures", "Failures", "chart-4"),
    ];
    view()
        .p_4()
        .gap_4()
        .w_96()
        .child(
            ui::chart_container().config(cfg.clone()).flex_col().child(
                ui::chart_plot()
                    .test_id("line-plot")
                    .data(rows.clone())
                    .accessibility_label("Line chart")
                    .child(ui::chart_grid().y(vec![0.0, 20.0, 40.0]))
                    .child(ui::chart_area().data_key("runs"))
                    .child(ui::chart_line().data_key("runs"))
                    .child(
                        ui::chart_axis()
                            .placement(AxisPlacement::Bottom)
                            .tick_values(vec![0.0, 1.0, 2.0])
                            .format(TickFormat::from_fn(|v, _| {
                                SharedString::from(format!("M{}", v as i32))
                            })),
                    ),
            ),
        )
        .child(
            ui::chart_container().config(cfg.clone()).flex_col().child(
                ui::chart_plot()
                    .test_id("bar-plot")
                    .data(rows)
                    .x_scale(Scale::Band(BandScale::default()))
                    .accessibility_label("Bar chart")
                    .child(ui::chart_bar().data_key("runs"))
                    .child(ui::chart_bar().data_key("failures")),
            ),
        )
        .child(
            ui::chart_container().config(cfg).flex_col().child(
                ui::chart_plot()
                    .test_id("pie-plot")
                    .data(shares)
                    .accessibility_label("Pie chart")
                    .child(ui::chart_pie().value(RowAccessor::from("value")).color(
                        RowText::from_fn(|i| {
                            SharedString::from(if i == 0 { "runs" } else { "failures" })
                        }),
                    )),
            ),
        )
}

#[test]
fn chart_plot_and_all_marks_render_and_report_hover() {
    let mut app = start::<ChartPrimitivesDemo>();
    app.wait_for("M0").unwrap();
    assert!(app.screen().layout("id:line-plot").unwrap().is_some());
    assert!(app.screen().layout("id:bar-plot").unwrap().is_some());
    assert!(app.screen().layout("id:pie-plot").unwrap().is_some());
    app.hover("id:line-plot").unwrap();
    let val = app
        .screen()
        .accessibility(Some("id:line-plot"))
        .unwrap()
        .unwrap()
        .value
        .unwrap_or_default();
    assert!(val.contains("Runs:"), "unexpected readout: {val}");
}

#[component]
fn ChartCustomTooltipDemo() -> impl IntoElement {
    let rows = Rows::from_columns(2, [(SharedString::from("runs"), vec![12.0, 24.0])]);
    let cfg = vec![ChartSeries::new("runs", "Runs", "chart-2")];
    let hovered = signal(None::<u32>);
    view().p_4().w_96().child(
        ui::chart_container().config(cfg).flex_col().child(
            ui::chart_plot()
                .test_id("custom-plot")
                .data(rows)
                .on_hover_change(move |i: &Option<u32>| hovered.set(*i))
                .tooltip_content(when(
                    move || hovered.get().is_some(),
                    move || {
                        view()
                            .test_id("custom-tip")
                            .child(text(move || format!("Custom row {:?}", hovered.get())))
                    },
                ))
                .child(ui::chart_line().data_key("runs")),
        ),
    )
}

#[test]
fn chart_plot_renders_custom_tooltip_slot_on_hover() {
    let mut app = start::<ChartCustomTooltipDemo>();
    app.wait_for("id:custom-plot").unwrap();
    assert_eq!(app.screen().count("id:custom-tip").unwrap(), 0);
    app.hover("id:custom-plot").unwrap();
    app.wait_for("id:custom-tip").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("Custom row Some("))
    );
}

#[component]
fn PhoneSheetAndTitleBarDemo() -> impl IntoElement {
    let open = signal(false);
    view()
        .p_4()
        .gap_3()
        .child(
            ui::sidebar_title_bar()
                .test_id("stbar")
                .height(Some(44.0))
                .start(Some(12.0))
                .end(Some(12.0))
                .child(text("Workspace")),
        )
        .child(
            ui::button()
                .test_id("open-sheet")
                .on_press(move || open.set(true))
                .child("Open sheet"),
        )
        .child(
            ui::phone_sheet()
                .open(move || Some(open.get()))
                .on_open_change(move |v: &bool| open.set(*v))
                .title(Some(SharedString::from("Details")))
                .detents(vec!["medium".into(), "large".into()])
                .child(text("Sheet body"))
                .child(
                    ui::button()
                        .test_id("close-sheet")
                        .on_press(move || open.set(false))
                        .child("Done"),
                ),
        )
}

#[test]
fn phone_sheet_and_sidebar_title_bar_work() {
    let mut app = start::<PhoneSheetAndTitleBarDemo>();
    app.wait_for("text:Workspace").unwrap();
    let bar = app.screen().layout("id:stbar").unwrap().unwrap();
    assert_eq!(bar.bounds.size.height, px(44.0));

    app.press("id:open-sheet").unwrap();
    app.wait_for("role:dialog[Details]").unwrap();
    app.wait_for("text:Sheet body").unwrap();
    app.press("id:close-sheet").unwrap();
    app.wait_for_gone("id:close-sheet", Duration::from_secs(1))
        .unwrap();
}

#[component]
fn MenuTooltipEscapeDemo() -> impl IntoElement {
    view().p_4().child(
        ui::dropdown_menu()
            .trigger(
                ui::icon_button()
                    .test_id("more")
                    .icon(IconName::MoreHorizontal)
                    .label("More"),
            )
            .child(ui::dropdown_menu_item().child("Copy path")),
    )
}

#[test]
fn dropdown_menu_suppresses_trigger_tooltip_so_first_escape_closes_menu() {
    let mut app = start::<MenuTooltipEscapeDemo>();
    app.wait_for("id:more").unwrap();
    app.hover("id:more").unwrap();
    app.press("id:more").unwrap();
    app.wait_for("role:menuitem[Copy path]").unwrap();
    assert_eq!(app.screen().count("text:More").unwrap(), 0);
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:menuitem[Copy path]", Duration::from_secs(1))
        .unwrap();
}

fn observe_shimmer_pause(app: &mut Headless) -> impl Fn() -> bool + use<> {
    let paused = Arc::new(Mutex::new(None));
    let seen = Arc::clone(&paused);
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Shader {
                layer: Some(layer), ..
            } = item
            {
                *seen.lock().unwrap() = Some(layer.paused);
            }
        }
    });
    move || paused.lock().unwrap().expect("mounted shimmer")
}

#[component]
fn SecondaryShimmer() -> impl IntoElement {
    view().child(
        nsh_core::element::desktop::window()
            .id("preview")
            .default_size(Size::new(px(600.0), px(500.0)))
            .content(|| {
                view()
                    .child(view().h(px(350.0)))
                    .child(agentui::shimmer::shimmer(|| true, 14.0, text("Rendering")))
            }),
    )
}

#[test]
fn shimmer_uses_the_secondary_windows_content_bounds() {
    let mut config = EngineConfig::new(nsh_testing::windowed_root::<SecondaryShimmer>());
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.viewport = Size::new(px(320.0), px(240.0));
    let mut app = Headless::start(config).unwrap();
    let paused = observe_shimmer_pause(&mut app);
    app.wait_for("text:Rendering").unwrap();
    app.settle();
    let preview = app.window_state("preview").unwrap().unwrap();
    assert!(preview.content_bounds.size.height > px(350.0));
    assert!(!paused(), "visible below the main surface in preview");
}

#[component]
fn ReflowShimmer() -> impl IntoElement {
    let expanded = signal(false);
    let viewport = element_ref();
    provide_context(agentui::components::clamp::ClampScroll {
        viewport,
        offset: computed(|| 0.0),
    });
    view()
        .child(
            view()
                .test_id("toggle")
                .h(px(40.0))
                .w(px(80.0))
                .on_press(move |_: &()| expanded.update(|v| *v = !*v)),
        )
        .child(
            scroll()
                .element_ref(&viewport)
                .w(px(240.0))
                .h(px(100.0))
                .child(dynamic(move || {
                    view().h(px(if expanded.get() { 200.0 } else { 0.0 }))
                }))
                .child(view().child(agentui::shimmer::shimmer(|| true, 14.0, text("Rendering"))))
                .child(view().h(px(500.0))),
        )
}

#[test]
fn shimmer_rechecks_ancestor_reflow_without_scrolling() {
    let mut app = start::<ReflowShimmer>();
    let paused = observe_shimmer_pause(&mut app);
    app.wait_for("text:Rendering").unwrap();
    app.settle();
    assert!(!paused());
    for hidden in [true, false] {
        app.press("id:toggle").unwrap();
        app.wait(Duration::from_millis(600)).unwrap();
        app.settle();
        assert_eq!(paused(), hidden, "visibility after ancestor moved");
    }
}

#[component]
fn ScrolledShimmer() -> impl IntoElement {
    let viewport = element_ref();
    let offset = signal(0.0f64);
    provide_context(agentui::components::clamp::ClampScroll {
        viewport,
        offset: computed(move || offset.get()),
    });
    scroll()
        .element_ref(&viewport)
        .test_id("viewport")
        .w(px(240.0))
        .h(px(100.0))
        .on_scroll(move |e: &ScrollEvent| offset.set(e.offset.y.0 as f64))
        .child(agentui::shimmer::shimmer(|| true, 14.0, text("Working")))
        .child(view().h(px(800.0)))
}

#[test]
fn shimmer_progress_rests_each_cycle_and_stops_out_of_view_or_with_reduced_motion() {
    // Replay the app's actual animation ops and shader slot binding as a host would.
    let mut app = start::<ScrolledShimmer>();
    let animator = Arc::new(Mutex::new(nsh_core::animation::Animator::default()));
    let host = Arc::clone(&animator);
    app.observe(move |_, batch| {
        let mut host = host.lock().unwrap();
        for item in &batch.items {
            host.apply(item);
        }
    });
    app.wait_for("text:Working").unwrap();
    app.settle();
    let progress = |ms: u32| {
        let mut host = animator.lock().unwrap();
        host.tick(f64::from(ms) / 1000.0);
        let mut value = None;
        host.write(Some, |_, _, slots| {
            if let [(_, progress)] = slots {
                value = Some(progress.number());
            }
        });
        value.expect("bound shimmer progress")
    };
    // A mount can join anywhere in the shared cycle. Find the next wrap.
    let mut previous = progress(0);
    let start = (10..=2010)
        .step_by(10)
        .find(|&ms| {
            let next = progress(ms);
            let wrapped = next < previous;
            previous = next;
            wrapped
        })
        .expect("the sweep repeats");
    for cycle in [start, start + 2000, start + 4000] {
        for ms in (0..600).step_by(10) {
            assert_eq!(progress(cycle + ms), 0.0, "rest at {ms} ms");
        }
        assert!((progress(cycle + 1300) - 0.5).abs() < 0.01);
        assert!(progress(cycle + 1990) > 0.98);
    }
    app.scroll("id:viewport", px(300.0)).unwrap();
    app.settle();
    assert!(!animator.lock().unwrap().animating());
    assert_eq!(progress(9000), progress(10200));
    app.scroll("id:viewport", px(-300.0)).unwrap();
    app.settle();
    assert_ne!(progress(11000), progress(12000));
    app.set_environment("reduce-motion", |env| env.reduce_motion = true)
        .unwrap();
    app.settle();
    assert!(!animator.lock().unwrap().animating());
    assert_eq!(progress(13000), progress(14500));
}

#[component]
fn ShimmerRootTitlesDemo() -> impl IntoElement {
    let active = signal(true);
    view()
        .p_4()
        .gap_3()
        .child(
            ui::trace().child(
                ui::trace_line()
                    .status(move || active.get().then_some(TraceLineStatus::Running))
                    .child(ui::trace_title().child("Running search")),
            ),
        )
        .child(
            ui::attachment()
                .state(move || {
                    if active.get() {
                        AttachmentState::Uploading
                    } else {
                        AttachmentState::default()
                    }
                })
                .child(ui::attachment_content().child(ui::attachment_title().child("report.pdf"))),
        )
        .child(
            ui::button()
                .test_id("toggle-shimmer")
                .on_press(move || active.update(|v| *v = !*v))
                .child(text(move || if active.get() { "Stop" } else { "Start" })),
        )
}

#[test]
fn shimmer_renders_on_component_root_titles() {
    let mut app = start::<ShimmerRootTitlesDemo>();
    let shaders: Arc<Mutex<HashMap<NodeId, Option<Arc<ShaderLayer>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let seen = Arc::clone(&shaders);
    app.observe(move |_step, batch| {
        let mut map = seen.lock().unwrap();
        for item in &batch.items {
            if let MountItem::Shader { id, layer } = item {
                map.insert(*id, layer.clone());
            }
        }
    });

    app.wait_for("text:Running search").unwrap();
    app.wait_for("text:report.pdf").unwrap();

    // Both TraceTitle and AttachmentTitle mount their ShaderEffect inside a
    // wrapper view so Core::retag does not drop node.shader.
    let active_layers: Vec<Arc<ShaderLayer>> = {
        let map = shaders.lock().unwrap();
        map.values().flatten().cloned().collect()
    };
    assert_eq!(
        active_layers.len(),
        2,
        "expected shimmer shader layers for TraceTitle and AttachmentTitle"
    );
    for layer in &active_layers {
        assert_eq!(layer.role, ShaderRole::Effect);
        assert!(!layer.shader.animated());
        assert!(layer.progress_slot().is_some());
        assert!(!layer.paused, "running/uploading shimmer should be active");
    }

    // Stopping running/uploading pauses both shimmer layers.
    app.press("id:toggle-shimmer").unwrap();
    app.wait_for("text:Start").unwrap();
    app.settle();
    let paused_layers: Vec<Arc<ShaderLayer>> = {
        let map = shaders.lock().unwrap();
        map.values().flatten().cloned().collect()
    };
    assert_eq!(paused_layers.len(), 2);
    assert!(
        paused_layers.iter().all(|l| l.paused),
        "idle shimmer layers should be paused"
    );

    // Resuming reactivates them, and reduce_motion pauses them again.
    app.press("id:toggle-shimmer").unwrap();
    app.wait_for("text:Stop").unwrap();
    app.settle();
    assert!(
        shaders
            .lock()
            .unwrap()
            .values()
            .flatten()
            .all(|l| !l.paused)
    );
    app.set_environment("reduce-motion", |env| env.reduce_motion = true)
        .unwrap();
    app.settle();
    assert!(
        shaders.lock().unwrap().values().flatten().all(|l| l.paused),
        "reduce_motion must pause shimmer layers"
    );
}

#[test]
fn qr_code_high_ecc_uses_larger_matrix_than_low() {
    let high = agentui::viewers::qr::encode(
        "https://example.com",
        agentui::viewers::qr::Ecc::from_letter("H"),
    );
    let low = agentui::viewers::qr::encode(
        "https://example.com",
        agentui::viewers::qr::Ecc::from_letter("L"),
    );
    assert!(
        high.data.len() > low.data.len(),
        "ECC H ({}) should produce a larger matrix than ECC L ({})",
        high.data.len(),
        low.data.len()
    );
}

#[component]
fn BackdropDialogDemo() -> impl IntoElement {
    ui::dialog()
        .open(true)
        .test_id("dlg")
        .child(ui::dialog_header().child(ui::dialog_title().child("Backdrop check")))
}

#[test]
fn modal_backdrop_skips_blur_on_macos_and_keeps_it_on_ios() {
    for (os, idiom, expect_blur) in [
        (
            nsh_core::platform::Os::MacOs,
            nsh_core::platform::Idiom::Desktop,
            false,
        ),
        (
            nsh_core::platform::Os::Ios,
            nsh_core::platform::Idiom::Phone,
            true,
        ),
    ] {
        let root = nsh_testing::windowed_root::<BackdropDialogDemo>()
            .tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.os = os;
        config.environment.idiom = idiom;
        let mut app = Headless::start(config).expect("engine starts");
        let styles: Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let seen = Arc::clone(&styles);
        app.observe(move |_step, batch| {
            let mut smap = seen.lock().unwrap();
            for item in &batch.items {
                if let MountItem::ViewStyle { id, style } = item {
                    smap.insert(*id, (**style).clone());
                }
            }
        });
        app.wait_for("id:dlg:backdrop").unwrap();
        let backdrop_id = app
            .screen()
            .press_target("id:dlg:backdrop")
            .unwrap()
            .expect("backdrop node");
        let style = styles
            .lock()
            .unwrap()
            .get(&backdrop_id)
            .expect("backdrop style")
            .clone();
        assert_ne!(
            style.background_color,
            nsh_core::Color::TRANSPARENT,
            "{os:?}: backdrop should have bg-overlay fill"
        );
        let has_blur = style
            .effects
            .as_ref()
            .is_some_and(|e| !e.backdrop_filters.is_empty());
        assert_eq!(has_blur, expect_blur, "{os:?}: backdrop blur mismatch");
    }
}

#[component]
fn ToolbarKeysDemo() -> impl IntoElement {
    let picked = signal(SharedString::from("none"));
    view()
        .p_4()
        .child(
            ui::toolbar()
                .test_id("keys")
                .accessibility_label("Formatting")
                .child(
                    ui::button()
                        .test_id("k-bold")
                        .on_press(move || picked.set("bold".into()))
                        .child("Bold"),
                )
                .child(
                    ui::button()
                        .test_id("k-italic")
                        .on_press(move || picked.set("italic".into()))
                        .child("Italic"),
                )
                .child(
                    ui::button()
                        .test_id("k-strike")
                        .disabled(true)
                        .on_press(move || picked.set("strike".into()))
                        .child("Strike"),
                )
                .child(
                    ui::button()
                        .test_id("k-code")
                        .on_press(move || picked.set("code".into()))
                        .child("Code"),
                ),
        )
        .child(
            ui::button()
                .test_id("k-after")
                .on_press(move || picked.set("after".into()))
                .child("After"),
        )
        .child(text(move || format!("Picked: {}", picked.get())))
}

#[test]
fn toolbar_is_one_tab_stop_whose_arrows_move_between_its_actions() {
    let mut app = start::<ToolbarKeysDemo>();
    app.wait_for("Picked: none").unwrap();
    // Tab enters on the first action; Right moves to the next.
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: italic").unwrap();
    // Right skips the disabled Strike and lands on Code.
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: code").unwrap();
    // Home is the first action, End the last enabled one.
    app.press_key("home").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: bold").unwrap();
    app.press_key("end").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: code").unwrap();
    // Left skips the disabled Strike back to Italic.
    app.press_key("left").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: italic").unwrap();
    // The toolbar is one stop: the next Tab leaves it for the button after it.
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: after").unwrap();
    // Shift+Tab comes back to the action the focus last left.
    app.press_key("shift+tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Picked: italic").unwrap();
}

#[component]
fn MediaPaint() -> impl IntoElement {
    use agentui::theme::color;
    view()
        .child(
            view()
                .test_id("outline")
                .size_4()
                .bg(color::foreground().opacity(0.15)),
        )
        .child(
            view()
                .test_id("muted-ink")
                .size_4()
                .bg(color::muted_foreground()),
        )
        .child(
            agentui::components::chip()
                .test_id("chip")
                .child(ui::icon().name(IconName::Copy01).test_id("glyph")),
        )
        .child(
            ui::chart_tooltip_content()
                .active(true)
                .indicator(ui::ChartTooltipContentIndicator::Dashed)
                .payload(vec![ui::ChartTooltipItem {
                    key: "calls".into(),
                    value: 1.0,
                    color: Some("chart-2".into()),
                    ..Default::default()
                }]),
        )
}

#[test]
fn dark_chip_uses_a_faint_outline_and_muted_glyph_and_tooltip_dashes_have_no_fill() {
    let root = nsh_testing::windowed_root::<MediaPaint>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Dark;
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
    app.wait_for("id:glyph").unwrap();
    let nodes = app.screen().layout_nodes();
    let styles = styles.lock().unwrap();
    let style = |name: &str| {
        let node = nodes
            .iter()
            .find(|node| node.test_id.as_deref() == Some(name))
            .unwrap();
        &styles[&node.id]
    };
    let outline = style("outline").background_color;
    assert!(
        style("chip")
            .effects
            .as_ref()
            .unwrap()
            .box_shadows
            .iter()
            .any(|shadow| shadow.inset && shadow.color == outline)
    );
    assert_eq!(
        style("glyph").tint_color,
        Some(style("muted-ink").background_color)
    );
    let dash = styles
        .values()
        .find(|style| style.borders.style == nsh_core::BorderStyle::Dashed)
        .expect("dashed indicator");
    assert_eq!(dash.borders.widths.left, px(1.5));
    assert_eq!(dash.background_color, nsh_core::Color::TRANSPARENT);
}

#[component]
fn ButtonAndCardEdges() -> impl IntoElement {
    view()
        .gap_2()
        .child(ui::button().test_id("plain").child("Save"))
        .child(ui::button().test_id("popup").has_popup(true).child("Menu"))
        .child(ui::button().test_id("invalid").invalid(true).child("Retry"))
        .child(
            ui::card()
                .test_id("card")
                .last_image(true)
                .child(view().test_id("cover").h_8()),
        )
}

#[test]
fn button_exposes_popup_state_to_screen_readers() {
    let mut app = start::<ButtonAndCardEdges>();
    app.wait_for("id:popup").unwrap();
    assert!(
        !app.screen()
            .accessibility_state("id:plain")
            .unwrap()
            .has_popup
    );
    assert!(
        app.screen()
            .accessibility_state("id:popup")
            .unwrap()
            .has_popup
    );
}

#[test]
fn button_invalid_ring_and_press_offset_and_card_image_clip() {
    use nsh_core::tailwind::state::PRESSED;

    let mut app = start::<ButtonAndCardEdges>();
    let styles: Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>> = Arc::default();
    let tracked = Arc::new(Mutex::new(HashMap::new()));
    let seen = Arc::clone(&styles);
    let states_seen = Arc::clone(&tracked);
    app.observe(move |_, batch| {
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    seen.lock().unwrap().insert(*id, (**style).clone());
                }
                MountItem::TrackStates { id, states } => {
                    states_seen.lock().unwrap().insert(*id, *states);
                }
                _ => {}
            }
        }
    });
    app.wait_for("id:cover").unwrap();
    let nodes = app.screen().layout_nodes();
    let node = |name: &str| {
        nodes
            .iter()
            .find(|n| n.test_id.as_deref() == Some(name))
            .unwrap()
    };
    let style = |id| styles.lock().unwrap()[&id].clone();
    let invalid = style(node("invalid").id);
    assert_ne!(
        invalid.borders.colors,
        style(node("plain").id).borders.colors
    );
    assert!(
        invalid
            .effects
            .unwrap()
            .box_shadows
            .iter()
            .any(|shadow| shadow.spread == px(3.0))
    );

    let clip = style(node("cover").parent);
    let radius = style(node("card").id).border_radius;
    assert!(radius > px(0.0));
    assert!(clip.overflow_hidden);
    assert_eq!(clip.corner_radius.bottom_left, Some(radius));
    assert_eq!(clip.corner_radius.bottom_right, Some(radius));
    assert_eq!(clip.radii().top_left, px(0.0));
    assert_eq!(clip.radii().top_right, px(0.0));

    // Headless drag_and_hold dispatches PressDown. macOS also reports PRESSED
    // separately for views that request it, which drives the active style.
    assert_ne!(tracked.lock().unwrap()[&node("plain").id] & PRESSED, 0);
    let translate_y = |id| {
        style(id)
            .transform
            .ops()
            .iter()
            .find(|op| op.kind == nsh_core::TransformKind::TranslateY)
            .map_or(0.0, |op| op.value)
    };
    let control = app.engine().control();
    for (name, offset) in [("plain", 1.0), ("popup", 0.0)] {
        let id = node(name).id;
        assert_eq!(translate_y(id), 0.0, "{name} at rest");
        control.set_states(id, PRESSED);
        assert!(app.settle());
        assert_eq!(translate_y(id), offset, "{name} pressed");
        control.set_states(id, 0);
        assert!(app.settle());
        assert_eq!(translate_y(id), 0.0, "{name} released");
    }
}
