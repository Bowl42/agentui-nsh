//! ResizablePanelGroup and ResizablePanel from Rust, headless: initial panel sizes,
//! handle drag resizing respecting min/max limits, and disabled locking.

use agentui::ui::{self, ResizablePanelGroupOrientation};
use nsh_core::element::ComponentBuilder;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{DragOptions, Headless};

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(600.0), px(400.0));
    Headless::start(config).expect("the engine starts")
}

// Tab visits views on desktop. Keep the phone fixture for touch drags.
fn desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(600.0), px(400.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn PercentPanels() -> impl IntoElement {
    view().w(px(600.0)).h(px(300.0)).child(
        ui::resizable_panel_group()
            .child(
                ui::resizable_panel()
                    .default_size_percent(25.0)
                    .test_id("quarter")
                    .child("Quarter"),
            )
            .child(ui::resizable_panel().child("Rest")),
    )
}

#[test]
fn a_percentage_uses_the_group_extent() {
    let mut app = start::<PercentPanels>();
    app.wait_for("id:quarter").unwrap();
    let pane = app.screen().layout("id:quarter").unwrap().unwrap().bounds;
    assert!((pane.size.width.0 - 150.0).abs() <= 1.0);
}

#[component]
fn Panels() -> impl IntoElement {
    let last_sizes = signal(SharedString::from("none"));
    let locked = signal(false);
    view()
        .size_full()
        .flex_col()
        .child(
            ui::button()
                .test_id("lock")
                .on_press(move || locked.update(|v| *v = !*v))
                .child("Toggle lock"),
        )
        .child(text(move || {
            SharedString::from(format!("Sizes: {}", last_sizes.get()))
        }))
        .child(
            ui::resizable_panel_group()
                .orientation(ResizablePanelGroupOrientation::Horizontal)
                .with_handle(true)
                .handle_accessibility_label(Some("Resize sidebar".into()))
                .disabled(move || locked.get())
                .on_resize(move |sizes: &Vec<Points>| {
                    let joined = sizes
                        .iter()
                        .map(|p| format!("{}", p.0.round() as i32))
                        .collect::<Vec<_>>()
                        .join(",");
                    last_sizes.set(SharedString::from(joined));
                })
                .child(
                    ui::resizable_panel()
                        .test_id("left")
                        .default_size(Some(200.0))
                        .min_size(120.0)
                        .max_size(Some(320.0))
                        .child(text("Left pane")),
                )
                .child(
                    ui::resizable_panel()
                        .test_id("right")
                        .min_size(120.0)
                        .child(text("Right pane")),
                ),
        )
}

#[test]
fn keyboard_moves_the_separator() {
    let mut app = desktop::<Panels>();
    app.wait_for("id:left").unwrap();
    app.wait_for("label:Resize sidebar").unwrap();
    assert_eq!(app.screen().count("label:Resize sidebar").unwrap(), 1);
    assert_eq!(app.screen().count("role:adjustable").unwrap(), 1);
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(
        app.screen()
            .layout("id:left")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0
            > 200.0
    );
}

#[test]
fn keyboard_respects_limits_and_lock() {
    let mut app = desktop::<Panels>();
    app.wait_for("id:left").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    for (key, width) in [
        ("home", 120.0),
        ("left", 120.0),
        ("end", 320.0),
        ("right", 320.0),
    ] {
        app.press_key(key).unwrap();
        assert_eq!(
            app.screen()
                .layout("id:left")
                .unwrap()
                .unwrap()
                .bounds
                .size
                .width
                .0
                .round(),
            width
        );
    }
    app.press("id:lock").unwrap();
    app.press_key("left").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:left")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0
            .round(),
        320.0
    );
}

#[component]
fn VerticalPanels() -> impl IntoElement {
    view().size_full().child(
        ui::resizable_panel_group()
            .orientation(ResizablePanelGroupOrientation::Vertical)
            .child(
                ui::resizable_panel()
                    .test_id("top")
                    .default_size(Some(100.0))
                    .child("Top"),
            )
            .child(ui::resizable_panel().child("Bottom")),
    )
}

#[test]
fn down_grows_the_upper_panel() {
    let mut app = desktop::<VerticalPanels>();
    app.wait_for("id:top").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:top")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0
            .round(),
        110.0
    );
}

#[test]
fn resizable_panels_layout_resize_within_bounds_and_respect_disabled() {
    let mut app = start::<Panels>();
    app.wait_for("text:Left pane").unwrap();
    app.wait_for("text:Right pane").unwrap();

    let left_before = app.screen().layout("id:left").unwrap().unwrap().bounds;
    let right_before = app.screen().layout("id:right").unwrap().unwrap().bounds;
    assert_eq!(left_before.size.width.0.round(), 200.0);
    assert!(right_before.origin.x.0 >= left_before.origin.x.0 + left_before.size.width.0);

    // Drag the handle right by 60pt; left grows from 200 to ~260.
    app.drag(
        "role:adjustable[Resize sidebar]",
        Point::new(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    let left_after = app.screen().layout("id:left").unwrap().unwrap().bounds;
    assert!((left_after.size.width.0 - 260.0).abs() <= 2.0);
    assert!(!app.screen().texts().contains(&"Sizes: none"));

    // Locking prevents further drags from changing panel width.
    app.press("id:lock").unwrap();
    let _ = app.drag(
        "role:adjustable[Resize sidebar]",
        Point::new(px(-50.0), px(0.0)),
        DragOptions::default(),
    );
    let left_locked = app.screen().layout("id:left").unwrap().unwrap().bounds;
    assert_eq!(
        left_locked.size.width.0.round(),
        left_after.size.width.0.round()
    );
}
